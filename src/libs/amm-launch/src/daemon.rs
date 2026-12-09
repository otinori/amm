//! Resident daemon: owns every child CLI (as a PTY), serves the IPC endpoint.
use crate::platform::{self, Conn, Group, Guard, Listener};
use crate::proto::*;
use portable_pty::{native_pty_system, CommandBuilder, MasterPty, PtySize};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const SCROLLBACK: usize = 64 * 1024;
static SIGNALLED: AtomicBool = AtomicBool::new(false);

struct ChildEntry {
  id: u32,
  profile: String,
  pid: u32,
  group: Group,
  master: Mutex<Box<dyn MasterPty + Send>>,
  writer: Mutex<Box<dyn Write + Send>>,
  scroll: Mutex<Vec<u8>>,
  subs: Mutex<Vec<(u64, Conn)>>,
  alive: AtomicBool,
}

struct State {
  children: Mutex<BTreeMap<u32, Arc<ChildEntry>>>,
  next_id: AtomicU32,
  next_sub: AtomicU64,
  guard: Guard,
  shutdown: AtomicBool,
  trust_list: PathBuf,
}

/// Trust gate shared by `run` (review S1). Pure for testing.
pub fn check_trusted(trust_list: &Path, profiles_path: &Path) -> Result<(), String> {
  if amm_profile::is_trusted_in(trust_list, profiles_path) {
    Ok(())
  } else {
    Err(not_trusted_message(profiles_path))
  }
}

/// Load the profiles and check trust on the same single read of the file, so a file
/// swapped between the check and the use cannot run unapproved content.
pub fn load_trusted_profiles(trust_list: &Path, profiles_path: &Path) -> Result<Vec<amm_profile::LaunchProfile>, String> {
  let loaded = amm_profile::load_profiles_once(profiles_path)?;
  if amm_profile::is_hash_trusted_in(trust_list, profiles_path, &loaded.content_hash) {
    Ok(loaded.profiles)
  } else {
    Err(not_trusted_message(profiles_path))
  }
}

fn not_trusted_message(profiles_path: &Path) -> String {
  {
    format!(
      "profiles file is not trusted (new or changed since approval): {}\nreview it, then run: amm-launch trust \"{}\"",
      profiles_path.display(),
      profiles_path.display()
    )
  }
}

fn expand_home(p: &str) -> PathBuf {
  if let Some(rest) = p.strip_prefix("~/").or_else(|| p.strip_prefix("~\\")) {
    if let Some(h) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
      return PathBuf::from(h).join(rest);
    }
  }
  PathBuf::from(p)
}

pub fn run_daemon(trust_list: PathBuf) -> Result<(), String> {
  let listener = Listener::bind()?;
  platform::install_shutdown_signals(&SIGNALLED);
  // Parent-death protection FIRST: no child may exist outside it.
  let guard = Guard::new()?;
  let state = Arc::new(State {
    children: Mutex::new(BTreeMap::new()),
    next_id: AtomicU32::new(1),
    next_sub: AtomicU64::new(1),
    guard,
    shutdown: AtomicBool::new(false),
    trust_list,
  });
  {
    let st = state.clone();
    std::thread::spawn(move || loop {
      match listener.accept() {
        Ok(c) => {
          let st = st.clone();
          std::thread::spawn(move || handle_conn(c, st));
        }
        Err(_) => std::thread::sleep(Duration::from_millis(100)),
      }
    });
  }
  while !SIGNALLED.load(Ordering::SeqCst) && !state.shutdown.load(Ordering::SeqCst) {
    if !state.guard.healthy() {
      eprintln!("protection helper died; shutting down");
      break;
    }
    std::thread::sleep(Duration::from_millis(100));
  }
  kill_all(&state);
  platform::cleanup_endpoint();
  Ok(())
}

fn kill_all(state: &Arc<State>) {
  let children = state.children.lock().unwrap_or_else(|e| e.into_inner());
  let alive: Vec<&Group> = children.values().filter(|c| c.alive.load(Ordering::SeqCst)).map(|c| &c.group).collect();
  state.guard.shutdown_all(&alive);
}

fn read_line(s: &mut Conn) -> Option<String> {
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

fn send(s: &mut Conn, r: &Response) {
  if let Ok(mut j) = serde_json::to_string(r) {
    j.push('\n');
    let _ = s.write_all(j.as_bytes());
  }
}

fn handle_conn(mut s: Conn, state: Arc<State>) {
  // review S2: Listener::accept already rejected other OS users / remote clients.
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
          state.guard.terminate(&c.group);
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
  let profiles = load_trusted_profiles(&state.trust_list, &path)?; // review S1 (check + load on one read)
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
  #[cfg(windows)]
  let raw: Option<isize> = child.as_raw_handle().map(|h| h as isize);
  #[cfg(not(windows))]
  let raw: Option<isize> = None;
  let reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
  let writer = pair.master.take_writer().map_err(|e| e.to_string())?;
  let group = state.guard.protect(pid, raw)?;
  let id = state.next_id.fetch_add(1, Ordering::SeqCst);
  let entry = Arc::new(ChildEntry {
    id,
    profile: p.name.clone(),
    pid,
    group,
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
    st.guard.release(&entry.group);
    let mut subs = entry.subs.lock().unwrap_or_else(|e| e.into_inner());
    for (_, s) in subs.iter_mut() {
      let _ = write_frame(s, F_EXIT, &[]);
      s.shutdown();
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

fn do_attach(mut s: Conn, state: &Arc<State>, id: u32, rows: u16, cols: u16) {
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
    w.set_write_timeout(Some(Duration::from_millis(500)));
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
