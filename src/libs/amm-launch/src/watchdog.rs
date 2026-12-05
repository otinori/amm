//! Parent-death protection (design #7). The daemon keeps the write end of a
//! pipe open to a small watchdog process. If the daemon dies for ANY reason
//! (SIGKILL, crash) the OS closes that pipe, the watchdog sees EOF and kills
//! every registered child process group. The daemon in turn shuts down if
//! the watchdog disappears, so neither side can outlive the other.
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};

pub struct WatchdogHandle {
  child: Child,
  stdin: std::process::ChildStdin,
}

impl WatchdogHandle {
  /// Spawn `<current exe> __watchdog` in its own session.
  pub fn spawn() -> std::io::Result<Self> {
    use std::os::unix::process::CommandExt;
    let exe = std::env::current_exe()?;
    let mut cmd = Command::new(exe);
    cmd.arg("__watchdog").stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
    unsafe {
      cmd.pre_exec(|| {
        libc::setsid();
        Ok(())
      });
    }
    let mut child = cmd.spawn()?;
    let stdin = child.stdin.take().ok_or_else(|| std::io::Error::other("no watchdog stdin"))?;
    Ok(WatchdogHandle { child, stdin })
  }

  pub fn add(&mut self, pgid: i32) -> std::io::Result<()> {
    writeln!(self.stdin, "add {pgid}")?;
    self.stdin.flush()
  }

  pub fn del(&mut self, pgid: i32) -> std::io::Result<()> {
    writeln!(self.stdin, "del {pgid}")?;
    self.stdin.flush()
  }

  /// false once the watchdog process is gone.
  pub fn is_alive(&mut self) -> bool {
    matches!(self.child.try_wait(), Ok(None))
  }

  pub fn pid(&self) -> u32 {
    self.child.id()
  }
}

/// Entry point of the watchdog process: read "add N"/"del N" until EOF, then
/// kill every remaining group (TERM, brief grace, KILL).
pub fn run_watchdog() {
  let mut groups: Vec<i32> = vec![];
  for line in BufReader::new(std::io::stdin()).lines() {
    let Ok(line) = line else { break };
    let mut it = line.split_whitespace();
    match (it.next(), it.next().and_then(|n| n.parse::<i32>().ok())) {
      (Some("add"), Some(g)) if g > 1 => groups.push(g),
      (Some("del"), Some(g)) => groups.retain(|x| *x != g),
      _ => {}
    }
  }
  kill_groups(&groups);
}

pub fn kill_groups(groups: &[i32]) {
  for g in groups {
    unsafe { libc::killpg(*g, libc::SIGTERM) };
  }
  std::thread::sleep(std::time::Duration::from_millis(1500));
  for g in groups {
    unsafe { libc::killpg(*g, libc::SIGKILL) };
  }
}
