use crate::util::write_private_atomic;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

/// Manual goal memo per (profile, slot). Persisted (owner-only) so it
/// survives restarts (spec: 手動ゴールメモ).
pub struct GoalNotes {
  path: PathBuf,
  notes: Mutex<BTreeMap<String, String>>,
}

fn key(profile: &str, slot: u32) -> String {
  format!("{profile}#{slot}")
}

impl GoalNotes {
  pub fn load(path: PathBuf) -> Self {
    let notes = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    GoalNotes { path, notes: Mutex::new(notes) }
  }

  pub fn get(&self, profile: &str, slot: u32) -> Option<String> {
    self.notes.lock().unwrap_or_else(|e| e.into_inner()).get(&key(profile, slot)).cloned()
  }

  /// Empty text removes the note.
  pub fn set(&self, profile: &str, slot: u32, text: &str) -> std::io::Result<()> {
    let mut n = self.notes.lock().unwrap_or_else(|e| e.into_inner());
    if text.trim().is_empty() {
      n.remove(&key(profile, slot));
    } else {
      n.insert(key(profile, slot), text.to_string());
    }
    let json = serde_json::to_string_pretty(&*n).map_err(std::io::Error::other)?;
    write_private_atomic(&self.path, json.as_bytes())
  }

  pub fn clear(&self) -> std::io::Result<()> {
    self.notes.lock().unwrap_or_else(|e| e.into_inner()).clear();
    match std::fs::remove_file(&self.path) {
      Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
      _ => Ok(()),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn persists_across_reload() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("goal-notes.json");
    GoalNotes::load(p.clone()).set("claude", 1, "認証を直す").unwrap();
    assert_eq!(GoalNotes::load(p.clone()).get("claude", 1).as_deref(), Some("認証を直す"));
    assert_eq!(GoalNotes::load(p).get("claude", 2), None);
  }

  #[test]
  fn empty_text_removes() {
    let d = tempfile::tempdir().unwrap();
    let g = GoalNotes::load(d.path().join("g.json"));
    g.set("a", 1, "x").unwrap();
    g.set("a", 1, "  ").unwrap();
    assert_eq!(g.get("a", 1), None);
  }
}
