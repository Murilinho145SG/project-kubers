//! Gets Minecraft from Mojang and tells how to start it: the game, its
//! libraries, sounds and pictures, and the Java that it needs.

mod command;
mod java;
mod server;
mod skin;
mod version;

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::{fs, io};

use kubers_files::write_whole;
use kubers_net::{Download, Net, NetError, Progress};
use serde::Deserialize;
use thiserror::Error;

pub use command::{Player, Start};
pub use server::{GameData, ServerStart};
pub use skin::Skin;

use crate::version::{File, Listed, Manifest, Version};

const MANIFEST: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const RESOURCES: &str = "https://resources.download.minecraft.net";
/// Versions before 1.7.2 want their sounds in other places.
const OLDEST: &str = "2013-10-22";

/// Until 1.18.1 the game's own settings for its log let strangers run code
/// through the chat, so Mojang's are needed. Later on they only turn the log
/// into XML, which nobody who reads it expects.
const LOG_IS_SAFE: &str = "2021-12-10";

/// The game could not be made ready.
#[derive(Debug, Error)]
pub enum MinecraftError {
    /// Something could not be downloaded.
    #[error(transparent)]
    Net(#[from] NetError),
    /// Mojang does not have this version.
    #[error("there is no Minecraft {0}")]
    NoVersion(String),
    /// Mojang has no server for this version, or one that kubers cannot start.
    #[error("kubers cannot run a server of Minecraft {0}")]
    NoServer(String),
    /// The game did not say what kubers asked it.
    #[error("Minecraft {0} does not say what is in it")]
    NoReports(String),
    /// Mojang has no Java for this computer.
    #[error("Mojang has no {0} for this computer")]
    NoJava(String),
    /// A file of the game could not be used.
    #[error("cannot use {}: {source}", path.display())]
    File {
        /// The file.
        path: PathBuf,
        /// What went wrong.
        source: io::Error,
    },
}

impl MinecraftError {
    fn file(path: &Path) -> impl FnOnce(io::Error) -> Self {
        let path = path.to_owned();
        move |source| Self::File { path, source }
    }
}

/// A version of the game that can be played.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// Its name, such as `26.1.2`.
    pub id: String,
    /// Whether it is finished, and not a snapshot.
    pub is_finished: bool,
}

/// What is being done to get the game ready.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Finding out what the version is made of.
    Looking,
    /// Getting Java.
    Java,
    /// Getting the game and its libraries.
    Game,
    /// Getting sounds, languages and the like.
    Assets,
}

/// The folder with all that instances have in common.
#[derive(Debug, Clone)]
pub struct Minecraft {
    folder: PathBuf,
    net: Net,
}

#[derive(Deserialize)]
struct AssetIndex {
    objects: HashMap<String, Asset>,
}

#[derive(Deserialize)]
struct Asset {
    hash: String,
    size: u64,
}

impl Minecraft {
    /// Uses a folder, which need not be there yet.
    #[must_use]
    pub fn new(folder: PathBuf, net: Net) -> Self {
        Self { folder, net }
    }

    /// The folder with the sounds and pictures of all versions, in which the
    /// game also keeps the skins that it has seen.
    #[must_use]
    pub fn assets_folder(&self) -> PathBuf {
        self.folder.join("assets")
    }

    /// Lists the versions, the newest first.
    ///
    /// # Errors
    ///
    /// Fails when they cannot be had now and never were before.
    pub fn releases(&self) -> Result<Vec<Release>, MinecraftError> {
        let listed = self.manifest()?.versions.into_iter();
        let playable = listed.filter(|version| version.release_time.as_str() >= OLDEST);
        Ok(playable
            .map(|version| Release {
                is_finished: version.kind == "release",
                id: version.id,
            })
            .collect())
    }

    /// Mojang's list, or the last one that came when there is no internet.
    fn manifest(&self) -> Result<Manifest, MinecraftError> {
        let kept = self.folder.join("versions.json");
        let bytes = match self.net.bytes(MANIFEST, &[]) {
            Ok(bytes) => {
                write_whole(&kept, &bytes).map_err(MinecraftError::file(&kept))?;
                bytes
            }
            Err(error) => fs::read(&kept).map_err(|_| error)?,
        };
        parse(&bytes, MANIFEST)
    }

    /// Gets a version ready to be started. What is there already is not
    /// downloaded again, and nothing is asked for when all of it is.
    ///
    /// # Errors
    ///
    /// Fails when something cannot be downloaded or written.
    pub fn prepare(
        &self,
        id: &str,
        progress: &Progress,
        step: impl Fn(Step),
    ) -> Result<Start, MinecraftError> {
        step(Step::Looking);
        let version = self.version(id, progress)?;

        step(Step::Java);
        let java = self.java(&version, progress)?;

        step(Step::Game);
        let libraries = self.folder.join("libraries");
        let mut downloads = Vec::new();
        let mut class_path = Vec::new();
        let mut natives = Vec::new();
        for library in &version.libraries {
            let (own, native) = library.files();
            for (file, list) in [(own, &mut class_path), (native, &mut natives)] {
                if let Some(file) = file {
                    let path = inside(&libraries, file.path.as_deref().unwrap_or_default())?;
                    downloads.push(download(file, path.clone()));
                    list.push(path);
                }
            }
        }
        let client = self.version_file(id, "jar")?;
        downloads.push(download(&version.downloads.client, client.clone()));
        class_path.push(client);
        let logging = version
            .logging
            .as_ref()
            .filter(|_| version.release_time.as_str() < LOG_IS_SAFE)
            .and_then(|logging| logging.client.as_ref());
        let logging = logging
            .map(|logging| {
                let name = logging.file.id.as_deref().unwrap_or("log.xml");
                let path = inside(&self.folder.join("assets/log_configs"), name)?;
                downloads.push(download(&logging.file, path.clone()));
                let path = path.to_string_lossy();
                Ok::<_, MinecraftError>(logging.argument.replace("${path}", &path))
            })
            .transpose()?;
        self.net.fetch(downloads, progress)?;
        let unpacked = self.folder.join("natives").join(id);
        fs::create_dir_all(&unpacked).map_err(MinecraftError::file(&unpacked))?;
        for native in natives {
            unpack(&native, &unpacked).map_err(MinecraftError::file(&native))?;
        }

        step(Step::Assets);
        let assets = self.assets_folder();
        self.assets(&version.asset_index, &assets, progress)?;
        Ok(Start {
            java,
            class_path,
            logging,
            natives: unpacked,
            assets,
            version,
        })
    }

    fn java(&self, version: &Version, progress: &Progress) -> Result<PathBuf, MinecraftError> {
        // The oldest versions do not say, and all want this one.
        let java = version.java.as_ref();
        let java = java.map_or("jre-legacy", |java| java.component.as_str());
        java::prepare(&self.net, &self.folder.join("java"), java, progress)
    }

    fn version(&self, id: &str, progress: &Progress) -> Result<Version, MinecraftError> {
        let path = self.version_file(id, "json")?;
        if !path.is_file() {
            let mut listed = self.manifest()?.versions.into_iter();
            let Some(Listed { url, sha1, .. }) = listed.find(|listed| listed.id == id) else {
                return Err(MinecraftError::NoVersion(id.to_owned()));
            };
            let file = Download {
                url,
                path: path.clone(),
                sha1: Some(sha1),
                size: None,
            };
            self.net.fetch(vec![file], progress)?;
        }
        read(&path)
    }

    fn version_file(&self, id: &str, kind: &str) -> Result<PathBuf, MinecraftError> {
        inside(&self.folder.join("versions"), &format!("{id}/{id}.{kind}"))
    }

    fn assets(
        &self,
        index: &File,
        folder: &Path,
        progress: &Progress,
    ) -> Result<(), MinecraftError> {
        let id = index.id.as_deref().unwrap_or_default();
        let path = inside(&folder.join("indexes"), &format!("{id}.json"))?;
        self.net
            .fetch(vec![download(index, path.clone())], progress)?;
        let index: AssetIndex = read(&path)?;
        let objects = folder.join("objects");
        let files = index.objects.into_values().map(|Asset { hash, size }| {
            let name = format!("{}/{hash}", hash.get(..2).unwrap_or_default());
            Ok(Download {
                url: format!("{RESOURCES}/{name}"),
                path: inside(&objects, &name)?,
                sha1: Some(hash),
                size: Some(size),
            })
        });
        let files: Result<Vec<Download>, MinecraftError> = files.collect();
        let mut files = files?;
        // Several names can stand for the same file.
        files.sort_by(|one, other| one.path.cmp(&other.path));
        files.dedup();
        Ok(self.net.fetch(files, progress)?)
    }
}

fn download(file: &File, path: PathBuf) -> Download {
    Download {
        url: file.url.clone(),
        path,
        sha1: Some(file.sha1.clone()),
        size: Some(file.size),
    }
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, MinecraftError> {
    let bytes = fs::read(path).map_err(MinecraftError::file(path))?;
    parse(&bytes, &path.display().to_string())
}

fn parse<T: serde::de::DeserializeOwned>(bytes: &[u8], from: &str) -> Result<T, MinecraftError> {
    let answer = serde_json::from_slice(bytes);
    Ok(answer.map_err(|source| NetError::Answer {
        url: from.to_owned(),
        source,
    })?)
}

/// A path inside of a folder, refusing names that would lead out of it.
fn inside(folder: &Path, name: &str) -> Result<PathBuf, MinecraftError> {
    let name = Path::new(name);
    let mut parts = name.components();
    let stays = parts.all(|part| matches!(part, Component::Normal(_)));
    if stays && !name.as_os_str().is_empty() {
        return Ok(folder.join(name));
    }
    let source = io::Error::other("this name does not belong in the game's folder");
    Err(MinecraftError::file(name)(source))
}

/// Unpacks the code for this system, all into one folder.
fn unpack(jar: &Path, folder: &Path) -> io::Result<()> {
    let mut jar = zip::ZipArchive::new(fs::File::open(jar)?)?;
    for at in 0..jar.len() {
        let mut file = jar.by_index(at)?;
        let name = file
            .enclosed_name()
            .filter(|name| !name.starts_with("META-INF"));
        let Some(name) = name
            .as_deref()
            .and_then(Path::file_name)
            .filter(|_| file.is_file())
        else {
            continue;
        };
        let mut bytes = Vec::new();
        io::copy(&mut file, &mut bytes)?;
        write_whole(&folder.join(name), &bytes)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_cannot_lead_out_of_the_folder() {
        let folder = Path::new("/games");
        assert_eq!(inside(folder, "a/b.jar").unwrap(), folder.join("a/b.jar"));
        for name in ["../x", "a/../../x", "/etc/passwd", ""] {
            assert!(inside(folder, name).is_err(), "{name}");
        }
    }
}
