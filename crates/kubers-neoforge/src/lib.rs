//! Loads NeoForge mods without NeoForge being installed.
//!
//! NeoForge mods are written against a changed Minecraft. This crate makes
//! it, from the game the player has and what NeoForge publishes, and has the
//! game start as NeoForge. What does so is Java, in this crate's `java`
//! folder, and enters as a Java agent: launchers do not always say on the
//! command line which class starts the game.

mod releases;

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs, io};

use kubers_files::write_whole;
use thiserror::Error;

use crate::releases::Release;

const JAR: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/neoforge.jar"));
const LOCATOR: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/locator.jar"));

/// NeoForge was not made ready.
#[derive(Debug, Error)]
pub enum PrepareError {
    /// kubers does not know this version of NeoForge.
    #[error("kubers cannot get NeoForge {0}")]
    Unsupported(String),
    /// One of kubers' own files could not be written.
    #[error("cannot write {}", path.display())]
    Write {
        /// The file.
        path: PathBuf,
        /// What went wrong.
        source: io::Error,
    },
    /// The game's Java did not start.
    #[error("cannot run {}", java.display())]
    Java {
        /// The Java that the game's command names.
        java: OsString,
        /// What went wrong.
        source: io::Error,
    },
    /// NeoForge could not be downloaded or put together.
    #[error("{0}")]
    Install(String),
}

/// The versions of `NeoForge` that kubers has for a version of Minecraft, the
/// oldest first. That is the one to take unless a mod asks for more: mods are
/// built with what was there, and later ones may lack some of it.
pub fn versions_for(minecraft: &str) -> impl DoubleEndedIterator<Item = &'static str> {
    let releases = releases::RELEASES.iter();
    let own = releases.filter(move |release| release.minecraft == minecraft);
    own.map(|release| release.version)
}

/// The versions of Minecraft that kubers has a `NeoForge` for, the oldest first.
pub fn minecraft_versions() -> impl DoubleEndedIterator<Item = &'static str> {
    let releases = releases::RELEASES.chunk_by(|a, b| a.minecraft == b.minecraft);
    releases.map(|releases| releases[0].minecraft)
}

/// The Java that runs the game, and its class path.
#[derive(Debug, Clone, Copy)]
pub struct Java<'a> {
    /// The program.
    pub program: &'a OsStr,
    /// The game and its libraries, as the launcher lists them.
    pub class_path: &'a OsStr,
}

/// Mods that NeoForge would not find or could not load by itself.
#[derive(Debug, Clone, Default)]
pub struct ExtraMods {
    /// The jars to load along with those in the mods folder.
    pub load: Vec<PathBuf>,
    /// The files in the mods folder to leave alone.
    pub hide: Vec<String>,
}

/// Gets everything ready in a folder of kubers' own, inside the one the
/// game runs in. The first time takes a download, unless the launcher has
/// the files already.
///
/// `folder` is where in `game` kubers keeps its files, and `version` one of
/// [`versions_for`] the game.
///
/// # Errors
///
/// Fails when kubers does not have the version, or NeoForge cannot
/// be downloaded or put together.
pub fn prepare(
    game: &Path,
    folder: &Path,
    version: &str,
    java: Java<'_>,
    extra: &ExtraMods,
) -> Result<Loader, PrepareError> {
    let release =
        releases::find(version).ok_or_else(|| PrepareError::Unsupported(version.to_owned()))?;
    let own = folder.join("neoforge");
    let jar = own.join("kubers.jar");
    write(&game.join(&jar), JAR)?;

    let installed = own.join(release.version);
    if !game.join(&installed).exists() {
        install(release, java, &game.join(&jar), &game.join(&installed))?;
    }
    let has_extra = !extra.load.is_empty() || !extra.hide.is_empty();
    let extra = has_extra
        .then(|| write_extra(game, &own, extra))
        .transpose()?;
    Ok(Loader {
        jar,
        libraries: game.join(&installed).join("libraries"),
        installed,
        extra,
    })
}

fn write_extra(game: &Path, own: &Path, extra: &ExtraMods) -> Result<[PathBuf; 2], PrepareError> {
    let hide = extra.hide.iter().map(|file| format!("hide {file}\n"));
    let load = extra
        .load
        .iter()
        .map(|jar| format!("load {}\n", jar.display()));
    let files = [own.join("mods.txt"), own.join("locator.jar")];
    let list: String = hide.chain(load).collect();
    write(&game.join(&files[0]), list.as_bytes())?;
    write(&game.join(&files[1]), LOCATOR)?;
    Ok(files)
}

/// Installs under another name first, so that what has the right one is
/// always whole.
fn install(
    release: &Release,
    java: Java<'_>,
    jar: &Path,
    installed: &Path,
) -> Result<(), PrepareError> {
    let mut unfinished = installed.as_os_str().to_owned();
    unfinished.push(".new");
    let unfinished = PathBuf::from(unfinished);
    let failed = |path: &Path| {
        let path = path.to_owned();
        move |source| PrepareError::Write { path, source }
    };
    if unfinished.exists() {
        fs::remove_dir_all(&unfinished).map_err(failed(&unfinished))?;
    }
    fs::create_dir_all(&unfinished).map_err(failed(&unfinished))?;

    let entries = [jar.to_owned()]
        .into_iter()
        .chain(env::split_paths(java.class_path));
    let class_path = env::join_paths(entries)
        .map_err(|error| PrepareError::Install(format!("cannot tell Java its files: {error}")))?;
    let output = Command::new(java.program)
        .arg("-cp")
        .arg(class_path)
        .arg("kubers.neoforge.Install")
        .args([&release.installer(), release.sha256])
        .arg(&unfinished)
        // What it says on the way is for the player to see.
        .stderr(std::process::Stdio::inherit())
        .output()
        .map_err(|source| PrepareError::Java {
            java: java.program.to_owned(),
            source,
        })?;
    if !output.status.success() {
        let reason = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        return Err(PrepareError::Install(reason));
    }
    fs::rename(&unfinished, installed).map_err(failed(installed))
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), PrepareError> {
    write_whole(path, bytes).map_err(|source| PrepareError::Write {
        path: path.to_owned(),
        source,
    })
}

/// NeoForge, ready to go along with a game.
#[derive(Debug)]
pub struct Loader {
    jar: PathBuf,
    installed: PathBuf,
    libraries: PathBuf,
    /// The list of extra mods, and what shows them to NeoForge.
    extra: Option<[PathBuf; 2]>,
}

impl Loader {
    /// What Java is to be told to load it, when it runs in the game's folder.
    #[must_use]
    pub fn options(&self) -> Vec<OsString> {
        // Not the whole path: Java would trip over a `=` in it.
        let mut agent = OsString::from("-javaagent:");
        agent.push(&self.jar);
        agent.push("=");
        agent.push(&self.installed);
        for file in self.extra.iter().flatten() {
            agent.push(",");
            agent.push(file);
        }
        let mut libraries = OsString::from("-DlibraryDirectory=");
        libraries.push(&self.libraries);
        let mut options = vec![agent, libraries];
        // What NeoForge's installer has launchers say.
        options.extend(
            [
                "--add-opens",
                "java.base/java.lang.invoke=ALL-UNNAMED",
                "--add-exports",
                "jdk.naming.dns/com.sun.jndi.dns=java.naming",
            ]
            .map(OsString::from),
        );
        options
    }
}
