//! What the game calls things.

use std::borrow::Cow;
use std::fmt;

use serde::{Deserialize, Serialize};

macro_rules! name {
    ($(#[$about:meta])* $name:ident) => {
        $(#[$about])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(Cow<'static, str>);

        impl $name {
            /// The one of that name. Whether there is one shows when it is used.
            #[must_use]
            pub const fn named(id: &'static str) -> Self {
                Self(Cow::Borrowed(id))
            }

            /// Its whole name.
            #[must_use]
            pub fn id(&self) -> &str {
                &self.0
            }
        }

        impl From<String> for $name {
            fn from(id: String) -> Self {
                Self(Cow::Owned(id))
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(&self.0)
            }
        }
    };
}

name! {
    /// A kind of block, by its name, such as `minecraft:stone`. Those of the mod
    /// itself come from [`names!`](crate::names).
    Block
}

name! {
    /// A kind of item, by its name, such as `minecraft:stick`. Those of the mod
    /// itself come from [`names!`](crate::names).
    Item
}

name! {
    /// One of the looks of a block that has several, such as `lit`. Those in
    /// `mod.toml` come from [`names!`](crate::names): `blocks::lamp::LIT`.
    Look
}

name! {
    /// Slots of a block that are for the same, such as `ore`. Those in
    /// `mod.toml` come from [`names!`](crate::names): `blocks::crusher::slots::ORE`.
    Slots
}

name! {
    /// A bar on a screen, such as `progress`. Those in `mod.toml` come from
    /// [`names!`](crate::names): `blocks::crusher::bars::PROGRESS`.
    Bar
}

name! {
    /// A text on a screen, such as `status`. Those in `mod.toml` come from
    /// [`names!`](crate::names): `blocks::crusher::texts::STATUS`.
    Text
}

name! {
    /// A button, by its whole name with that of its screen, such as
    /// `ores:crusher/start`. Those in `mod.toml` come from
    /// [`names!`](crate::names): `blocks::crusher::buttons::START`.
    Button
}

name! {
    /// A screen that belongs to no block, such as `shop`. Those in `mod.toml`
    /// come from [`names!`](crate::names): `screens::SHOP`.
    Screen
}

name! {
    /// A kind of creature, by its name, such as `minecraft:pig`. Those of the mod
    /// itself come from [`names!`](crate::names): `mobs::IMP`.
    MobKind
}

name! {
    /// A kind of fluid, by its name, such as `minecraft:water`. Those of the mod
    /// itself come from [`names!`](crate::names): `fluids::OIL`.
    Fluid
}

name! {
    /// A tank of a block, such as `fuel`. Those in `mod.toml` come from
    /// [`names!`](crate::names): `blocks::generator::tanks::FUEL`.
    Tank
}

name! {
    /// One of the mod's own hooks. Those in `mod.toml` come from
    /// [`names!`](crate::names): `hooks::CACTUS_GROWS`.
    Hook
}

impl Look {
    /// How a block looks when nothing else is said.
    pub const PLAIN: Self = Self::named("plain");
}

impl Fluid {
    /// The game's water.
    pub const WATER: Self = Self::named("minecraft:water");
    /// The game's lava.
    pub const LAVA: Self = Self::named("minecraft:lava");
}

impl Block {
    /// The item that places this block. Nearly every block has one of the same
    /// name.
    #[must_use]
    pub fn item(&self) -> Item {
        Item(self.0.clone())
    }
}
