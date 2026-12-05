use crate::log::InstructionEntry;

#[derive(Default, Clone)]
pub struct TimelineFilter {
  pub profile: Option<String>,
  pub slot: Option<u32>,
}

/// Cross-pane timeline, newest first (spec: 全ペイン横断タイムライン).
pub fn timeline(entries: &[InstructionEntry], f: &TimelineFilter) -> Vec<InstructionEntry> {
  let mut v: Vec<InstructionEntry> = entries
    .iter()
    .filter(|e| f.profile.as_deref().map_or(true, |p| e.profile == p) && f.slot.map_or(true, |s| e.slot == s))
    .cloned()
    .collect();
  v.sort_by(|a, b| b.ts.cmp(&a.ts));
  v
}

#[cfg(test)]
mod tests {
  use super::*;

  fn e(p: &str, ts: u64) -> InstructionEntry {
    InstructionEntry { ts, profile: p.into(), slot: 1, nickname: None, targets: vec![], text: "x".into() }
  }

  #[test]
  fn newest_first_and_filtered() {
    let es = vec![e("claude", 1), e("codex", 2), e("claude", 3)];
    let all = timeline(&es, &TimelineFilter::default());
    assert_eq!(all.iter().map(|x| x.ts).collect::<Vec<_>>(), vec![3, 2, 1]);
    let only = timeline(&es, &TimelineFilter { profile: Some("claude".into()), slot: None });
    assert_eq!(only.len(), 2);
  }
}
