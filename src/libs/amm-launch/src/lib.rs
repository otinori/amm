//! amm-launch: resident launcher (openspec: add-context-recall-and-launcher).
//! Unix: Unix domain socket + watchdog process. Windows: Named Pipe + Job Object.
pub mod client;
pub mod daemon;
pub mod proto;

#[cfg(unix)]
mod sock;
#[cfg(unix)]
pub mod watchdog;
#[cfg(unix)]
#[path = "platform_unix.rs"]
pub mod platform;
#[cfg(windows)]
#[path = "platform_windows.rs"]
pub mod platform;
