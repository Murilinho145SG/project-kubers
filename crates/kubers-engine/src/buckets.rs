//! Buckets that players fill at the tanks of mods' blocks, and empty into them.

use kubers_core::KrsUse;

use crate::bytes::Place;
use crate::holder::Chest;
use crate::session::Session;
use crate::show;
use crate::stack::Stack;

/// How much is in one.
const BUCKET: i32 = 1000;
const EMPTY: &str = "minecraft:bucket";

/// A fluid that comes in buckets.
struct Bucketful {
    fluid: &'static str,
    item: &'static str,
    /// The sounds of filling a bucket with it and of emptying that.
    sounds: [&'static str; 2],
}

const ALL: [Bucketful; 2] = [
    Bucketful {
        fluid: "minecraft:water",
        item: "minecraft:water_bucket",
        sounds: ["item.bucket.fill", "item.bucket.empty"],
    },
    Bucketful {
        fluid: "minecraft:lava",
        item: "minecraft:lava_bucket",
        sounds: ["item.bucket.fill_lava", "item.bucket.empty_lava"],
    },
];

impl Session<'_> {
    /// Fills or empties a bucket at a block with tanks, and gives whether that
    /// went.
    pub(crate) fn use_bucket(&self, place: Place, is_other_hand: bool) -> bool {
        const HEARD: f64 = 16.0;
        let shared = self.shared;
        let Some(held) = self.held_item(is_other_hand) else {
            return false;
        };
        let is_empty = held == EMPTY;
        if !is_empty && !ALL.iter().any(|it| it.item == held) {
            return false;
        }
        let Some(chest) = shared.world.chest(place) else {
            return false;
        };
        let done = if is_empty {
            self.fill_bucket(&chest)
        } else {
            self.empty_bucket(&chest, held)
        };
        let Some((new, sound)) = done else {
            return false;
        };
        shared.note_filled(&chest);
        let catalog = &shared.catalog;
        // Those who build freely keep what they hold, and get the other once.
        if let Some(item) = catalog.known("item", new) {
            self.player.with_items(&catalog.numbers, |items| {
                if items.count(item) == 0 {
                    items.give(&Stack::plain(item, 1), catalog.stack(item));
                }
            });
        }
        if let Some(sound) = catalog.known("sound_event", sound) {
            let sound = show::sound(place, sound, &catalog.numbers);
            shared.players.tell_near(place, HEARD, &sound);
        }
        true
    }

    /// Gives the item that comes of it, and how that sounds.
    fn fill_bucket(&self, chest: &Chest) -> Option<(&'static str, &'static str)> {
        let catalog = &self.shared.catalog;
        chest.with_works(|works| {
            works.tanks.iter_mut().find_map(|tank| {
                let of = ALL
                    .iter()
                    .find(|it| catalog.is_called("fluid", tank.fluid, it.fluid))?;
                (tank.amount >= BUCKET).then(|| tank.drain(BUCKET))?;
                Some((of.item, of.sounds[0]))
            })
        })?
    }

    fn empty_bucket(&self, chest: &Chest, held: &str) -> Option<(&'static str, &'static str)> {
        let catalog = &self.shared.catalog;
        let machine = chest.holder.as_machine()?;
        let of = ALL.iter().find(|it| it.item == held)?;
        let what = (catalog.known("fluid", of.fluid)?, BUCKET);
        chest.with_works(|works| {
            // All of it or nothing.
            let before = works.tanks.clone();
            let poured = works.pour_in(machine, what, catalog, KrsUse::lets_players_in);
            if poured < BUCKET {
                works.tanks = before;
                return None;
            }
            Some((EMPTY, of.sounds[1]))
        })?
    }
}
