//! The world on disk, in the game's own form. So the game's own server can open
//! it, and this one can open what that made.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use thiserror::Error;

use crate::bytes::{Malformed, Place};
use crate::chunk::{BOTTOM, Chunk, Cube, SECTIONS};
use crate::level::Level;
use crate::nbt::{Compound, Tag};
use crate::region::{RegionAt, Regions};
use crate::states::{Named, States};
use crate::world::ColumnAt;

/// What a column that is done is marked with. The game's own server keeps those
/// that it has only begun too.
const DONE: &str = "minecraft:full";
/// The blocks that wait for something, in a column.
const WAITS: &str = "block_ticks";

/// The world's files cannot be used.
#[derive(Debug, Error)]
pub enum StoreError {
    /// A file or folder cannot be used.
    #[error("cannot use {}: {source}", path.display())]
    File {
        /// The file or folder.
        path: PathBuf,
        /// What went wrong.
        source: io::Error,
    },
    /// Another server has the world open.
    #[error("another server has the world in {} open", .0.display())]
    Taken(PathBuf),
    /// The world's main file makes no sense.
    #[error("{} is malformed", .0.display())]
    Malformed(PathBuf),
    /// Part of the world could not be saved.
    #[error("cannot save part of the world: {0}")]
    Save(io::Error),
}

/// Why a column cannot be read.
#[derive(Debug, Error)]
pub(crate) enum ColumnError {
    #[error("{0}")]
    File(#[from] io::Error),
    #[error("it is malformed")]
    Malformed,
    #[error("it is from another version of Minecraft")]
    Version,
    #[error("it has {0}, which is not in this version")]
    Unknown(String),
}

impl From<Malformed> for ColumnError {
    fn from(_: Malformed) -> Self {
        Self::Malformed
    }
}

/// A block that is to be told when some time has passed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Wait {
    pub(crate) place: Place,
    pub(crate) block: String,
    /// The ticks until then.
    pub(crate) ticks: i32,
}

/// What is kept of a column.
#[derive(Debug, Clone)]
pub(crate) struct Kept {
    pub(crate) chunk: Chunk,
    /// The blocks of mods that wait for something. Those of the game's own are
    /// left as they are.
    pub(crate) waits: Vec<Wait>,
}

#[derive(Debug)]
pub(crate) struct Store {
    pub(crate) level: Level,
    regions: Regions,
    states: Arc<States>,
    /// The version of the game's files, which grows with each of its versions.
    version: i32,
    /// Where players appear, from above.
    pub(crate) spawn: (i32, i32),
    /// Held for as long as the world is open.
    _lock: File,
}

impl Store {
    pub(crate) fn open(
        folder: &Path,
        states: Arc<States>,
        version: i32,
    ) -> Result<Self, StoreError> {
        let failed = |path: &Path| {
            let path = path.to_owned();
            move |source| StoreError::File { path, source }
        };
        fs::create_dir_all(folder).map_err(failed(folder))?;
        let path = folder.join("session.lock");
        let mut options = OpenOptions::new();
        let lock = options.write(true).create(true).truncate(false);
        let lock = lock.open(&path).map_err(failed(&path))?;
        match lock.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Err(StoreError::Taken(folder.to_owned())),
            Err(TryLockError::Error(source)) => return Err(failed(&path)(source)),
        }

        let level = Level::new(folder);
        let spawn = level.spawn()?;
        Ok(Self {
            level,
            regions: Regions::new(folder.join("dimensions/minecraft/overworld/region")),
            states,
            version,
            spawn,
            _lock: lock,
        })
    }

    /// Reads a column, if there is one.
    pub(crate) fn read(&self, at: ColumnAt) -> Result<Option<Kept>, ColumnError> {
        let Some(column) = self.column(at)? else {
            return Ok(None);
        };
        let chunk = self.blocks(&column)?;
        let waits = column.get(WAITS).and_then(Tag::as_list);
        let waits = waits.unwrap_or_default().iter();
        Ok(Some(Kept {
            chunk,
            waits: waits.filter_map(|wait| self.wait(wait)).collect(),
        }))
    }

    /// One of the blocks that wait, if a mod's.
    fn wait(&self, wait: &Tag) -> Option<Wait> {
        let wait = wait.as_compound()?;
        let block = wait.get("i")?.as_text()?;
        let is_of_a_mod = self.states.is_of_a_mod(self.states.usual(block)?);
        let number = |name| wait.get(name)?.as_int();
        is_of_a_mod.then_some(Wait {
            place: Place {
                x: number("x")?,
                y: number("y")?,
                z: number("z")?,
            },
            block: block.to_owned(),
            ticks: number("t")?,
        })
    }

    /// Puts down which blocks of mods wait, among those of the game.
    fn put_waits(&self, column: &mut Compound, waits: &[Wait]) {
        let old = column.get(WAITS).and_then(Tag::as_list);
        let others = old.unwrap_or_default().iter();
        let others = others.filter(|wait| self.wait(wait).is_none());
        let mut all: Vec<_> = others.filter_map(Tag::as_compound).cloned().collect();
        all.extend(waits.iter().map(|wait| {
            let mut tag = Compound::default();
            tag.set("i", Tag::name(&wait.block));
            let Place { x, y, z } = wait.place;
            // None of them comes before others.
            for (name, value) in [("x", x), ("y", y), ("z", z), ("t", wait.ticks), ("p", 0)] {
                tag.set(name, Tag::int(value));
            }
            tag
        }));
        if all.is_empty() {
            column.remove(WAITS);
        } else {
            column.set(WAITS, Tag::compounds(all));
        }
    }

    /// The blocks of a column.
    fn blocks(&self, column: &Compound) -> Result<Chunk, ColumnError> {
        let mut chunk = Chunk::empty();
        for section in sections(column) {
            let number = height(section).ok_or(Malformed)? - BOTTOM / 16;
            let number = usize::try_from(number).ok();
            let blocks = section.get("block_states").and_then(Tag::as_compound);
            // Those above and below the world only have light in them.
            let (Some(number), Some(blocks)) = (number.filter(|it| *it < SECTIONS), blocks) else {
                continue;
            };
            let palette = blocks.get("palette").and_then(Tag::as_list);
            let mut kinds = Vec::new();
            for kind in palette.ok_or(Malformed)? {
                let named = named(kind).ok_or(Malformed)?;
                let known = self.states.number(&named);
                kinds.push(known.ok_or(ColumnError::Unknown(named.block))?);
            }
            let places = blocks.get("data").and_then(Tag::as_longs);
            let places = places.unwrap_or_default();
            chunk.set_cube(number, &Cube { kinds, places })?;
        }
        Ok(chunk)
    }

    /// The column as it is on disk, if it is there and done.
    fn column(&self, at: ColumnAt) -> Result<Option<Compound>, ColumnError> {
        let Some(bytes) = self.regions.read(at)? else {
            return Ok(None);
        };
        let column = Compound::read_file(&bytes)?;
        if column.get("DataVersion").and_then(Tag::as_int) != Some(self.version) {
            return Err(ColumnError::Version);
        }
        let status = column.get("Status").and_then(Tag::as_text);
        Ok((status == Some(DONE)).then_some(column))
    }

    /// Writes columns of one file, all of them or none.
    pub(crate) fn write(&self, at: RegionAt, columns: &[(ColumnAt, Kept)]) -> io::Result<()> {
        let mut written = Vec::new();
        for (at, Kept { chunk, waits }) in columns {
            let old = self.column(*at).map_err(io::Error::other)?;
            let mut column = match old {
                None => self.blank(*at),
                Some(mut column) => {
                    let before = self.blocks(&column).map_err(io::Error::other)?;
                    self.forget_held(&mut column, &before, chunk);
                    column
                }
            };
            self.put(&mut column, chunk);
            self.put_waits(&mut column, waits);
            written.push((*at, column.write_file()));
        }
        self.regions.write(at, &written)
    }

    fn blank(&self, at: ColumnAt) -> Compound {
        let mut column = Compound::default();
        column.set("DataVersion", Tag::int(self.version));
        column.set("xPos", Tag::int(at.x));
        column.set("yPos", Tag::int(BOTTOM / 16));
        column.set("zPos", Tag::int(at.z));
        column.set("Status", Tag::name(DONE));
        column
    }

    /// Puts the blocks into a column, and leaves what else is in it.
    fn put(&self, column: &mut Compound, chunk: &Chunk) {
        let mut by_height: BTreeMap<i32, Compound> = sections(column)
            .filter_map(|section| Some((height(section)?, section.clone())))
            .collect();
        for (y, cube) in (BOTTOM / 16..).zip(chunk.cubes()) {
            let kinds = cube.kinds.iter().filter_map(|&kind| self.states.name(kind));
            let mut blocks = Compound::default();
            blocks.set("palette", Tag::compounds(kinds.map(compound_of).collect()));
            if !cube.places.is_empty() {
                blocks.set("data", Tag::longs(&cube.places));
            }
            let section = by_height.entry(y).or_insert_with(|| {
                let mut section = Compound::default();
                section.set("Y", Tag::byte(y.to_le_bytes()[0]));
                section
            });
            section.set("block_states", Tag::Compound(blocks));
            if section.get("biomes").is_none() {
                let mut biomes = Compound::default();
                biomes.set("palette", Tag::names(&["minecraft:plains"]));
                section.set("biomes", Tag::Compound(biomes));
            }
        }
        for section in by_height.values_mut() {
            section.remove("SkyLight");
            section.remove("BlockLight");
        }
        column.set(
            "sections",
            Tag::compounds(by_height.into_values().collect()),
        );
        // The game works these out again when they are missing.
        column.remove("isLightOn");
        column.remove("Heightmaps");
    }

    /// Takes out what was in chests and the like that are no longer there.
    fn forget_held(&self, column: &mut Compound, before: &Chunk, now: &Chunk) {
        let Some(held) = column.get("block_entities").and_then(Tag::as_list) else {
            return;
        };
        let is_same = |held: &&Compound| {
            let at = |name| held.get(name).and_then(Tag::as_int);
            let (Some(x), Some(y), Some(z)) = (at("x"), at("y"), at("z")) else {
                return true;
            };
            let block = |chunk: &Chunk| {
                let named = self.states.name(chunk.get(x, y, z)?)?;
                Some(named.block.as_str())
            };
            block(before) == block(now)
        };
        let held = held.iter().filter_map(Tag::as_compound);
        let kept = held.filter(is_same).cloned().collect();
        column.set("block_entities", Tag::compounds(kept));
    }
}

fn sections(column: &Compound) -> impl Iterator<Item = &Compound> {
    let sections = column.get("sections").and_then(Tag::as_list);
    let sections = sections.unwrap_or_default().iter();
    sections.filter_map(Tag::as_compound)
}

/// How high a section is, in steps of 16 blocks.
fn height(section: &Compound) -> Option<i32> {
    section.get("Y")?.as_int()
}

fn named(kind: &Tag) -> Option<Named> {
    let kind = kind.as_compound()?;
    let mut named = Named {
        block: kind.get("Name")?.as_text()?.to_owned(),
        ..Named::default()
    };
    if let Some(properties) = kind.get("Properties") {
        for (name, value) in properties.as_compound()?.iter() {
            let value = value.as_text()?.to_owned();
            named.properties.insert(name.to_owned(), value);
        }
    }
    Some(named)
}

fn compound_of(named: &Named) -> Compound {
    let mut kind = Compound::default();
    kind.set("Name", Tag::name(&named.block));
    if !named.properties.is_empty() {
        let mut properties = Compound::default();
        for (name, value) in &named.properties {
            properties.set(name, Tag::name(value));
        }
        kind.set("Properties", Tag::Compound(properties));
    }
    kind
}

#[cfg(test)]
mod tests {
    use kubers_core::KrsBlock;

    use super::*;

    const AT: ColumnAt = ColumnAt { x: -3, z: 40 };

    fn states() -> Arc<States> {
        let report = r#"{
            "minecraft:air": { "definition": { "type": "minecraft:block" }, "states": [{ "id": 0, "default": true }] },
            "minecraft:chest": { "definition": { "type": "minecraft:block" }, "states": [
                { "id": 1, "properties": { "facing": "north", "waterlogged": "true" } },
                { "id": 2, "default": true,
                    "properties": { "facing": "north", "waterlogged": "false" } },
                { "id": 3, "properties": { "facing": "south", "waterlogged": "false" } }
            ] },
            "minecraft:stone": { "definition": { "type": "minecraft:block" }, "states": [{ "id": 4, "default": true }] }
        }"#;
        Arc::new(States::new(serde_json::from_str(report).unwrap()))
    }

    fn open(folder: &Path) -> Store {
        Store::open(folder, states(), 7).unwrap()
    }

    fn chest(x: i32) -> Compound {
        let mut held = Compound::default();
        for (name, value) in [("x", x), ("y", 5), ("z", 640)] {
            held.set(name, Tag::int(value));
        }
        held
    }

    fn kept(chunk: &Chunk) -> Kept {
        Kept {
            chunk: chunk.clone(),
            waits: Vec::new(),
        }
    }

    fn write_raw(store: &Store, column: &Compound) {
        let columns = [(AT, column.write_file())];
        store.regions.write(RegionAt::of(AT), &columns).unwrap();
    }

    #[test]
    fn all_blocks_come_back_with_their_forms() {
        let folder = tempfile::tempdir().unwrap();
        let store = open(folder.path());
        assert!(store.read(AT).unwrap().is_none());
        let mut chunk = Chunk::flat(&[4, 4]);
        for (y, state) in [(-60, 1), (0, 2), (319, 3)] {
            chunk.set(-48, y, 640, state);
        }
        let columns = [(AT, kept(&chunk))];
        store.write(RegionAt::of(AT), &columns).unwrap();
        let read = store.read(AT).unwrap().unwrap();
        assert!(read.chunk.cubes().eq(chunk.cubes()));
    }

    #[test]
    fn what_the_engine_does_not_know_stays_in_the_file() {
        let folder = tempfile::tempdir().unwrap();
        let store = open(folder.path());
        let mut chunk = Chunk::empty();
        chunk.set(-48, 5, 640, 2);
        chunk.set(-47, 5, 640, 2);
        let mut column = store.blank(AT);
        store.put(&mut column, &chunk);
        column.set("InhabitedTime", Tag::int(5));
        column.set(
            "block_entities",
            Tag::compounds(vec![chest(-48), chest(-47)]),
        );
        write_raw(&store, &column);

        // One chest turns around, the other makes way.
        chunk.set(-48, 5, 640, 3);
        chunk.set(-47, 5, 640, 4);
        store
            .write(RegionAt::of(AT), &[(AT, kept(&chunk))])
            .unwrap();
        let column = store.column(AT).unwrap().unwrap();
        assert_eq!(column.get("InhabitedTime"), Some(&Tag::int(5)));
        let kept = Tag::compounds(vec![chest(-48)]);
        assert_eq!(column.get("block_entities"), Some(&kept));
    }

    #[test]
    fn what_cannot_be_read_is_not_written_over() {
        let folder = tempfile::tempdir().unwrap();
        let store = open(folder.path());
        let mut chunk = Chunk::empty();
        chunk.set(0, 0, 0, 4);
        let mut newer = store.blank(AT);
        store.put(&mut newer, &chunk);
        newer.set("DataVersion", Tag::int(8));
        let mut of_a_mod = store.blank(AT);
        let mut section = Compound::default();
        section.set("Y", Tag::byte(0));
        let mut blocks = Compound::default();
        let mut kind = Compound::default();
        kind.set("Name", Tag::name("create:shaft"));
        blocks.set("palette", Tag::compounds(vec![kind]));
        section.set("block_states", Tag::Compound(blocks));
        of_a_mod.set("sections", Tag::compounds(vec![section]));
        for (column, reason) in [(newer, "another version"), (of_a_mod, "create:shaft")] {
            write_raw(&store, &column);
            let error = store.read(AT).unwrap_err().to_string();
            assert!(error.contains(reason), "{error}");
            let columns = [(AT, kept(&chunk))];
            assert!(store.write(RegionAt::of(AT), &columns).is_err());
            let there = store.regions.read(AT).unwrap().unwrap();
            assert_eq!(there, column.write_file());
        }
    }

    #[test]
    fn blocks_of_mods_wait_on_among_those_of_the_game() {
        let folder = tempfile::tempdir().unwrap();
        let mut states = Arc::into_inner(states()).unwrap();
        let of_a_mod = KrsBlock {
            id: "box".to_owned(),
            has_front: false,
            looks: Vec::new(),
        };
        states.add("try", &of_a_mod).unwrap();
        let store = Store::open(folder.path(), Arc::new(states), 7).unwrap();
        let chunk = Chunk::flat(&[4]);
        let mut column = store.blank(AT);
        store.put(&mut column, &chunk);
        let mut of_the_game = chest(-48);
        of_the_game.set("i", Tag::name("minecraft:chest"));
        of_the_game.set("t", Tag::int(3));
        column.set(WAITS, Tag::compounds(vec![of_the_game.clone()]));
        write_raw(&store, &column);

        let wait = Wait {
            place: Place {
                x: -47,
                y: 5,
                z: 640,
            },
            block: "try:box".to_owned(),
            ticks: 9,
        };
        let mut told = kept(&chunk);
        told.waits.push(wait.clone());
        // Twice, for the second time its own are there already.
        for _ in 0..2 {
            let columns = [(AT, told.clone())];
            store.write(RegionAt::of(AT), &columns).unwrap();
        }
        assert_eq!(store.read(AT).unwrap().unwrap().waits, [wait]);
        let column = store.column(AT).unwrap().unwrap();
        let all = column.get(WAITS).and_then(Tag::as_list).unwrap();
        assert_eq!(all.len(), 2);
        assert!(all.contains(&Tag::Compound(of_the_game)));
    }

    #[test]
    fn a_world_is_open_only_once() {
        let folder = tempfile::tempdir().unwrap();
        let store = open(folder.path());
        let again = Store::open(folder.path(), states(), 7);
        assert!(matches!(again, Err(StoreError::Taken(_))));
        drop(store);
        open(folder.path());
    }
}
