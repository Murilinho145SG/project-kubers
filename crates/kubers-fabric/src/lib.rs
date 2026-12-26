//! Loads Fabric mods without Fabric Loader.
//!
//! What does it runs inside the game and is Java, in this crate's `java`
//! folder: a class loader that has the game and the mods together, Mixin to
//! let mods change the game, and Fabric's own API on top. It enters as a
//! Java agent, since launchers do not always say on the command line which
//! class starts the game.

mod plan;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::{fs, io};

use kubers_core::{Mod, Side};
use thiserror::Error;

use crate::plan::Plan;

/// The version of Fabric Loader this one does the same as.
pub const VERSION: &str = "0.20.1";

const LOADER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/loader.jar"));

/// Fabric Loader brings it, so mods count on it being there.
const MIXIN_EXTRAS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/mixinextras.jar"));
const MIXIN_EXTRAS_VERSION: &str = "0.5.5";

/// The first Minecraft whose code has its real names, which is all that
/// kubers can load mods into.
const OLDEST_MINECRAFT: u32 = 26;

/// The game was not made ready.
#[derive(Debug, Error)]
pub enum PrepareError {
    /// One of kubers' own files could not be written.
    #[error("cannot write {}", path.display())]
    Write {
        /// The file.
        path: PathBuf,
        /// What went wrong.
        source: io::Error,
    },
    /// A jar's path cannot be passed on to Java.
    #[error("the path {} has characters that are not text", .0.display())]
    Path(PathBuf),
}

/// Tells whether kubers can load mods into a version of Minecraft.
#[must_use]
pub fn supports(minecraft: &str) -> bool {
    minecraft
        .split_once('.')
        .and_then(|(year, _)| year.parse::<u32>().ok())
        .is_some_and(|year| year >= OLDEST_MINECRAFT)
}

/// Gets everything ready in a folder of kubers' own, inside the one the
/// game runs in.
///
/// `mods` are the ones to load, each with the jar it is in, and `folder` is
/// where in `game` kubers keeps its files.
///
/// # Errors
///
/// Fails when the files cannot be written there.
pub fn prepare(
    game: &Path,
    folder: &Path,
    minecraft: &str,
    side: Side,
    mods: &[(Mod, PathBuf)],
) -> Result<Loader, PrepareError> {
    let own = game.join(folder);
    let extras = own.join("mixinextras.jar");
    let plan = Plan::new(minecraft, side, mods, &extras)?;
    write(&own.join("loader.jar"), LOADER)?;
    write(&extras, MIXIN_EXTRAS)?;
    write(&own.join("plan.json"), plan.to_json().as_bytes())?;
    Ok(Loader {
        folder: folder.to_owned(),
    })
}

/// Leaves a file that is right already alone: another game may be using it.
fn write(path: &Path, bytes: &[u8]) -> Result<(), PrepareError> {
    if fs::read(path).is_ok_and(|there| there == bytes) {
        return Ok(());
    }
    let write = || {
        fs::create_dir_all(path.parent().unwrap_or(path))?;
        let unfinished = path.with_extension("new");
        fs::write(&unfinished, bytes)?;
        fs::rename(unfinished, path)
    };
    write().map_err(|source| PrepareError::Write {
        path: path.to_owned(),
        source,
    })
}

/// The loader, ready to go along with a game.
#[derive(Debug)]
pub struct Loader {
    folder: PathBuf,
}

impl Loader {
    /// What Java is to be told to load it, when it runs in the game's folder.
    #[must_use]
    pub fn agent(&self) -> OsString {
        // Not the whole path: Java would trip over a `=` in it.
        let mut agent = self.folder.join("loader.jar").into_os_string();
        agent.push("=");
        agent.push(self.folder.join("plan.json"));
        agent
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_games_with_their_real_names_are_supported() {
        for minecraft in ["26.1", "26.3", "27.1-snapshot-2"] {
            assert!(supports(minecraft), "{minecraft}");
        }
        for minecraft in ["1.21.11", "1.20.1", "25w14a"] {
            assert!(!supports(minecraft), "{minecraft}");
        }
    }
}
