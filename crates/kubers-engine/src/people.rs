//! What the world keeps of those who play: where they were and what they had.
//! It is in the game's own files, of which the engine changes only that.

use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;

use crate::catalog::Catalog;
use crate::items::{BAG, HANDS, Items};
use crate::nbt::{Compound, Tag};
use crate::players::Spot;
use crate::stack::Stack;
use crate::store::ColumnError;
use crate::whole::write_whole;

const OVERWORLD: &str = "minecraft:overworld";
/// Items that nothing is known of and whose place was taken, as when a mod is
/// gone. They come back with it.
const ASIDE: &str = "kubers:aside";
/// What a player has on, by the names in the file, each with its slot.
const WORN: [(&str, usize); 5] = [
    ("head", 5),
    ("chest", 6),
    ("legs", 7),
    ("feet", 8),
    ("offhand", 45),
];

/// Someone as the world last knew them.
#[derive(Debug, Default)]
pub(crate) struct Known {
    /// Nothing for one who was in another dimension.
    pub(crate) spot: Option<Spot>,
    pub(crate) items: Items,
}

#[derive(Debug)]
pub(crate) struct People {
    folder: PathBuf,
    /// The version of the game's files.
    version: i32,
}

impl People {
    pub(crate) fn new(world: &Path, version: i32) -> Self {
        Self {
            folder: world.join("players/data"),
            version,
        }
    }

    fn path(&self, uuid: u128) -> PathBuf {
        let id = format!("{uuid:032x}");
        let parts = [&id[..8], &id[8..12], &id[12..16], &id[16..20], &id[20..]];
        self.folder.join(parts.join("-")).with_extension("dat")
    }

    /// What the world knows of someone, which is nothing of who is new.
    pub(crate) fn read(&self, uuid: u128, catalog: &Catalog) -> Result<Known, ColumnError> {
        let Some(file) = self.file(uuid)? else {
            return Ok(Known::default());
        };
        let mut items = Items::default();
        for Listed { slot, stack, .. } in listed(&file, catalog) {
            if let (Some(slot), Some(stack)) = (slot, stack) {
                items.set(slot, Some(stack));
            }
        }
        let worn = file.get("equipment").and_then(Tag::as_compound);
        for (name, slot) in WORN {
            let stack = worn.and_then(|worn| worn.get(name)?.as_compound());
            let stack = stack.and_then(|stack| Stack::from_file(stack, catalog));
            items.set(slot, stack);
        }
        let held = file.get("SelectedItemSlot").and_then(Tag::as_int);
        let held = held.and_then(|held| i16::try_from(held).ok());
        // What makes no sense leaves the first one in the hand.
        let _ = items.hold(held.unwrap_or_default());
        // The game is told of all there is anyway.
        items.news();
        Ok(Known {
            spot: spot(&file),
            items,
        })
    }

    /// Keeps where someone is and what they have.
    pub(crate) fn write(
        &self,
        uuid: u128,
        spot: &Spot,
        items: &Items,
        catalog: &Catalog,
    ) -> Result<(), ColumnError> {
        let old = self.file(uuid)?;
        let mut file = old.clone().unwrap_or_else(|| {
            const CREATIVE: i32 = 1;
            let mut file = Compound::default();
            file.set("playerGameType", Tag::int(CREATIVE));
            let parts: [[u8; 4]; 4] = std::array::from_fn(|at| {
                let bytes = uuid.to_be_bytes();
                std::array::from_fn(|byte| bytes[at * 4 + byte])
            });
            file.set("UUID", Tag::ints(&parts.map(i32::from_be_bytes)));
            file
        });
        file.set("DataVersion", Tag::int(self.version));
        file.set("Dimension", Tag::name(OVERWORLD));
        file.set("Pos", Tag::doubles(&[spot.x, spot.y, spot.z]));
        file.set("Rotation", Tag::floats(&[spot.yaw, spot.pitch]));
        file.set(
            "SelectedItemSlot",
            Tag::int(i32::try_from(items.holds()).unwrap_or_default()),
        );
        put_items(&mut file, items, catalog);
        if old.as_ref() == Some(&file) {
            return Ok(());
        }
        fs::create_dir_all(&self.folder)?;
        let mut bytes = GzEncoder::new(Vec::new(), Compression::default());
        bytes.write_all(&file.write_file())?;
        write_whole(&self.path(uuid), &bytes.finish()?)?;
        Ok(())
    }

    fn file(&self, uuid: u128) -> Result<Option<Compound>, ColumnError> {
        let file = match File::open(self.path(uuid)) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            file => file?,
        };
        let mut bytes = Vec::new();
        GzDecoder::new(file)
            .read_to_end(&mut bytes)
            .map_err(io::Error::other)?;
        let file = Compound::read_file(&bytes)?;
        let is_ours = file.get("DataVersion").and_then(Tag::as_int) == Some(self.version);
        is_ours.then_some(Some(file)).ok_or(ColumnError::Version)
    }
}

fn spot(file: &Compound) -> Option<Spot> {
    /// Beyond that the game takes nobody.
    const EDGE: f64 = 29_999_984.0;
    let is_here = file.get("Dimension")?.as_text() == Some(OVERWORLD);
    let [x, y, z] = file.get("Pos")?.as_doubles()?;
    let is_inside = [x, y, z].iter().all(|at| at.abs() <= EDGE);
    let turned: Option<[f64; 2]> = file.get("Rotation").and_then(Tag::as_doubles);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "these are written with as few digits"
    )]
    let [yaw, pitch] = turned.unwrap_or_default().map(|angle| angle as f32);
    (is_here && is_inside).then_some(Spot {
        x,
        y,
        z,
        yaw,
        pitch,
        is_on_ground: false,
    })
}

/// The number that the file gives a slot, if it has it in its list.
fn number(slot: usize) -> Option<u8> {
    let number = match slot {
        slot if HANDS.contains(&slot) => slot - HANDS.start,
        slot if BAG.contains(&slot) => slot,
        _ => return None,
    };
    u8::try_from(number).ok()
}

/// Something in the list of what someone carries.
struct Listed<'a> {
    /// Its slot, unless that is taken.
    slot: Option<usize>,
    /// Nothing for what is not known.
    stack: Option<Stack>,
    written: &'a Compound,
}

fn listed<'a>(file: &'a Compound, catalog: &Catalog) -> Vec<Listed<'a>> {
    let mut taken = Vec::new();
    let mut all = Vec::new();
    for list in ["Inventory", ASIDE] {
        let list = file.get(list).and_then(Tag::as_list).unwrap_or_default();
        for written in list.iter().filter_map(Tag::as_compound) {
            let at = written.get("Slot").and_then(Tag::as_int);
            let is_its = |slot: &usize| number(*slot).map(i32::from) == at;
            let slot = HANDS.chain(BAG).find(is_its);
            let slot = slot.filter(|slot| !taken.contains(slot));
            taken.extend(slot);
            all.push(Listed {
                slot,
                stack: Stack::from_file(written, catalog),
                written,
            });
        }
    }
    all
}

fn put_items(file: &mut Compound, items: &Items, catalog: &Catalog) {
    let mut list = Vec::new();
    for slot in HANDS.chain(BAG) {
        if let (Some(stack), Some(number)) = (items.get(slot), number(slot)) {
            let mut item = stack.to_file(catalog);
            item.set("Slot", Tag::byte(number));
            list.push(item);
        }
    }
    let mut aside = Vec::new();
    for it in listed(file, catalog) {
        match it.slot {
            // The player has had it since, and it is where they put it.
            Some(_) if it.stack.is_some() => {}
            Some(slot) if items.get(slot).is_none() => list.push(it.written.clone()),
            _ => aside.push(it.written.clone()),
        }
    }
    file.set("Inventory", Tag::compounds(list));
    if aside.is_empty() {
        file.remove(ASIDE);
    } else {
        file.set(ASIDE, Tag::compounds(aside));
    }
    let worn = file.get("equipment").and_then(Tag::as_compound);
    let mut worn = worn.cloned().unwrap_or_default();
    for (name, slot) in WORN {
        let there = worn.get(name).and_then(Tag::as_compound);
        let is_unknown = there.is_some_and(|it| Stack::from_file(it, catalog).is_none());
        match items.get(slot) {
            Some(stack) => worn.set(name, Tag::Compound(stack.to_file(catalog))),
            None if is_unknown => {}
            None => worn.remove(name),
        }
    }
    file.set("equipment", Tag::Compound(worn));
}
