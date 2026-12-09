// Named Pipe JSON-RPC client helpers. Rust port of the connection/RPC
// helpers in src/apps/Amm.Mcp/Program.cs (ConnectAsync/CallToolAsync) and
// src/modules/Amm.PowerShell/Pipe/AmmPipeClient.cs, talking to the same
// wire protocol Amm.Tauri's src-tauri/src/mcp.rs implements.
use serde_json::{json, Value};
use std::io;
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
#[cfg(windows)]
use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeClient};
#[cfg(unix)]
use tokio::net::UnixStream;

// windows::Win32::Foundation::ERROR_PIPE_BUSY, hardcoded to avoid pulling
// the `windows` crate into this binary just for one constant.
#[cfg(windows)]
const ERROR_PIPE_BUSY: i32 = 231;

#[cfg(windows)]
type Stream = NamedPipeClient;
#[cfg(unix)]
type Stream = UnixStream;

// spec: ps-module's macOS delta - AMM_MCP_SOCKET_PATH mirrors
// AMM_MCP_PIPE_NAME's override role, but holds a full path (not a bare
// name) since Unix domain sockets are addressed by filesystem path.
#[cfg(windows)]
pub fn default_pipe_name() -> String {
  std::env::var("AMM_MCP_PIPE_NAME").unwrap_or_else(|_| format!("amm-mcp-{}", whoami_user()))
}

#[cfg(unix)]
pub fn default_pipe_name() -> String {
  if let Ok(path) = std::env::var("AMM_MCP_SOCKET_PATH") {
    return path;
  }
  let uid = unsafe { libc::getuid() };
  std::env::temp_dir().join(format!("amm-mcp-{uid}")).join("mcp.sock").to_string_lossy().into_owned()
}

#[cfg(windows)]
fn whoami_user() -> String {
  std::env::var("USERNAME").unwrap_or_default()
}

pub struct PipeConn {
  reader: BufReader<tokio::io::ReadHalf<Stream>>,
  writer: tokio::io::WriteHalf<Stream>,
}

// security: the pipe name is predictable (`amm-mcp-<user>`), so another local user can create
// it first. Before anything is sent (approval answers, tool calls), the server on the other end
// must be running as the current user; otherwise the connection is dropped. The client also
// opens the pipe at identification level so a server cannot impersonate this user.
#[cfg(windows)]
async fn open_stream(pipe_name: &str) -> io::Result<Stream> {
  // SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION
  const SQOS_IDENTIFICATION: u32 = 0x0010_0000 | 0x0001_0000;
  let addr = format!(r"\\.\pipe\{pipe_name}");
  let stream = ClientOptions::new().security_qos_flags(SQOS_IDENTIFICATION).open(&addr)?;
  verify_server_is_current_user(&stream)?;
  Ok(stream)
}

#[cfg(windows)]
fn verify_server_is_current_user(stream: &NamedPipeClient) -> io::Result<()> {
  use std::os::windows::io::AsRawHandle;
  use windows::Win32::Foundation::{CloseHandle, HANDLE};
  use windows::Win32::Security::{EqualSid, GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER};
  use windows::Win32::System::Pipes::GetNamedPipeServerProcessId;
  use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION};

  let deny = |what: &str| io::Error::new(io::ErrorKind::PermissionDenied, format!("amm-mcp: refusing to talk to the pipe server ({what}); it is not running as the current user"));

  // The user SID of a token, as a buffer holding a TOKEN_USER (the SID points into it).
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

  unsafe {
    let mut pid = 0u32;
    GetNamedPipeServerProcessId(HANDLE(stream.as_raw_handle()), &mut pid).map_err(|_| deny("could not identify its process"))?;
    let server = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).map_err(|_| deny("its process cannot be inspected"))?;
    let mut server_token = HANDLE::default();
    let opened = OpenProcessToken(server, TOKEN_QUERY, &mut server_token);
    let _ = CloseHandle(server);
    opened.map_err(|_| deny("its token cannot be read"))?;
    let mut own_token = HANDLE::default();
    let own_opened = OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut own_token);
    let (server_user, own_user) = if own_opened.is_ok() { (token_user(server_token), token_user(own_token)) } else { (None, None) };
    let _ = CloseHandle(server_token);
    if own_opened.is_ok() {
      let _ = CloseHandle(own_token);
    }
    match (server_user, own_user) {
      (Some(s), Some(o)) => {
        let s_sid = (*(s.as_ptr() as *const TOKEN_USER)).User.Sid;
        let o_sid = (*(o.as_ptr() as *const TOKEN_USER)).User.Sid;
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

// pipe_name here is already a full socket path (see default_pipe_name/
// AMM_MCP_SOCKET_PATH above), not a bare name needing a prefix.
//
// security: the socket lives under a predictable directory in the shared temp dir. Before
// anything is sent, check that the peer process is the current user (SO_PEERCRED / LOCAL_PEERCRED).
#[cfg(unix)]
async fn open_stream(pipe_name: &str) -> io::Result<Stream> {
  let stream = UnixStream::connect(pipe_name).await?;
  let peer = stream.peer_cred()?;
  if peer.uid() != unsafe { libc::geteuid() } {
    return Err(io::Error::new(io::ErrorKind::PermissionDenied, "amm-mcp: refusing to talk to a socket served by another user"));
  }
  Ok(stream)
}

// Retry loop bounded by timeout_ms overall - mirrors .NET
// NamedPipeClientStream.ConnectAsync(timeoutMs)'s external contract. The
// ERROR_PIPE_BUSY retry is Windows Named Pipe-specific (no equivalent
// "busy" state for Unix domain sockets, whose listen() backlog already
// queues concurrent connections); the NotFound retry (waiting for the
// server to start listening/create the socket file) applies to both.
pub async fn connect(pipe_name: &str, timeout_ms: u64) -> io::Result<PipeConn> {
  let deadline = Instant::now() + Duration::from_millis(timeout_ms.max(1));
  loop {
    match open_stream(pipe_name).await {
      Ok(stream) => {
        let (read_half, write_half) = tokio::io::split(stream);
        return Ok(PipeConn { reader: BufReader::new(read_half), writer: write_half });
      }
      #[cfg(windows)]
      Err(e) if e.raw_os_error() == Some(ERROR_PIPE_BUSY) => {
        if Instant::now() >= deadline {
          return Err(io::Error::new(io::ErrorKind::TimedOut, "amm-mcp: timed out waiting for a free pipe instance"));
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
      }
      Err(e) if Instant::now() >= deadline => return Err(e),
      Err(e) if e.kind() == io::ErrorKind::NotFound => {
        if Instant::now() >= deadline {
          return Err(e);
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
      }
      Err(e) => return Err(e),
    }
  }
}

impl PipeConn {
  pub async fn write_line(&mut self, value: &Value) -> io::Result<()> {
    let mut line = value.to_string();
    line.push('\n');
    self.writer.write_all(line.as_bytes()).await?;
    self.writer.flush().await
  }

  pub async fn read_line(&mut self) -> io::Result<Option<String>> {
    let mut line = String::new();
    let n = self.reader.read_line(&mut line).await?;
    if n == 0 {
      return Ok(None);
    }
    while line.ends_with('\n') || line.ends_with('\r') {
      line.pop();
    }
    Ok(Some(line))
  }

  pub async fn read_line_timeout(&mut self, timeout_ms: u64) -> io::Result<Option<String>> {
    match tokio::time::timeout(Duration::from_millis(timeout_ms), self.read_line()).await {
      Ok(res) => res,
      Err(_) => Err(io::Error::new(io::ErrorKind::TimedOut, "amm-mcp: timed out waiting for response")),
    }
  }

  // MCP-standard initialize -> tools/call round trip, matching
  // Program.cs's CallToolAsync exactly (initialize response is read and
  // discarded, same as the .NET client).
  pub async fn call_tool(&mut self, tool_name: &str, arguments: Value) -> io::Result<Option<Value>> {
    let init_req = json!({
      "jsonrpc": "2.0",
      "id": 0,
      "method": "initialize",
      "params": {
        "protocolVersion": "2024-11-05",
        "capabilities": {},
        "clientInfo": { "name": "amm-mcp-cli", "version": "0.3.0" },
      },
    });
    self.write_line(&init_req).await?;
    self.read_line().await?; // discard initialize response

    let req = json!({
      "jsonrpc": "2.0",
      "id": 1,
      "method": "tools/call",
      "params": { "name": tool_name, "arguments": arguments },
    });
    self.write_line(&req).await?;
    let Some(line) = self.read_line().await? else { return Ok(None) };
    Ok(serde_json::from_str(&line).ok())
  }

  pub fn into_halves(self) -> (BufReader<tokio::io::ReadHalf<Stream>>, tokio::io::WriteHalf<Stream>) {
    (self.reader, self.writer)
  }
}

#[cfg(all(test, windows))]
mod tests {
  use super::*;
  use tokio::net::windows::named_pipe::ServerOptions;

  #[tokio::test]
  async fn accepts_a_pipe_server_running_as_the_current_user() {
    let bs = char::from(92u8);
    let name = format!("amm-mcp-identity-test-{}", std::process::id());
    let addr = format!("{bs}{bs}.{bs}pipe{bs}{name}");
    let _server = ServerOptions::new().first_pipe_instance(true).create(&addr).unwrap();
    assert!(open_stream(&name).await.is_ok(), "a server of the same user must pass the identity check");
  }
}
