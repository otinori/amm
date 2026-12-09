//! Shared, OS-API-free profile logic for `amm-launch` (design.md #0).
//! The trust file format is byte-compatible with the GUI's
//! `trusted-profiles.json` (path + SHA-256 content hash), so a file approved
//! in the GUI is trusted by the launcher and vice versa.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub fn app_data_base_dir() -> PathBuf {
  #[cfg(windows)]
  {
    std::env::var("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default()
  }
  #[cfg(target_os = "macos")]
  {
    std::env::var("HOME").map(|h| PathBuf::from(h).join("Library").join("Application Support")).unwrap_or_default()
  }
  #[cfg(all(unix, not(target_os = "macos")))]
  {
    std::env::var("XDG_DATA_HOME")
      .map(PathBuf::from)
      .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".local").join("share")))
      .unwrap_or_default()
  }
}

pub fn trusted_paths_file() -> PathBuf {
  app_data_base_dir().join("amm").join("trusted-profiles.json")
}

#[derive(Serialize, Deserialize, Clone)]
pub struct TrustedEntry {
  pub path: String,
  pub content_hash: String,
}

/// Content hash stored in the trust file. SHA-256, prefixed so it can never equal a
/// legacy 16-hex FNV-1a entry: files trusted by an older build simply re-prompt once.
pub fn content_hash(data: &[u8]) -> String {
  use sha2::{Digest, Sha256};
  let digest = Sha256::digest(data);
  let mut s = String::from("sha256:");
  for b in digest {
    s.push_str(&format!("{b:02x}"));
  }
  s
}

pub fn load_entries(list: &Path) -> Vec<TrustedEntry> {
  std::fs::read_to_string(list).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Trusted iff (path, current content hash) is on the list.
pub fn is_trusted_in(list: &Path, path: &Path) -> bool {
  let Ok(content) = std::fs::read(path) else { return false };
  let canon = path.to_string_lossy().to_lowercase();
  let hash = content_hash(&content);
  load_entries(list).iter().any(|e| e.path.to_lowercase() == canon && e.content_hash == hash)
}

pub fn mark_trusted_in(list: &Path, path: &Path) -> std::io::Result<()> {
  let content = std::fs::read(path)?;
  write_entry(list, path, content_hash(&content))
}

/// Trust the file only if its bytes are still exactly the ones the user was shown
/// (`expected` = their `content_hash`). One read, so what is hashed is what is recorded.
pub fn mark_trusted_if_hash_in(list: &Path, path: &Path, expected: &str) -> std::io::Result<bool> {
  let content = std::fs::read(path)?;
  let hash = content_hash(&content);
  if hash != expected {
    return Ok(false);
  }
  write_entry(list, path, hash)?;
  Ok(true)
}

fn write_entry(list: &Path, path: &Path, hash: String) -> std::io::Result<()> {
  let canon = path.to_string_lossy().to_string();
  let mut v = load_entries(list);
  v.retain(|e| !e.path.eq_ignore_ascii_case(&canon));
  v.push(TrustedEntry { path: canon, content_hash: hash });
  if let Some(dir) = list.parent() {
    std::fs::create_dir_all(dir)?;
  }
  std::fs::write(list, serde_json::to_string_pretty(&v).map_err(std::io::Error::other)?)
}

pub fn is_trusted(path: &Path) -> bool {
  is_trusted_in(&trusted_paths_file(), path)
}
pub fn mark_trusted_if_hash(path: &Path, expected: &str) -> std::io::Result<bool> {
  mark_trusted_if_hash_in(&trusted_paths_file(), path, expected)
}
pub fn mark_trusted(path: &Path) -> std::io::Result<()> {
  mark_trusted_in(&trusted_paths_file(), path)
}

/// The subset of `SessionProfile` the launcher needs. Unknown keys ignored.
#[derive(Deserialize, Debug, Clone, Default)]
pub struct LaunchProfile {
  pub name: String,
  #[serde(default, rename = "commandType")]
  pub command_type: String,
  pub executable: String,
  #[serde(default)]
  pub args: Vec<String>,
  #[serde(default, rename = "resumeOnStart")]
  pub resume_on_start: bool,
  #[serde(default, rename = "workingDirectory")]
  pub working_directory: Option<String>,
}

#[derive(Deserialize, Default)]
struct ProfilesDoc {
  #[serde(default)]
  profiles: Vec<LaunchProfile>,
}

/// Read-only load (the launcher never writes profiles.amm).
pub fn load_profiles(path: &Path) -> Result<Vec<LaunchProfile>, String> {
  let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
  serde_json::from_str::<ProfilesDoc>(&text).map(|d| d.profiles).map_err(|e| format!("{}: {e}", path.display()))
}

/// What one read of a profiles file yields: the parsed profiles and the hash of the
/// very bytes they were parsed from. Trust is decided on, and recorded for, that
/// hash - never on a second read of the path, which could see a different file.
pub struct LoadedProfiles {
  pub profiles: Vec<LaunchProfile>,
  pub content_hash: String,
}

pub fn load_profiles_once(path: &Path) -> Result<LoadedProfiles, String> {
  let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
  let hash = content_hash(&bytes);
  let text = String::from_utf8(bytes).map_err(|e| format!("{}: {e}", path.display()))?;
  let profiles = serde_json::from_str::<ProfilesDoc>(&text).map(|d| d.profiles).map_err(|e| format!("{}: {e}", path.display()))?;
  Ok(LoadedProfiles { profiles, content_hash: hash })
}

/// Trusted iff (path, `hash`) is on the list. `hash` must be that of the bytes the caller
/// is about to use (see `load_profiles_once`).
pub fn is_hash_trusted_in(list: &Path, path: &Path, hash: &str) -> bool {
  let canon = path.to_string_lossy().to_lowercase();
  load_entries(list).iter().any(|e| e.path.to_lowercase() == canon && e.content_hash == hash)
}

/// Record trust for exactly the bytes whose hash is `hash` (the ones that were shown).
pub fn mark_hash_trusted_in(list: &Path, path: &Path, hash: &str) -> std::io::Result<()> {
  write_entry(list, path, hash.to_string())
}

pub fn mark_hash_trusted(path: &Path, hash: &str) -> std::io::Result<()> {
  mark_hash_trusted_in(&trusted_paths_file(), path, hash)
}

/// Quote a string for showing to someone who must approve it: Rust `{:?}` escaping
/// (control characters, quotes) plus the bidirectional-control and line-separator
/// characters that `{:?}` leaves alone, so nothing can hide or reorder what is read.
pub fn display_escaped(s: &str) -> String {
  let mut out = String::new();
  for c in format!("{s:?}").chars() {
    if matches!(c as u32, 0x061c | 0x200e | 0x200f | 0x2028 | 0x2029 | 0x202a..=0x202e | 0x2066..=0x2069) {
      out.push_str(&format!("{}u{{{:04x}}}", char::from(92u8), c as u32));
    } else {
      out.push(c);
    }
  }
  out
}

pub fn effective_args(p: &LaunchProfile) -> Vec<String> {
  let mut a = p.args.clone();
  if p.resume_on_start {
    match p.command_type.as_str() {
      "ClaudeCode" | "CopilotCli" => a.push("--resume".into()),
      "Codex" => a.push("resume".into()),
      _ => {}
    }
  }
  a
}

/// Bare names are PATH-searched using only absolute PATH entries (a relative
/// entry such as "." could be a hijack vector); explicit paths pass through.
pub fn resolve_executable(exe: &str) -> String {
  let exe = exe.trim();
  if exe.contains('/') || exe.contains('\\') || Path::new(exe).is_absolute() {
    return exe.to_string();
  }
  if let Some(paths) = std::env::var_os("PATH") {
    for dir in std::env::split_paths(&paths) {
      if !dir.is_absolute() {
        continue;
      }
      let cand = dir.join(exe);
      if cand.is_file() {
        return cand.to_string_lossy().into_owned();
      }
      #[cfg(windows)]
      for ext in ["exe", "cmd", "bat"] {
        let c = dir.join(format!("{exe}.{ext}"));
        if c.is_file() {
          return c.to_string_lossy().into_owned();
        }
      }
    }
  }
  exe.to_string()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn untrusted_then_trusted_then_tampered() {
    let d = tempfile::tempdir().unwrap();
    let list = d.path().join("trusted.json");
    let prof = d.path().join("profiles.amm");
    std::fs::write(&prof, r#"{"profiles":[]}"#).unwrap();
    assert!(!is_trusted_in(&list, &prof));
    mark_trusted_in(&list, &prof).unwrap();
    assert!(is_trusted_in(&list, &prof));
    std::fs::write(&prof, r#"{"profiles":[{"name":"x","executable":"rm"}]}"#).unwrap();
    assert!(!is_trusted_in(&list, &prof), "content change must force re-confirmation");
  }

  #[test]
  fn legacy_fnv_entry_is_not_trusted_and_new_hash_is_sha256() {
    let d = tempfile::tempdir().unwrap();
    let prof = d.path().join("p.amm");
    std::fs::write(&prof, "x").unwrap();
    let list = d.path().join("t.json");
    // 16-hex FNV-1a of "x" as an older build would have written it
    let legacy = vec![TrustedEntry { path: prof.to_string_lossy().to_string(), content_hash: "af63dc4c8601ec8c".to_string() }];
    std::fs::write(&list, serde_json::to_string(&legacy).unwrap()).unwrap();
    assert!(!is_trusted_in(&list, &prof), "legacy hash must force one re-confirmation");
    mark_trusted_in(&list, &prof).unwrap();
    assert!(is_trusted_in(&list, &prof));
    assert!(load_entries(&list)[0].content_hash.starts_with("sha256:"));
    // known SHA-256 vector for "abc"
    assert_eq!(content_hash(b"abc"), "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
  }

  #[test]
  fn mark_if_hash_refuses_a_file_that_changed_since_it_was_shown() {
    let d = tempfile::tempdir().unwrap();
    let prof = d.path().join("p.amm");
    let list = d.path().join("t.json");
    std::fs::write(&prof, "shown").unwrap();
    let shown = content_hash(b"shown");
    std::fs::write(&prof, "swapped").unwrap();
    assert!(!mark_trusted_if_hash_in(&list, &prof, &shown).unwrap());
    assert!(!is_trusted_in(&list, &prof));
    std::fs::write(&prof, "shown").unwrap();
    assert!(mark_trusted_if_hash_in(&list, &prof, &shown).unwrap());
    assert!(is_trusted_in(&list, &prof));
  }

  #[test]
  fn trust_is_decided_on_the_bytes_that_were_loaded() {
    let d = tempfile::tempdir().unwrap();
    let prof = d.path().join("p.amm");
    let list = d.path().join("t.json");
    std::fs::write(&prof, r#"{"profiles":[{"name":"a","executable":"safe"}]}"#).unwrap();
    let loaded = load_profiles_once(&prof).unwrap();
    mark_hash_trusted_in(&list, &prof, &loaded.content_hash).unwrap();
    assert!(is_hash_trusted_in(&list, &prof, &loaded.content_hash));
    // the file is swapped after loading: the loaded buffer stays trusted, a fresh read does not
    std::fs::write(&prof, r#"{"profiles":[{"name":"a","executable":"evil"}]}"#).unwrap();
    assert_eq!(loaded.profiles[0].executable, "safe");
    let again = load_profiles_once(&prof).unwrap();
    assert!(!is_hash_trusted_in(&list, &prof, &again.content_hash));
  }

  #[test]
  fn display_escaped_hides_nothing() {
    let shown = display_escaped("a\nb\u{202e}c");
    assert!(!shown.contains('\n') && !shown.contains('\u{202e}'), "{shown}");
    assert!(shown.contains("u{202e}"));
  }

  #[test]
  fn gui_compatible_trust_format() {
    let d = tempfile::tempdir().unwrap();
    let prof = d.path().join("p.amm");
    std::fs::write(&prof, "x").unwrap();
    let list = d.path().join("t.json");
    mark_trusted_in(&list, &prof).unwrap();
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&list).unwrap()).unwrap();
    assert!(v[0]["path"].is_string() && v[0]["content_hash"].is_string());
  }

  #[test]
  fn loads_subset_and_resume_args() {
    let d = tempfile::tempdir().unwrap();
    let prof = d.path().join("p.amm");
    std::fs::write(&prof, r#"{"profiles":[{"name":"c","commandType":"ClaudeCode","executable":"claude","args":["-x"],"resumeOnStart":true,"theme":{"a":"b"}}],"mcpServers":[]}"#).unwrap();
    let ps = load_profiles(&prof).unwrap();
    assert_eq!(effective_args(&ps[0]), vec!["-x", "--resume"]);
  }

  #[test]
  fn bare_name_ignores_relative_path_entries() {
    assert_eq!(resolve_executable("/bin/sh"), "/bin/sh");
    assert_eq!(resolve_executable("definitely-not-a-real-binary-xyz"), "definitely-not-a-real-binary-xyz");
  }
}
