//! How kubers' windows look: colors, letters, icons, small parts, the logo
//! and what is around them.

pub mod frame;
pub mod icon;
pub mod menu;
pub mod stack;
pub mod style;
pub mod tip;

use std::ffi::OsStr;
use std::process::Command;

/// Opens a folder or a page with what the system has for it.
pub fn show(what: impl AsRef<OsStr>) {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    // Without that program there is nothing better to do, and nothing is lost.
    let _ = Command::new(program).arg(what).spawn();
}
