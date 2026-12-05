use crate::proto::*;
use crate::sock;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

fn read_line(s: &mut UnixStream) -> Result<String, String> {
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
pub fn connect(auto_start: bool) -> Result<UnixStream, String> {
  let path = sock::socket_path();
  if let Ok(s) = UnixStream::connect(&path) {
    return Ok(s);
  }
  if !auto_start {
    return Err("daemon is not running (start with: amm-launch daemon)".into());
  }
  spawn_daemon()?;
  let t = Instant::now();
  while t.elapsed() < Duration::from_secs(3) {
    if let Ok(s) = UnixStream::connect(&path) {
      return Ok(s);
    }
    std::thread::sleep(Duration::from_millis(100));
  }
  Err("daemon did not start in time".into())
}

fn spawn_daemon() -> Result<(), String> {
  use std::os::unix::process::CommandExt;
  let exe = std::env::current_exe().map_err(|e| e.to_string())?;
  let mut c = std::process::Command::new(exe);
  c.arg("daemon").stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
  unsafe {
    c.pre_exec(|| {
      libc::setsid();
      Ok(())
    });
  }
  c.spawn().map(|_| ()).map_err(|e| e.to_string())
}

pub fn request(req: &Request, auto_start: bool) -> Result<Response, String> {
  let mut s = connect(auto_start)?;
  let mut j = serde_json::to_string(req).map_err(|e| e.to_string())?;
  j.push('\n');
  s.write_all(j.as_bytes()).map_err(|e| e.to_string())?;
  let line = read_line(&mut s)?;
  serde_json::from_str(&line).map_err(|e| e.to_string())
}

struct RawMode(libc::termios);
impl RawMode {
  fn enter() -> Result<Self, String> {
    unsafe {
      let mut t: libc::termios = std::mem::zeroed();
      if libc::tcgetattr(0, &mut t) != 0 {
        return Err("stdin is not a terminal".into());
      }
      let orig = t;
      libc::cfmakeraw(&mut t);
      libc::tcsetattr(0, libc::TCSANOW, &t);
      Ok(RawMode(orig))
    }
  }
}
impl Drop for RawMode {
  fn drop(&mut self) {
    unsafe { libc::tcsetattr(0, libc::TCSANOW, &self.0) };
  }
}

fn term_size() -> (u16, u16) {
  unsafe {
    let mut ws: libc::winsize = std::mem::zeroed();
    if libc::ioctl(1, libc::TIOCGWINSZ, &mut ws) == 0 && ws.ws_row > 0 && ws.ws_col > 0 {
      (ws.ws_row, ws.ws_col)
    } else {
      (24, 80)
    }
  }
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
  let raw = RawMode::enter()?;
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
            let _ = ws2.shutdown(std::net::Shutdown::Both);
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
