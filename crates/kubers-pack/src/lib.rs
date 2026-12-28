//! Reads modpacks, in the form of Modrinth and in that of `CurseForge`: which
//! game and mods they are for, and the files that they bring themselves.
//!
//! A modpack comes from strangers. Whatever it says, its files stay in the
//! folder of the game, and it names only places that Modrinth allows.

mod curseforge;
mod modrinth;

use std::fs::{self, File};
use std::io::{self, BufReader, Read};
use std::path::{Component, Path, PathBuf};

use kubers_core::Loader;
use thiserror::Error;
use zip::ZipArchive;
use zip::result::ZipError;

/// The largest list of files to read, far beyond any there is.
const LARGEST_LIST: u64 = 64 << 20;

/// A modpack could not be used.
#[derive(Debug, Error)]
pub enum PackError {
    /// Its file cannot be read.
    #[error("cannot read the modpack")]
    Read(#[from] ZipError),
    /// Its list of files makes no sense.
    #[error("cannot understand the modpack's list")]
    List(#[from] serde_json::Error),
    /// It is of no kind that is known.
    #[error("this is no modpack of Modrinth or CurseForge")]
    Unknown,
    /// It does not say which game it is for.
    #[error("the modpack does not say which Minecraft it is for")]
    NoGame,
    /// It names a file that would land outside of the game's folder.
    #[error("the modpack has a file in a forbidden place: {0}")]
    BadPath(String),
    /// It wants a file from a place that modpacks may not name.
    #[error("the modpack wants a file from a forbidden address: {0}")]
    BadAddress(String),
    /// One of its files could not be written.
    #[error("cannot write {}", path.display())]
    Write {
        /// The file.
        path: PathBuf,
        /// What went wrong.
        source: io::Error,
    },
}

/// A file that a modpack wants from the internet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wanted {
    /// Where it goes, in the game's folder.
    pub path: PathBuf,
    /// Where it comes from.
    pub url: String,
    /// Its checksum.
    pub sha1: String,
    /// Its size.
    pub size: Option<u64>,
    /// Whether the player may do without it.
    pub is_optional: bool,
}

/// A file of `CurseForge` that a modpack wants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Numbered {
    /// The file's number.
    pub id: u64,
    /// Whether the player may do without it.
    pub is_optional: bool,
}

/// What a modpack wants from the internet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Files {
    /// From anywhere, as Modrinth has it.
    Listed(Vec<Wanted>),
    /// By the numbers that `CurseForge` gave them.
    Numbered(Vec<Numbered>),
}

/// What a modpack says of itself.
#[derive(Debug, Clone, PartialEq, Eq)]
struct About {
    minecraft: String,
    loader: Option<Loader>,
    files: Files,
    /// The folders in it that are copied into the game's, the last one over
    /// those before.
    folders: Vec<String>,
}

/// A modpack's file, opened.
#[derive(Debug)]
pub struct Pack {
    archive: ZipArchive<BufReader<File>>,
    about: About,
}

impl Pack {
    /// Opens a modpack and reads what it says.
    ///
    /// # Errors
    ///
    /// Fails when it is damaged, or names what it may not.
    pub fn open(path: &Path) -> Result<Self, PackError> {
        let file = File::open(path).map_err(ZipError::from)?;
        let mut archive = ZipArchive::new(BufReader::new(file))?;
        let about = if let Some(list) = list(&mut archive, modrinth::LIST)? {
            modrinth::read(&list)?
        } else if let Some(list) = list(&mut archive, curseforge::LIST)? {
            curseforge::read(&list)?
        } else {
            return Err(PackError::Unknown);
        };
        Ok(Self { archive, about })
    }

    /// The version of Minecraft that it is for.
    #[must_use]
    pub fn minecraft(&self) -> &str {
        &self.about.minecraft
    }

    /// The loader that its mods need, if it says so.
    #[must_use]
    pub fn loader(&self) -> Option<Loader> {
        self.about.loader
    }

    /// What it wants from the internet.
    #[must_use]
    pub fn files(&self) -> &Files {
        &self.about.files
    }

    /// Puts the files that it brings itself, such as settings, into the folder
    /// of the game.
    ///
    /// # Errors
    ///
    /// Fails when it is damaged, or a file would land elsewhere or cannot be
    /// written.
    pub fn unpack(&mut self, game: &Path) -> Result<(), PackError> {
        for folder in &self.about.folders {
            let start = format!("{}/", folder.trim_end_matches('/'));
            for at in 0..self.archive.len() {
                let mut file = self.archive.by_index(at)?;
                // Links could lead anywhere.
                if !file.is_file() {
                    continue;
                }
                let name = file.name()?.into_owned();
                let Some(name) = name.strip_prefix(&start) else {
                    continue;
                };
                let path = game.join(inside(name)?);
                write(&path, &mut file).map_err(|source| PackError::Write { path, source })?;
            }
        }
        Ok(())
    }
}

fn write(path: &Path, from: &mut impl Read) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    io::copy(from, &mut File::create(path)?)?;
    Ok(())
}

fn list(
    archive: &mut ZipArchive<BufReader<File>>,
    name: &str,
) -> Result<Option<Vec<u8>>, PackError> {
    let file = match archive.by_name(name) {
        Ok(file) => file,
        Err(ZipError::FileNotFound) => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let mut bytes = Vec::new();
    let read = file.take(LARGEST_LIST).read_to_end(&mut bytes);
    read.map_err(ZipError::from)?;
    Ok(Some(bytes))
}

/// The path that a modpack gives a file, if it stays in the folder that it is
/// put in, on every system.
fn inside(path: &str) -> Result<PathBuf, PackError> {
    let is_plain = |part: Component<'_>| matches!(part, Component::Normal(_));
    let own = Path::new(path);
    let is_fine =
        !path.is_empty() && !path.contains(['\\', ':', '\0']) && own.components().all(is_plain);
    is_fine
        .then(|| own.to_owned())
        .ok_or_else(|| PackError::BadPath(path.to_owned()))
}

#[cfg(test)]
mod tests;
