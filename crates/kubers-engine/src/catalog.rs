//! What the game itself knows: the numbers of its packets, blocks and items,
//! and the names of all else. Every version has its own, so they are read from
//! what that version says of itself, and none are written down here.

use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use thiserror::Error;
use zip::ZipArchive;
use zip::result::ZipError;

use crate::chunk::State;
use crate::numbers::Numbers;
use crate::states::States;
use crate::tags::{Names, Tags};

/// The registries that players' games are told of, in the order of the game's
/// own server (`RegistryDataLoader.SYNCHRONIZED_REGISTRIES`).
const TOLD: [&str; 28] = [
    "worldgen/biome",
    "chat_type",
    "trim_pattern",
    "trim_material",
    "wolf_variant",
    "wolf_sound_variant",
    "pig_variant",
    "pig_sound_variant",
    "frog_variant",
    "cat_variant",
    "cat_sound_variant",
    "cow_sound_variant",
    "cow_variant",
    "chicken_sound_variant",
    "chicken_variant",
    "zombie_nautilus_variant",
    "painting_variant",
    "dimension_type",
    "damage_type",
    "banner_pattern",
    "enchantment",
    "jukebox_song",
    "instrument",
    "test_environment",
    "test_instance",
    "dialog",
    "world_clock",
    "timeline",
];
/// Where the game's own things are in its jar.
const DATA: &str = "data/minecraft/";
/// What the names of the game's own things begin with.
const OWN: &str = "minecraft:";

/// What the game says of itself cannot be used.
#[derive(Debug, Error)]
pub enum CatalogError {
    /// A file cannot be read.
    #[error("cannot read {}: {source}", path.display())]
    File {
        /// The file.
        path: PathBuf,
        /// What went wrong.
        source: io::Error,
    },
    /// A file is not as expected.
    #[error("{} is malformed: {source}", path.display())]
    Malformed {
        /// The file.
        path: PathBuf,
        /// What went wrong.
        source: serde_json::Error,
    },
    /// The engine does not speak the language of this version.
    #[error("the engine in Rust is only for Minecraft {known} so far, not {found}")]
    Version {
        /// The version that it is for.
        known: &'static str,
        /// The version that was given.
        found: String,
    },
    /// Something that the engine needs is not there.
    #[error("Minecraft says nothing of {0}")]
    Missing(String),
}

impl CatalogError {
    pub(crate) fn file(path: &Path) -> impl FnOnce(io::Error) -> Self {
        let path = path.to_owned();
        move |source| Self::File { path, source }
    }

    fn malformed(path: &Path) -> impl FnOnce(serde_json::Error) -> Self {
        let path = path.to_owned();
        move |source| Self::Malformed { path, source }
    }
}

/// The files that a version of the game says all of this in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sources {
    /// The folder of reports that the game writes about itself.
    pub reports: PathBuf,
    /// The jar with the server's own code and data.
    pub jar: PathBuf,
}

/// All of it, ready for use.
#[derive(Debug)]
pub struct Catalog {
    pub(crate) version: Version,
    pub(crate) numbers: Numbers,
    /// The registries that players are told of, each with what is in it. The
    /// place of a name is its number.
    pub(crate) told: Vec<(&'static str, Vec<String>)>,
    pub(crate) tags: Tags,
    pub(crate) states: Arc<States>,
    /// What each item puts in the world, by the item's number.
    placed: Vec<Option<State>>,
    /// The number of players among all creatures.
    pub(crate) player_type: i32,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Version {
    pub(crate) name: String,
    #[serde(rename = "protocol_version")]
    pub(crate) protocol: i32,
    /// The number of the form that its files have.
    #[serde(rename = "world_version")]
    pub(crate) files: i32,
}

#[derive(Deserialize)]
struct Registry {
    entries: BTreeMap<String, Entry>,
}

#[derive(Deserialize)]
struct Entry {
    protocol_id: i32,
}

impl Catalog {
    /// Reads what a version says of itself.
    ///
    /// # Errors
    ///
    /// Fails when something cannot be read or is missing, or the engine is not
    /// made for the version.
    pub fn read(sources: &Sources) -> Result<Self, CatalogError> {
        let jar = &sources.jar;
        let file = File::open(jar).map_err(CatalogError::file(jar))?;
        let broken = |error: ZipError| CatalogError::file(jar)(error.into());
        let mut zip = ZipArchive::new(BufReader::new(file)).map_err(broken)?;

        let version: Version = {
            let mut text = String::new();
            let mut file = zip.by_name("version.json").map_err(broken)?;
            file.read_to_string(&mut text)
                .map_err(CatalogError::file(jar))?;
            serde_json::from_str(&text).map_err(CatalogError::malformed(jar))?
        };
        if version.name != Numbers::VERSION {
            return Err(CatalogError::Version {
                known: Numbers::VERSION,
                found: version.name,
            });
        }
        let numbers = Numbers::read(&report(&sources.reports, "packets")?)?;

        let files: Vec<String> = zip
            .file_names()
            .map(|name| Ok(name?.into_owned()))
            .collect::<Result<_, ZipError>>()
            .map_err(broken)?;
        let told: Vec<_> = TOLD
            .into_iter()
            .map(|registry| (registry, names_in(&files, registry)))
            .collect();
        let registries: HashMap<String, Registry> = report(&sources.reports, "registries")?;
        let mut names: Names = registries
            .iter()
            .map(|(registry, it)| {
                let numbered = it.entries.iter();
                let numbered = numbered.map(|(name, entry)| (name.clone(), entry.protocol_id));
                (plain(registry).to_owned(), numbered.collect())
            })
            .collect();
        for (registry, entries) in &told {
            let numbered = entries.iter().cloned().zip(0..);
            names.insert((*registry).to_owned(), numbered.collect());
        }
        let tags = Tags::read(&mut zip, &files, &names).map_err(|error| match error {
            crate::tags::TagError::Jar(error) => CatalogError::file(jar)(error),
            crate::tags::TagError::Json(error) => CatalogError::malformed(jar)(error),
        })?;

        let states = States::new(report(&sources.reports, "blocks")?);
        let items = names
            .get("item")
            .ok_or_else(|| CatalogError::Missing("items".into()))?;
        let mut placed = vec![None; items.len()];
        for (item, &number) in items {
            let slot = usize::try_from(number)
                .ok()
                .and_then(|at| placed.get_mut(at));
            if let Some(slot) = slot {
                *slot = states.usual(item);
            }
        }
        let player_type = names
            .get("entity_type")
            .and_then(|types| types.get("minecraft:player"));
        let player_type = *player_type.ok_or_else(|| CatalogError::Missing("players".into()))?;
        Ok(Self {
            version,
            numbers,
            told,
            tags,
            states: Arc::new(states),
            placed,
            player_type,
        })
    }

    /// The usual state of a block, by its name without `minecraft:`.
    pub(crate) fn block(&self, name: &str) -> Result<State, CatalogError> {
        let found = self.states.usual(&format!("{OWN}{name}"));
        found.ok_or_else(|| CatalogError::Missing(format!("the block {name}")))
    }

    /// What an item puts in the world, if it is a block.
    pub(crate) fn placed_by(&self, item: i32) -> Option<State> {
        *self.placed.get(usize::try_from(item).ok()?)?
    }

    /// The number of an entry in one of the registries that players are told of.
    pub(crate) fn number(&self, registry: &str, name: &str) -> Result<i32, CatalogError> {
        let missing = || CatalogError::Missing(format!("{name} in {registry}"));
        let (_, entries) = self
            .told
            .iter()
            .find(|(told, _)| *told == registry)
            .ok_or_else(missing)?;
        let is_it = |entry: &String| plain(entry) == name;
        let place = entries.iter().position(is_it).ok_or_else(missing)?;
        i32::try_from(place).map_err(|_| missing())
    }
}

/// A name without what all of the game's own begin with.
fn plain(name: &str) -> &str {
    name.strip_prefix(OWN).unwrap_or(name)
}

fn report<T: DeserializeOwned>(folder: &Path, name: &str) -> Result<T, CatalogError> {
    let path = folder.join(name).with_extension("json");
    let bytes = fs::read(&path).map_err(CatalogError::file(&path))?;
    serde_json::from_slice(&bytes).map_err(CatalogError::malformed(&path))
}

/// The names of what the game's data has of one kind, in order.
fn names_in(files: &[String], registry: &str) -> Vec<String> {
    let folder = format!("{DATA}{registry}/");
    let mut names: Vec<_> = files
        .iter()
        .filter_map(|file| file.strip_prefix(&folder)?.strip_suffix(".json"))
        .map(|name| format!("{OWN}{name}"))
        .collect();
    names.sort_unstable();
    names
}
