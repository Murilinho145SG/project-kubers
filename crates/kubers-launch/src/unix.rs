//! Makes kubers and the game live and die as one, since launchers only know
//! of kubers' process.

use std::io;
use std::process::Child;
use std::thread;

use rustix::process::{Pid, Signal, kill_process};
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals as Incoming;

/// The signals that ask kubers to stop, held back so the game can go first
/// and save the world.
pub(crate) struct Signals(Incoming);

impl Signals {
    pub(crate) fn hold() -> io::Result<Self> {
        Incoming::new([SIGHUP, SIGINT, SIGTERM]).map(Self)
    }

    pub(crate) fn pass_on_to(mut self, game: &Child) {
        let game = Pid::from_child(game);
        thread::spawn(move || {
            for signal in self.0.forever() {
                // A terminal sends Ctrl+C to the game by itself.
                if signal != SIGINT {
                    // It fails only when the game is already gone.
                    let _ = kill_process(game, Signal::TERM);
                }
            }
        });
    }
}

/// Turns this process into the game, set to end if `parent` does: launchers
/// stop a game by killing the process they started, which gives kubers no
/// chance to stop the game itself.
///
/// Returns only when it fails.
#[cfg(target_os = "linux")]
#[must_use]
pub fn become_game(command: &[std::ffi::OsString], parent: u32) -> io::Error {
    use std::os::unix::process::{CommandExt, parent_id};

    let Some((program, arguments)) = command.split_first() else {
        return io::ErrorKind::InvalidInput.into();
    };
    if let Err(error) = rustix::process::set_parent_process_death_signal(Some(Signal::KILL)) {
        return error.into();
    }
    // The parent may have ended before that took effect.
    if parent_id() != parent {
        return io::ErrorKind::BrokenPipe.into();
    }
    std::process::Command::new(program).args(arguments).exec()
}
