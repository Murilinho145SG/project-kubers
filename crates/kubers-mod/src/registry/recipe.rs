//! How things are made.

use serde_json::{Value as Json, json};

use crate::settings::About;
use crate::{Ingredient, Item};

/// A way to make something, on a crafting table or in a furnace.
///
/// ```
/// use kubers_mod::prelude::*;
///
/// let torch = shaped!["C", "S"; C = tags::COALS, S = items::STICK].count(4);
/// let paper = shapeless![items::SUGAR_CANE, items::WATER_BUCKET];
/// let glass = Recipe::smelt(items::SAND).seconds(5);
/// ```
#[derive(Debug, Clone)]
pub struct Recipe(About);

impl Recipe {
    /// What [`shaped!`](crate::shaped) makes: rows of letters, and what each
    /// stands for.
    #[must_use]
    pub fn shaped(rows: &[&str], letters: &[(&str, Ingredient)]) -> Self {
        let mut about = About::default();
        about.set("shape", rows);
        let letters = letters.iter().map(|(letter, what)| (*letter, json!(what)));
        about.set(
            "where",
            letters.collect::<std::collections::BTreeMap<_, _>>(),
        );
        Self(about)
    }

    /// What [`shapeless!`](crate::shapeless) makes: one to nine things, however
    /// they lie.
    #[must_use]
    pub fn shapeless(from: &[Ingredient]) -> Self {
        let mut about = About::default();
        about.set("from", from);
        Self(about)
    }

    /// Something that goes in a furnace, for ten seconds if nothing else is said.
    #[must_use]
    pub fn smelt(what: impl Into<Ingredient>) -> Self {
        let mut about = About::default();
        about.set("smelt", what.into());
        Self(about)
    }

    /// How many it makes: one without it.
    #[must_use]
    pub fn count(mut self, count: u8) -> Self {
        self.0.set("count", count);
        self
    }

    /// How long it takes in a furnace.
    #[must_use]
    pub fn seconds(mut self, seconds: u16) -> Self {
        self.0.set("seconds", seconds);
        self
    }

    /// What the player learns from taking it out of the furnace.
    #[must_use]
    pub fn experience(mut self, points: impl Into<crate::Number>) -> Self {
        self.0.set("experience", points.into());
        self
    }

    pub(super) fn making(mut self, item: &Item) -> Json {
        self.0.set("makes", item);
        Json::Object(self.0.0)
    }
}

/// A recipe for a crafting table: up to three rows of up to three letters, and what
/// each letter stands for. A space is for nothing.
///
/// ```
/// use kubers_mod::prelude::*;
///
/// let press = shaped![
///     "PSP",
///     "B B",
///     "PPP";
///     P = tags::PLANKS, S = items::PISTON, B = items::BUCKET
/// ];
/// ```
#[macro_export]
macro_rules! shaped {
    ($($row:literal),+ $(,)?; $($letter:ident = $what:expr),+ $(,)?) => {
        $crate::Recipe::shaped(
            &[$($row),+],
            &[$((::core::stringify!($letter), $crate::Ingredient::from($what))),+],
        )
    };
}

/// A recipe for a crafting table where it does not matter how things lie.
///
/// ```
/// use kubers_mod::prelude::*;
///
/// let pie = shapeless![items::PUMPKIN, items::SUGAR, items::EGG];
/// ```
#[macro_export]
macro_rules! shapeless {
    ($($what:expr),+ $(,)?) => {
        $crate::Recipe::shapeless(&[$($crate::Ingredient::from($what)),+])
    };
}
