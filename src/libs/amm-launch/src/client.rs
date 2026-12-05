use crate::proto::*;
use crate::platform::{self, Conn, RawTerm};
use std::io::{Read, Write};
use std::time::{Duration, Instant};

fn read_line(s: &mut Conn) -> Result<String, String> {
  let mut buf = vec![];
  let mut b = [0u8; 1];
  loop {
    match s.read(&mut b) {
      Ok(1) if b[0] == b'\n' => return String::from_utf8(buf).map_err(|e| e.to_string()),
      Ok(1) => buf.push(b[0]),
      _ => return Err("daemon closed the connection".into()),
    }
  }
}

/// Connect, auto-starting the daemon if none is running.
pub fn connect(auto_start: bool) -> Result<Conn, String> {
  if let Ok(s) = platform::connect() {
    return Ok(s);
  }
  if !auto_start {
    return Err("daemon is not running (start with: amm-launch daemon)".into());
  }
  platform::spawn_daemon_detached()?;
  let t = Instant::now();
  while t.elapsed() < Duration::from_secs(3) {
    if let Ok(s) = platform::connect() {
      return Ok(s);
    }
    std::thread::sleep(Duration::from_millis(100));
  }
  Err("daemon did not start in time".into())
}

pub fn request(req: &Request, auto_start: bool) -> Result<Response, String> {
  let mut s = connect(auto_start)?;
  let mut j = serde_json::to_string(req).map_err(|e| e.to_string())?;
  j.push('\n');
  s.write_all(j.as_bytes()).map_err(|e| e.to_string())?;
  let line = read_line(&mut s)?;
  serde_json::from_str(&line).map_err(|e| e.to_string())
}

fn term_size() -> (u16, u16) {
  platform::term_size()
}

/// Ctrl+] detaches (the child keeps running). Ctrl+C is passed through.
pub const DETACH_KEY: u8 = 0x1d;

pub fn attach(id: u32) -> Result<(), String> {
  let (rows, cols) = term_size();
  let mut s = connect(false)?;
  let mut j = serde_json::to_string(&Request::Attach { id, rows, cols }).map_err(|e| e.to_string())?;
  j.push('\n');
  s.write_all(j.as_bytes()).map_err(|e| e.to_string())?;
  let resp: Response = serde_json::from_str(&read_line(&mut s)?).map_err(|e| e.to_string())?;
  if !resp.ok {
    return Err(resp.error.unwrap_or_default());
  }
  let raw = RawTerm::enter()?;
  eprint!("[attached to {id}; Ctrl+] to detach]\r\n");

  // terminal size watcher
  let mut ws = s.try_clone().map_err(|e| e.to_string())?;
  let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
  let stop2 = stop.clone();
  std::thread::spawn(move || {
    let mut last = (rows, cols);
    while !stop2.load(std::sync::atomic::Ordering::SeqCst) {
      std::thread::sleep(Duration::from_millis(200));
      let cur = term_size();
      if cur != last {
        last = cur;
        if write_frame(&mut ws, F_RESIZE, &resize_payload(cur.0, cur.1)).is_err() {
          break;
        }
      }
    }
  });

  // stdin -> daemon
  let mut ws2 = s.try_clone().map_err(|e| e.to_string())?;
  std::thread::spawn(move || {
    let mut buf = [0u8; 1024];
    let mut stdin = std::io::stdin();
    loop {
      match stdin.read(&mut buf) {
        Ok(0) | Err(_) => break,
        Ok(n) => {
          if let Some(pos) = buf[..n].iter().position(|b| *b == DETACH_KEY) {
            if pos > 0 {
              let _ = write_frame(&mut ws2, F_DATA, &buf[..pos]);
            }
            let _ = write_frame(&mut ws2, F_DETACH, &[]);
            ws2.shutdown();
            break;
          }
          if write_frame(&mut ws2, F_DATA, &buf[..n]).is_err() {
            break;
          }
        }
      }
    }
  });

  // daemon -> stdout
  let mut exited = false;
  let mut out = std::io::stdout();
  while let Ok((t, p)) = read_frame(&mut s) {
    match t {
      F_DATA => {
        let _ = out.write_all(&p);
        let _ = out.flush();
      }
      F_EXIT => {
        exited = true;
        break;
      }
      _ => {}
    }
  }
  stop.store(true, std::sync::atomic::Ordering::SeqCst);
  drop(raw);
  eprintln!("\r\n[{}]", if exited { "process exited" } else { "detached" });
  Ok(())
}
