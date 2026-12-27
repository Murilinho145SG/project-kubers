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

impl Look {
    /// How a block looks when nothing else is said.
    pub const PLAIN: Self = Self::named("plain");
}

impl Block {
    /// The item that places this block. Nearly every block has one of the same
    /// name.
    #[must_use]
    pub fn item(&self) -> Item {
        Item(self.0.clone())
    }
}
