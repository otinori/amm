//! End-to-end: trust gate, run/ls/stop, and "children die when the daemon is
//! killed with SIGKILL" within 3 seconds (acceptance criterion).
#![cfg(unix)]
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

struct Env {
  dir: tempfile::TempDir,
}

impl Env {
  fn new() -> Self {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("run")).unwrap();
    Env { dir }
  }
  fn profiles(&self) -> PathBuf {
    self.dir.path().join("profiles.amm")
  }
  fn cmd(&self, args: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_amm-launch"));
    c.args(args)
      .env("XDG_RUNTIME_DIR", self.dir.path().join("run"))
      .env("XDG_DATA_HOME", self.dir.path().join("data"))
      .env("AMM_PROFILES", self.profiles())
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(Stdio::piped());
    c
  }
  fn out(&self, args: &[&str]) -> (bool, String) {
    let o = self.cmd(args).output().unwrap();
    (o.status.success(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
  }
  fn trust(&self) {
    let mut ch = self.cmd(&["trust", self.profiles().to_str().unwrap()]).spawn().unwrap();
    use std::io::Write;
    ch.stdin.take().unwrap().write_all(b"y\n").unwrap();
    assert!(ch.wait().unwrap().success());
  }
}

fn alive(pid: u32) -> bool {
  Path::new(&format!("/proc/{pid}")).exists() || unsafe { libc_kill(pid) }
}
unsafe fn libc_kill(pid: u32) -> bool {
  extern "C" {
    fn kill(pid: i32, sig: i32) -> i32;
  }
  kill(pid as i32, 0) == 0
}

fn pid_of(out: &str) -> u32 {
  out.split("pid=").nth(1).unwrap().split_whitespace().next().unwrap().parse().unwrap()
}

#[test]
fn untrusted_then_run_then_children_die_with_daemon() {
  let e = Env::new();
  // a unique marker makes the grandchild easy to find
  std::fs::write(e.profiles(), r#"{"profiles":[{"name":"s","executable":"/bin/sh","args":["-c","sleep 317 & sleep 318"]}]}"#).unwrap();

  let (ok, msg) = e.out(&["run", "s"]);
  assert!(!ok && msg.contains("not trusted"), "untrusted file must be refused: {msg}");

  e.trust();
  let (ok, msg) = e.out(&["run", "s"]);
  assert!(ok, "{msg}");
  let (_, ls) = e.out(&["ls"]);
  assert!(ls.contains("running"), "{ls}");
  let child = pid_of(&ls);
  assert!(alive(child));

  // tamper with the file: must be refused again
  std::fs::write(e.profiles(), r#"{"profiles":[{"name":"s","executable":"/bin/echo"}]}"#).unwrap();
  let (ok, msg) = e.out(&["run", "s"]);
  assert!(!ok && msg.contains("not trusted"), "{msg}");

  // SIGKILL the daemon: the whole tree must disappear within 3 seconds
  let daemon = Command::new("pgrep").args(["-f", "amm-launch.*daemon"]).output().unwrap();
  let _ = daemon; // pgrep may also match the test runner; find via socket owner instead
  let pid_dir = e.dir.path().join("run");
  assert!(pid_dir.join(format!("amm-launch-{}", unsafe { geteuid() })).join("sock").exists());
  let daemon_pid = find_daemon_pid(e.dir.path());
  Command::new("kill").args(["-9", &daemon_pid.to_string()]).status().unwrap();
  let t = Instant::now();
  while alive(child) && t.elapsed() < Duration::from_secs(3) {
    std::thread::sleep(Duration::from_millis(100));
  }
  assert!(!alive(child), "child must be killed within 3s after the daemon is SIGKILLed");
  let leftover = Command::new("pgrep").args(["-f", "sleep 31[78]"]).output().unwrap();
  assert!(String::from_utf8_lossy(&leftover.stdout).trim().is_empty(), "grandchildren must be gone too");
}

extern "C" {
  fn geteuid() -> u32;
}

/// the daemon is the process whose environment has our unique XDG_RUNTIME_DIR and runs `daemon`
fn find_daemon_pid(root: &Path) -> u32 {
  let needle = format!("XDG_RUNTIME_DIR={}", root.join("run").display());
  for entry in std::fs::read_dir("/proc").unwrap().flatten() {
    let Some(pid) = entry.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else { continue };
    let (Ok(cmdline), Ok(environ)) = (std::fs::read(format!("/proc/{pid}/cmdline")), std::fs::read(format!("/proc/{pid}/environ"))) else { continue };
    let cl = String::from_utf8_lossy(&cmdline).replace('\0', " ");
    if cl.contains("amm-launch daemon") && String::from_utf8_lossy(&environ).split('\0').any(|v| v == needle) {
      return pid;
    }
  }
  panic!("daemon not found");
}

#[test]
fn stop_kills_the_process_tree() {
  let e = Env::new();
  std::fs::write(e.profiles(), r#"{"profiles":[{"name":"s","executable":"/bin/sh","args":["-c","sleep 327 & sleep 328"]}]}"#).unwrap();
  e.trust();
  assert!(e.out(&["run", "s"]).0);
  let (_, ls) = e.out(&["ls"]);
  let child = pid_of(&ls);
  assert!(e.out(&["stop", "1"]).0);
  let t = Instant::now();
  while alive(child) && t.elapsed() < Duration::from_secs(4) {
    std::thread::sleep(Duration::from_millis(100));
  }
  assert!(!alive(child));
  let (_, ls) = e.out(&["ls"]);
  assert!(ls.contains("exited"), "{ls}");
  assert!(e.out(&["shutdown"]).0);
}
