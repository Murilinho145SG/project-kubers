//! So many of an item, as games are told of it and as the world's files keep it.
//!
//! What can be special about an item, such as its enchantments, is written one
//! way in packets and another way in files. The engine knows both for a few
//! kinds only. All others are kept as they came: those of a packet go into the
//! file, and those of a file to the game and back. So whichever way an item
//! goes, it loses nothing.

use crate::bytes::{Malformed, Put, Take};
use crate::catalog::Catalog;
use crate::nbt::{Compound, Tag};

const KINDS: &str = "data_component_type";
/// The kind that holds whatever anybody wants to put to an item.
const DATA: &str = "minecraft:custom_data";
/// What a file says and the engine does not understand, for the game to keep.
const OF_FILE: &str = "kubers:of_file";
/// What a game says and the engine does not understand, for the file to keep.
const OF_GAME: &str = "kubers:of_game";

/// What is special about an item, by the numbers of the kinds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Special {
    added: Vec<(i32, Vec<u8>)>,
    /// What such items usually have, and these do not.
    gone: Vec<i32>,
}

impl Special {
    /// However they came, the same items are to be the same.
    fn sort(&mut self) {
        self.added.sort_unstable();
        self.gone.sort_unstable();
    }
}

/// So many of an item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Stack {
    pub(crate) item: i32,
    pub(crate) count: i32,
    special: Special,
}

impl Stack {
    /// Those with nothing special about them.
    pub(crate) fn plain(item: i32, count: i32) -> Self {
        Self {
            item,
            count,
            special: Special::default(),
        }
    }

    /// Whether they can lie in one slot.
    pub(crate) fn is_like(&self, other: &Self) -> bool {
        self.item == other.item && self.special == other.special
    }

    /// The same, but so many.
    pub(crate) fn of(&self, count: i32) -> Self {
        Self {
            count,
            ..self.clone()
        }
    }

    /// Reads what a game says that is in a slot.
    pub(crate) fn read(packet: &mut Take<'_>) -> Result<Option<Self>, Malformed> {
        let count = packet.var()?;
        if count <= 0 {
            return Ok(None);
        }
        let item = packet.var()?;
        let (added, gone) = (packet.var()?, packet.var()?);
        let mut special = Special::default();
        for _ in 0..added {
            let kind = packet.var()?;
            // A game says how long each is, and is not told so itself.
            let length = usize::try_from(packet.var()?).map_err(|_| Malformed)?;
            special.added.push((kind, packet.raw(length)?.to_vec()));
        }
        for _ in 0..gone {
            special.gone.push(packet.var()?);
        }
        special.sort();
        Ok(Some(Self {
            item,
            count,
            special,
        }))
    }

    /// Reads one from a file, unless there is no such item, as when it is of a
    /// mod that is not there.
    pub(crate) fn from_file(file: &Compound, catalog: &Catalog) -> Option<Self> {
        let item = catalog.known("item", file.get("id")?.as_text()?)?;
        let count = file.get("count").and_then(Tag::as_int).unwrap_or(1);
        let empty = Compound::default();
        let special = file.get("components").and_then(Tag::as_compound);
        let special = special_from_file(special.unwrap_or(&empty), catalog);
        (count > 0).then_some(Self {
            item,
            count,
            special,
        })
    }

    pub(crate) fn to_file(&self, catalog: &Catalog) -> Compound {
        let mut file = Compound::default();
        file.set("id", Tag::name(catalog.item(self.item).unwrap_or_default()));
        file.set("count", Tag::int(self.count));
        let special = special_to_file(&self.special, catalog);
        if !special.is_empty() {
            file.set("components", Tag::Compound(special));
        }
        file
    }
}

/// Tells a game what is in a slot.
pub(crate) fn put_stack(packet: &mut Vec<u8>, stack: Option<&Stack>) {
    let Some(stack) = stack else {
        packet.var(0);
        return;
    };
    packet.var(stack.count);
    packet.var(stack.item);
    packet.count(stack.special.added.len());
    packet.count(stack.special.gone.len());
    for (kind, value) in &stack.special.added {
        packet.var(*kind);
        packet.raw(value);
    }
    for kind in &stack.special.gone {
        packet.var(*kind);
    }
}

fn special_from_file(file: &Compound, catalog: &Catalog) -> Special {
    let mut special = Special::default();
    let mut unknown = Compound::default();
    let mut data = Compound::default();
    for (name, value) in file.iter() {
        if let Some(gone) = name.strip_prefix('!') {
            special.gone.extend(catalog.known(KINDS, gone));
        } else if let (DATA, Tag::Compound(all)) = (name, value) {
            data = all.clone();
        } else if let Some(kind) = catalog.known(KINDS, name)
            && let Some(value) = Form::of(name).and_then(|form| form.to_game(value, catalog))
        {
            special.added.push((kind, value));
        } else {
            unknown.set(name, value.clone());
        }
    }
    if let Some(of_game) = data.get(OF_GAME).and_then(Tag::as_compound) {
        let of_game = of_game.iter();
        special.added.extend(of_game.filter_map(|(name, value)| {
            Some((catalog.known(KINDS, name)?, value.as_bytes()?.to_vec()))
        }));
        data.remove(OF_GAME);
    }
    if !unknown.is_empty() {
        data.set(OF_FILE, Tag::Compound(unknown));
    }
    if let Some(kind) = catalog.known(KINDS, DATA).filter(|_| !data.is_empty()) {
        let mut value = Vec::new();
        Tag::Compound(data).put(&mut value);
        special.added.push((kind, value));
    }
    special.sort();
    special
}

fn special_to_file(special: &Special, catalog: &Catalog) -> Compound {
    let mut file = Compound::default();
    let mut unknown = Compound::default();
    let mut data = Compound::default();
    for (kind, value) in &special.added {
        // A game that names a kind which there is not has made it up.
        let Some(name) = catalog.name(KINDS, *kind) else {
            continue;
        };
        if name == DATA {
            if let Ok(Tag::Compound(all)) = Tag::take(&mut Take(value)) {
                data = all;
            }
        } else if let Some(value) = Form::of(name).and_then(|form| form.to_file(value, catalog)) {
            file.set(name, value);
        } else {
            unknown.set(name, Tag::bytes(value));
        }
    }
    if let Some(of_file) = data.get(OF_FILE).and_then(Tag::as_compound) {
        for (name, value) in of_file.iter() {
            file.set(name, value.clone());
        }
        data.remove(OF_FILE);
    }
    if !unknown.is_empty() {
        data.set(OF_GAME, Tag::Compound(unknown));
    }
    if !data.is_empty() {
        file.set(DATA, Tag::Compound(data));
    }
    for kind in &special.gone {
        if let Some(name) = catalog.name(KINDS, *kind) {
            file.set(&format!("!{name}"), Tag::Compound(Compound::default()));
        }
    }
    file
}

/// How a kind that the engine understands is written.
#[derive(Clone, Copy)]
enum Form {
    Number,
    /// It is there or not.
    Mark,
    Words,
    Lines,
    /// Enchantments with their levels.
    Levels,
}

impl Form {
    fn of(name: &str) -> Option<Self> {
        Some(match name.strip_prefix("minecraft:")? {
            "damage" | "max_damage" | "max_stack_size" | "repair_cost" => Self::Number,
            "unbreakable" => Self::Mark,
            "custom_name" | "item_name" => Self::Words,
            "lore" => Self::Lines,
            "enchantments" | "stored_enchantments" => Self::Levels,
            _ => return None,
        })
    }

    fn to_game(self, file: &Tag, catalog: &Catalog) -> Option<Vec<u8>> {
        let mut value = Vec::new();
        match self {
            Self::Number => value.var(file.as_int()?),
            Self::Mark => {}
            Self::Words => file.put(&mut value),
            Self::Lines => {
                let lines = file.as_list()?;
                value.count(lines.len());
                for line in lines {
                    line.put(&mut value);
                }
            }
            Self::Levels => {
                let levels: Vec<_> = file.as_compound()?.iter().collect();
                value.count(levels.len());
                for (name, level) in levels {
                    value.var(catalog.known("enchantment", name)?);
                    value.var(level.as_int()?);
                }
            }
        }
        Some(value)
    }

    fn to_file(self, value: &[u8], catalog: &Catalog) -> Option<Tag> {
        let mut value = Take(value);
        let file = match self {
            Self::Number => Tag::int(value.var().ok()?),
            Self::Mark => Tag::Compound(Compound::default()),
            Self::Words => Tag::take(&mut value).ok()?,
            Self::Lines => {
                let mut lines = Vec::new();
                for _ in 0..value.var().ok()? {
                    lines.push(Tag::take(&mut value).ok()?);
                }
                Tag::list(lines)?
            }
            Self::Levels => {
                let mut levels = Compound::default();
                for _ in 0..value.var().ok()? {
                    let enchantment = catalog.name("enchantment", value.var().ok()?)?;
                    levels.set(enchantment, Tag::int(value.var().ok()?));
                }
                Tag::Compound(levels)
            }
        };
        // What is left over would be lost.
        value.0.is_empty().then_some(file)
    }
}
