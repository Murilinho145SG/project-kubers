//! Loads mods made for kubers itself: `.krs` files, which hold a program in
//! WebAssembly, and helps to make them.
//!
//! The game only knows mods in jars, so each becomes one that `NeoForge` loads.
//! What runs their programs is Java, in this crate's `java` folder: a mod too,
//! which brings Chicory, a WebAssembly machine.

mod bodies;
mod build;
mod changes;
mod convert;
mod create;
mod data;
mod describe;
mod develop;
mod engine;
mod fluids;
mod gear;
mod ground;
mod hooks;
mod looks;
mod manifest;
mod mobs;
mod package;
mod screen;

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::{fs, io, iter};

use kubers_files::write_whole;
use thiserror::Error;

pub use crate::build::{BuildError, build};
pub use crate::create::{CreateError, Sdk, Starter, create};
pub use crate::develop::{UpdateError, Workshop};
pub use crate::engine::for_engine;
use crate::package::Package;
pub use crate::package::PackageError;

/// Where in kubers' folder the game looks for new versions of mods.
const RELOAD: &str = "krs/reload";

/// What puts hooks in the game's methods.
const HOOKS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/hooks.jar"));

const GAME_PART: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/kubers_krs.jar"));

/// Whether these mods load on a version of Minecraft. What they can do goes
/// through the game's own code, so each one has to be tried.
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
    /// A mod cannot be used.
    #[error("cannot load the mod {file}")]
    Mod {
        /// Its file name.
        file: String,
        /// What is wrong with it.
        source: PackageError,
    },
    /// A mod needs what kubers' own engine does not have yet.
    #[error(
        "{file} needs {what}, which the engine in Rust does not have yet; for it, make a server \
         with --engine java"
    )]
    Beyond {
        /// Its file name.
        file: String,
        /// What it needs.
        what: &'static str,
    },
    /// Two files hold mods of the same name, of which the game takes one.
    #[error("{first} and {second} have the same mod id; remove one of them")]
    Twice {
        /// One of the file names.
        first: String,
        /// The other.
        second: String,
    },
}

/// Finds the `.krs` files in a mods folder.
///
/// # Errors
///
/// Fails when the folder cannot be listed.
pub fn find(mods: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(mods)? {
        let path = entry?.path();
        let is_mod = path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("krs"));
        if is_mod && path.is_file() {
            found.push(path);
        }
    }
    found.sort();
    Ok(found)
}

/// Gets mods ready in a folder of kubers' own, inside the one the game runs
/// in.
///
/// `folder` is where in `game` kubers keeps its files, and `others` are the
/// mods that load along with these: the file of each, by its identifier.
///
/// # Errors
///
/// Fails when a mod cannot be used, or a file not be written.
pub fn prepare(
    game: &Path,
    folder: &Path,
    files: &[PathBuf],
    others: &BTreeMap<String, String>,
) -> Result<KrsMods, PrepareError> {
    let own = folder.join("krs");
    let converted = game.join(own.join("mods"));
    let failed = |path: &Path| {
        let path = path.to_owned();
        move |source| PrepareError::Write { path, source }
    };
    // Few and small, so made anew every time. New versions from the last time
    // are in the mods folder by now.
    for old in [&converted, &game.join(folder).join(RELOAD)] {
        if old.exists() {
            fs::remove_dir_all(old).map_err(failed(old))?;
        }
    }
    fs::create_dir_all(&converted).map_err(failed(&converted))?;

    let mut mods = BTreeMap::new();
    let mut hooks = String::new();
    for path in files {
        let file = path.file_name().unwrap_or_default().to_string_lossy();
        let broken = |source| PrepareError::Mod {
            file: file.clone().into_owned(),
            source,
        };
        let package = Package::read(path).map_err(broken)?;
        let id = package.manifest.id.clone();
        let same = mods.get(&id).map(|(file, _)| file).or(others.get(&id));
        if let Some(first) = same {
            return Err(PrepareError::Twice {
                first: first.clone(),
                second: file.into_owned(),
            });
        }
        hooks.push_str(&hooks::plan(&id, &package.manifest.hooks));
        let jar = converted.join(format!("{id}.jar"));
        convert::convert(package, &jar).map_err(broken)?;
        mods.insert(id, (file.into_owned(), jar));
    }
    let mut jars: Vec<_> = mods.into_values().map(|(_, jar)| jar).collect();

    let list = own.join("mods.txt");
    let lines: Vec<_> = jars.iter().map(|jar| jar.display().to_string()).collect();
    let lines = lines.join("\n");
    let game_part = game.join(own.join("kubers_krs.jar"));
    let (editor, plan) = (own.join("hooks.jar"), own.join("hooks.txt"));
    for (path, bytes) in [
        (&game.join(&list), lines.as_bytes()),
        (&game_part, GAME_PART),
        (&game.join(&editor), HOOKS),
        (&game.join(&plan), hooks.as_bytes()),
    ] {
        write_whole(path, bytes).map_err(failed(path))?;
    }
    jars.push(game_part);
    // Without hooks, no class of the game is touched.
    let hooks = (!hooks.is_empty()).then_some((editor, plan));
    Ok(KrsMods { list, jars, hooks })
}

/// The mods, ready to go along with `NeoForge`.
#[derive(Debug)]
pub struct KrsMods {
    list: PathBuf,
    jars: Vec<PathBuf>,
    /// What puts the mods' hooks in, and what it goes by.
    hooks: Option<(PathBuf, PathBuf)>,
}

impl KrsMods {
    /// The jars that `NeoForge` is to load for them.
    #[must_use]
    pub fn jars(&self) -> &[PathBuf] {
        &self.jars
    }

    /// What Java is to be told, when it runs in the game's folder.
    #[must_use]
    pub fn options(&self) -> Vec<OsString> {
        let mut list = OsString::from("-Dkubers.krs=");
        list.push(&self.list);
        let agent = self.hooks.as_ref().map(|(editor, plan)| {
            let mut agent = OsString::from("-javaagent:");
            agent.push(editor);
            agent.push("=");
            agent.push(plan);
            agent
        });
        iter::once(list).chain(agent).collect()
    }
}
