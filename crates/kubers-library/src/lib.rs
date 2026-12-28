//! The instances that kubers keeps itself: folders with a game each.
//!
//! Each has `kubers.json`, which says what it is, and the game in `game`.

mod mods;

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{fs, io};

use kubers_files::write_whole;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use mods::ModFile;

const ABOUT: &str = "kubers.json";
/// The folder that the game runs in.
const GAME: &str = "game";
/// Enough for the game and a fair number of mods.
const MEMORY: u32 = 4096;

/// An instance's files could not be used.
#[derive(Debug, Error)]
#[error("cannot use {}: {source}", path.display())]
pub struct LibraryError {
    /// The file or folder.
    pub path: PathBuf,
    /// What went wrong.
    pub source: io::Error,
}

/// What the player set for an instance, and what happened to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct About {
    /// The name shown.
    pub name: String,
    /// The version of Minecraft.
    pub minecraft: String,
    /// How much memory the game may take, in megabytes.
    pub memory: u32,
    /// For how many seconds it was played.
    #[serde(default)]
    pub played: u64,
    /// When it was last opened, in seconds since 1970.
    #[serde(default)]
    pub opened: u64,
    /// Whether its mods are to stay as they are, as those of a modpack that
    /// belong together.
    #[serde(default)]
    pub is_locked: bool,
}

/// An instance and where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instance {
    /// Its folder.
    pub folder: PathBuf,
    /// What is known of it.
    pub about: About,
}

impl Instance {
    /// The folder that the game runs in.
    #[must_use]
    pub fn game(&self) -> PathBuf {
        self.folder.join(GAME)
    }

    /// Keeps what was changed in [`Instance::about`].
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be written.
    pub fn save(&self) -> Result<(), LibraryError> {
        let path = self.folder.join(ABOUT);
        let bytes = serde_json::to_vec_pretty(&self.about).map_err(io::Error::from);
        bytes
            .and_then(|bytes| write_whole(&path, &bytes))
            .map_err(failed(&path))
    }

    /// Notes that the game is being opened.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be written.
    pub fn note_opened(&mut self) -> Result<(), LibraryError> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        self.about.opened = now.unwrap_or_default().as_secs();
        self.save()
    }

    /// Adds to the time that it was played.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be written.
    pub fn note_played(&mut self, time: Duration) -> Result<(), LibraryError> {
        self.about.played += time.as_secs();
        self.save()
    }
}

/// The folder with all instances.
#[derive(Debug, Clone)]
pub struct Library(PathBuf);

impl Library {
    /// Uses a folder, which need not be there yet.
    #[must_use]
    pub fn new(folder: PathBuf) -> Self {
        Self(folder)
    }

    /// Lists the instances, the last opened first.
    ///
    /// # Errors
    ///
    /// Fails when the folder cannot be read. An instance that is damaged is
    /// left out.
    pub fn list(&self) -> Result<Vec<Instance>, LibraryError> {
        let entries = match fs::read_dir(&self.0) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(source) => return Err(failed(&self.0)(source)),
        };
        let mut instances: Vec<Instance> = entries
            .filter_map(Result::ok)
            .filter_map(|entry| read(&entry.path()))
            .collect();
        instances.sort_by_cached_key(|one| {
            let about = &one.about;
            (std::cmp::Reverse(about.opened), about.name.to_lowercase())
        });
        Ok(instances)
    }

    /// Makes an instance of plain Minecraft.
    ///
    /// # Errors
    ///
    /// Fails when its files cannot be written.
    pub fn create(&self, name: &str, minecraft: &str) -> Result<Instance, LibraryError> {
        self.build(name, minecraft, |game| {
            let mods = game.join("mods");
            fs::create_dir_all(&mods).map_err(failed(&mods))
        })
    }

    /// Reads one instance, as it is now.
    ///
    /// # Errors
    ///
    /// Fails when the folder holds none.
    pub fn open(&self, folder: &Path) -> Result<Instance, LibraryError> {
        let is_ours = folder.parent() == Some(&self.0);
        let instance = is_ours.then(|| read(folder)).flatten();
        let missing = || failed(folder)(io::Error::other("there is no instance here"));
        instance.ok_or_else(missing)
    }

    /// Makes an instance out of a copy of another game's folder, with its
    /// worlds and mods. That one is not touched.
    ///
    /// # Errors
    ///
    /// Fails when a file cannot be copied. What was copied until then is
    /// removed again.
    pub fn copy(&self, game: &Path, name: &str, minecraft: &str) -> Result<Instance, LibraryError> {
        self.build(name, minecraft, |own| copy_folder(game, own))
    }

    /// Makes another instance just like one, with its worlds and settings. It
    /// was never played.
    ///
    /// # Errors
    ///
    /// Fails like [`Library::copy`].
    pub fn duplicate(&self, instance: &Instance, name: &str) -> Result<Instance, LibraryError> {
        let mut copy = self.copy(&instance.game(), name, &instance.about.minecraft)?;
        copy.about = About {
            name: copy.about.name,
            played: 0,
            opened: 0,
            ..instance.about.clone()
        };
        copy.save()?;
        Ok(copy)
    }

    /// Makes an instance whose game's folder is filled by `fill`. That is
    /// there already, and empty.
    ///
    /// # Errors
    ///
    /// Fails when `fill` does, or a file cannot be written. Nothing is left of
    /// the instance then.
    pub fn build<E: From<LibraryError>>(
        &self,
        name: &str,
        minecraft: &str,
        fill: impl FnOnce(&Path) -> Result<(), E>,
    ) -> Result<Instance, E> {
        let folder = self.free_folder(name);
        let game = folder.join(GAME);
        let filled = fs::create_dir_all(&game).map_err(|source| failed(&game)(source).into());
        filled.and_then(|()| fill(&game)).inspect_err(|_| {
            // It is of no use to anyone, and what matters is the first error.
            let _ = fs::remove_dir_all(&folder);
        })?;
        Ok(Self::settle(folder, name, minecraft)?)
    }

    /// Removes an instance with all that is in it.
    ///
    /// # Errors
    ///
    /// Fails when it is not in the library or a file cannot be removed.
    pub fn remove(&self, folder: &Path) -> Result<(), LibraryError> {
        let instance = self.open(folder)?;
        fs::remove_dir_all(&instance.folder).map_err(failed(&instance.folder))
    }

    /// Only a folder with this file is an instance, so it is written last.
    fn settle(folder: PathBuf, name: &str, minecraft: &str) -> Result<Instance, LibraryError> {
        let instance = Instance {
            folder,
            about: About {
                name: name.to_owned(),
                minecraft: minecraft.to_owned(),
                memory: MEMORY,
                played: 0,
                opened: 0,
                is_locked: false,
            },
        };
        instance.save()?;
        Ok(instance)
    }

    /// A folder of that name, as far as every system allows it, that is not
    /// there yet.
    fn free_folder(&self, name: &str) -> PathBuf {
        let is_fine = |letter: char| letter.is_alphanumeric() || " -_()+.".contains(letter);
        let plain = name.replace(|letter| !is_fine(letter), "-");
        let plain = plain.trim_matches([' ', '.']);
        let plain = if plain.is_empty() { "instance" } else { plain };
        let mut folder = self.0.join(plain);
        let mut number = 2;
        while folder.exists() {
            folder = self.0.join(format!("{plain} {number}"));
            number += 1;
        }
        folder
    }
}

fn read(folder: &Path) -> Option<Instance> {
    let about = serde_json::from_slice(&fs::read(folder.join(ABOUT)).ok()?).ok()?;
    Some(Instance {
        folder: folder.to_owned(),
        about,
    })
}

/// Links are left out: they could lead anywhere, even back into the folder.
fn copy_folder(from: &Path, to: &Path) -> Result<(), LibraryError> {
    fs::create_dir_all(to).map_err(failed(to))?;
    for entry in fs::read_dir(from).map_err(failed(from))? {
        let entry = entry.map_err(failed(from))?;
        let (path, target) = (entry.path(), to.join(entry.file_name()));
        let kind = entry.file_type().map_err(failed(&path))?;
        if kind.is_dir() {
            copy_folder(&path, &target)?;
        } else if kind.is_file() {
            fs::copy(&path, &target).map_err(failed(&path))?;
        }
    }
    Ok(())
}

fn failed(path: &Path) -> impl FnOnce(io::Error) -> LibraryError {
    let path = path.to_owned();
    move |source| LibraryError { path, source }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instances_keep_what_is_noted_and_go_alone() {
        let folder = tempfile::tempdir().unwrap();
        let library = Library::new(folder.path().join("instances"));
        assert!(library.list().unwrap().is_empty());
        let mut first = library.create("My: world", "26.1.2").unwrap();
        let second = library.create("My: world", "26.1.2").unwrap();
        assert_ne!(first.folder, second.folder);
        first.about.memory = 6000;
        first.note_played(Duration::from_secs(90)).unwrap();
        first.note_opened().unwrap();
        assert_eq!(library.open(&first.folder).unwrap(), first);
        assert_eq!(library.list().unwrap(), [first.clone(), second.clone()]);

        library.remove(&first.folder).unwrap();
        assert_eq!(library.list().unwrap(), [second]);
    }

    #[test]
    fn instances_from_before_there_were_locks_are_open() {
        let about = r#"{"name":"Old","minecraft":"26.1.2","memory":4096}"#;
        let about: About = serde_json::from_str(about).unwrap();
        assert!(!about.is_locked);
    }

    #[test]
    fn a_duplicate_has_all_but_the_time_that_was_played() {
        let folder = tempfile::tempdir().unwrap();
        let library = Library::new(folder.path().to_owned());
        let mut first = library.create("One", "26.1.2").unwrap();
        fs::write(first.game().join("options.txt"), "fov:1").unwrap();
        first.about.memory = 8192;
        first.note_played(Duration::from_secs(90)).unwrap();
        let second = library.duplicate(&first, "Two").unwrap();
        assert!(second.game().join("options.txt").is_file());
        assert_eq!((second.about.memory, second.about.played), (8192, 0));
        assert_eq!(library.open(&second.folder).unwrap().about.name, "Two");
    }

    #[test]
    fn games_are_copied_and_stay_where_they_were() {
        let folder = tempfile::tempdir().unwrap();
        let theirs = folder.path().join("theirs");
        fs::create_dir_all(theirs.join("saves/World")).unwrap();
        fs::write(theirs.join("options.txt"), "fov:1").unwrap();
        let library = Library::new(folder.path().join("instances"));
        let ours = library.copy(&theirs, "../Theirs", "26.1.2").unwrap();
        assert_eq!(ours.folder.parent(), Some(library.0.as_path()));
        assert!(ours.game().join("saves/World").is_dir());
        assert_eq!(library.list().unwrap(), [ours]);

        let stopped = library.build("Half", "26.1.2", |game| {
            fs::write(game.join("options.txt"), "").unwrap();
            Err(failed(game)(io::Error::other("no internet")))
        });
        assert!(stopped.is_err() && !library.0.join("Half").exists());

        assert!(library.remove(&theirs).is_err());
        assert!(library.remove(&library.0).is_err());
        assert!(theirs.join("options.txt").is_file());
    }
}
