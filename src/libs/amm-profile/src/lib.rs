//! Shared, OS-API-free profile logic for `amm-launch` (design.md #0).
//! The trust file format is byte-compatible with the GUI's
//! `trusted-profiles.json` (path + FNV-1a content hash), so a file approved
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

fn fnv1a_hash(data: &[u8]) -> String {
  let mut hash: u64 = 0xcbf29ce484222325;
  for &b in data {
    hash ^= b as u64;
    hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
  }
  format!("{hash:016x}")
}

pub fn load_entries(list: &Path) -> Vec<TrustedEntry> {
  std::fs::read_to_string(list).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Trusted iff (path, current content hash) is on the list.
pub fn is_trusted_in(list: &Path, path: &Path) -> bool {
  let Ok(content) = std::fs::read(path) else { return false };
  let canon = path.to_string_lossy().to_lowercase();
  let hash = fnv1a_hash(&content);
  load_entries(list).iter().any(|e| e.path.to_lowercase() == canon && e.content_hash == hash)
}

pub fn mark_trusted_in(list: &Path, path: &Path) -> std::io::Result<()> {
  let content = std::fs::read(path)?;
  let canon = path.to_string_lossy().to_string();
  let mut v = load_entries(list);
  v.retain(|e| !e.path.eq_ignore_ascii_case(&canon));
  v.push(TrustedEntry { path: canon, content_hash: fnv1a_hash(&content) });
  if let Some(dir) = list.parent() {
    std::fs::create_dir_all(dir)?;
  }
  std::fs::write(list, serde_json::to_string_pretty(&v).map_err(std::io::Error::other)?)
}

pub fn is_trusted(path: &Path) -> bool {
  is_trusted_in(&trusted_paths_file(), path)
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
