use crate::util::{now_secs, open_private, write_private_atomic};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

/// One instruction. Key is (`profile`, `slot`) - NOT the pane id, which
/// changes on every restart (review D5). A broadcast is ONE entry with
/// several `targets` (review N2).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct InstructionEntry {
  pub ts: u64,
  pub profile: String,
  /// launch sequence number of that profile (1-based)
  pub slot: u32,
  #[serde(default)]
  pub nickname: Option<String>,
  /// destination pane labels (len > 1 = broadcast)
  #[serde(default)]
  pub targets: Vec<String>,
  pub text: String,
}

pub struct LogConfig {
  pub enabled: bool,
  pub max_entries: usize,
  pub max_age_days: u64,
  /// regexes; an instruction matching any is NOT recorded
  pub exclude_patterns: Vec<String>,
}

impl Default for LogConfig {
  fn default() -> Self {
    // spec defaults: 30 days / 2000 entries
    LogConfig { enabled: true, max_entries: 2000, max_age_days: 30, exclude_patterns: vec![] }
  }
}

/// Append-only JSONL. Single in-process writer (Mutex); truncation is
/// tmp+rename so a crash never leaves a half-written file.
pub struct InstructionLog {
  path: PathBuf,
  cfg: Mutex<LogConfig>,
  lock: Mutex<()>,
}

impl InstructionLog {
  pub fn new(path: PathBuf, cfg: LogConfig) -> Self {
    InstructionLog { path, cfg: Mutex::new(cfg), lock: Mutex::new(()) }
  }

  pub fn set_config(&self, cfg: LogConfig) {
    *self.cfg.lock().unwrap_or_else(|e| e.into_inner()) = cfg;
  }

  fn excluded(cfg: &LogConfig, text: &str) -> bool {
    cfg.exclude_patterns.iter().filter_map(|p| Regex::new(p).ok()).any(|re| re.is_match(text))
  }

  /// Returns Ok(true) if recorded, Ok(false) if skipped (disabled/blank/excluded).
  pub fn append(&self, mut entry: InstructionEntry) -> std::io::Result<bool> {
    let cfg = self.cfg.lock().unwrap_or_else(|e| e.into_inner());
    if !cfg.enabled || entry.text.trim().is_empty() || Self::excluded(&cfg, &entry.text) {
      return Ok(false);
    }
    let (max_entries, max_age) = (cfg.max_entries, cfg.max_age_days);
    drop(cfg);
    if entry.ts == 0 {
      entry.ts = now_secs();
    }
    let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(dir) = self.path.parent() {
      std::fs::create_dir_all(dir)?;
    }
    let mut f = open_private(&self.path, true)?;
    let mut line = serde_json::to_string(&entry).map_err(std::io::Error::other)?;
    line.push('\n');
    f.write_all(line.as_bytes())?;
    drop(f);
    self.prune_locked(max_entries, max_age)?;
    Ok(true)
  }

  fn read_locked(&self) -> Vec<InstructionEntry> {
    let Ok(text) = std::fs::read_to_string(&self.path) else { return vec![] };
    // A corrupt line is skipped rather than failing the whole log.
    text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
  }

  pub fn read_all(&self) -> Vec<InstructionEntry> {
    let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
    self.read_locked()
  }

  fn prune_locked(&self, max_entries: usize, max_age_days: u64) -> std::io::Result<()> {
    let all = self.read_locked();
    let cutoff = now_secs().saturating_sub(max_age_days.saturating_mul(86_400));
    let mut kept: Vec<&InstructionEntry> = all.iter().filter(|e| e.ts >= cutoff).collect();
    if kept.len() > max_entries {
      kept.drain(0..kept.len() - max_entries);
    }
    if kept.len() == all.len() {
      return Ok(());
    }
    let mut out = String::new();
    for e in kept {
      out.push_str(&serde_json::to_string(e).map_err(std::io::Error::other)?);
      out.push('\n');
    }
    write_private_atomic(&self.path, out.as_bytes())
  }

  /// spec: 全ログ削除コマンド
  pub fn clear(&self) -> std::io::Result<()> {
    let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
    match std::fs::remove_file(&self.path) {
      Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
      _ => Ok(()),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn e(text: &str, ts: u64) -> InstructionEntry {
    InstructionEntry { ts, profile: "claude".into(), slot: 1, nickname: None, targets: vec!["p1".into()], text: text.into() }
  }

  #[test]
  fn appends_with_profile_and_time() {
    let d = tempfile::tempdir().unwrap();
    let log = InstructionLog::new(d.path().join("log.jsonl"), LogConfig::default());
    assert!(log.append(e("テストを直して", 0)).unwrap());
    let all = log.read_all();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].profile, "claude");
    assert!(all[0].ts > 0);
  }

  #[test]
  fn broadcast_is_one_entry() {
    let d = tempfile::tempdir().unwrap();
    let log = InstructionLog::new(d.path().join("log.jsonl"), LogConfig::default());
    let mut x = e("全員へ", 0);
    x.targets = vec!["a".into(), "b".into(), "c".into()];
    log.append(x).unwrap();
    let all = log.read_all();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].targets.len(), 3);
  }

  #[test]
  fn exclude_pattern_and_disable_skip_recording() {
    let d = tempfile::tempdir().unwrap();
    let cfg = LogConfig { exclude_patterns: vec!["sk-[A-Za-z0-9]+".into()], ..Default::default() };
    let log = InstructionLog::new(d.path().join("log.jsonl"), cfg);
    assert!(!log.append(e("key is sk-abc123", 0)).unwrap());
    assert!(log.append(e("normal", 0)).unwrap());
    assert_eq!(log.read_all().len(), 1);
    log.set_config(LogConfig { enabled: false, ..Default::default() });
    assert!(!log.append(e("another", 0)).unwrap());
    assert_eq!(log.read_all().len(), 1);
  }

  #[test]
  fn prunes_by_count_and_age() {
    let d = tempfile::tempdir().unwrap();
    let cfg = LogConfig { max_entries: 3, ..Default::default() };
    let log = InstructionLog::new(d.path().join("log.jsonl"), cfg);
    for i in 0..5 {
      log.append(e(&format!("m{i}"), 0)).unwrap();
    }
    let all = log.read_all();
    assert_eq!(all.iter().map(|x| x.text.as_str()).collect::<Vec<_>>(), vec!["m2", "m3", "m4"]);
    // age: an entry older than 30 days is dropped on the next append
    log.append(e("old", 1)).unwrap();
    assert!(log.read_all().iter().all(|x| x.text != "old"));
  }

  #[test]
  fn clear_removes_file() {
    let d = tempfile::tempdir().unwrap();
    let log = InstructionLog::new(d.path().join("log.jsonl"), LogConfig::default());
    log.append(e("x", 0)).unwrap();
    log.clear().unwrap();
    assert!(log.read_all().is_empty());
    log.clear().unwrap(); // idempotent
  }

  #[test]
  fn corrupt_line_is_skipped() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("log.jsonl");
    let log = InstructionLog::new(p.clone(), LogConfig::default());
    log.append(e("ok", 0)).unwrap();
    std::fs::OpenOptions::new().append(true).open(&p).unwrap().write_all(b"{broken\n").unwrap();
    assert_eq!(log.read_all().len(), 1);
  }

  #[cfg(unix)]
  #[test]
  fn file_is_owner_only() {
    use std::os::unix::fs::PermissionsExt;
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("log.jsonl");
    let log = InstructionLog::new(p.clone(), LogConfig::default());
    log.append(e("x", 0)).unwrap();
    assert_eq!(std::fs::metadata(&p).unwrap().permissions().mode() & 0o777, 0o600);
  }
}
