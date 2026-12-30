//! So many of an item, as games are told of it and as the world's files keep it.
//!
//! What can be special about an item, such as its enchantments, is written one
//! way in packets and another way in files. The engine knows both for a few
//! kinds only. All others are kept as they came: those of a packet go into the
//! file, and those of a file to the game and back. So whichever way an item
//! goes, it loses nothing.

use std::sync::Arc;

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
/// The same, once somebody else has the item.
const OF_OTHER: &str = "kubers:of_other";
/// How many bytes may be special about an item. Books and full boxes take a few
/// thousand.
const MOST: usize = 32_768;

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
    /// Shared, for stacks are looked at far more often than changed.
    special: Arc<Special>,
}

impl Stack {
    /// Those with nothing special about them.
    pub(crate) fn plain(item: i32, count: i32) -> Self {
        Self {
            item,
            count,
            special: Arc::default(),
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

    /// About how many bytes are special about it.
    pub(crate) fn size(&self) -> usize {
        let added = self.special.added.iter();
        added.map(|(_, value)| value.len() + 1).sum::<usize>() + self.special.gone.len()
    }

    /// Whether it is what a game takes it for. That gives of special things only
    /// how many there are.
    pub(crate) fn is_as_told(&self, item: i32, count: i32, [added, gone]: [usize; 2]) -> bool {
        let special = &self.special;
        [self.item, self.count] == [item, count]
            && [special.added.len(), special.gone.len()] == [added, gone]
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
        let mut size = 0;
        for _ in 0..added {
            let kind = packet.var()?;
            // A game says how long each is, and is not told so itself.
            let length = usize::try_from(packet.var()?).map_err(|_| Malformed)?;
            special.added.push((kind, packet.raw(length)?.to_vec()));
            size += length;
            if size > MOST {
                return Err(Malformed);
            }
        }
        for _ in 0..gone {
            special.gone.push(packet.var()?);
        }
        special.sort();
        Ok(Some(Self {
            item,
            count,
            special: Arc::new(special),
        }))
    }

    /// The same for anybody but the one whose game told of them. Games close at
    /// what makes no sense to them, so others get only what is known to make some.
    /// The rest is kept with the item, for nobody to read.
    pub(crate) fn for_others(&self, catalog: &Catalog) -> Self {
        if self.size() == 0 {
            return self.clone();
        }
        let mut file = special_to_file(&self.special, catalog);
        if let Some(Tag::Compound(data)) = file.get(DATA)
            && let Some(unknown) = data.get(OF_GAME)
        {
            let mut data = data.clone();
            data.set(OF_OTHER, unknown.clone());
            data.remove(OF_GAME);
            file.set(DATA, Tag::Compound(data));
        }
        Self {
            special: Arc::new(special_from_file(&file, catalog)),
            ..*self
        }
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
            special: Arc::new(special),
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

/// The levels that an enchantment may have.
const LEVELS: std::ops::RangeInclusive<i32> = 0..=255;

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
    /// What is in a bottle, if that is one of the usual potions.
    Potion,
    /// How far a rocket flies, if it has no stars.
    Rocket,
}

impl Form {
    fn of(name: &str) -> Option<Self> {
        Some(match name.strip_prefix("minecraft:")? {
            "damage"
            | "max_damage"
            | "max_stack_size"
            | "ominous_bottle_amplifier"
            | "repair_cost" => Self::Number,
            "unbreakable" => Self::Mark,
            "custom_name" | "item_name" => Self::Words,
            "lore" => Self::Lines,
            "enchantments" | "stored_enchantments" => Self::Levels,
            "potion_contents" => Self::Potion,
            "fireworks" => Self::Rocket,
            _ => return None,
        })
    }

    fn to_game(self, file: &Tag, catalog: &Catalog) -> Option<Vec<u8>> {
        let mut value = Vec::new();
        match self {
            Self::Number => value.var(file.as_int().filter(|number| *number >= 0)?),
            Self::Mark => {}
            Self::Words => is_fine(file).then(|| file.put(&mut value))?,
            Self::Lines => {
                let lines = file.as_list()?;
                value.count(lines.len());
                for line in lines {
                    is_fine(line).then(|| line.put(&mut value))?;
                }
            }
            Self::Levels => {
                let levels: Vec<_> = file.as_compound()?.iter().collect();
                value.count(levels.len());
                for (name, level) in levels {
                    value.var(catalog.known("enchantment", name)?);
                    value.var(level.as_int().filter(|level| LEVELS.contains(level))?);
                }
            }
            Self::Potion => {
                let file = file.as_compound()?;
                let potion = catalog.known("potion", file.get("potion")?.as_text()?)?;
                value.flag(true);
                value.var(potion);
                // No color, no effects and no name of its own.
                value.raw(&[0; 3]);
                (file.len() == 1).then_some(())?;
            }
            Self::Rocket => {
                let file = file.as_compound()?;
                let far = file.get("flight_duration")?.as_int()?;
                value.var(u8::try_from(far).ok()?.into());
                value.count(0);
                (file.len() == 1).then_some(())?;
            }
        }
        Some(value)
    }

    fn to_file(self, value: &[u8], catalog: &Catalog) -> Option<Tag> {
        let mut value = Take(value);
        let file = match self {
            Self::Number => Tag::int(value.var().ok().filter(|number| *number >= 0)?),
            Self::Mark => Tag::Compound(Compound::default()),
            Self::Words => words(&mut value)?,
            Self::Lines => {
                let mut lines = Vec::new();
                for _ in 0..value.var().ok()? {
                    lines.push(words(&mut value)?);
                }
                Tag::list(lines)?
            }
            Self::Levels => {
                let mut levels = Compound::default();
                for _ in 0..value.var().ok()? {
                    let enchantment = catalog.name("enchantment", value.var().ok()?)?;
                    let level = value.var().ok().filter(|level| LEVELS.contains(level))?;
                    levels.set(enchantment, Tag::int(level));
                }
                Tag::Compound(levels)
            }
            Self::Potion => {
                let is_there = value.flag().ok()?;
                let potion = catalog.name("potion", value.var().ok()?)?;
                let mut file = Compound::default();
                file.set("potion", Tag::name(potion));
                let is_usual = value.raw(3).ok()? == [0; 3];
                (is_there && is_usual).then_some(Tag::Compound(file))?
            }
            Self::Rocket => {
                let far = value.var().ok()?;
                let mut file = Compound::default();
                file.set("flight_duration", Tag::byte(u8::try_from(far).ok()?));
                (value.var().ok()? == 0).then_some(Tag::Compound(file))?
            }
        };
        // What is left over would be lost.
        value.0.is_empty().then_some(file)
    }
}

fn words(value: &mut Take<'_>) -> Option<Tag> {
    Tag::take(value).ok().filter(is_fine)
}

/// Whether every game can read these words. There are more that games can, which
/// are kept like all else that is not understood.
fn is_fine(words: &Tag) -> bool {
    const STYLES: [&str; 5] = [
        "bold",
        "italic",
        "underlined",
        "strikethrough",
        "obfuscated",
    ];
    const COLORS: &str = "black dark_blue dark_green dark_aqua dark_red dark_purple gold gray \
                          dark_gray blue green aqua red light_purple yellow white";
    let Some(parts) = words.as_compound() else {
        return words.as_text().is_some();
    };
    let is_color = |color: &str| {
        let is_number = |it: &str| it.len() == 6 && it.bytes().all(|it| it.is_ascii_hexdigit());
        COLORS.split(' ').any(|known| known == color)
            || color.strip_prefix('#').is_some_and(is_number)
    };
    let is_known = |(name, value): (&str, &Tag)| match name {
        "text" => value.as_text().is_some(),
        "color" => value.as_text().is_some_and(is_color),
        "extra" => {
            let extra = value.as_list().unwrap_or_default();
            !extra.is_empty() && extra.iter().all(is_fine)
        }
        _ => STYLES.contains(&name) && value.as_int().is_some(),
    };
    parts.get("text").is_some() && parts.iter().all(is_known)
}
