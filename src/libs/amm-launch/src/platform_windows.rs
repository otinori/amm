//! Windows platform layer: Named Pipe restricted to the current user (+ remote
//! clients rejected, first-instance flag against squatting) and Job Objects
//! (KILL_ON_JOB_CLOSE) so every child dies with the daemon.
//! NOTE: compile-checked via the windows-gnu target; NOT yet run on real Windows.
use std::fs::File;
use std::io::{Read, Write};
use std::os::windows::io::{FromRawHandle, RawHandle};
use std::sync::Mutex;
use std::time::Duration;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, LocalFree, ERROR_PIPE_CONNECTED, HANDLE, HLOCAL};
use windows::Win32::Security::Authorization::{ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW};
use windows::Win32::Security::{GetTokenInformation, TokenUser, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER};
use windows::Win32::Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX};
use windows::Win32::System::Console::*;
use windows::Win32::System::JobObjects::*;
use windows::Win32::System::Pipes::*;
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION};

fn pipe_name() -> String {
  format!(r"\\.\pipe\amm-launch-{}", std::env::var("USERNAME").unwrap_or_else(|_| "unknown".into()))
}

fn wide(s: &str) -> Vec<u16> {
  s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn current_user_sid_string() -> windows::core::Result<String> {
  unsafe {
    let mut token = HANDLE::default();
    OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)?;
    let mut len = 0u32;
    let _ = GetTokenInformation(token, TokenUser, None, 0, &mut len);
    let mut buf = vec![0u8; len as usize];
    let r = GetTokenInformation(token, TokenUser, Some(buf.as_mut_ptr() as *mut _), len, &mut len);
    let _ = CloseHandle(token);
    r?;
    let tu = &*(buf.as_ptr() as *const TOKEN_USER);
    let mut sid = windows::core::PWSTR::null();
    ConvertSidToStringSidW(tu.User.Sid, &mut sid)?;
    let out = sid.to_string();
    let _ = LocalFree(Some(HLOCAL(sid.0 as *mut core::ffi::c_void)));
    out.map_err(|_| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))
  }
}

/// DACL with exactly one ACE: current user, generic-all (same approach as amm's mcp.rs).
fn user_only_attrs() -> Result<SECURITY_ATTRIBUTES, String> {
  let sid = current_user_sid_string().map_err(|e| e.to_string())?;
  let sddl = wide(&format!("D:(A;;GA;;;{sid})"));
  let mut psd = PSECURITY_DESCRIPTOR::default();
  unsafe { ConvertStringSecurityDescriptorToSecurityDescriptorW(PCWSTR(sddl.as_ptr()), 1, &mut psd, None) }.map_err(|e| e.to_string())?;
  Ok(SECURITY_ATTRIBUTES { nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: psd.0, bInheritHandle: windows::core::BOOL(0) })
}

pub struct Conn(File);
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
  /// Server side: end the instance. Clients just drop the handle.
  pub fn shutdown(&self) {
    use std::os::windows::io::AsRawHandle;
    unsafe {
      let _ = DisconnectNamedPipe(HANDLE(self.0.as_raw_handle()));
    }
  }
  /// Not available for synchronous pipe handles (documented limitation).
  pub fn set_write_timeout(&self, _d: Option<Duration>) {}
}

struct SendAttrs(SECURITY_ATTRIBUTES);
unsafe impl Send for SendAttrs {}
unsafe impl Sync for SendAttrs {}

pub struct Listener {
  name: Vec<u16>,
  attrs: SendAttrs,
  next: Mutex<isize>,
}

fn create_instance(name: &[u16], attrs: &SECURITY_ATTRIBUTES, first: bool) -> Result<isize, String> {
  let mut open_mode = PIPE_ACCESS_DUPLEX;
  if first {
    open_mode |= FILE_FLAG_FIRST_PIPE_INSTANCE;
  }
  let h = unsafe {
    CreateNamedPipeW(
      PCWSTR(name.as_ptr()),
      open_mode,
      PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
      PIPE_UNLIMITED_INSTANCES,
      64 * 1024,
      64 * 1024,
      0,
      Some(attrs as *const _),
    )
  };
  if h.is_invalid() {
    return Err(format!("CreateNamedPipe: {}", std::io::Error::last_os_error()));
  }
  Ok(h.0 as isize)
}

impl Listener {
  pub fn bind() -> Result<Self, String> {
    let name = wide(&pipe_name());
    let attrs = user_only_attrs()?;
    // FILE_FLAG_FIRST_PIPE_INSTANCE fails if a daemon (or a squatter) already owns the name.
    let first = create_instance(&name, &attrs, true).map_err(|e| format!("{e} (is another amm-launch daemon already running?)"))?;
    Ok(Listener { name, attrs: SendAttrs(attrs), next: Mutex::new(first) })
  }

  pub fn accept(&self) -> std::io::Result<Conn> {
    let h = {
      let mut n = self.next.lock().unwrap_or_else(|e| e.into_inner());
      let cur = *n;
      *n = create_instance(&self.name, &self.attrs.0, false).map_err(std::io::Error::other)?;
      cur
    };
    let handle = HANDLE(h as *mut core::ffi::c_void);
    // The instance was created before the next one, so a client that connected
    // meanwhile makes ConnectNamedPipe report ERROR_PIPE_CONNECTED: that is success.
    if let Err(e) = unsafe { ConnectNamedPipe(handle, None) } {
      if e.code() != ERROR_PIPE_CONNECTED.to_hresult() {
        unsafe {
          let _ = CloseHandle(handle);
        }
        return Err(std::io::Error::other(e.to_string()));
      }
    }
    Ok(Conn(unsafe { File::from_raw_handle(h as RawHandle) }))
  }
}

/// The user SID of a token, as a buffer holding a TOKEN_USER (the SID points into it).
unsafe fn token_user(token: HANDLE) -> Option<Vec<u8>> {
  let mut len = 0u32;
  let _ = GetTokenInformation(token, TokenUser, None, 0, &mut len);
  if len == 0 {
    return None;
  }
  let mut buf = vec![0u8; len as usize];
  GetTokenInformation(token, TokenUser, Some(buf.as_mut_ptr() as *mut _), len, &mut len).ok()?;
  Some(buf)
}

/// security: the pipe name is predictable, so another local user can create it first. Before any
/// request is sent, the process serving the pipe must run as the current user.
fn verify_server_is_current_user(pipe: &File) -> std::io::Result<()> {
  use std::os::windows::io::AsRawHandle;
  use windows::Win32::Security::EqualSid;
  let deny = |what: &str| std::io::Error::new(std::io::ErrorKind::PermissionDenied, format!("refusing to use the amm-launch pipe ({what}); its server is not running as the current user"));
  unsafe {
    let mut pid = 0u32;
    GetNamedPipeServerProcessId(HANDLE(pipe.as_raw_handle()), &mut pid).map_err(|_| deny("could not identify its process"))?;
    let server = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).map_err(|_| deny("its process cannot be inspected"))?;
    let mut server_token = HANDLE::default();
    let opened = OpenProcessToken(server, TOKEN_QUERY, &mut server_token);
    let _ = CloseHandle(server);
    opened.map_err(|_| deny("its token cannot be read"))?;
    let mut own_token = HANDLE::default();
    let own_opened = OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut own_token);
    let users = if own_opened.is_ok() { (token_user(server_token), token_user(own_token)) } else { (None, None) };
    let _ = CloseHandle(server_token);
    if own_opened.is_ok() {
      let _ = CloseHandle(own_token);
    }
    match users {
      (Some(s), Some(o)) => {
        let (s_sid, o_sid) = ((*(s.as_ptr() as *const TOKEN_USER)).User.Sid, (*(o.as_ptr() as *const TOKEN_USER)).User.Sid);
        if EqualSid(s_sid, o_sid).is_ok() {
          Ok(())
        } else {
          Err(deny("different user"))
        }
      }
      _ => Err(deny("user could not be determined")),
    }
  }
}

pub fn connect() -> std::io::Result<Conn> {
  use std::os::windows::fs::OpenOptionsExt;
  // SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION: the server may identify this user but not impersonate it.
  const SQOS_IDENTIFICATION: u32 = 0x0010_0000 | 0x0001_0000;
  let name = pipe_name();
  for _ in 0..20 {
    match std::fs::OpenOptions::new().read(true).write(true).security_qos_flags(SQOS_IDENTIFICATION).open(&name) {
      Ok(f) => {
        verify_server_is_current_user(&f)?;
        return Ok(Conn(f));
      }
      Err(e) if e.raw_os_error() == Some(231) => std::thread::sleep(Duration::from_millis(50)), // ERROR_PIPE_BUSY
      Err(e) => return Err(e),
    }
  }
  Err(std::io::Error::other("pipe busy"))
}

pub fn cleanup_endpoint() {}

pub fn spawn_daemon_detached() -> Result<(), String> {
  use std::os::windows::process::CommandExt;
  let exe = std::env::current_exe().map_err(|e| e.to_string())?;
  // DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW
  std::process::Command::new(exe)
    .arg("daemon")
    .stdin(std::process::Stdio::null())
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::null())
    .creation_flags(0x0000_0008 | 0x0000_0200 | 0x0800_0000)
    .spawn()
    .map(|_| ())
    .map_err(|e| e.to_string())
}

/// Console Ctrl+C/Ctrl+Break/close of the (detached) daemon: set the flag.
pub fn install_shutdown_signals(flag: &'static std::sync::atomic::AtomicBool) {
  use std::sync::atomic::{AtomicPtr, Ordering};
  static FLAG: AtomicPtr<std::sync::atomic::AtomicBool> = AtomicPtr::new(std::ptr::null_mut());
  unsafe extern "system" fn handler(_: u32) -> windows::core::BOOL {
    let p = FLAG.load(Ordering::SeqCst);
    if !p.is_null() {
      unsafe { (*p).store(true, Ordering::SeqCst) };
    }
    windows::core::BOOL(1)
  }
  FLAG.store(flag as *const _ as *mut _, Ordering::SeqCst);
  unsafe {
    let _ = SetConsoleCtrlHandler(Some(handler), true);
  }
}

/// One nested Job Object per child so a stop kills the whole process tree.
pub struct Group {
  job: isize,
}

pub struct Guard {
  _main_job: isize, // held for the daemon's whole life; closing it (also on crash/kill) kills all children
}

fn job_handle(h: isize) -> HANDLE {
  HANDLE(h as *mut core::ffi::c_void)
}

impl Guard {
  pub fn new() -> Result<Self, String> {
    unsafe {
      let job = CreateJobObjectW(None, PCWSTR::null()).map_err(|e| e.to_string())?;
      let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
      info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
      SetInformationJobObject(job, JobObjectExtendedLimitInformation, &info as *const _ as *const core::ffi::c_void, std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32)
        .map_err(|e| e.to_string())?;
      // The daemon itself joins the job: every child (and grandchild) it spawns inherits
      // membership, and when the daemon dies the OS closes the last handle and kills them all.
      AssignProcessToJobObject(job, GetCurrentProcess()).map_err(|e| format!("cannot join job object: {e}"))?;
      Ok(Guard { _main_job: job.0 as isize })
    }
  }

  pub fn healthy(&self) -> bool {
    true
  }

  pub fn protect(&self, _pid: u32, raw_handle: Option<isize>) -> Result<Group, String> {
    let h = raw_handle.ok_or("no process handle")?;
    unsafe {
      let job = CreateJobObjectW(None, PCWSTR::null()).map_err(|e| e.to_string())?;
      AssignProcessToJobObject(job, job_handle(h)).map_err(|e| {
        let _ = CloseHandle(job);
        format!("assign child to job: {e}")
      })?;
      Ok(Group { job: job.0 as isize })
    }
  }

  pub fn terminate(&self, g: &Group) {
    unsafe {
      let _ = TerminateJobObject(job_handle(g.job), 1);
    }
  }

  pub fn release(&self, g: &Group) {
    unsafe {
      let _ = TerminateJobObject(job_handle(g.job), 1); // leftovers of the tree
      let _ = CloseHandle(job_handle(g.job));
    }
  }

  pub fn shutdown_all(&self, groups: &[&Group]) {
    for g in groups {
      self.terminate(g);
    }
  }
}

pub struct RawTerm {
  stdin: HANDLE,
  stdout: HANDLE,
  in_mode: CONSOLE_MODE,
  out_mode: CONSOLE_MODE,
}

impl RawTerm {
  pub fn enter() -> Result<Self, String> {
    unsafe {
      let stdin = GetStdHandle(STD_INPUT_HANDLE).map_err(|e| e.to_string())?;
      let stdout = GetStdHandle(STD_OUTPUT_HANDLE).map_err(|e| e.to_string())?;
      let mut in_mode = CONSOLE_MODE(0);
      let mut out_mode = CONSOLE_MODE(0);
      GetConsoleMode(stdin, &mut in_mode).map_err(|_| "stdin is not a console".to_string())?;
      GetConsoleMode(stdout, &mut out_mode).map_err(|_| "stdout is not a console".to_string())?;
      // raw input: no echo/line buffering/Ctrl+C processing (Ctrl+C reaches the child as 0x03), VT sequences
      let raw_in = CONSOLE_MODE((in_mode.0 & !(ENABLE_ECHO_INPUT.0 | ENABLE_LINE_INPUT.0 | ENABLE_PROCESSED_INPUT.0)) | ENABLE_VIRTUAL_TERMINAL_INPUT.0);
      SetConsoleMode(stdin, raw_in).map_err(|e| e.to_string())?;
      let _ = SetConsoleMode(stdout, CONSOLE_MODE(out_mode.0 | ENABLE_VIRTUAL_TERMINAL_PROCESSING.0));
      Ok(RawTerm { stdin, stdout, in_mode, out_mode })
    }
  }
}
impl Drop for RawTerm {
  fn drop(&mut self) {
    unsafe {
      let _ = SetConsoleMode(self.stdin, self.in_mode);
      let _ = SetConsoleMode(self.stdout, self.out_mode);
    }
  }
}

pub fn term_size() -> (u16, u16) {
  unsafe {
    if let Ok(h) = GetStdHandle(STD_OUTPUT_HANDLE) {
      let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
      if GetConsoleScreenBufferInfo(h, &mut info).is_ok() {
        let rows = (info.srWindow.Bottom - info.srWindow.Top + 1) as u16;
        let cols = (info.srWindow.Right - info.srWindow.Left + 1) as u16;
        if rows > 0 && cols > 0 {
          return (rows, cols);
        }
      }
    }
  }
  (24, 80)
}
