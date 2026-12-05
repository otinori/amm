//! Resident daemon: owns every child CLI (as a PTY), serves the IPC socket.
use crate::proto::*;
use crate::sock;
use crate::watchdog::{self, WatchdogHandle};
use portable_pty::{native_pty_system, CommandBuilder, MasterPty, PtySize};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const SCROLLBACK: usize = 64 * 1024;
static SIGNALLED: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(_: libc::c_int) {
  SIGNALLED.store(true, Ordering::SeqCst);
}

struct ChildEntry {
  id: u32,
  profile: String,
  pid: u32,
  pgid: i32,
  master: Mutex<Box<dyn MasterPty + Send>>,
  writer: Mutex<Box<dyn Write + Send>>,
  scroll: Mutex<Vec<u8>>,
  subs: Mutex<Vec<(u64, UnixStream)>>,
  alive: AtomicBool,
}

struct State {
  children: Mutex<BTreeMap<u32, Arc<ChildEntry>>>,
  next_id: AtomicU32,
  next_sub: AtomicU64,
  watchdog: Mutex<WatchdogHandle>,
  shutdown: AtomicBool,
  trust_list: PathBuf,
}

/// Trust gate shared by `run` (review S1). Pure for testing.
pub fn check_trusted(trust_list: &Path, profiles_path: &Path) -> Result<(), String> {
  if amm_profile::is_trusted_in(trust_list, profiles_path) {
    Ok(())
  } else {
    Err(format!(
      "profiles file is not trusted (new or changed since approval): {}\nreview it, then run: amm-launch trust \"{}\"",
      profiles_path.display(),
      profiles_path.display()
    ))
  }
}

fn expand_home(p: &str) -> PathBuf {
  if let Some(rest) = p.strip_prefix("~/") {
    if let Some(h) = std::env::var_os("HOME") {
      return PathBuf::from(h).join(rest);
    }
  }
  PathBuf::from(p)
}

pub fn run_daemon(trust_list: PathBuf) -> Result<(), String> {
  let dir = sock::socket_dir();
  sock::ensure_private_dir(&dir).map_err(|e| e.to_string())?;
  let path = sock::socket_path();
  if path.exists() {
    if UnixStream::connect(&path).is_ok() {
      return Err("another amm-launch daemon is already running".into());
    }
    let _ = std::fs::remove_file(&path); // stale
  }
  // Bind under a tight umask so the socket is never briefly group/world accessible.
  let old = unsafe { libc::umask(0o177) };
  let listener = UnixListener::bind(&path);
  unsafe { libc::umask(old) };
  let listener = listener.map_err(|e| e.to_string())?;
  listener.set_nonblocking(true).map_err(|e| e.to_string())?;
  unsafe {
    libc::signal(libc::SIGTERM, on_signal as *const () as usize);
    libc::signal(libc::SIGINT, on_signal as *const () as usize);
    libc::signal(libc::SIGPIPE, libc::SIG_IGN);
  }
  let wd = WatchdogHandle::spawn().map_err(|e| format!("watchdog: {e}"))?;
  let state = Arc::new(State {
    children: Mutex::new(BTreeMap::new()),
    next_id: AtomicU32::new(1),
    next_sub: AtomicU64::new(1),
    watchdog: Mutex::new(wd),
    shutdown: AtomicBool::new(false),
    trust_list,
  });
  while !SIGNALLED.load(Ordering::SeqCst) && !state.shutdown.load(Ordering::SeqCst) {
    // watchdog gone -> we must not keep children alive unprotected
    if !state.watchdog.lock().unwrap_or_else(|e| e.into_inner()).is_alive() {
      eprintln!("watchdog died; shutting down");
      break;
    }
    match listener.accept() {
      Ok((s, _)) => {
        let st = state.clone();
        std::thread::spawn(move || handle_conn(s, st));
      }
      Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(100)),
      Err(_) => std::thread::sleep(Duration::from_millis(100)),
    }
  }
  kill_all(&state);
  let _ = std::fs::remove_file(&path);
  Ok(())
}

fn kill_all(state: &Arc<State>) {
  let groups: Vec<i32> = state.children.lock().unwrap_or_else(|e| e.into_inner()).values().filter(|c| c.alive.load(Ordering::SeqCst)).map(|c| c.pgid).collect();
  watchdog::kill_groups(&groups);
  let mut wd = state.watchdog.lock().unwrap_or_else(|e| e.into_inner());
  for g in groups {
    let _ = wd.del(g);
  }
}

fn read_line(s: &mut UnixStream) -> Option<String> {
  let mut buf = vec![];
  let mut b = [0u8; 1];
  loop {
    match s.read(&mut b) {
      Ok(1) => {
        if b[0] == b'\n' {
          return String::from_utf8(buf).ok();
        }
        buf.push(b[0]);
        if buf.len() > 64 * 1024 {
          return None;
        }
      }
      _ => return None,
    }
  }
}

fn send(s: &mut UnixStream, r: &Response) {
  if let Ok(mut j) = serde_json::to_string(r) {
    j.push('\n');
    let _ = s.write_all(j.as_bytes());
  }
}

fn handle_conn(mut s: UnixStream, state: Arc<State>) {
  // review S2: only the same OS user may talk to the daemon.
  if !sock::is_same_user(&s) {
    return;
  }
  let _ = s.set_nonblocking(false);
  let Some(line) = read_line(&mut s) else { return };
  let req: Request = match serde_json::from_str(&line) {
    Ok(r) => r,
    Err(e) => return send(&mut s, &Response::err(format!("bad request: {e}"))),
  };
  match req {
    Request::Run { profile, profiles_path, cwd } => match do_run(&state, &profile, &profiles_path, cwd.as_deref()) {
      Ok(id) => send(&mut s, &Response { ok: true, id: Some(id), ..Default::default() }),
      Err(e) => send(&mut s, &Response::err(e)),
    },
    Request::Ls => {
      let items = state
        .children
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .values()
        .map(|c| Item { id: c.id, profile: c.profile.clone(), pid: c.pid, alive: c.alive.load(Ordering::SeqCst) })
        .collect();
      send(&mut s, &Response { ok: true, items, ..Default::default() })
    }
    Request::Stop { id } => {
      let c = state.children.lock().unwrap_or_else(|e| e.into_inner()).get(&id).cloned();
      match c {
        Some(c) if c.alive.load(Ordering::SeqCst) => {
          let g = c.pgid;
          unsafe { libc::killpg(g, libc::SIGTERM) };
          std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(1500));
            unsafe { libc::killpg(g, libc::SIGKILL) }; // ESRCH if already gone: harmless
          });
          send(&mut s, &Response::ok())
        }
        Some(_) => send(&mut s, &Response::err("already exited")),
        None => send(&mut s, &Response::err(format!("no such id: {id}"))),
      }
    }
    Request::Shutdown => {
      send(&mut s, &Response::ok());
      state.shutdown.store(true, Ordering::SeqCst);
    }
    Request::Attach { id, rows, cols } => do_attach(s, &state, id, rows, cols),
  }
}

fn do_run(state: &Arc<State>, profile: &str, profiles_path: &str, cwd: Option<&str>) -> Result<u32, String> {
  let path = PathBuf::from(profiles_path);
  check_trusted(&state.trust_list, &path)?; // review S1
  let profiles = amm_profile::load_profiles(&path)?;
  let p = profiles.iter().find(|p| p.name == profile).ok_or_else(|| {
    format!("no such profile '{profile}'. available: {}", profiles.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", "))
  })?;
  let exe = amm_profile::resolve_executable(&p.executable);
  let mut cmd = CommandBuilder::new(&exe);
  cmd.args(amm_profile::effective_args(p));
  let wd = cwd.map(expand_home).or_else(|| p.working_directory.as_deref().filter(|w| !w.trim().is_empty()).map(expand_home));
  if let Some(wd) = wd {
    if !wd.is_dir() {
      return Err(format!("working directory does not exist: {}", wd.display()));
    }
    cmd.cwd(wd);
  }
  let pair = native_pty_system().openpty(PtySize { rows: 24, cols: 80, pixel_width: 0, pixel_height: 0 }).map_err(|e| e.to_string())?;
  let mut child = pair.slave.spawn_command(cmd).map_err(|e| format!("spawn {exe}: {e}"))?;
  drop(pair.slave);
  let pid = child.process_id().ok_or("no pid")?;
  let pgid = pid as i32; // portable-pty makes the child a session/group leader (setsid)
  let reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
  let writer = pair.master.take_writer().map_err(|e| e.to_string())?;
  state.watchdog.lock().unwrap_or_else(|e| e.into_inner()).add(pgid).map_err(|e| {
    unsafe { libc::killpg(pgid, libc::SIGKILL) };
    format!("watchdog registration failed (child killed): {e}")
  })?;
  let id = state.next_id.fetch_add(1, Ordering::SeqCst);
  let entry = Arc::new(ChildEntry {
    id,
    profile: p.name.clone(),
    pid,
    pgid,
    master: Mutex::new(pair.master),
    writer: Mutex::new(writer),
    scroll: Mutex::new(vec![]),
    subs: Mutex::new(vec![]),
    alive: AtomicBool::new(true),
  });
  state.children.lock().unwrap_or_else(|e| e.into_inner()).insert(id, entry.clone());
  let st = state.clone();
  std::thread::spawn(move || {
    pump_output(reader, &entry);
    let _ = child.wait();
    entry.alive.store(false, Ordering::SeqCst);
    // reap leftovers of the group, then stop watching it (avoids pgid reuse hazards)
    unsafe { libc::killpg(entry.pgid, libc::SIGKILL) };
    let _ = st.watchdog.lock().unwrap_or_else(|e| e.into_inner()).del(entry.pgid);
    let mut subs = entry.subs.lock().unwrap_or_else(|e| e.into_inner());
    for (_, s) in subs.iter_mut() {
      let _ = write_frame(s, F_EXIT, &[]);
      let _ = s.shutdown(std::net::Shutdown::Both);
    }
    subs.clear();
  });
  Ok(id)
}

fn pump_output(mut reader: Box<dyn Read + Send>, e: &Arc<ChildEntry>) {
  let mut buf = [0u8; 8192];
  loop {
    let n = match reader.read(&mut buf) {
      Ok(0) | Err(_) => break,
      Ok(n) => n,
    };
    {
      let mut sc = e.scroll.lock().unwrap_or_else(|x| x.into_inner());
      sc.extend_from_slice(&buf[..n]);
      if sc.len() > SCROLLBACK {
        let cut = sc.len() - SCROLLBACK;
        sc.drain(0..cut);
      }
    }
    let mut subs = e.subs.lock().unwrap_or_else(|x| x.into_inner());
    subs.retain_mut(|(_, s)| write_frame(s, F_DATA, &buf[..n]).is_ok());
  }
}

fn do_attach(mut s: UnixStream, state: &Arc<State>, id: u32, rows: u16, cols: u16) {
  let Some(c) = state.children.lock().unwrap_or_else(|e| e.into_inner()).get(&id).cloned() else {
    return send(&mut s, &Response::err(format!("no such id: {id}")));
  };
  if !c.alive.load(Ordering::SeqCst) {
    return send(&mut s, &Response::err("already exited"));
  }
  if rows > 0 && cols > 0 {
    let _ = c.master.lock().unwrap_or_else(|e| e.into_inner()).resize(PtySize { rows, cols, pixel_width: 0, pixel_height: 0 });
  }
  send(&mut s, &Response::ok());
  let token = state.next_sub.fetch_add(1, Ordering::SeqCst);
  {
    // replay scrollback and register under the same lock so no output is lost/duplicated
    let sc = c.scroll.lock().unwrap_or_else(|e| e.into_inner());
    let Ok(mut w) = s.try_clone() else { return };
    let _ = w.set_write_timeout(Some(Duration::from_millis(500)));
    if write_frame(&mut w, F_DATA, &sc).is_err() {
      return;
    }
    c.subs.lock().unwrap_or_else(|e| e.into_inner()).push((token, w));
  }
  loop {
    match read_frame(&mut s) {
      Ok((F_DATA, p)) => {
        let mut w = c.writer.lock().unwrap_or_else(|e| e.into_inner());
        if w.write_all(&p).and_then(|_| w.flush()).is_err() {
          break;
        }
      }
      Ok((F_RESIZE, p)) => {
        if let Some((r, co)) = parse_resize(&p) {
          let _ = c.master.lock().unwrap_or_else(|e| e.into_inner()).resize(PtySize { rows: r, cols: co, pixel_width: 0, pixel_height: 0 });
        }
      }
      Ok((F_DETACH, _)) | Err(_) => break,
      Ok(_) => {}
    }
  }
  c.subs.lock().unwrap_or_else(|e| e.into_inner()).retain(|(t, _)| *t != token);
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn untrusted_profiles_refuse_to_run() {
    let d = tempfile::tempdir().unwrap();
    let list = d.path().join("t.json");
    let prof = d.path().join("p.amm");
    std::fs::write(&prof, r#"{"profiles":[{"name":"x","executable":"/bin/sh"}]}"#).unwrap();
    let e = check_trusted(&list, &prof).unwrap_err();
    assert!(e.contains("not trusted") && e.contains("amm-launch trust"));
    amm_profile::mark_trusted_in(&list, &prof).unwrap();
    assert!(check_trusted(&list, &prof).is_ok());
    std::fs::write(&prof, r#"{"profiles":[{"name":"x","executable":"/bin/evil"}]}"#).unwrap();
    assert!(check_trusted(&list, &prof).is_err(), "changed content -> re-confirm");
  }
}
