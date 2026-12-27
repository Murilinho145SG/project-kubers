//! What can stand in the brackets of `#[block(...)]` and the others. Each setting
//! is a method here: `hardness = 2` calls `hardness(2)`, `front` calls `front()`,
//! and `food(hunger = 5)` calls `food` with a function that calls `hunger(5)`.

mod part;
mod value;

use std::ops::RangeInclusive;

use serde::Serialize;
use serde_json::{Map, Value as Json, json};

use crate::{Biome, Item, MobKind};

pub use part::{
    BarSettings, ButtonSettings, EnergySettings, LabelSettings, LookSettings, ScreenSettings,
    SlotSettings, TankSettings,
};
pub use value::{
    Armor, BlockSound, Body, Color, Cuboid, Fills, Ground, Ingredient, Loot, Material, Name,
    Number, Tier, Tool,
};

/// Something being described, the way `kubers build` writes it down.
#[derive(Debug, Clone, Default)]
pub(crate) struct About(pub(crate) Map<String, Json>);

impl About {
    /// # Panics
    ///
    /// Panics when the value is none that JSON has, which no setting takes.
    pub(crate) fn set(&mut self, key: &str, value: impl Serialize) {
        let value = serde_json::to_value(value).expect("settings are plain values");
        self.0.insert(key.to_owned(), value);
    }

    /// Adds something of a name to one of its parts.
    pub(crate) fn add(&mut self, part: &str, name: &str, about: Self) {
        let part = self.0.entry(part).or_insert_with(|| json!({}));
        if let Some(part) = part.as_object_mut() {
            part.insert(name.to_owned(), Json::Object(about.0));
        }
    }

    pub(crate) fn has(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }
}

/// Has a method for each setting. `into` is for those that take several kinds of
/// values, and without a value it is enough that the setting is there.
macro_rules! settings {
    ($($(#[$about:meta])* $name:ident $([$($field:ident: $field_of:ty),*])? {
        $($(#[$setting_about:meta])* $setting:ident $(($($of:tt)*))?;)*
    })*) => {$(
        $(#[$about])*
        #[derive(Debug, Clone, Default)]
        pub struct $name {
            pub(crate) about: $crate::settings::About,
            $($(pub(crate) $field: $field_of,)*)?
        }

        #[expect(clippy::return_self_not_must_use, reason = "macros call them")]
        impl $name {
            $($crate::settings::settings!(@ $(#[$setting_about])* $setting $(($($of)*))?);)*
        }
    )*};
    (@ $(#[$about:meta])* $setting:ident) => {
        $(#[$about])*
        pub fn $setting(mut self) -> Self {
            self.about.set(stringify!($setting), true);
            self
        }
    };
    (@ $(#[$about:meta])* $setting:ident(into $of:ty)) => {
        $(#[$about])*
        pub fn $setting(mut self, it: impl Into<$of>) -> Self {
            self.about.set(stringify!($setting), it.into());
            self
        }
    };
    (@ $(#[$about:meta])* $setting:ident($of:ty)) => {
        $(#[$about])*
        pub fn $setting(mut self, it: $of) -> Self {
            self.about.set(stringify!($setting), it);
            self
        }
    };
}

pub(crate) use settings;

settings! {
    /// `#[kubers_mod::main(...)]`.
    ModSettings {
        /// What players call the mod, if not what Cargo does.
        name(&str);
        /// What it is about, if not what `Cargo.toml` says.
        description(&str);
    }
    /// `#[block(...)]`.
    BlockSettings [screen: Option<ScreenSettings>] {
        /// What players call it: a text, or one for each language.
        name(into Name);
        /// How long it takes to break: stone has 1.5, as those have that do not
        /// say it.
        hardness(into Number);
        /// The light it gives, from 0 to 15.
        light(u8);
        /// What it sounds like, if not like stone.
        sound(BlockSound);
        /// It has a front, which turns to who places it.
        front;
        /// What breaks it faster.
        tool(Tool);
        /// The least that the tool has to be made of for the block to drop
        /// anything.
        tier(Tier);
        /// What it leaves when it is broken, if not itself.
        drops(Vec<Loot>);
        /// What it is made up of when it is no whole cube: each from one corner to
        /// the other, in sixteenths.
        boxes(Vec<Cuboid>);
        /// Whether players and all else bump into it.
        solid(bool);
        /// What is behind it shows through its picture, as with glass.
        clear;
    }
    /// `#[item(...)]`.
    ItemSettings {
        /// What players call it: a text, or one for each language.
        name(into Name);
        /// How many fit in one slot, from 1 to 99.
        stack(u8);
        /// It tells the mod when players use it, though it is a tool.
        usable;
        /// It glints like something enchanted.
        glint;
        /// What is written below its name.
        tooltip(into Name);
        /// How often it can be used up a little before it breaks.
        durability(u16);
        /// What kind of tool it is, which needs a `material` too.
        tool(Tool);
        /// What piece of armor it is, which needs a `material` too.
        armor(Armor);
        /// How much a tool hurts, if not as much as others of its kind, in half
        /// hearts.
        damage(into Number);
        /// How often in a second it does so with all its might.
        attacks(into Number);
    }
    /// `food(...)` of an item.
    FoodSettings {
        /// In half drumsticks: bread has 5.
        hunger(u8);
        /// How long that lasts, in the same measure: bread has 6.
        saturation(into Number);
        /// It can be eaten without being hungry.
        always;
    }
    /// `#[mob(...)]`.
    MobSettings {
        /// What players call it: a text, or one for each language.
        name(into Name);
        /// Which of the game's creatures it is built like, or `Own` for a body
        /// made in Blockbench.
        body(Body);
        /// In half hearts: a zombie has 20.
        health(into Number);
        /// What its blows do, in half hearts. Without, it never fights.
        damage(into Number);
        /// How fast it walks: a zombie has 0.23.
        speed(into Number);
        /// How large it is, beside those of the game with the same body.
        size(into Number);
        /// What players learn from killing it.
        experience(u16);
        /// The item that animals follow, and have young from.
        food(into Item);
        /// What it leaves when it dies.
        drops(Vec<Loot>);
        /// The creature it sounds like, if not the one with the same body.
        sounds(into MobKind);
    }
    /// `found(...)` of a block: where it lies in the ground of new parts of the
    /// world.
    OreSettings {
        /// How many veins there are in each piece of the world, 16 blocks wide.
        veins(u8);
        /// How many blocks a vein has at most: iron has 9.
        size(u8);
        /// Where in the world, if not everywhere there is such ground.
        biomes(into Biome);
    }
    /// `found(...)` of a creature: where the game brings it by itself.
    SpawnSettings {
        /// Where in the world, if not in all of the overworld.
        biomes(into Biome);
        /// How often, beside the others there: zombies have 95, cows 8.
        often(u16);
    }
    /// `#[fluid(...)]`.
    FluidSettings {
        /// What players call it: a text, or one for each language.
        name(into Name);
        /// The light it gives, from 0 to 15.
        light(u8);
        /// It flows like lava, and not like water.
        thick;
        /// What its picture is colored with, if it is not to be as it is.
        color(into Color);
    }
    /// `armor(...)` of a material, in half shields.
    ArmorSettings {
        /// How well a helmet protects.
        helmet(u8);
        /// How well a chestplate protects.
        chestplate(u8);
        /// How well leggings protect.
        leggings(u8);
        /// How well boots protect.
        boots(u8);
        /// How long it lasts: iron has 15, diamond 33.
        lasts(u8);
        /// Against heavy blows: diamond has 2.
        toughness(into Number);
        /// How much of a push it takes away, up to 1: netherite has 0.1.
        steadiness(into Number);
    }
}

#[expect(
    clippy::return_self_not_must_use,
    clippy::must_use_candidate,
    reason = "macros call them"
)]
impl BlockSettings {
    /// Has `tick` called every so many ticks, of which a second has 20.
    pub fn ticks(mut self, every: u32) -> Self {
        self.about.set("ticks", every.max(1));
        self
    }

    /// Where it lies in the ground.
    pub fn found(mut self, about: impl FnOnce(OreSettings) -> OreSettings) -> Self {
        self.about
            .set("found", about(OreSettings::default()).about.0);
        self
    }
}

#[expect(
    clippy::return_self_not_must_use,
    clippy::must_use_candidate,
    reason = "macros call them"
)]
impl OreSettings {
    /// What it takes the place of.
    pub fn ground(mut self, grounds: impl IntoIterator<Item = Ground>) -> Self {
        let grounds: Vec<_> = grounds.into_iter().collect();
        self.about.set("in", grounds);
        self
    }

    /// From how far down to how far up.
    pub fn heights(mut self, heights: RangeInclusive<i16>) -> Self {
        self.about.set("heights", [heights.start(), heights.end()]);
        self
    }
}

#[expect(clippy::return_self_not_must_use, reason = "macros call them")]
impl ItemSettings {
    /// What comes of eating it.
    pub fn food(mut self, about: impl FnOnce(FoodSettings) -> FoodSettings) -> Self {
        self.about
            .set("food", about(FoodSettings::default()).about.0);
        self
    }

    /// What a tool or armor is made of.
    pub fn material(mut self, material: impl Into<Material>) -> Self {
        let material = material.into();
        self.about.set("material", material.id());
        if let Material::Own(own) = material {
            // Goes to where the materials are when the item is added.
            self.about.set(OWN_MATERIAL, own.about.0);
        }
        self
    }
}

/// Where an item has its material until it is added.
pub(crate) const OWN_MATERIAL: &str = "own material";

#[expect(
    clippy::return_self_not_must_use,
    clippy::must_use_candidate,
    reason = "macros call them"
)]
impl MobSettings {
    /// It goes for players, and comes when it is dark.
    pub fn monster(mut self) -> Self {
        self.about.set("kind", "monster");
        self
    }

    /// It comes on grass, and stays.
    pub fn animal(mut self) -> Self {
        self.about.set("kind", "animal");
        self
    }

    /// How wide and high a body of its own is, in blocks.
    pub fn room(mut self, room: (f32, f32)) -> Self {
        self.about.set("box", room);
        self
    }

    /// Where the game brings it by itself.
    pub fn found(mut self, about: impl FnOnce(SpawnSettings) -> SpawnSettings) -> Self {
        self.about
            .set("found", about(SpawnSettings::default()).about.0);
        self
    }
}

#[expect(
    clippy::return_self_not_must_use,
    clippy::must_use_candidate,
    reason = "macros call them"
)]
impl SpawnSettings {
    /// How many come together.
    pub fn group(mut self, group: RangeInclusive<u8>) -> Self {
        self.about.set("group", [group.start(), group.end()]);
        self
    }
}

settings! {
    /// `#[material(...)]`: what tools and armor are made of.
    MaterialSettings {
        /// How often a tool can be used: iron has 250.
        durability(u16);
        /// What it can break: the same as tools of that.
        level(Tier);
        /// How fast it breaks what it is for: iron has 6.
        speed(into Number);
        /// What it adds to the damage of all its tools, in half hearts: iron has
        /// 2.
        damage(into Number);
        /// How good the enchantments are that it gets: iron has 14.
        enchanting(u8);
        /// The item that mends it on an anvil.
        repair(into Item);
    }
}

#[expect(
    clippy::return_self_not_must_use,
    clippy::must_use_candidate,
    reason = "macros call them"
)]
impl MaterialSettings {
    #[doc(hidden)]
    pub fn new(id: &'static str) -> Self {
        let mut new = Self::default();
        new.about.set("id", id);
        new
    }

    /// How well armor of it protects.
    pub fn armor(mut self, about: impl FnOnce(ArmorSettings) -> ArmorSettings) -> Self {
        self.about
            .set("armor", about(ArmorSettings::default()).about.0);
        self
    }
}

impl ModSettings {
    #[doc(hidden)]
    #[must_use]
    pub fn new(id: &str, name: &str, version: &str, description: &str) -> Self {
        let mut new = Self::default().name(name).description(description);
        new.about.set("id", id);
        new.about.set("version", version);
        new
    }
}
