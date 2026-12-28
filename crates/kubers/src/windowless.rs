//! Opens kubers on Windows without a console beside its window. There a program
//! either always has one or never, and the commands of kubers need theirs.

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::process::Command;
use std::{env, io};

/// Runs a program without showing its console.
#[cfg(windows)]
fn hide(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide(_: &mut Command) {}

fn main() -> io::Result<()> {
    let kubers = env::current_exe()?.with_file_name(format!("kubers{}", env::consts::EXE_SUFFIX));
    let mut command = Command::new(kubers);
    command.args(env::args_os().skip(1));
    hide(&mut command);
    command.spawn().map(drop)
}
