//! amm-launch: resident launcher (openspec: add-context-recall-and-launcher).
//! Unix (macOS/Linux) is implemented here. Windows needs Job Object +
//! Named Pipe support that has NOT been implemented/verified yet.
pub mod proto;
#[cfg(unix)]
pub mod sock;
#[cfg(unix)]
pub mod watchdog;
#[cfg(unix)]
pub mod daemon;
#[cfg(unix)]
pub mod client;
