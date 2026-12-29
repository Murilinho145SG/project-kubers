//! The world on disk, in the game's own form. So the game's own server can open
//! it, and this one can open what that made.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use flate2::read::GzDecoder;
use thiserror::Error;

use crate::bytes::Malformed;
use crate::chunk::{BOTTOM, Chunk, Cube, SECTIONS};
use crate::nbt::{Compound, Tag};
use crate::region::{RegionAt, Regions};
use crate::states::{Named, States};
use crate::world::ColumnAt;

/// What a column that is done is marked with. The game's own server keeps those
/// that it has only begun too.
const DONE: &str = "minecraft:full";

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

#[derive(Debug)]
pub(crate) struct Store {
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

        let path = folder.join("level.dat");
        let at = match File::open(&path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => (0, 0),
            file => {
                let mut bytes = Vec::new();
                GzDecoder::new(file.map_err(failed(&path))?)
                    .read_to_end(&mut bytes)
                    .map_err(failed(&path))?;
                let level = Compound::read_file(&bytes);
                spawn(&level.map_err(|_| StoreError::Malformed(path))?).unwrap_or_default()
            }
        };
        Ok(Self {
            regions: Regions::new(folder.join("dimensions/minecraft/overworld/region")),
            states,
            version,
            spawn: at,
            _lock: lock,
        })
    }

    /// Reads a column, if there is one.
    pub(crate) fn read(&self, at: ColumnAt) -> Result<Option<Chunk>, ColumnError> {
        let column = self.column(at)?;
        column.map(|column| self.blocks(&column)).transpose()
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
    pub(crate) fn write(&self, at: RegionAt, chunks: &[(ColumnAt, Chunk)]) -> io::Result<()> {
        let mut columns = Vec::new();
        for (at, chunk) in chunks {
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
            columns.push((*at, column.write_file()));
        }
        self.regions.write(at, &columns)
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

/// Where the world's main file says that players appear.
fn spawn(level: &Compound) -> Option<(i32, i32)> {
    let data = level.get("Data")?.as_compound()?;
    let spawn = data.get("spawn")?.as_compound()?;
    match spawn.get("pos")?.as_ints()?[..] {
        [x, _, z] => Some((x, z)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: ColumnAt = ColumnAt { x: -3, z: 40 };

    fn states() -> Arc<States> {
        let report = r#"{
            "minecraft:air": { "states": [{ "id": 0, "default": true }] },
            "minecraft:chest": { "states": [
                { "id": 1, "properties": { "facing": "north", "waterlogged": "true" } },
                { "id": 2, "default": true,
                    "properties": { "facing": "north", "waterlogged": "false" } },
                { "id": 3, "properties": { "facing": "south", "waterlogged": "false" } }
            ] },
            "minecraft:stone": { "states": [{ "id": 4, "default": true }] }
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
        let columns = [(AT, chunk.clone())];
        store.write(RegionAt::of(AT), &columns).unwrap();
        let read = store.read(AT).unwrap().unwrap();
        assert!(read.cubes().eq(chunk.cubes()));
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
        store.write(RegionAt::of(AT), &[(AT, chunk)]).unwrap();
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
            let columns = [(AT, chunk.clone())];
            assert!(store.write(RegionAt::of(AT), &columns).is_err());
            let there = store.regions.read(AT).unwrap().unwrap();
            assert_eq!(there, column.write_file());
        }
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
