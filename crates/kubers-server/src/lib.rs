//! A server of kubers: its folder, and the door that players come in by.
//!
//! The game itself listens where only this computer reaches it. The door
//! stands in front, tells kubers which mods the server has, and passes
//! everyone else on to the game.

mod door;
mod mods;
mod properties;

use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::{fs, io};

use kubers_files::write_whole;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use door::Door;

/// Describes the server. The rest of kubers knows an instance by the same name.
const SETTINGS: &str = "kubers.json";
const MODS: &str = "mods";
/// Says whether the owner agrees to Mojang's terms, in the game's own format.
const TERMS: &str = "eula.txt";
/// The game's own settings.
const PROPERTIES: &str = "server.properties";

/// A server could not be made or opened.
#[derive(Debug, Error)]
pub enum ServerError {
    /// There is no server in the folder.
    #[error("there is no kubers server in {}", .0.display())]
    NoServer(PathBuf),
    /// There is one already.
    #[error("there is a server in {} already", .0.display())]
    Taken(PathBuf),
    /// The server's settings make no sense.
    #[error("{} is malformed: {source}", path.display())]
    Settings {
        /// The file.
        path: PathBuf,
        /// What went wrong.
        source: serde_json::Error,
    },
    /// A file of the server cannot be read or written.
    #[error("cannot use {}: {source}", path.display())]
    File {
        /// The file.
        path: PathBuf,
        /// What went wrong.
        source: io::Error,
    },
    /// Players cannot be let in there.
    #[error("cannot listen on {address}: {source}")]
    Listen {
        /// Where players were to come in.
        address: SocketAddr,
        /// What went wrong.
        source: io::Error,
    },
}

impl ServerError {
    fn file(path: &Path) -> impl FnOnce(io::Error) -> Self {
        let path = path.to_owned();
        move |source| Self::File { path, source }
    }
}

/// What runs the world of a server.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    /// Minecraft's own server, which mods in Java need.
    #[default]
    Java,
    /// kubers' own, which has no Java in it.
    Rust,
}

/// What the owner of a server decides.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    /// What players see it called.
    pub name: String,
    /// Its version of Minecraft.
    pub minecraft: String,
    /// What runs its world.
    #[serde(default)]
    pub engine: Engine,
    /// The memory that the game may use, in megabytes.
    #[serde(default = "default_memory")]
    pub memory: u32,
    /// Where players come in.
    #[serde(default = "default_address")]
    pub address: SocketAddr,
}

fn default_memory() -> u32 {
    4096
}

fn default_address() -> SocketAddr {
    // Minecraft's own port, which players need not write.
    SocketAddr::from(([0, 0, 0, 0], 25565))
}

/// The folder of a server.
#[derive(Debug, Clone)]
pub struct Server {
    folder: PathBuf,
    /// What its owner decided.
    pub settings: Settings,
}

impl Server {
    /// Makes a server in a folder, which may have mods and a world in it.
    ///
    /// # Errors
    ///
    /// Fails when there is one already, or the folder cannot be written to.
    pub fn create(folder: &Path, minecraft: &str, engine: Engine) -> Result<Self, ServerError> {
        let file = folder.join(SETTINGS);
        if file.exists() {
            return Err(ServerError::Taken(folder.to_owned()));
        }
        let mods = folder.join(MODS);
        fs::create_dir_all(&mods).map_err(ServerError::file(&mods))?;
        let name = folder.canonicalize().map_err(ServerError::file(folder))?;
        let name = name.file_name().unwrap_or_default().to_string_lossy();
        let settings = Settings {
            name: name.into_owned(),
            minecraft: minecraft.to_owned(),
            engine,
            memory: default_memory(),
            address: match engine {
                Engine::Java => default_address(),
                // Nobody asks Mojang who players are there, so the owner has to
                // open it to others knowingly.
                Engine::Rust => {
                    SocketAddr::new(Ipv4Addr::LOCALHOST.into(), default_address().port())
                }
            },
        };
        let malformed = |source| ServerError::Settings {
            path: file.clone(),
            source,
        };
        let text = serde_json::to_vec_pretty(&settings).map_err(malformed)?;
        write_whole(&file, &text).map_err(ServerError::file(&file))?;
        Self::open(folder)
    }

    /// Opens the server in a folder.
    ///
    /// # Errors
    ///
    /// Fails when there is none, or its settings make no sense.
    pub fn open(folder: &Path) -> Result<Self, ServerError> {
        let path = folder.join(SETTINGS);
        let text = match fs::read(&path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(ServerError::NoServer(folder.to_owned()));
            }
            text => text.map_err(ServerError::file(&path))?,
        };
        let settings = serde_json::from_slice(&text)
            .map_err(|source| ServerError::Settings { path, source })?;
        let folder = folder.canonicalize().map_err(ServerError::file(folder))?;
        Ok(Self { folder, settings })
    }

    /// Where the game runs.
    #[must_use]
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Where its mods are.
    #[must_use]
    pub fn mods(&self) -> PathBuf {
        self.folder.join(MODS)
    }

    /// The folder of its world, which is where the game's own server has it.
    #[must_use]
    pub fn world(&self) -> PathBuf {
        self.folder.join("world")
    }

    /// The file that says who may use the game's commands.
    #[must_use]
    pub fn operators(&self) -> PathBuf {
        self.folder.join("ops.json")
    }

    /// What new operators may do, from 1 to 4.
    ///
    /// # Errors
    ///
    /// Fails when the game's settings cannot be read.
    pub fn operator_level(&self) -> Result<u8, ServerError> {
        const USUAL: u8 = 4;
        let text = self.properties()?;
        let level = properties::get(&text, "op-permission-level");
        let level = level.and_then(|level| level.parse().ok());
        Ok(level.unwrap_or(USUAL).clamp(1, USUAL))
    }

    /// Whether the owner agreed to Mojang's terms, without which the game does
    /// not open. Where nothing is said yet, a file to do so in is written, as
    /// the game itself would. Nobody but the owner may agree.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be read or written.
    pub fn is_agreed(&self) -> Result<bool, ServerError> {
        let path = self.folder.join(TERMS);
        match fs::read_to_string(&path) {
            Ok(text) => Ok(properties::get(&text, "eula")
                .is_some_and(|agreed| agreed.eq_ignore_ascii_case("true"))),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let text = "# https://aka.ms/MinecraftEULA\neula=false\n";
                fs::write(&path, text).map_err(ServerError::file(&path))?;
                Ok(false)
            }
            Err(error) => Err(ServerError::file(&path)(error)),
        }
    }

    /// Has the game listen only to this computer, so that nobody gets past the
    /// door. Its other settings stay as they are.
    ///
    /// # Errors
    ///
    /// Fails when the game's settings cannot be read or written.
    pub fn close_in(&self) -> Result<(), ServerError> {
        let path = self.folder.join(PROPERTIES);
        let text = self.properties()?;
        let text = properties::set(&text, "server-ip", "127.0.0.1");
        fs::write(&path, text).map_err(ServerError::file(&path))
    }

    /// Whether the game asks Mojang who players are, as it does unless its
    /// settings say otherwise.
    ///
    /// # Errors
    ///
    /// Fails when the game's settings cannot be read.
    pub fn asks_mojang(&self) -> Result<bool, ServerError> {
        Ok(properties::get(&self.properties()?, "online-mode") != Some("false"))
    }

    fn properties(&self) -> Result<String, ServerError> {
        let path = self.folder.join(PROPERTIES);
        match fs::read(&path) {
            Ok(text) => Ok(String::from_utf8_lossy(&text).into_owned()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::new()),
            Err(error) => Err(ServerError::file(&path)(error)),
        }
    }
}
