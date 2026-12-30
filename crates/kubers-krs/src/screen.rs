//! What blocks hold, and the screens that show it. Authors say where things are;
//! the size of the screen and all else is worked out here.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::data::ingredient;
use crate::fluids::Tank;
use crate::manifest::{Manifest, Name, check_languages, is_id};

pub(crate) mod plain;
mod written;

pub(crate) use written::storage;

/// The game's own screens are as wide.
const WIDTH: u16 = 176;
/// As far as a picture of the game's size goes.
const LARGEST: u16 = 256;
/// A slot with its edge.
const SLOT: u16 = 18;
/// What the player carries, with the bar at its end and the edge below.
const INVENTORY: u16 = 83;
/// Between what a screen shows and the player's slots, for the name of those.
const ABOVE_INVENTORY: u16 = 13;
const EDGE: u16 = 8;

/// Slots of a block that are for the same.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Slots {
    /// Where the first one is on the screen.
    #[serde(default = "first_place")]
    at: [u16; 2],
    /// How many there are, across and down.
    #[serde(default = "one_by_one")]
    size: [u16; 2],
    #[serde(default)]
    kind: SlotKind,
    /// What goes in, if not everything.
    takes: Option<Vec<String>>,
}

/// Who may do what with slots.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum SlotKind {
    /// Players and pipes put in and take out.
    #[default]
    Storage,
    /// Pipes only put in.
    Input,
    /// Players and pipes only take out.
    Output,
    /// Pipes stay out.
    Private,
}

impl SlotKind {
    /// What kubers' part in the game calls it.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Storage => "storage",
            Self::Input => "input",
            Self::Output => "output",
            Self::Private => "private",
        }
    }
}

fn first_place() -> [u16; 2] {
    // Where a chest's are.
    [EDGE, SLOT]
}

fn one_by_one() -> [u16; 2] {
    [1, 1]
}

/// The energy of a block, in the unit that the mods of `NeoForge` share.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Energy {
    holds: u32,
    /// How much cables may bring in a tick, if not as much as fits.
    takes: Option<u32>,
    /// How much it gives to all around it in a tick.
    #[serde(default)]
    gives: u32,
}

/// What players see when they open something.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Screen {
    /// What is written on top. A block's screen has the name of the block.
    title: Option<Name>,
    /// Whether it shows what the player carries.
    inventory: Option<bool>,
    width: Option<u16>,
    height: Option<u16>,
    #[serde(default)]
    bars: BTreeMap<String, Bar>,
    #[serde(default)]
    buttons: BTreeMap<String, Button>,
    #[serde(default)]
    texts: BTreeMap<String, Text>,
}

/// Something that fills up.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Bar {
    at: [u16; 2],
    size: Option<[u16; 2]>,
    #[serde(default)]
    fills: Fills,
    color: Option<Color>,
    shows: Option<Shows>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Fills {
    #[default]
    Arrow,
    Right,
    Up,
}

/// What a bar shows by itself.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Shows {
    Energy,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Button {
    at: [u16; 2],
    size: Option<[u16; 2]>,
    name: Name,
    /// What is drawn on it in place of the name.
    item: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Text {
    at: [u16; 2],
    color: Option<Color>,
    /// What it says until the mod writes something else.
    says: Option<Name>,
}

/// Such as `#ff8800`.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(try_from = "String")]
pub(crate) struct Color(u32);

impl TryFrom<String> for Color {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        let digits = text.strip_prefix('#').filter(|digits| digits.len() == 6);
        digits
            .and_then(|digits| u32::from_str_radix(digits, 16).ok())
            .map(Self)
            .ok_or_else(|| format!("\"{text}\" is no color; one looks like \"#ff8800\""))
    }
}

impl Color {
    pub(crate) const WHITE: Self = Self(0x00FF_FFFF);

    /// What the game wants: with how solid it is in front, and as Java writes
    /// numbers.
    pub(crate) fn number(self) -> i32 {
        (0xFF00_0000 | self.0).cast_signed()
    }
}

/// A place on the screen with its size.
#[derive(Clone, Copy)]
pub(crate) struct Area {
    pub(crate) at: [u16; 2],
    pub(crate) size: [u16; 2],
}

impl Area {
    fn right(self) -> u32 {
        u32::from(self.at[0]) + u32::from(self.size[0])
    }

    fn bottom(self) -> u32 {
        u32::from(self.at[1]) + u32::from(self.size[1])
    }

    fn overlaps(self, other: Self) -> bool {
        u32::from(self.at[0]) < other.right()
            && u32::from(other.at[0]) < self.right()
            && u32::from(self.at[1]) < other.bottom()
            && u32::from(other.at[1]) < self.bottom()
    }
}

impl Slots {
    fn count(&self) -> u16 {
        self.size[0].saturating_mul(self.size[1])
    }

    fn area(&self) -> Area {
        Area {
            at: self.at,
            size: self.size.map(|slots| slots.saturating_mul(SLOT)),
        }
    }
}

impl Bar {
    fn area(&self) -> Area {
        let usual = match self.fills {
            Fills::Arrow => [24, 15],
            Fills::Right => [54, 8],
            Fills::Up => [10, 54],
        };
        Area {
            at: self.at,
            size: self.size.unwrap_or(usual),
        }
    }

    fn color(&self) -> Color {
        let usual = match (self.shows, self.fills) {
            (Some(Shows::Energy), _) => 0x00C0_281E,
            (None, Fills::Arrow) => 0x00FF_FFFF,
            (None, _) => 0x003F_A03F,
        };
        self.color.unwrap_or(Color(usual))
    }
}

impl Button {
    fn area(&self) -> Area {
        let usual = if self.item.is_some() { 20 } else { 60 };
        Area {
            at: self.at,
            size: self.size.unwrap_or([usual, 20]),
        }
    }
}

impl Text {
    fn area(&self) -> Area {
        // How long it is depends on what it says.
        Area {
            at: self.at,
            size: [1, 9],
        }
    }
}

/// A block's part in this, or a screen that belongs to none.
#[derive(Clone, Copy)]
pub(crate) struct Shown<'a> {
    id: &'a str,
    slots: &'a BTreeMap<String, Slots>,
    tanks: &'a BTreeMap<String, Tank>,
    energy: Option<&'a Energy>,
    screen: &'a Screen,
}

/// All the screens of a mod, by the ids of their blocks or their own.
pub(crate) fn all(manifest: &Manifest) -> impl Iterator<Item = Shown<'_>> {
    static NO_SLOTS: BTreeMap<String, Slots> = BTreeMap::new();
    static NO_TANKS: BTreeMap<String, Tank> = BTreeMap::new();
    static PLAIN: Screen = Screen {
        title: None,
        inventory: None,
        width: None,
        height: None,
        bars: BTreeMap::new(),
        buttons: BTreeMap::new(),
        texts: BTreeMap::new(),
    };
    let blocks = manifest.blocks.iter().filter_map(|(id, block)| {
        let has_one = block.screen.is_some() || !block.slots.is_empty() || !block.tanks.is_empty();
        has_one.then(|| Shown {
            id,
            slots: &block.slots,
            tanks: &block.tanks,
            energy: block.energy.as_ref(),
            screen: block.screen.as_ref().unwrap_or(&PLAIN),
        })
    });
    let own = manifest.screens.iter().map(|(id, screen)| Shown {
        id,
        slots: &NO_SLOTS,
        tanks: &NO_TANKS,
        energy: None,
        screen,
    });
    blocks.chain(own)
}

/// Finds what is wrong with any of it.
pub(crate) fn check(manifest: &Manifest) -> Result<(), String> {
    for (id, block) in &manifest.blocks {
        for (name, slots) in &block.slots {
            slots
                .check(manifest, name)
                .map_err(|error| format!("the slots \"{name}\" of \"{id}\": {error}"))?;
        }
        if block.energy.as_ref().is_some_and(|energy| {
            energy.holds == 0
                || [energy.holds, energy.takes.unwrap_or(0), energy.gives]
                    .iter()
                    .any(|number| i32::try_from(*number).is_err())
        }) {
            return Err(format!("the energy of \"{id}\" makes no sense"));
        }
        if block
            .screen
            .as_ref()
            .is_some_and(|screen| screen.title.is_some())
        {
            return Err(format!(
                "the screen of \"{id}\" has the name of the block, and no title of its own"
            ));
        }
    }
    for (id, screen) in &manifest.screens {
        if !is_id(id) || manifest.blocks.contains_key(id) {
            return Err(format!("a screen cannot be called \"{id}\""));
        }
        if screen.title.is_none() {
            return Err(format!("the screen \"{id}\" has no title"));
        }
    }
    all(manifest).try_for_each(|shown| {
        shown
            .check(manifest)
            .map_err(|error| format!("the screen of \"{}\": {error}", shown.id))
    })
}

impl Slots {
    fn check(&self, manifest: &Manifest, name: &str) -> Result<(), String> {
        if !is_id(name) {
            return Err("that cannot be their name".to_owned());
        }
        if self.size.contains(&0) || self.count() > 162 {
            return Err("there are from 1 to 162".to_owned());
        }
        let takes = self.takes.iter().flatten();
        takes
            .map(|name| ingredient(manifest, name))
            .try_for_each(|name| name.map(drop))
    }
}

impl<'a> Shown<'a> {
    fn check(self, manifest: &Manifest) -> Result<(), String> {
        let Screen {
            bars,
            buttons,
            texts,
            ..
        } = self.screen;
        let names = bars.keys().chain(buttons.keys()).chain(texts.keys());
        if let Some(name) = names.into_iter().find(|name| !is_id(name)) {
            return Err(format!("nothing on it can be called \"{name}\""));
        }
        self.names()
            .try_for_each(|(_, name)| check_languages(Some(name)))?;
        if self.energy.is_none() && bars.values().any(|bar| bar.shows.is_some()) {
            return Err("it shows energy, but the block has none".to_owned());
        }
        for item in buttons.values().filter_map(|button| button.item.as_ref()) {
            manifest.full_name(item)?;
        }
        let slots: Vec<_> = self.slots.iter().collect();
        for (index, (name, one)) in slots.iter().enumerate() {
            let over = slots[..index]
                .iter()
                .find(|(_, other)| one.area().overlaps(other.area()));
            if let Some((other, _)) = over {
                return Err(format!(
                    "the slots \"{name}\" are over \"{other}\"; at = (x, y) puts them elsewhere"
                ));
            }
        }
        let (width, height) = (self.width(), self.height());
        if !(WIDTH..=LARGEST).contains(&width) || height > LARGEST {
            return Err(format!(
                "it is {WIDTH} to {LARGEST} pixels wide, and at most {LARGEST} high"
            ));
        }
        let is_out = |area: &Area| {
            area.right() > width.into() || area.bottom() > self.inventory().unwrap_or(height).into()
        };
        if self.areas().any(|area| is_out(&area)) {
            return Err("something on it is outside of it".to_owned());
        }
        Ok(())
    }

    fn areas(self) -> impl Iterator<Item = Area> {
        let slots = self.slots.values().map(Slots::area);
        let bars = self.screen.bars.values().map(Bar::area);
        let buttons = self.screen.buttons.values().map(Button::area);
        let texts = self.screen.texts.values().map(Text::area);
        let tanks = self.tanks.values().map(Tank::area);
        slots.chain(tanks).chain(bars).chain(buttons).chain(texts)
    }

    fn width(self) -> u16 {
        self.screen.width.unwrap_or(WIDTH)
    }

    /// How far down everything goes that is not the player's.
    fn content(self) -> u16 {
        let lowest = self.areas().map(Area::bottom).max().unwrap_or(0);
        u16::try_from(lowest).unwrap_or(u16::MAX).max(2 * SLOT)
    }

    fn height(self) -> u16 {
        let needed = if self.has_inventory() {
            self.content().saturating_add(ABOVE_INVENTORY + INVENTORY)
        } else {
            self.content().saturating_add(EDGE)
        };
        self.screen.height.unwrap_or(needed).max(needed)
    }

    fn has_inventory(self) -> bool {
        self.screen
            .inventory
            .unwrap_or(!self.slots.is_empty() || !self.tanks.is_empty())
    }

    /// How far down the player's slots are.
    fn inventory(self) -> Option<u16> {
        self.has_inventory().then(|| self.height() - INVENTORY)
    }

    /// What players read on it, by what the game calls it.
    pub(crate) fn names(self) -> impl Iterator<Item = (String, &'a Name)> {
        let id = self.id;
        let title = self
            .screen
            .title
            .iter()
            .map(move |name| (id.to_owned(), name));
        let buttons = self.screen.buttons.iter();
        let buttons =
            buttons.map(move |(button, about)| (format!("{id}.button.{button}"), &about.name));
        let texts = self.screen.texts.iter().filter_map(move |(text, about)| {
            let says = about.says.as_ref()?;
            Some((format!("{id}.text.{text}"), says))
        });
        title.chain(buttons).chain(texts)
    }
}
