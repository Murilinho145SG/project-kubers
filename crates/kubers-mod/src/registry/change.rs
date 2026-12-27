//! Changes to what is there without the mod.

use serde::Serialize;
use serde_json::json;

use super::Registry;
use crate::{Block, FoodSettings, Item, Loot, MobKind, Number};

/// Something that [`Registry::change`] can change: an [`Item`], a [`Block`] or a
/// [`MobKind`].
pub trait Changeable {
    /// What can be changed about it.
    type Change<'a>;

    #[doc(hidden)]
    fn change(self, game: &mut Registry) -> Self::Change<'_>;
}

macro_rules! changes {
    ($($(#[$about:meta])* $change:ident of $kind:ident $section:literal {
        $($(#[$setting_about:meta])* $setting:ident($($of:tt)*);)*
    })*) => {$(
        $(#[$about])*
        #[derive(Debug)]
        pub struct $change<'a> {
            game: &'a mut Registry,
            id: String,
        }

        impl Changeable for $kind {
            type Change<'a> = $change<'a>;

            fn change(self, game: &mut Registry) -> $change<'_> {
                $change { game, id: self.id().to_owned() }
            }
        }

        #[expect(clippy::return_self_not_must_use, reason = "it is all done by then")]
        impl $change<'_> {
            $(changes!(@ $section $(#[$setting_about])* $setting($($of)*));)*
        }
    )*};
    (@ $section:literal $(#[$about:meta])* $setting:ident(into $of:ty)) => {
        $(#[$about])*
        pub fn $setting(self, it: impl Into<$of>) -> Self {
            self.game.set_change($section, &self.id, stringify!($setting), it.into());
            self
        }
    };
    (@ $section:literal $(#[$about:meta])* $setting:ident($of:ty)) => {
        $(#[$about])*
        pub fn $setting(self, it: $of) -> Self {
            self.game.set_change($section, &self.id, stringify!($setting), it);
            self
        }
    };
}

changes! {
    /// What can be changed about an item.
    ItemChange of Item "items" {
        /// How many fit in one slot, from 1 to 99.
        stack(u8);
        /// How often it can be used up a little before it breaks.
        durability(u16);
        /// Whether it glints like something enchanted.
        glint(bool);
    }
    /// What can be changed about a block.
    BlockChange of Block "blocks" {
        /// How long it takes to break. Below 0 it cannot be broken, as bedrock.
        hardness(into Number);
        /// How well it stands explosions: stone has 6, obsidian 1200.
        resistance(into Number);
        /// The light it gives, from 0 to 15.
        light(u8);
    }
    /// What can be changed about a creature.
    MobChange of MobKind "mobs" {
        /// In half hearts: a zombie has 20.
        health(into Number);
        /// What its blows do, in half hearts.
        damage(into Number);
        /// How fast it walks.
        speed(into Number);
        /// How large it is: 1 is as it always was.
        size(into Number);
    }
}

#[expect(clippy::return_self_not_must_use, reason = "it is all done by then")]
impl ItemChange<'_> {
    /// Has it be eaten, or be other food than before.
    pub fn food(self, about: impl FnOnce(FoodSettings) -> FoodSettings) -> Self {
        let food = about(FoodSettings::default()).about.0;
        self.game.set_change("items", &self.id, "food", food);
        self
    }
}

macro_rules! drops {
    ($($change:ident $section:literal)*) => {$(
        #[expect(clippy::return_self_not_must_use, reason = "it is all done by then")]
        impl $change<'_> {
            /// What it leaves, in place of what it left before.
            pub fn drops<const MANY: usize>(self, drops: [Loot; MANY]) -> Self {
                let drops = Vec::from(drops);
                self.game.set_change($section, &self.id, "drops", drops);
                self
            }
        }
    )*};
}

drops! { BlockChange "blocks" MobChange "mobs" }

impl Registry {
    fn set_change(&mut self, section: &str, id: &str, what: &str, value: impl Serialize) {
        let changes = self.about.0.entry("changes").or_insert_with(|| json!({}));
        // Makes what is not there yet.
        changes[section][id][what] = json!(value);
    }
}
