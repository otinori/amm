//! Unix platform layer: UDS (0700 dir, 0600 socket, peer-UID check) and
//! watchdog-based "children die with the daemon" protection.
use crate::sock;
use crate::watchdog::{self, WatchdogHandle};
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::Mutex;
use std::time::Duration;

pub struct Conn(UnixStream);
impl Read for Conn {
  fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
    self.0.read(b)
  }
}
impl Write for Conn {
  fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
    self.0.write(b)
  }
  fn flush(&mut self) -> std::io::Result<()> {
    self.0.flush()
  }
}
impl Conn {
  pub fn try_clone(&self) -> std::io::Result<Conn> {
    self.0.try_clone().map(Conn)
  }
  pub fn shutdown(&self) {
    let _ = self.0.shutdown(std::net::Shutdown::Both);
  }
  pub fn set_write_timeout(&self, d: Option<Duration>) {
    let _ = self.0.set_write_timeout(d);
  }
}

pub struct Listener(UnixListener);
impl Listener {
  pub fn bind() -> Result<Self, String> {
    let dir = sock::socket_dir();
    sock::ensure_private_dir(&dir).map_err(|e| e.to_string())?;
    let path = sock::socket_path();
    if path.exists() {
      if UnixStream::connect(&path).is_ok() {
        return Err("another amm-launch daemon is already running".into());
      }
      let _ = std::fs::remove_file(&path); // stale
    }
    // tight umask: the socket is never briefly group/world accessible
    let old = unsafe { libc::umask(0o177) };
    let l = UnixListener::bind(&path);
    unsafe { libc::umask(old) };
    l.map(Listener).map_err(|e| e.to_string())
  }
  /// Blocks; connections from another OS user are dropped (review S2).
  pub fn accept(&self) -> std::io::Result<Conn> {
    loop {
      let (s, _) = self.0.accept()?;
      if sock::is_same_user(&s) {
        return Ok(Conn(s));
      }
    }
  }
}

/// security: before anything is sent, the socket directory must be ours and private (0700), and
/// the process on the other end must be the same user - otherwise another local user who got
/// there first could answer requests (and read what is sent) in place of the daemon.
pub fn connect() -> std::io::Result<Conn> {
  sock::ensure_private_dir(&sock::socket_dir())?;
  let s = UnixStream::connect(sock::socket_path())?;
  if !sock::is_same_user(&s) {
    return Err(std::io::Error::other("refusing to use a daemon socket served by another user"));
  }
  Ok(Conn(s))
}

pub fn cleanup_endpoint() {
  let _ = std::fs::remove_file(sock::socket_path());
}

pub fn spawn_daemon_detached() -> Result<(), String> {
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

pub fn install_shutdown_signals(flag: &'static std::sync::atomic::AtomicBool) {
  use std::sync::atomic::{AtomicPtr, Ordering};
  static FLAG: AtomicPtr<std::sync::atomic::AtomicBool> = AtomicPtr::new(std::ptr::null_mut());
  extern "C" fn on_signal(_: libc::c_int) {
    let p = FLAG.load(Ordering::SeqCst);
    if !p.is_null() {
      unsafe { (*p).store(true, Ordering::SeqCst) };
    }
  }
  FLAG.store(flag as *const _ as *mut _, Ordering::SeqCst);
  unsafe {
    libc::signal(libc::SIGTERM, on_signal as *const () as usize);
    libc::signal(libc::SIGINT, on_signal as *const () as usize);
    libc::signal(libc::SIGPIPE, libc::SIG_IGN);
  }
}

/// One process group per child (portable-pty makes the child a session leader).
pub struct Group {
  pgid: i32,
}

pub struct Guard {
  wd: Mutex<WatchdogHandle>,
}

impl Guard {
  pub fn new() -> Result<Self, String> {
    WatchdogHandle::spawn().map(|w| Guard { wd: Mutex::new(w) }).map_err(|e| format!("watchdog: {e}"))
  }

  pub fn healthy(&self) -> bool {
    self.wd.lock().unwrap_or_else(|e| e.into_inner()).is_alive()
  }

  pub fn protect(&self, pid: u32, _raw_handle: Option<isize>) -> Result<Group, String> {
    let pgid = pid as i32;
    self.wd.lock().unwrap_or_else(|e| e.into_inner()).add(pgid).map_err(|e| {
      unsafe { libc::killpg(pgid, libc::SIGKILL) };
      format!("watchdog registration failed (child killed): {e}")
    })?;
    Ok(Group { pgid })
  }

  /// Graceful stop: SIGTERM, then SIGKILL after a grace period.
  pub fn terminate(&self, g: &Group) {
    let pg = g.pgid;
    unsafe { libc::killpg(pg, libc::SIGTERM) };
    std::thread::spawn(move || {
      std::thread::sleep(Duration::from_millis(1500));
      unsafe { libc::killpg(pg, libc::SIGKILL) }; // ESRCH if gone: harmless
    });
  }

  /// The child exited: reap stragglers and stop watching (avoids pgid reuse hazards).
  pub fn release(&self, g: &Group) {
    unsafe { libc::killpg(g.pgid, libc::SIGKILL) };
    let _ = self.wd.lock().unwrap_or_else(|e| e.into_inner()).del(g.pgid);
  }

  pub fn shutdown_all(&self, groups: &[&Group]) {
    let ids: Vec<i32> = groups.iter().map(|g| g.pgid).collect();
    watchdog::kill_groups(&ids);
    for g in groups {
      let _ = self.wd.lock().unwrap_or_else(|e| e.into_inner()).del(g.pgid);
    }
  }
}

pub struct RawTerm(libc::termios);
impl RawTerm {
  pub fn enter() -> Result<Self, String> {
    unsafe {
      let mut t: libc::termios = std::mem::zeroed();
      if libc::tcgetattr(0, &mut t) != 0 {
        return Err("stdin is not a terminal".into());
      }
      let orig = t;
      libc::cfmakeraw(&mut t);
      libc::tcsetattr(0, libc::TCSANOW, &t);
      Ok(RawTerm(orig))
    }
  }
}
impl Drop for RawTerm {
  fn drop(&mut self) {
    unsafe { libc::tcsetattr(0, libc::TCSANOW, &self.0) };
  }
}

pub fn term_size() -> (u16, u16) {
  unsafe {
    let mut ws: libc::winsize = std::mem::zeroed();
    if libc::ioctl(1, libc::TIOCGWINSZ, &mut ws) == 0 && ws.ws_row > 0 && ws.ws_col > 0 {
      (ws.ws_row, ws.ws_col)
    } else {
      (24, 80)
    }
  }
}
