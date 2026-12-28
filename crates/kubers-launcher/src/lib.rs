//! kubers' own launcher: the window with the player's instances, accounts and
//! mods. What it does to them is done by a [`Backend`], since the features
//! behind it do not know each other.

mod door;
mod jobs;
mod pictures;
mod scenery;
mod stay;
mod tray;
mod window;
mod words;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use kubers_core::{Help, Language, Site};
use kubers_net::Progress;
use thiserror::Error;

/// The window could not be opened.
#[derive(Debug, Error)]
#[error("cannot open a window: {0}")]
pub struct LauncherError(String);

/// Why something that the player asked for was not done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// The internet, or the server, cannot be reached.
    NoInternet,
    /// `CurseForge` was asked without a key.
    NoKey,
    /// `CurseForge` does not take the key for this.
    KeyRefused,
    /// A mod has no file for the instance's game.
    NoFile(String),
    /// The game does not take this name for a player.
    BadName,
    /// There is an account of this name.
    NameTaken,
    /// There is no account to play with.
    NoAccount,
    /// The player called it off.
    Cancelled,
    /// Anything else, for those who can use it.
    Other(String),
}

/// What came of something that the player asked for.
pub type Answer<T> = Result<T, Failure>;

/// An account to play with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// What it is known by.
    pub id: String,
    /// The player's name.
    pub name: String,
    /// Whether it is the one in use.
    pub is_used: bool,
}

/// An instance, as the player sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instance {
    /// Its folder, by which it is known.
    pub folder: PathBuf,
    /// The folder that the game runs in.
    pub game: PathBuf,
    /// Its name.
    pub name: String,
    /// The version of Minecraft.
    pub minecraft: String,
    /// What kubers does for it.
    pub help: Help,
    /// How many files its mods folder has in use.
    pub mods: usize,
    /// How much memory the game may take, in megabytes.
    pub memory: u32,
    /// For how many minutes it was played.
    pub played: u64,
}

/// A version of Minecraft.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    /// Its name.
    pub minecraft: String,
    /// What kubers does for it.
    pub help: Help,
    /// Whether it is finished, and not a snapshot.
    pub is_finished: bool,
}

/// An instance of another launcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Other {
    /// The launcher's name.
    pub launcher: String,
    /// The instance's name.
    pub name: String,
    /// The folder that its game runs in.
    pub game: PathBuf,
    /// The version of Minecraft.
    pub minecraft: String,
    /// What kubers would do for it here.
    pub help: Help,
}

/// A file in the mods folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModFile {
    /// The file's name.
    pub file: String,
    /// Where it is now.
    pub path: PathBuf,
    /// The mod's name and version, when they could be read.
    pub about: Option<(String, String)>,
    /// Whether the game loads it.
    pub is_on: bool,
}

/// A mod that was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// Where.
    pub site: Site,
    /// What it is known by there.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Who made it.
    pub author: String,
    /// What it does.
    pub about: String,
    /// Its page.
    pub page: String,
    /// Where its picture is.
    pub icon: Option<String>,
}

/// A file that its author only lets people get from the site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByHand {
    /// The mod's name.
    pub name: String,
    /// The page to get it from.
    pub page: String,
}

/// A picture to show.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Picture {
    /// The last one that the player took in an instance, given its game's
    /// folder.
    Taken(PathBuf),
    /// The one that a mod brings, given its file.
    Mod(PathBuf),
    /// One from the internet.
    Online(String),
}

/// What is being done.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Stage {
    /// Finding out what is needed.
    #[default]
    Looking,
    /// Downloading Java.
    Java,
    /// Downloading the game.
    Game,
    /// Downloading its sounds and pictures.
    Assets,
    /// Downloading mods.
    Mods,
    /// The game is open.
    Playing,
}

/// Something that takes a while: how far it is, and the way to stop it.
/// Clones are the same one.
#[derive(Debug, Clone, Default)]
pub struct Job {
    /// How far the downloads are.
    pub progress: Progress,
    stage: Arc<Mutex<Stage>>,
}

impl Job {
    /// Tells what is being done now.
    pub fn enter(&self, stage: Stage) {
        *self.stage.lock().unwrap_or_else(PoisonError::into_inner) = stage;
    }

    fn stage(&self) -> Stage {
        *self.stage.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What does the things that the window offers. All of it is called away from
/// the window's own thread, and may take its time.
#[expect(
    missing_docs,
    clippy::missing_errors_doc,
    reason = "each is named for what the player asks for, and fails when it is not done"
)]
pub trait Backend: Send + Sync {
    fn accounts(&self) -> Answer<Vec<Account>>;
    fn add_account(&self, name: &str) -> Answer<()>;
    fn use_account(&self, id: &str) -> Answer<()>;
    fn remove_account(&self, id: &str) -> Answer<()>;

    /// Lists the instances, the last played first.
    fn instances(&self) -> Answer<Vec<Instance>>;
    /// Lists the versions of Minecraft, the best to offer first.
    fn versions(&self) -> Answer<Vec<Version>>;
    fn create(&self, name: &str, minecraft: &str) -> Answer<()>;
    fn others(&self) -> Answer<Vec<Other>>;
    /// Copies an instance of another launcher. That one stays as it is.
    fn bring(&self, other: &Other) -> Answer<()>;
    fn change(&self, folder: &Path, name: &str, memory: u32) -> Answer<()>;
    /// Removes an instance, with its worlds.
    fn remove(&self, folder: &Path) -> Answer<()>;

    fn mods(&self, folder: &Path) -> Answer<Vec<ModFile>>;
    fn switch_mod(&self, folder: &Path, file: &str, is_on: bool) -> Answer<()>;
    fn remove_mod(&self, folder: &Path, file: &str) -> Answer<()>;
    /// Checks the mods, giving a report if something is wrong.
    fn problems(&self, folder: &Path) -> Answer<Option<String>>;

    /// Plays, and returns once the game is closed. Gives a report if it
    /// crashed.
    fn play(&self, folder: &Path, job: &Job) -> Answer<Option<String>>;

    /// Finds what most players have, for the version to offer first.
    fn popular(&self) -> Answer<Vec<Found>>;
    fn search(&self, folder: &Path, site: Site, text: &str, skip: usize) -> Answer<Vec<Found>>;
    /// Installs a mod and those that it needs. Gives the ones that have to be
    /// downloaded by hand.
    fn install(&self, folder: &Path, site: Site, id: &str, job: &Job) -> Answer<Vec<ByHand>>;
    /// Gives a picture's file, if there is one.
    fn picture(&self, picture: &Picture) -> Option<Vec<u8>>;
}

/// Opens the launcher, and returns once the player quits it. Closing its window
/// does so only where the system has no bar to keep an icon in. If the launcher
/// is open already, that one shows itself instead.
///
/// `folder` is where the launcher keeps its things.
///
/// # Errors
///
/// Fails when there is no screen to open it on.
pub fn open(
    language: Language,
    folder: &Path,
    backend: Arc<dyn Backend>,
) -> Result<(), LauncherError> {
    stay::open(language, folder, backend)
}
