use crate::log::InstructionEntry;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::Mutex;

/// Rule-based 3-line summary. No LLM, no network (spec: 要約は外部送信しない).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Summary {
  /// 目的: the goal memo if set, else the first instruction of the window
  pub purpose: String,
  /// 現在地: the latest instruction
  pub current: String,
  /// 次の一手: latest instruction that looks unfinished/forward-looking
  pub next: String,
  pub instruction_count: usize,
}

const WINDOW: usize = 20;
const NEXT_HINTS: &[&str] = &["次", "続き", "あと", "TODO", "todo", "next", "then", "after", "?", "？", "して", "ください"];

fn clip(s: &str, n: usize) -> String {
  let one: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
  if one.chars().count() <= n {
    one
  } else {
    one.chars().take(n).collect::<String>() + "…"
  }
}

/// `entries` must be this pane's instructions in chronological order.
pub fn summarize(entries: &[InstructionEntry], goal_note: Option<&str>) -> Summary {
  let start = entries.len().saturating_sub(WINDOW);
  let win = &entries[start..];
  let purpose = match goal_note.map(str::trim).filter(|g| !g.is_empty()) {
    Some(g) => clip(g, 120),
    None => win.first().map(|e| clip(&e.text, 120)).unwrap_or_else(|| "(指示なし)".into()),
  };
  let current = win.last().map(|e| clip(&e.text, 120)).unwrap_or_else(|| "(指示なし)".into());
  let next = win
    .iter()
    .rev()
    .find(|e| NEXT_HINTS.iter().any(|h| e.text.contains(h)))
    .map(|e| clip(&e.text, 120))
    .unwrap_or_else(|| "—".into());
  Summary { purpose, current, next, instruction_count: entries.len() }
}

fn fingerprint(profile: &str, slot: u32, entries: &[InstructionEntry], goal_note: Option<&str>) -> u64 {
  let mut h = std::collections::hash_map::DefaultHasher::new();
  profile.hash(&mut h);
  slot.hash(&mut h);
  entries.len().hash(&mut h);
  entries.last().map(|e| e.ts).hash(&mut h);
  goal_note.hash(&mut h);
  h.finish()
}

/// Caches per (profile, slot). Invalidated by: a new instruction, a goal
/// memo change, or a profile change (review D4).
#[derive(Default)]
pub struct SummaryCache {
  map: Mutex<HashMap<(String, u32), (u64, Summary)>>,
}

impl SummaryCache {
  /// Returns (summary, regenerated?)
  pub fn get_or_generate(&self, profile: &str, slot: u32, entries: &[InstructionEntry], goal_note: Option<&str>) -> (Summary, bool) {
    let fp = fingerprint(profile, slot, entries, goal_note);
    let mut m = self.map.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((cached_fp, s)) = m.get(&(profile.to_string(), slot)) {
      if *cached_fp == fp {
        return (s.clone(), false);
      }
    }
    let s = summarize(entries, goal_note);
    m.insert((profile.to_string(), slot), (fp, s.clone()));
    (s, true)
  }

  pub fn clear(&self) {
    self.map.lock().unwrap_or_else(|e| e.into_inner()).clear();
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn e(text: &str, ts: u64) -> InstructionEntry {
    InstructionEntry { ts, profile: "c".into(), slot: 1, nickname: None, targets: vec![], text: text.into() }
  }

  #[test]
  fn three_lines() {
    let s = summarize(&[e("認証バグを直す", 1), e("テストを書いて", 2), e("次にPRを作って", 3)], None);
    assert_eq!(s.purpose, "認証バグを直す");
    assert_eq!(s.current, "次にPRを作って");
    assert_eq!(s.next, "次にPRを作って");
  }

  #[test]
  fn goal_note_overrides_purpose() {
    let s = summarize(&[e("a", 1)], Some("リリース準備"));
    assert_eq!(s.purpose, "リリース準備");
  }

  #[test]
  fn empty_is_safe() {
    let s = summarize(&[], None);
    assert_eq!(s.instruction_count, 0);
  }

  #[test]
  fn cache_reused_then_invalidated() {
    let c = SummaryCache::default();
    let es = vec![e("a", 1)];
    assert!(c.get_or_generate("c", 1, &es, None).1);
    assert!(!c.get_or_generate("c", 1, &es, None).1, "no new instruction -> cached");
    assert!(c.get_or_generate("c", 1, &es, Some("goal")).1, "goal memo change -> regenerate");
    let es2 = vec![e("a", 1), e("b", 2)];
    assert!(c.get_or_generate("c", 1, &es2, Some("goal")).1, "new instruction -> regenerate");
  }
}

#[cfg(test)]
mod perf {
  use super::*;

  /// acceptance: summary generation within 1 second even for a full log.
  #[test]
  fn summary_of_full_log_is_fast() {
    let es: Vec<InstructionEntry> = (0..2000)
      .map(|i| InstructionEntry { ts: i, profile: "c".into(), slot: 1, nickname: None, targets: vec![], text: format!("指示 {i} 次にテストを実行して結果を報告") })
      .collect();
    let t = std::time::Instant::now();
    let _ = summarize(&es, Some("goal"));
    assert!(t.elapsed() < std::time::Duration::from_secs(1));
  }
}
