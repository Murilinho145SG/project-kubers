//! Runs the game and stays beside it until it ends, keeping what is needed
//! to tell why: the game cannot be counted on to explain its own death.

mod classpath;
mod evidence;
mod java;
mod output;
#[cfg(unix)]
mod unix;

use std::ffi::OsString;
use std::io;
use std::path::PathBuf;
use std::process::{Command, ExitStatus, Stdio};

use thiserror::Error;

pub use evidence::newest_report;
pub use java::{add_options, class_path, java};
#[cfg(target_os = "linux")]
pub use unix::become_game;

use crate::evidence::Evidence;
use crate::output::Relay;

/// Whether SDL, which opens the game's window since 26.3, says of it that the
/// desktop may ask it for signs of life. The game answers in the thread that
/// opens worlds. With many mods that takes a minute, and after five seconds
/// GNOME offers to end the game.
const ANSWERS: &str = "SDL_VIDEO_X11_NET_WM_PING";

/// The game could not be run.
#[derive(Debug, Error)]
pub enum LaunchError {
    /// No command was given.
    #[error("no command to run the game with")]
    NoCommand,
    /// The command did not start.
    #[error("cannot run {}", program.display())]
    Start {
        /// The program that did not start.
        program: OsString,
        /// What went wrong.
        source: io::Error,
    },
    /// The game started, but could not be followed to its end.
    #[error("lost track of the game")]
    Follow(#[from] io::Error),
}

/// How the game ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// The player closed it, or asked the system to.
    Normal,
    /// Something ended it by force, leaving it no chance to say why.
    Killed,
    /// It stopped on its own.
    Failed,
}

/// What the game left behind.
#[derive(Debug)]
pub struct Outcome {
    /// How it ended.
    pub ending: Ending,
    /// The exit code to pass on to whoever started kubers.
    pub code: u8,
    /// The crash report it wrote, if it did.
    pub report: Option<PathBuf>,
    /// The error log the JVM wrote, if it did.
    pub native_log: Option<PathBuf>,
    /// The game's own files that were missing when it started.
    pub missing_files: Vec<PathBuf>,
    /// The last of what it printed.
    pub output: String,
}

/// Runs the game with the command a launcher would have used, in the
/// current folder, which is the game's.
///
/// `wrapper` is a command line that ends up as the game itself; on Linux it
/// is what calls [`become_game`]. It must be called from the main thread,
/// for the game ends along with the thread that started it.
///
/// # Errors
///
/// Fails when the command cannot be run, not when the game crashes.
pub fn run(command: &[OsString], wrapper: &[OsString]) -> Result<Outcome, LaunchError> {
    if command.is_empty() {
        return Err(LaunchError::NoCommand);
    }
    let mut whole = wrapper.iter().chain(command);
    let program = whole.next().ok_or(LaunchError::NoCommand)?;
    let missing_files = classpath::missing_files(command);
    let evidence = Evidence::before(std::env::current_dir()?);

    #[cfg(unix)]
    let signals = unix::Signals::hold()?;
    let mut game = Command::new(program);
    if std::env::var_os(ANSWERS).is_none() {
        game.env(ANSWERS, "0");
    }
    let mut game = game
        .args(whole)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| LaunchError::Start {
            program: program.clone(),
            source,
        })?;
    #[cfg(unix)]
    signals.pass_on_to(&game);

    let relay = Relay::start(game.stdout.take(), game.stderr.take());
    let status = game.wait()?;
    let (ending, code) = read_status(status);
    Ok(Outcome {
        ending,
        code,
        report: evidence.new_report(),
        native_log: evidence.native_log(game.id()),
        missing_files,
        output: relay.finish(),
    })
}

fn read_status(status: ExitStatus) -> (Ending, u8) {
    #[cfg(unix)]
    let signal = std::os::unix::process::ExitStatusExt::signal(&status);
    #[cfg(not(unix))]
    let signal: Option<i32> = None;

    // Shells report a signal as 128 plus its number, and so does the JVM
    // when it closes the game because of one.
    let code = signal.map_or(status.code().unwrap_or(1), |signal| 128 + signal);
    let ending = match code {
        0 | 129 | 130 | 143 => Ending::Normal,
        137 => Ending::Killed,
        _ => Ending::Failed,
    };
    // Windows' codes do not fit; what matters is that it is not zero.
    (ending, u8::try_from(code).unwrap_or(1))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn sh(script: &str) -> Result<Outcome, LaunchError> {
        run(&["sh", "-c", script].map(OsString::from), &[])
    }

    #[test]
    fn endings_are_told_apart() {
        for (script, ending, code) in [
            ("exit 0", Ending::Normal, 0),
            ("exit 3", Ending::Failed, 3),
            ("kill -TERM $$", Ending::Normal, 143),
            ("kill -KILL $$", Ending::Killed, 137),
        ] {
            let outcome = sh(script).unwrap();
            assert_eq!((outcome.ending, outcome.code), (ending, code), "{script}");
        }
    }

    #[test]
    fn what_the_game_printed_is_kept() {
        let outcome = sh("echo out; echo err >&2; exit 1").unwrap();
        assert!(outcome.output.contains("out\n") && outcome.output.contains("err\n"));
    }

    #[test]
    fn the_desktop_does_not_ask_a_busy_game() {
        let outcome = sh(&format!("echo \"asks: ${ANSWERS}\"")).unwrap();
        assert!(outcome.output.contains("asks: 0\n"));
    }

    #[test]
    fn a_process_the_game_leaves_running_does_not_hold_us() {
        let start = std::time::Instant::now();
        sh("sleep 20 & exit 1").unwrap();
        assert!(start.elapsed().as_secs() < 10);
    }

    #[test]
    fn a_command_that_does_not_exist_is_an_error() {
        let error = run(&["/no/such/java".into()], &[]).unwrap_err();
        assert!(matches!(error, LaunchError::Start { .. }));
    }
}
