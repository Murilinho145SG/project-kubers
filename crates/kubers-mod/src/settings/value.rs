//! The values that settings take.

use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use serde::{Serialize, Serializer};
use serde_json::{Value as Json, json};

use super::MaterialSettings;
use crate::{Item, Tag};

macro_rules! choices {
    ($($(#[$about:meta])* $name:ident as $case:literal { $($(#[$choice_about:meta])* $choice:ident,)* })*) => {$(
        $(#[$about])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
        #[serde(rename_all = $case)]
        #[allow(missing_docs, reason = "most say it themselves")]
        pub enum $name {
            $($(#[$choice_about])* $choice,)*
        }
    )*};
}

choices! {
    /// What a block sounds like.
    BlockSound as "lowercase" { Glass, Grass, Gravel, Metal, Sand, Stone, Wood, Wool, }
    /// The game's kinds of tools.
    Tool as "lowercase" { Axe, Hoe, Pickaxe, Shovel, Sword, }
    /// What tools are made of, by what they can break.
    Tier as "lowercase" { Wood, Stone, Iron, Diamond, Netherite, }
    /// The pieces of armor.
    Armor as "lowercase" { Helmet, Chestplate, Leggings, Boots, }
    /// Which way a bar fills up.
    Fills as "lowercase" { Arrow, Right, Up, }
    /// The game's kinds of ground.
    Ground as "snake_case" { Stone, Deepslate, Netherrack, EndStone, }
    /// Those of the game that a creature can be built like.
    Body as "lowercase" {
        Player,
        Pig,
        Cow,
        Chicken,
        Spider,
        Creeper,
        /// One of the author's, made in Blockbench.
        Own,
    }
}

/// What tools and armor are made of.
#[derive(Debug, Clone)]
#[expect(missing_docs, reason = "most say it themselves")]
pub enum Material {
    Wood,
    Stone,
    Copper,
    Iron,
    Gold,
    Diamond,
    Netherite,
    /// One of the mod's own: see [`#[material]`](macro@crate::material).
    Own(MaterialSettings),
}

impl Material {
    /// What the game calls it.
    pub(super) fn id(&self) -> &str {
        match self {
            Self::Wood => "wooden",
            Self::Stone => "stone",
            Self::Copper => "copper",
            Self::Iron => "iron",
            Self::Gold => "gold",
            Self::Diamond => "diamond",
            Self::Netherite => "netherite",
            Self::Own(own) => own.about.0.get("id").and_then(Json::as_str).unwrap_or(""),
        }
    }
}

impl From<MaterialSettings> for Material {
    fn from(own: MaterialSettings) -> Self {
        Self::Own(own)
    }
}

/// A number that need not be whole.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(transparent)]
pub struct Number(f32);

impl From<f32> for Number {
    fn from(number: f32) -> Self {
        Self(number)
    }
}

impl From<i32> for Number {
    #[expect(clippy::cast_precision_loss, reason = "settings are small")]
    fn from(number: i32) -> Self {
        Self(number as f32)
    }
}

/// A part of a block, from one corner to the other, in sixteenths of the block:
/// `[4, 0, 4, 12, 2, 12]`.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(transparent)]
pub struct Cuboid([Number; 6]);

impl<T: Into<Number>> From<[T; 6]> for Cuboid {
    fn from(corners: [T; 6]) -> Self {
        Self(corners.map(Into::into))
    }
}

/// A color, as `0xE8871E`: two digits each for red, green and blue.
#[derive(Debug, Clone, Copy)]
pub struct Color(u32);

impl From<u32> for Color {
    fn from(color: u32) -> Self {
        Self(color)
    }
}

impl Serialize for Color {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.collect_str(&format_args!("#{:06x}", self.0))
    }
}

/// What players call something: the same everywhere, or by the game's language.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum Name {
    #[doc(hidden)]
    Everywhere(String),
    #[doc(hidden)]
    ByLanguage(BTreeMap<&'static str, &'static str>),
}

impl From<&str> for Name {
    fn from(name: &str) -> Self {
        Self::Everywhere(name.to_owned())
    }
}

impl From<String> for Name {
    fn from(name: String) -> Self {
        Self::Everywhere(name)
    }
}

impl<const MANY: usize> From<[(&'static str, &'static str); MANY]> for Name {
    fn from(names: [(&'static str, &'static str); MANY]) -> Self {
        Self::ByLanguage(names.into())
    }
}

/// An item, or any of those that a [`Tag`] has.
#[derive(Debug, Clone, Serialize)]
#[serde(transparent)]
pub struct Ingredient(String);

impl<T: Into<Item>> From<T> for Ingredient {
    fn from(item: T) -> Self {
        Self(item.into().id().to_owned())
    }
}

impl From<Tag> for Ingredient {
    fn from(tag: Tag) -> Self {
        Self(format!("#{tag}"))
    }
}

/// What a block or a creature leaves behind. An [`Item`] alone is one of it, every
/// time.
///
/// ```
/// use kubers_mod::prelude::*;
///
/// let some = Loot::of(items::EMERALD).count(1..=3).chance(0.1);
/// ```
#[derive(Debug, Clone, Serialize)]
#[serde(transparent)]
pub struct Loot(Json);

impl Loot {
    /// One of an item.
    #[must_use]
    pub fn of(item: impl Into<Item>) -> Self {
        Self(json!({ "item": item.into() }))
    }

    /// From so many to so many.
    #[must_use]
    pub fn count(mut self, count: RangeInclusive<u8>) -> Self {
        self.0["count"] = json!([count.start(), count.end()]);
        self
    }

    /// How likely it is, up to 1.
    #[must_use]
    pub fn chance(mut self, chance: f32) -> Self {
        self.0["chance"] = json!(chance);
        self
    }
}

impl<T: Into<Item>> From<T> for Loot {
    fn from(item: T) -> Self {
        Self::of(item)
    }
}
