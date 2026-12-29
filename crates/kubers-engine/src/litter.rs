//! What lies around on disk, in the game's own files for creatures and things.
//! The engine knows only items. All else in there stays as it is.

use std::io;
use std::path::Path;

use crate::catalog::Catalog;
use crate::fall::Fall;
use crate::nbt::{Compound, Tag};
use crate::region::{RegionAt, Regions};
use crate::stack::Stack;
use crate::store::ColumnError;
use crate::world::ColumnAt;

/// How many bytes the items of a column may take. One that is too large could not
/// be written at all, and would keep the others of its file from it too.
const MOST: usize = 700_000;
const ITEM: &str = "minecraft:item";

/// Items that somebody left somewhere.
#[derive(Debug, Clone)]
pub(crate) struct Left {
    pub(crate) uuid: u128,
    pub(crate) stack: Stack,
    pub(crate) fall: Fall,
    /// The ticks that they have been there.
    pub(crate) age: i32,
    /// The ticks until they can be taken up.
    pub(crate) delay: i32,
    /// Who threw them.
    pub(crate) by: Option<u128>,
    /// All that the file says of them.
    pub(crate) written: Compound,
}

/// What is to be kept of a column.
#[derive(Debug)]
pub(crate) struct Page {
    pub(crate) at: ColumnAt,
    pub(crate) items: Vec<Left>,
    /// Whether these are all there are. Otherwise they come to those in the file.
    pub(crate) is_all: bool,
}

#[derive(Debug)]
pub(crate) struct Litter {
    regions: Regions,
    /// The version of the game's files.
    version: i32,
}

impl Litter {
    pub(crate) fn new(world: &Path, version: i32) -> Self {
        let folder = world.join("dimensions/minecraft/overworld/entities");
        Self {
            regions: Regions::new(folder),
            version,
        }
    }

    /// The items that lie in a column.
    pub(crate) fn read(&self, at: ColumnAt, catalog: &Catalog) -> Result<Vec<Left>, ColumnError> {
        let column = self.column(at)?;
        let all = column.as_ref().map_or_default(all);
        Ok(all.iter().filter_map(|it| left(it, catalog)).collect())
    }

    /// Writes the items of columns that are in one file, all or none.
    pub(crate) fn write(&self, at: RegionAt, pages: &[Page], catalog: &Catalog) -> io::Result<()> {
        let mut written = Vec::new();
        for Page { at, items, is_all } in pages {
            let old = self.column(*at).map_err(io::Error::other)?;
            if old.is_none() && items.is_empty() {
                continue;
            }
            let mut column = old.unwrap_or_else(|| {
                let mut column = Compound::default();
                column.set("Position", Tag::ints(&[at.x, at.z]));
                column.set("DataVersion", Tag::int(self.version));
                column
            });
            let mut entities = all(&column);
            entities.retain(|it| !is_all || left(it, catalog).is_none());
            let mut size = 0;
            entities.extend(items.iter().map(|it| it.to_file(catalog)).take_while(|it| {
                size += it.write_file().len();
                size < MOST
            }));
            column.set("Entities", Tag::compounds(entities));
            written.push((*at, column.write_file()));
        }
        if written.is_empty() {
            return Ok(());
        }
        self.regions.write(at, &written)
    }

    fn column(&self, at: ColumnAt) -> Result<Option<Compound>, ColumnError> {
        let Some(bytes) = self.regions.read(at)? else {
            return Ok(None);
        };
        let column = Compound::read_file(&bytes)?;
        let version = column.get("DataVersion").and_then(Tag::as_int);
        if version != Some(self.version) {
            return Err(ColumnError::Version);
        }
        Ok(Some(column))
    }
}

/// All creatures and things of a column.
fn all(column: &Compound) -> Vec<Compound> {
    let all = column.get("Entities").and_then(Tag::as_list);
    let all = all.unwrap_or_default().iter();
    all.filter_map(Tag::as_compound).cloned().collect()
}

/// Reads one of them, unless it is no item or one that nothing is known of.
fn left(written: &Compound, catalog: &Catalog) -> Option<Left> {
    if written.get("id")?.as_text()? != ITEM {
        return None;
    }
    let number = |name| written.get(name).and_then(Tag::as_int);
    let motion = written.get("Motion").and_then(Tag::as_doubles);
    Some(Left {
        uuid: written.get("UUID")?.as_uuid()?,
        stack: Stack::from_file(written.get("Item")?.as_compound()?, catalog)?,
        fall: Fall {
            at: written.get("Pos")?.as_doubles()?,
            motion: motion.unwrap_or_default(),
            is_on_ground: false,
        },
        age: number("Age").unwrap_or_default(),
        delay: number("PickupDelay").unwrap_or_default(),
        by: written.get("Thrower").and_then(Tag::as_uuid),
        written: written.clone(),
    })
}

impl Left {
    fn to_file(&self, catalog: &Catalog) -> Compound {
        let mut file = self.written.clone();
        file.set("id", Tag::name(ITEM));
        file.set("UUID", Tag::uuid(self.uuid));
        file.set("Item", Tag::Compound(self.stack.to_file(catalog)));
        file.set("Pos", Tag::doubles(&self.fall.at));
        file.set("Motion", Tag::doubles(&self.fall.motion));
        file.set("OnGround", Tag::byte(self.fall.is_on_ground.into()));
        let short = |number: i32| Tag::short(i16::try_from(number).unwrap_or(i16::MAX));
        file.set("Age", short(self.age));
        file.set("PickupDelay", short(self.delay));
        if file.get("Health").is_none() {
            // As much as the game gives them.
            file.set("Health", Tag::short(5));
        }
        if let Some(by) = self.by {
            file.set("Thrower", Tag::uuid(by));
        }
        file
    }
}
