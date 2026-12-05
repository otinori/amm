// context-recall (openspec: add-context-recall-and-launcher). Thin Tauri
// wrappers over the `amm-recall` crate (pure logic, unit-tested standalone).
// Everything stays local: no network, no external process (spec: 要約は
// 外部送信しない).
use amm_recall::{GoalNotes, InstructionEntry, InstructionLog, LogConfig, Summary, SummaryCache, TimelineFilter};
use serde::Serialize;
use tauri::State;

pub struct RecallState {
  log: InstructionLog,
  goals: GoalNotes,
  cache: SummaryCache,
}

impl RecallState {
  pub fn new() -> Self {
    let dir = crate::app_data_base_dir().join("amm");
    RecallState {
      log: InstructionLog::new(dir.join("instruction-log.jsonl"), LogConfig::default()),
      goals: GoalNotes::load(dir.join("goal-notes.json")),
      cache: SummaryCache::default(),
    }
  }
}

#[derive(Serialize)]
pub struct TimelineRow {
  ts: u64,
  profile: String,
  slot: u32,
  nickname: Option<String>,
  targets: Vec<String>,
  text: String,
}

#[derive(Serialize)]
pub struct RecallGroup {
  profile: String,
  slot: u32,
  goal: Option<String>,
  summary: Summary,
  last_ts: u64,
}

/// One call per send (a broadcast is ONE call with several targets).
#[tauri::command]
pub(crate) fn recall_record(profile: Option<String>, slot: u32, nickname: Option<String>, targets: Vec<String>, text: String, st: State<RecallState>) {
  let _ = st.log.append(InstructionEntry { ts: 0, profile: profile.unwrap_or_else(|| "(ad-hoc)".into()), slot, nickname, targets, text });
}

/// Newest-first instruction timeline, optionally filtered by profile.
#[tauri::command]
pub(crate) fn recall_timeline(profile: Option<String>, limit: Option<usize>, st: State<RecallState>) -> Vec<TimelineRow> {
  let all = st.log.read_all();
  amm_recall::timeline(&all, &TimelineFilter { profile, slot: None })
    .into_iter()
    .take(limit.unwrap_or(200))
    .map(|e| TimelineRow { ts: e.ts, profile: e.profile, slot: e.slot, nickname: e.nickname, targets: e.targets, text: e.text })
    .collect()
}

/// Per-(profile,slot) goal + rule-based summary, newest activity first.
#[tauri::command]
pub(crate) fn recall_groups(st: State<RecallState>) -> Vec<RecallGroup> {
  let all = st.log.read_all();
  let mut keys: Vec<(String, u32)> = all.iter().map(|e| (e.profile.clone(), e.slot)).collect();
  keys.sort();
  keys.dedup();
  let mut out: Vec<RecallGroup> = keys
    .into_iter()
    .map(|(profile, slot)| {
      let es: Vec<InstructionEntry> = all.iter().filter(|e| e.profile == profile && e.slot == slot).cloned().collect();
      let goal = st.goals.get(&profile, slot);
      let (summary, _) = st.cache.get_or_generate(&profile, slot, &es, goal.as_deref());
      RecallGroup { last_ts: es.last().map(|e| e.ts).unwrap_or(0), profile, slot, goal, summary }
    })
    .collect();
  out.sort_by(|a, b| b.last_ts.cmp(&a.last_ts));
  out
}

#[tauri::command]
pub(crate) fn recall_set_goal(profile: Option<String>, slot: u32, text: String, st: State<RecallState>) -> Result<(), String> {
  st.goals.set(&profile.unwrap_or_else(|| "(ad-hoc)".into()), slot, &text).map_err(|e| e.to_string())
}

/// spec: 全ログ削除 (log + goal notes + summary cache)
#[tauri::command]
pub(crate) fn recall_clear_all(st: State<RecallState>) -> Result<(), String> {
  st.cache.clear();
  st.goals.clear().map_err(|e| e.to_string())?;
  st.log.clear().map_err(|e| e.to_string())
}
