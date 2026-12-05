use serde::{Deserialize, Serialize};
use std::io::{Read, Write};

/// Control requests: one JSON line each.
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "cmd", rename_all = "lowercase")]
pub enum Request {
  Run { profile: String, profiles_path: String, cwd: Option<String> },
  Ls,
  Stop { id: u32 },
  Attach { id: u32, rows: u16, cols: u16 },
  Shutdown,
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct Response {
  pub ok: bool,
  #[serde(default)]
  pub error: Option<String>,
  #[serde(default)]
  pub id: Option<u32>,
  #[serde(default)]
  pub items: Vec<Item>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Item {
  pub id: u32,
  pub profile: String,
  pub pid: u32,
  pub alive: bool,
}

impl Response {
  pub fn ok() -> Self {
    Response { ok: true, ..Default::default() }
  }
  pub fn err(m: impl Into<String>) -> Self {
    Response { ok: false, error: Some(m.into()), ..Default::default() }
  }
}

/// Attach stream framing: 1 byte type, u32 BE length, payload.
pub const F_DATA: u8 = 0;
pub const F_RESIZE: u8 = 1; // payload: rows u16 BE, cols u16 BE
pub const F_DETACH: u8 = 2;
pub const F_EXIT: u8 = 3; // daemon -> client: child exited
const MAX_FRAME: u32 = 1 << 20;

pub fn write_frame<W: Write>(w: &mut W, t: u8, payload: &[u8]) -> std::io::Result<()> {
  let mut buf = Vec::with_capacity(5 + payload.len());
  buf.push(t);
  buf.extend_from_slice(&(payload.len() as u32).to_be_bytes());
  buf.extend_from_slice(payload);
  w.write_all(&buf)
}

pub fn read_frame<R: Read>(r: &mut R) -> std::io::Result<(u8, Vec<u8>)> {
  let mut h = [0u8; 5];
  r.read_exact(&mut h)?;
  let len = u32::from_be_bytes([h[1], h[2], h[3], h[4]]);
  if len > MAX_FRAME {
    return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "frame too large"));
  }
  let mut p = vec![0u8; len as usize];
  r.read_exact(&mut p)?;
  Ok((h[0], p))
}

pub fn resize_payload(rows: u16, cols: u16) -> [u8; 4] {
  let r = rows.to_be_bytes();
  let c = cols.to_be_bytes();
  [r[0], r[1], c[0], c[1]]
}

pub fn parse_resize(p: &[u8]) -> Option<(u16, u16)> {
  (p.len() == 4).then(|| (u16::from_be_bytes([p[0], p[1]]), u16::from_be_bytes([p[2], p[3]])))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn frame_roundtrip() {
    let mut v = vec![];
    write_frame(&mut v, F_DATA, b"hello").unwrap();
    let (t, p) = read_frame(&mut &v[..]).unwrap();
    assert_eq!((t, p.as_slice()), (F_DATA, &b"hello"[..]));
  }

  #[test]
  fn oversized_frame_rejected() {
    let mut h = vec![F_DATA];
    h.extend_from_slice(&(MAX_FRAME + 1).to_be_bytes());
    assert!(read_frame(&mut &h[..]).is_err());
  }

  #[test]
  fn resize_roundtrip() {
    assert_eq!(parse_resize(&resize_payload(24, 80)), Some((24, 80)));
  }

  #[test]
  fn request_json() {
    let r: Request = serde_json::from_str(r#"{"cmd":"stop","id":3}"#).unwrap();
    assert!(matches!(r, Request::Stop { id: 3 }));
  }
}
