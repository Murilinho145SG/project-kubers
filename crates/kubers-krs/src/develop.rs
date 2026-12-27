//! Working on a mod while the game runs.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{fs, io, thread};

use kubers_files::write_whole;
use thiserror::Error;

use crate::build::{BuildError, build};
use crate::convert::contents;
use crate::package::{Package, PackageError};
use crate::{RELOAD, find};

/// How often to look whether something has changed.
const PAUSE: Duration = Duration::from_millis(300);

/// A new version of a mod did not get to the game.
#[derive(Debug, Error)]
pub enum UpdateError {
    /// It could not be built.
    #[error(transparent)]
    Build(#[from] BuildError),
    /// It could not be put where the game takes it from.
    #[error("cannot write {}", path.display())]
    Write {
        /// The file or folder.
        path: PathBuf,
        /// What went wrong.
        source: io::Error,
    },
}

/// A mod being worked on, and the game it is tried in.
#[derive(Debug)]
pub struct Workshop {
    folder: PathBuf,
    mods: PathBuf,
    reload: PathBuf,
    /// The mod's files when it was last built.
    seen: Files,
}

/// When each file was last changed, and how long it is.
type Files = BTreeMap<PathBuf, (Option<SystemTime>, u64)>;

impl Workshop {
    /// Takes the mod's folder, the game's mods folder, and the folder where
    /// kubers keeps its files for that game.
    #[must_use]
    pub fn new(folder: PathBuf, mods: PathBuf, own: &Path) -> Self {
        Self {
            folder,
            mods,
            reload: own.join(RELOAD),
            seen: Files::new(),
        }
    }

    /// Builds the mod, puts it in the mods folder for the next time the game
    /// opens, and offers it to the one that may be running. Gives the file in
    /// the mods folder, which takes the place of an older version there.
    ///
    /// # Errors
    ///
    /// Fails when the mod cannot be built, or not be put there. The game then
    /// goes on with what it has.
    pub fn update(&mut self) -> Result<PathBuf, UpdateError> {
        // Before building, for what is changed meanwhile is to be built too.
        self.seen = files(&self.folder);
        let built = build(&self.folder)?;
        let broken = |error: PackageError| UpdateError::Build(error.into());
        let package = Package::read(&built).map_err(broken)?;
        let id = package.manifest.id.clone();
        let bytes = fs::read(&built).map_err(failed(&built))?;
        let installed = self.place_for(&id, &built)?;
        write(&installed, &bytes)?;
        self.offer(&id, contents(package))?;
        Ok(installed)
    }

    /// Waits until one of the mod's files is another than when it was built.
    pub fn wait_for_change(&self) {
        while files(&self.folder) == self.seen {
            thread::sleep(PAUSE);
        }
    }

    fn place_for(&self, id: &str, built: &Path) -> Result<PathBuf, UpdateError> {
        let older = find(&self.mods)
            .map_err(failed(&self.mods))?
            .into_iter()
            .find(|file| Package::read(file).is_ok_and(|package| package.manifest.id == id));
        Ok(older.unwrap_or_else(|| self.mods.join(built.file_name().unwrap_or_default())))
    }

    fn offer(&self, id: &str, files: BTreeMap<String, Vec<u8>>) -> Result<(), UpdateError> {
        let folder = self.reload.join(id);
        for file in self::files(&folder).into_keys() {
            let name = file.strip_prefix(&folder).unwrap_or(&file);
            let is_gone = !files.keys().any(|kept| Path::new(kept) == name);
            if is_gone {
                fs::remove_file(&file).map_err(failed(&file))?;
            }
        }
        for (name, bytes) in files {
            write(&folder.join(name), &bytes)?;
        }
        // Now that all of it is there, the game may look.
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        write(
            &self.reload.join("changed.txt"),
            now.as_nanos().to_string().as_bytes(),
        )
    }
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), UpdateError> {
    write_whole(path, bytes).map_err(failed(path))
}

fn failed(path: &Path) -> impl FnOnce(io::Error) -> UpdateError + use<> {
    let path = path.to_owned();
    move |source| UpdateError::Write { path, source }
}

/// The files under a folder, but for what Cargo makes and what is hidden. One
/// that cannot be read, or goes meanwhile, is one that is not there.
fn files(folder: &Path) -> Files {
    let mut found = Files::new();
    let mut left = vec![folder.to_owned()];
    while let Some(folder) = left.pop() {
        for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
            let name = entry.file_name();
            let Ok(about) = entry.metadata() else {
                continue;
            };
            if name == "target" || name.to_string_lossy().starts_with('.') {
                continue;
            }
            if about.is_dir() {
                left.push(entry.path());
            } else {
                found.insert(entry.path(), (about.modified().ok(), about.len()));
            }
        }
    }
    found
}
