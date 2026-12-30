//! The game's own files for creatures and things that are not blocks. Each part
//! of the engine knows some of them. All else in there stays as it is.

use std::io;
use std::path::Path;

use crate::nbt::{Compound, Tag};
use crate::region::{RegionAt, Regions};
use crate::store::ColumnError;
use crate::world::ColumnAt;

/// How many bytes one kind of things may take in a column. One that is too large
/// could not be written at all, and would keep the others of its file from it too.
const MOST: usize = 700_000;

/// What is to be written of one column.
#[derive(Debug)]
pub(crate) struct Page {
    pub(crate) at: ColumnAt,
    pub(crate) things: Vec<Compound>,
    /// Whether that is all there is of its kind, and not only what is new.
    pub(crate) is_all: bool,
}

#[derive(Debug)]
pub(crate) struct Entities {
    regions: Regions,
    /// The version of the form that the files have.
    version: i32,
}

impl Entities {
    pub(crate) fn new(world: &Path, version: i32) -> Self {
        let folder = world.join("dimensions/minecraft/overworld/entities");
        Self {
            regions: Regions::new(folder),
            version,
        }
    }

    pub(crate) fn read(&self, at: ColumnAt) -> Result<Vec<Compound>, ColumnError> {
        Ok(self.column(at)?.as_ref().map_or_default(all))
    }

    /// Writes columns that are in the same file. `is_known` tells what whoever
    /// writes them knows of.
    pub(crate) fn write(
        &self,
        at: RegionAt,
        pages: &[Page],
        is_known: impl Fn(&Compound) -> bool,
    ) -> io::Result<()> {
        let mut written = Vec::new();
        for Page { at, things, is_all } in pages {
            let old = self.column(*at).map_err(io::Error::other)?;
            if old.is_none() && things.is_empty() {
                continue;
            }
            let mut column = old.unwrap_or_else(|| {
                let mut column = Compound::default();
                column.set("Position", Tag::ints(&[at.x, at.z]));
                column.set("DataVersion", Tag::int(self.version));
                column
            });
            let mut entities = all(&column);
            entities.retain(|it| !is_all || !is_known(it));
            let mut size = 0;
            let fitting = things.iter().take_while(|it| {
                size += it.write_file().len();
                size < MOST
            });
            entities.extend(fitting.cloned());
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

fn all(column: &Compound) -> Vec<Compound> {
    let all = column.get("Entities").and_then(Tag::as_list);
    let all = all.unwrap_or_default().iter();
    all.filter_map(Tag::as_compound).cloned().collect()
}
