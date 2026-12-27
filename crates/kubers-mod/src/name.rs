//! What the game calls things.

use std::borrow::Cow;
use std::fmt;

use serde::{Deserialize, Serialize};

macro_rules! names {
    ($($(#[$about:meta])* $name:ident;)*) => {$(
        $(#[$about])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(Cow<'static, str>);

        impl $name {
            /// The one of that whole name, for what other mods have. Whether there
            /// is one shows when it is used.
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

        impl From<&$name> for $name {
            fn from(name: &$name) -> Self {
                name.clone()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(&self.0)
            }
        }
    )*};
}

names! {
    /// A kind of block. The game's own are in [`blocks`](crate::blocks), and a
    /// mod's come from [`#[block]`](macro@crate::block).
    Block;
    /// A kind of item. The game's own are in [`items`](crate::items), and a mod's
    /// come from [`#[item]`](macro@crate::item).
    Item;
    /// A kind of creature. The game's own are in [`mobs`](crate::mobs), and a
    /// mod's come from [`#[mob]`](macro@crate::mob).
    MobKind;
    /// A kind of fluid. The game's own are in [`fluids`](crate::fluids), and a
    /// mod's come from [`#[fluid]`](macro@crate::fluid).
    Fluid;
    /// Items that are for the same, such as all planks: see
    /// [`tags`](crate::tags).
    Tag;
    /// Something to be heard: see [`sounds`](crate::sounds).
    Sound;
    /// What a potion does, for example: see [`effects`](crate::effects).
    Effect;
    /// Little things that fly about: see [`particles`](crate::particles).
    Particle;
    /// A part of the world, or several that are alike: see
    /// [`biomes`](crate::biomes).
    Biome;
}

impl Block {
    /// The item that places this block. Nearly every block has one of the same
    /// name.
    #[must_use]
    pub fn item(&self) -> Item {
        Item(self.0.clone())
    }
}

/// The item that places it: see [`Block::item`].
impl From<Block> for Item {
    fn from(block: Block) -> Self {
        Self(block.0)
    }
}

impl MobKind {
    /// The item that brings one, which nearly every kind has.
    #[must_use]
    pub fn egg(&self) -> Item {
        format!("{self}_spawn_egg").into()
    }
}
