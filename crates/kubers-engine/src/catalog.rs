//! What the game itself knows: the numbers of its packets, blocks and items,
//! and the names of all else. Every version has its own, so they are read from
//! what that version says of itself, and none are written down here.

use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use kubers_core::{KrsBlow, KrsMod};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use thiserror::Error;
use zip::ZipArchive;
use zip::result::ZipError;

use crate::chunk::State;
use crate::command::tree::Rules;
use crate::fluids::Fluid;
use crate::holder::STORAGE;
use crate::loot::Loot;
use crate::mobs::Kind;
use crate::numbers::Numbers;
use crate::phrase::English;
use crate::stack::Stack;
use crate::states::States;
use crate::tags::{Names, Tags};
use crate::toughness::Toughness;
use crate::wares::{self, Ware};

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
/// The kind of screen that those of mods made for kubers are.
pub(crate) const SCREEN: &str = "kubers_krs:screen";
/// What the names of the game's own things begin with.
pub(crate) const OWN: &str = "minecraft:";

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
    /// The game has no numbers left for the blocks of mods.
    #[error("the mods have more blocks than the game can tell apart")]
    Full,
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
    /// The names of all blocks and of all items, by their numbers.
    pub(crate) blocks: Vec<String>,
    pub(crate) items: Vec<String>,
    /// What each item puts in the world, by the item's number.
    placed: Vec<Option<State>>,
    /// What there is to know of each item, by its number.
    wares: Vec<Ware>,
    /// The numbers of all else, such as sounds.
    names: Names,
    /// The number of players among all creatures.
    pub(crate) player_type: i32,
    pub(crate) item_type: i32,
    /// What blocks leave when they break.
    pub(crate) loot: Loot,
    pub(crate) toughness: Toughness,
    /// The creatures of mods.
    kinds: Vec<Arc<Kind>>,
    pub(crate) rules: Rules,
    pub(crate) english: English,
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
    /// Reads what a version says of itself, and puts to it what mods add.
    ///
    /// # Errors
    ///
    /// Fails when something cannot be read or is missing, or the engine is not
    /// made for the version.
    pub fn read(sources: &Sources, mods: &[KrsMod]) -> Result<Self, CatalogError> {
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

        let mut states = States::new(report(&sources.reports, "blocks")?);
        let mut blocks = in_order(&names, "block")?;
        let mut items = in_order(&names, "item")?;
        number_mods(mods, &mut states, &mut blocks, &mut items)?;
        let wares = Ware::all(&sources.reports, &items, mods);
        for registry in ["block", "item"] {
            names.remove(registry);
        }
        let numbers_of = |names: &[String]| (names.iter().cloned().zip(0..)).collect();
        names.insert("item".to_owned(), numbers_of(&items));
        let creatures = names_of_mobs(mods);
        // What `kubers-krs` adds to every game, and the fluids of mods, behind all of
        // the game's own.
        let own = [("menu", SCREEN), ("block_entity_type", STORAGE)];
        let fluids = states.fluids().iter().skip(Fluid::all_of_the_game().len());
        let fluids = fluids.flat_map(|it| [("fluid", &*it.name), ("fluid", &*it.flowing)]);
        let creatures = creatures.iter().map(|name| ("entity_type", &**name));
        for (registry, name) in own.into_iter().chain(fluids).chain(creatures) {
            let entries = names.entry(registry.to_owned()).or_default();
            let last = entries.values().max().copied();
            entries.insert(name.to_owned(), last.map_or(0, |last| last + 1));
        }
        let kinds = Kind::all(mods, &names);
        let toughness = Toughness::new(report(&sources.reports, "resistances")?, &states, mods);
        let placed = items.iter().map(|item| states.usual(item)).collect();
        let loot = Loot::read(&mut zip, &files, mods).map_err(CatalogError::file(jar))?;
        let kind = |name: &str| {
            let kinds = names.get("entity_type");
            let kind = kinds.and_then(|kinds| kinds.get(&format!("{OWN}{name}")));
            kind.copied()
                .ok_or_else(|| CatalogError::Missing(format!("the kind of thing {name}")))
        };
        let (player_type, item_type) = (kind("player")?, kind("item")?);
        Ok(Self {
            version,
            numbers,
            told,
            tags,
            states: Arc::new(states),
            blocks,
            items,
            placed,
            wares,
            names,
            player_type,
            item_type,
            loot,
            toughness,
            kinds,
            rules: report(&sources.reports, "commands")?,
            english: English::read(&mut zip),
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

    /// The number that something in one of the game's registries has, by its
    /// name, which need not say that it is the game's own.
    pub(crate) fn known(&self, registry: &str, name: &str) -> Option<i32> {
        let entries = self.names.get(registry)?;
        entries.get(&with_origin(name)).copied()
    }

    /// Whether something is of a name, or in a group when that begins with a `#`.
    pub(crate) fn is_called(&self, registry: &str, number: i32, name: &str) -> bool {
        match name.strip_prefix('#') {
            Some(group) => self.tags.has(registry, &with_origin(group), number),
            None => self.known(registry, name) == Some(number),
        }
    }

    /// All names in one of the game's registries, each with its number.
    pub(crate) fn all(&self, registry: &str) -> Vec<(i32, &str)> {
        let entries = self.names.get(registry).into_iter().flatten();
        let mut all: Vec<_> = entries
            .map(|(name, &number)| (number, name.as_str()))
            .collect();
        all.sort_unstable();
        all
    }

    /// The name of what has a number in one of the game's registries.
    pub(crate) fn name(&self, registry: &str, number: i32) -> Option<&str> {
        let mut entries = self.names.get(registry)?.iter();
        let (name, _) = entries.find(|(_, entry)| **entry == number)?;
        Some(name)
    }

    /// A creature of a mod, by its full name.
    pub(crate) fn kind(&self, name: &str) -> Option<&Arc<Kind>> {
        self.kinds.iter().find(|kind| kind.name == name)
    }

    /// Whether the game or a mod has creatures or things of that name.
    pub(crate) fn has_entity(&self, name: &str) -> bool {
        self.kind(name).is_some() || self.known("entity_type", name).is_some()
    }

    /// The creature that an item brings.
    pub(crate) fn hatches(&self, item: i32) -> Option<&Arc<Kind>> {
        self.kinds.iter().find(|kind| kind.egg == Some(item))
    }

    /// What a blow with an item does, or with an empty hand.
    pub(crate) fn blow(&self, item: Option<i32>) -> KrsBlow {
        item.map_or(wares::USUAL, |item| self.ware(item)).blow
    }

    pub(crate) fn item(&self, number: i32) -> Option<&str> {
        let item = self.items.get(usize::try_from(number).ok()?)?;
        Some(item)
    }

    /// How many of an item fit in one slot.
    pub(crate) fn stack(&self, item: i32) -> i32 {
        self.ware(item).stack.into()
    }

    fn ware(&self, item: i32) -> Ware {
        let ware = usize::try_from(item).ok();
        let ware = ware.and_then(|item| self.wares.get(item));
        ware.copied().unwrap_or(wares::USUAL)
    }

    /// What there is of what a game says that there is, in one slot.
    pub(crate) fn check(&self, stack: &Stack) -> Option<Stack> {
        self.item(stack.item)?;
        let count = stack.count.min(self.stack(stack.item));
        Some(stack.of(count))
    }

    /// So many of an item, as they lie in slots.
    pub(crate) fn in_stacks(&self, item: i32, count: i32) -> impl Iterator<Item = Stack> + use<> {
        let most = self.stack(item);
        let mut left = count;
        std::iter::from_fn(move || {
            let part = left.min(most);
            left -= part;
            (part > 0).then(|| Stack::plain(item, part))
        })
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

/// Numbers what mods add behind all that the game has.
fn number_mods(
    mods: &[KrsMod],
    states: &mut States,
    blocks: &mut Vec<String>,
    items: &mut Vec<String>,
) -> Result<(), CatalogError> {
    // As the game does it: first the blocks of all mods, and their items
    // before the others.
    for it in mods {
        for block in &it.blocks {
            states.add(&it.id, block).ok_or(CatalogError::Full)?;
            let name = format!("{}:{}", it.id, block.id);
            blocks.push(name.clone());
            items.push(name);
        }
    }
    // Those that are fluids have a bucket, and no item of their own.
    for it in mods {
        for fluid in &it.fluids {
            states.add_fluid(&it.id, fluid).ok_or(CatalogError::Full)?;
            blocks.push(format!("{}:{}", it.id, fluid.id));
        }
    }
    for it in mods {
        items.extend(it.items.iter().map(|item| format!("{}:{}", it.id, item.id)));
    }
    Ok(())
}

fn names_of_mobs(mods: &[KrsMod]) -> Vec<String> {
    let all = mods
        .iter()
        .flat_map(|it| it.mobs.iter().map(move |mob| (it, mob)));
    all.map(|(it, mob)| format!("{}:{}", it.id, mob.id))
        .collect()
}

/// The names in one of the game's registries, by their numbers.
fn in_order(names: &Names, registry: &str) -> Result<Vec<String>, CatalogError> {
    let missing = || CatalogError::Missing(format!("the registry {registry}"));
    let numbered = names.get(registry).ok_or_else(missing)?;
    let mut ordered = vec![String::new(); numbered.len()];
    for (name, &number) in numbered {
        let place = usize::try_from(number).ok();
        let place = place.and_then(|place| ordered.get_mut(place));
        name.clone_into(place.ok_or_else(missing)?);
    }
    Ok(ordered)
}

/// A name with the game's own prefix, if it has none.
pub(crate) fn with_origin(name: &str) -> String {
    if name.contains(':') {
        name.to_owned()
    } else {
        format!("{OWN}{name}")
    }
}

/// A name without what all of the game's own begin with.
fn plain(name: &str) -> &str {
    name.strip_prefix(OWN).unwrap_or(name)
}

pub(crate) fn report<T: DeserializeOwned>(folder: &Path, name: &str) -> Result<T, CatalogError> {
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
