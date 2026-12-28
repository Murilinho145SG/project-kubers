//! The window that sets kubers up: it finds the launchers on the computer and
//! turns kubers on and off in their instances, or makes a new one.

mod command;
mod desk;
mod instances;
mod launchers;
mod settings;
mod window;
mod words;

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use kubers_core::{Help, Language, Loader};
use thiserror::Error;

/// What the window has to be told, for only other parts of kubers know it.
pub struct Setup {
    /// The language to speak.
    pub language: Language,
    /// The program that launchers get, which is this one.
    pub kubers: PathBuf,
    /// Finds out about the instance in a folder. It gives `None` when the game
    /// or its loader is not known.
    pub describe: fn(&Path) -> Option<Game>,
    /// The versions of Minecraft to offer for a new instance, the best first.
    pub versions: Vec<Version>,
}

/// The game of an instance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    /// The Minecraft version.
    pub minecraft: String,
    /// The loader that the launcher put there, with its version.
    pub loader: Option<(Loader, String)>,
    /// What kubers does for it.
    pub help: Help,
    /// Where its mods go.
    pub mods: PathBuf,
}

/// A version of Minecraft without a loader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    /// The version.
    pub minecraft: String,
    /// What kubers does for it.
    pub help: Help,
}

impl fmt::Debug for Setup {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Setup")
            .field("language", &self.language)
            .field("kubers", &self.kubers)
            .finish_non_exhaustive()
    }
}

/// Setting kubers up did not work.
#[derive(Debug, Error)]
pub enum SetupError {
    /// One of the launcher's files or folders cannot be read.
    #[error("cannot read {}", path.display())]
    Read {
        /// The file.
        path: PathBuf,
        /// What went wrong.
        source: io::Error,
    },
    /// One of the launcher's files cannot be written.
    #[error("cannot write {}", path.display())]
    Write {
        /// The file.
        path: PathBuf,
        /// What went wrong.
        source: io::Error,
    },
    /// The launcher is open, and would undo what is changed.
    #[error("{0} is open")]
    LauncherOpen(&'static str),
    /// The system has no window to give.
    #[error("cannot open a window: {0}")]
    Window(String),
}

impl SetupError {
    fn read(path: &Path, source: io::Error) -> Self {
        let path = path.to_owned();
        Self::Read { path, source }
    }

    fn write(path: &Path, source: io::Error) -> Self {
        let path = path.to_owned();
        Self::Write { path, source }
    }
}

/// An instance that a launcher has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// The launcher's name.
    pub launcher: &'static str,
    /// The instance's name.
    pub name: String,
    /// Its folder.
    pub folder: PathBuf,
    /// The folder inside it that its game runs in.
    pub game: PathBuf,
}

/// Finds the instances of all launchers. One whose files cannot be read is
/// passed over.
#[must_use]
pub fn find_instances() -> Vec<Found> {
    let launchers = launchers::find().into_iter();
    let of = |launcher: launchers::Launcher| {
        let settings = launcher.settings().ok()?;
        let list = instances::list(&launcher.instances(&settings), &settings).ok()?;
        let name = launcher.name();
        Some(list.into_iter().map(move |instance| Found {
            launcher: name,
            game: instance.game(),
            name: instance.name,
            folder: instance.folder,
        }))
    };
    launchers.filter_map(of).flatten().collect()
}

/// Opens the window, and returns once it is closed.
///
/// # Errors
///
/// Fails when there is no screen to open it on. What goes wrong later is told
/// in the window.
pub fn open(setup: Setup) -> Result<(), SetupError> {
    window::open(setup)
}
