//! context-recall (openspec: add-context-recall-and-launcher).
//!
//! Pure, OS-independent logic. Nothing here spawns processes or touches the
//! network (spec: "要約は外部送信しない").
mod goal;
mod log;
mod summary;
mod timeline;
mod util;

pub use goal::GoalNotes;
pub use log::{InstructionEntry, InstructionLog, LogConfig};
pub use summary::{summarize, Summary, SummaryCache};
pub use timeline::{timeline, TimelineFilter};
