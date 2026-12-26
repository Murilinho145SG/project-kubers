//! Works out which mod is behind a crash from what the game leaves behind:
//! its crash report, what it printed, or the JVM's own error log.
//!
//! The game's log is left out on purpose: a modpack that runs perfectly
//! logs thousands of errors, so finding one there proves nothing.

mod explain;
mod frame;
mod libraries;
mod native;
mod report;
mod throwable;

pub use explain::explain;
pub use native::explain_native;
pub use report::CrashReport;
