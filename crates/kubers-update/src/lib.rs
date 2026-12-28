//! New versions of kubers: finding the newest on GitHub, making sure that it
//! is genuine, and installing it the way that this copy was installed.
//!
//! Whoever can change a release can also change the checksums beside it. So
//! these are believed only with a signature by kubers' release key, whose
//! secret half is not on GitHub.

mod install;
mod release;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::{fs, io};

use kubers_net::{Net, NetError, Progress};
use semver::Version;
use thiserror::Error;

use crate::install::Install;
pub use crate::release::Release;

/// Where the newest version is to be had by hand.
pub const DOWNLOADS: &str = "https://kubersmc.github.io/#start";

/// Has the version that was installed last.
const TRIED: &str = "tried";

/// kubers could not be brought up to date.
#[derive(Debug, Error)]
pub enum UpdateError {
    /// Something could not be downloaded.
    #[error(transparent)]
    Net(#[from] NetError),
    /// The release is named after something else than a version.
    #[error("the release {0} has no version")]
    NoVersion(String),
    /// A file is missing from the release.
    #[error("the release has no {0}")]
    Missing(String),
    /// A file is not the one that was signed.
    #[error("{0} is not the file that was released")]
    Changed(String),
    /// Nobody with the release key has signed the release.
    #[error("the release is not signed by kubers: {0}")]
    Unsigned(#[from] minisign_verify::Error),
    /// The signature is real, but was made for another version.
    #[error("the signature was made for {0}")]
    SignedFor(String),
    /// A file could not be read or written.
    #[error("cannot put the new version in place: {0}")]
    File(#[from] io::Error),
    /// The system's package manager did not install it.
    #[error("the package manager ended with {0}")]
    Refused(String),
}

/// Keeps one copy of kubers up to date.
#[derive(Debug)]
pub struct Updates {
    net: Net,
    install: Option<Install>,
    /// Where packages are kept until they are installed.
    folder: PathBuf,
}

impl Updates {
    /// For the copy that a program file belongs to.
    #[must_use]
    pub fn new(net: Net, program: &Path, folder: PathBuf) -> Self {
        Self {
            net,
            install: Install::of(program),
            folder,
        }
    }

    /// Whether this copy can be replaced by a release. One that was built by
    /// hand cannot.
    #[must_use]
    pub fn can_install(&self, release: &Release) -> bool {
        let install = self.install.as_ref();
        install.is_some_and(|install| release.has(install.file_end()))
    }

    /// Looks for a release that is newer than this copy.
    ///
    /// # Errors
    ///
    /// Fails when GitHub cannot be asked, or the release is not genuine.
    pub fn newer(&self) -> Result<Option<Release>, UpdateError> {
        let Some(release) = Release::latest(&self.net)? else {
            return Ok(None);
        };
        let own = Version::parse(env!("CARGO_PKG_VERSION"));
        let own = own.map_err(|_| UpdateError::NoVersion(env!("CARGO_PKG_VERSION").into()))?;
        if release.version > own {
            return Ok(Some(release));
        }
        // What brought this version here is of no more use. It may not be there.
        let _ = fs::remove_dir_all(&self.folder);
        Ok(None)
    }

    /// Whether a release was installed before, without this copy being it now.
    /// Trying again and again by itself would never let the player in.
    #[must_use]
    pub fn was_tried(&self, release: &Release) -> bool {
        fs::read_to_string(self.folder.join(TRIED))
            .is_ok_and(|tried| tried == release.version.to_string())
    }

    /// Downloads a release, unless it is there already.
    ///
    /// # Errors
    ///
    /// Fails when it does not come or is not genuine.
    pub fn fetch(&self, release: &Release, progress: &Progress) -> Result<PathBuf, UpdateError> {
        let end = self.install()?.file_end();
        release.download(&self.net, end, &self.folder, progress)
    }

    /// Installs a release as far as that can be done while kubers runs. Gives
    /// what is left to do once it ends.
    ///
    /// # Errors
    ///
    /// Fails when it cannot be installed. The copy that is there goes on
    /// working.
    pub fn install_file(&self, release: &Release, file: &Path) -> Result<Next, UpdateError> {
        fs::write(self.folder.join(TRIED), release.version.to_string())?;
        self.install()?.put(file)
    }

    fn install(&self) -> Result<&Install, UpdateError> {
        let install = self.install.as_ref();
        install.ok_or_else(|| UpdateError::Missing("file for this copy".into()))
    }
}

/// How a new version takes over from this one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    /// It is in place, and only has to be started.
    Start(PathBuf),
    /// An installer that replaces kubers once it has ended, and starts it.
    Install {
        /// The program to run.
        program: PathBuf,
        /// What it is told.
        arguments: Vec<OsString>,
    },
}

impl Next {
    /// Lets the new version take over. Call this last: this process is to end
    /// right after, and on Linux and macOS it becomes the new version itself.
    ///
    /// # Errors
    ///
    /// Fails when it cannot be started.
    pub fn take_over(self) -> io::Result<()> {
        install::start(self)
    }
}

/// The program to run for another process of this copy, given the file that
/// this one runs from. An `AppImage` is unpacked only for as long as its first
/// process lives, so a game that outlives the launcher needs one of its own.
#[must_use]
pub fn program(running: PathBuf) -> PathBuf {
    install::image(&running).unwrap_or(running)
}
