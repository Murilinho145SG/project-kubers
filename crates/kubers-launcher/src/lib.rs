//! kubers' own launcher: the window with the player's instances, accounts and
//! mods. What it does to them is done by a [`Backend`], since the features
//! behind it do not know each other.

mod body;
mod door;
mod jobs;
mod keys;
mod pictures;
mod prose;
mod scenery;
mod stay;
mod tray;
mod window;
mod words;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use kubers_core::{Help, Kind, Language, Loader, Query, Site};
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
    /// A modpack has no version that kubers can run.
    NoPack(String),
    /// The author of a modpack only lets people get it from the site.
    OnlyOnSite(String),
    /// The game does not take this name for a player.
    BadName,
    /// There is an account of this name.
    NameTaken,
    /// There is no account to play with.
    NoAccount,
    /// The player called it off.
    Cancelled,
    /// The instance's mods are to stay as they are.
    Locked,
    /// The file is no skin.
    NoSkin,
    /// No player of this name has a skin.
    NoPlayer(String),
    /// The new version of kubers could not be installed.
    NotUpdated,
    /// Anything else, for those who can use it.
    Other(String),
}

/// What came of something that the player asked for.
pub type Answer<T> = Result<T, Failure>;

/// A version of kubers that is newer than this one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Newer {
    /// Its name.
    pub version: String,
    /// The page to get it from by hand.
    pub page: String,
    /// How it is installed.
    pub way: Way,
}

/// How a new version of kubers comes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// By itself, when kubers is opened.
    Alone,
    /// When the player asks for it, for it did not work by itself.
    Asked,
    /// Only by hand, since kubers did not install this copy.
    ByHand,
}

/// An account to play with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// What it is known by.
    pub id: String,
    /// The player's name.
    pub name: String,
    /// Whether it is the one in use.
    pub is_used: bool,
    /// What the skin is known by that it wears.
    pub skin: Option<String>,
}

/// What a player can look like.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skin {
    /// What it is known by.
    pub id: String,
    /// The name that the player gave it.
    pub name: String,
    /// Whether its arms are three pixels wide, not four.
    pub is_slim: bool,
    /// Its 64 by 64 pixels, with four bytes for each.
    pub pixels: Arc<[u8]>,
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
    /// The names of the loaders that these need, the most needed first.
    pub loaders: Vec<String>,
    /// How much memory the game may take, in megabytes.
    pub memory: u32,
    /// For how many minutes it was played.
    pub played: u64,
    /// Whether its mods are to stay as they are.
    pub is_locked: bool,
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
    /// What it says of itself, when that could be read.
    pub about: Option<Told>,
    /// Whether the game loads it.
    pub is_on: bool,
}

/// What a mod's file says of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Told {
    /// Its name.
    pub name: String,
    /// Its version.
    pub version: String,
    /// Who made it.
    pub author: String,
    /// What it does.
    pub text: String,
    /// The loaders that it is made for.
    pub loaders: Vec<Loader>,
    /// The versions of Minecraft that it asks for, in words.
    pub minecraft: Option<String>,
}

/// Where to look.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Within {
    /// Among the mods for an instance, given its folder.
    Instance(PathBuf),
    /// Among the modpacks for a version of Minecraft, or for all that kubers
    /// can run.
    Version(Option<String>),
}

impl Default for Within {
    fn default() -> Self {
        Self::Version(None)
    }
}

/// What to look for, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Search {
    /// The site.
    pub site: Site,
    /// What it has to go with.
    pub within: Within,
    /// The loader that it has to be for, if only one will do.
    pub loader: Option<Loader>,
    /// What the player wants.
    pub query: Query,
}

impl Default for Search {
    fn default() -> Self {
        Self {
            site: Site::Modrinth,
            within: Within::default(),
            loader: None,
            query: Query::default(),
        }
    }
}

/// A mod or modpack that was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// Where.
    pub site: Site,
    /// What it is.
    pub kind: Kind,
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
    /// The loaders that it has files for.
    pub loaders: Vec<Loader>,
    /// How often it was downloaded.
    pub downloads: u64,
}

/// All that a mod's page tells of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct About {
    /// The mod.
    pub found: Found,
    /// The versions of Minecraft that it has files for, the newest first.
    pub minecraft: Vec<String>,
    /// What its author writes about it, in HTML.
    pub text: String,
}

/// A file that its author only lets people get from the site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByHand {
    /// The mod's name.
    pub name: String,
    /// The page that downloads it.
    pub page: String,
    /// Where it belongs.
    pub path: PathBuf,
    /// Its checksum.
    pub sha1: Option<String>,
    /// Its size.
    pub size: u64,
}

/// A picture to show.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Picture {
    /// The last one that the player took in an instance, given its game's
    /// folder.
    Taken(PathBuf),
    /// The one that a mod brings, given its file.
    Mod(PathBuf),
    /// A small one from the internet.
    Online(String),
    /// One from the internet, to look at.
    Large(String),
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

    /// Looks for a newer version of kubers.
    fn newer(&self) -> Answer<Option<Newer>>;
    /// Downloads the one that was found last.
    fn fetch_newer(&self, job: &Job) -> Answer<()>;
    /// Installs it. The launcher ends after, for it to take over.
    fn install_newer(&self) -> Answer<()>;

    /// Lists the player's skins, the newest first.
    fn skins(&self) -> Answer<Vec<Skin>>;
    /// Adds skins from files. The account in use wears the last one.
    fn add_skins(&self, files: &[PathBuf]) -> Answer<()>;
    /// Adds the skin of the player with a name, for the account in use to wear.
    fn add_skin_of(&self, player: &str) -> Answer<()>;
    fn change_skin(&self, id: &str, name: &str, is_slim: bool) -> Answer<()>;
    fn remove_skin(&self, id: &str) -> Answer<()>;
    /// Has the account in use wear a skin, or none.
    fn wear(&self, id: Option<&str>) -> Answer<()>;

    /// Lists the instances, the last played first.
    fn instances(&self) -> Answer<Vec<Instance>>;
    /// Lists the versions of Minecraft, the best to offer first.
    fn versions(&self) -> Answer<Vec<Version>>;
    fn create(&self, name: &str, minecraft: &str) -> Answer<()>;
    fn others(&self) -> Answer<Vec<Other>>;
    /// Copies an instance of another launcher. That one stays as it is.
    fn bring(&self, other: &Other) -> Answer<()>;
    fn change(&self, folder: &Path, name: &str, memory: u32) -> Answer<()>;
    /// Keeps the mods of an instance from being changed, or lets them be.
    fn lock(&self, folder: &Path, is_locked: bool) -> Answer<()>;
    /// Makes another instance just like one, worlds and all.
    fn duplicate(&self, folder: &Path, name: &str) -> Answer<()>;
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
    /// Finds mods or modpacks, leaving out the first ones.
    fn search(&self, search: &Search, skip: usize) -> Answer<Vec<Found>>;
    /// Tells which of a site's mods an instance has, by what they are known by
    /// there.
    fn installed(&self, folder: &Path, site: Site) -> Answer<Vec<String>>;
    /// Reads the page of a mod.
    fn about(&self, site: Site, id: &str) -> Answer<About>;
    /// Reads the page of the mod that a file is of, if a site has it.
    fn about_file(&self, file: &Path) -> Answer<Option<About>>;
    /// Installs a mod and those that it needs. Gives the ones that have to be
    /// downloaded by hand.
    fn install(&self, folder: &Path, site: Site, id: &str, job: &Job) -> Answer<Vec<ByHand>>;
    /// Makes an instance out of a modpack, for this version of Minecraft if one
    /// is given. Its mods are locked. Gives its folder, and what has to be downloaded by hand.
    fn install_pack(
        &self,
        pack: &Found,
        minecraft: Option<&str>,
        job: &Job,
    ) -> Answer<(PathBuf, Vec<ByHand>)>;
    /// Puts the files that the player has downloaded by now where they belong
    /// in an instance. Tells for each whether it is there.
    fn take_in(&self, folder: &Path, files: &[ByHand]) -> Answer<Vec<bool>>;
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
