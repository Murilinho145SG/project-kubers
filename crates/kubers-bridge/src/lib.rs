//! Has `NeoForge` load Fabric mods along with its own, and lets the two kinds
//! work with each other's.
//!
//! `NeoForge` only loads jars that describe themselves its way, so Fabric's
//! are converted first. What runs their code when its time has come, and what
//! passes energy between the two kinds of machines, is Java, in this crate's
//! `java` folder. Fabric's API itself comes from its port to `NeoForge`, a mod
//! that players install like any other.

mod convert;
mod manifest;

use std::collections::HashSet;
use std::ffi::OsString;
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::{fs, io};

use kubers_core::{Loader, Mod, Side};
use kubers_files::write_whole;
use thiserror::Error;

use crate::convert::{ConvertError, Converted, convert};

/// The version of Fabric Loader that the mods find.
pub const FABRIC_VERSION: &str = "0.19.5";

const AGENT: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/bridge.jar"));
const GAME_PART: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/kubers_bridge.jar"));

/// The bundled mods that `NeoForge` brings itself.
const BUILT_IN: [&str; 1] = ["mixinextras"];

/// Whether both kinds of mods load together on a version of Minecraft. Much of
/// what this does depends on the game's own code, so each one has to be tried.
#[must_use]
pub fn supports(minecraft: &str) -> bool {
    minecraft == "26.1.2"
}

/// The mods were not made ready.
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
    /// A mod's jar could not be converted.
    #[error("cannot prepare the mod {name}: {reason}")]
    Mod {
        /// The mod.
        name: String,
        /// What went wrong.
        reason: String,
    },
}

/// Gets the mods ready in a folder of kubers' own, inside the one the game
/// runs in. Jars converted before are used again.
///
/// `folder` is where in `game` kubers keeps its files, and `guests` are the
/// mods to load beside `NeoForge`'s, each with the jar it is in.
///
/// # Errors
///
/// Fails when a mod cannot be converted, or a file not be written.
pub fn prepare(
    game: &Path,
    folder: &Path,
    side: Side,
    guests: &[(Mod, PathBuf)],
) -> Result<Bridge, PrepareError> {
    let own = folder.join("bridge");
    let converted = own.join("mods");
    let game_part = own.join("kubers_bridge.jar");
    write(&game.join(own.join("bridge.jar")), AGENT)?;
    write(&game.join(&game_part), GAME_PART)?;

    let mut plan = match side {
        Side::Client => "side CLIENT\n",
        Side::Server => "side SERVER\n",
    }
    .to_owned();
    let mut jars = vec![game.join(game_part)];
    let mut used = HashSet::new();
    for (each, jar) in guests {
        if BUILT_IN.contains(&each.id.as_str()) {
            continue;
        }
        if each.loader != Loader::Fabric {
            jars.push(jar.clone());
            continue;
        }
        let Converted {
            jar,
            fabric_id,
            mixins,
            access_widener,
            marked,
        } = convert(each, jar, side, &game.join(&converted))
            .map_err(|error| failed(each, &error))?;
        // Writing to a string never fails.
        let _ = writeln!(plan, "jar {}", jar.display());
        if let Some(file) = access_widener {
            let _ = writeln!(plan, "open {file}");
        }
        for package in mixins {
            let _ = writeln!(plan, "mixins {package}");
        }
        for class in marked {
            let _ = writeln!(plan, "marked {class}");
        }
        if fabric_id != each.id.as_str() {
            let _ = writeln!(plan, "call {} {fabric_id}", each.id);
        }
        used.extend(jar.file_name().map(OsString::from));
        jars.push(jar);
    }
    write(&game.join(own.join("plan.txt")), plan.as_bytes())?;
    remove_others(&game.join(converted), &used);
    Ok(Bridge { folder: own, jars })
}

fn failed(each: &Mod, error: &ConvertError) -> PrepareError {
    PrepareError::Mod {
        name: each.name.clone(),
        reason: error.to_string(),
    }
}

/// Jars of mods that are gone only take up room, so one that stays behind
/// does no harm.
fn remove_others(folder: &Path, used: &HashSet<OsString>) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        if !used.contains(&entry.file_name()) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), PrepareError> {
    write_whole(path, bytes).map_err(|source| PrepareError::Write {
        path: path.to_owned(),
        source,
    })
}

/// The mods, ready to go along with `NeoForge`.
#[derive(Debug)]
pub struct Bridge {
    folder: PathBuf,
    jars: Vec<PathBuf>,
}

impl Bridge {
    /// The jars that `NeoForge` is to load for it.
    #[must_use]
    pub fn jars(&self) -> &[PathBuf] {
        &self.jars
    }

    /// What Java is to be told on top of what loads `NeoForge`, when it runs
    /// in the game's folder.
    #[must_use]
    pub fn options(&self) -> Vec<OsString> {
        // Not the whole path: Java would trip over a `=` in it.
        let mut agent = OsString::from("-javaagent:");
        agent.push(self.folder.join("bridge.jar"));
        agent.push("=");
        agent.push(self.folder.join("plan.txt"));
        vec![agent]
    }
}
