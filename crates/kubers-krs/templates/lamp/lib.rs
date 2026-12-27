//! A lamp that players switch by hand, by redstone, or with a remote from afar.
//! It goes out by itself after a while.

use kubers_mod::{
    BlockTimer, BlockUpdate, BlockUse, ItemUse, Look, Mod, Place, WorldError, names, recall,
    register, remember,
};
use serde::{Deserialize, Serialize};

// Gives blocks::LAMP and all else that mod.toml has.
names!();

/// In ticks, of which the game has 20 in a second.
const TIME_LIT: u32 = 20 * 30;

/// What the mod remembers.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Lamps {
    times_lit: u32,
    last: Option<Place>,
}

impl Lamps {
    fn switch(&mut self, place: Place) -> Result<(), WorldError> {
        if is_lit(place) {
            place.set_look(&Look::PLAIN)?;
        } else {
            place.set_look(&blocks::lamp::LIT)?;
            place.wake_after(TIME_LIT)?;
            self.times_lit += 1;
        }
        self.last = Some(place);
        place.play_sound("minecraft:block.lever.click")
    }
}

fn is_lit(place: Place) -> bool {
    place.look() == Some(blocks::lamp::LIT)
}

impl Mod for Lamps {
    fn start() -> Self {
        Self::default()
    }

    // Kept with the world, and when a new version of the mod takes over.
    fn save(&self) -> Vec<u8> {
        remember(self)
    }

    fn load(&mut self, saved: &[u8]) {
        *self = recall(saved);
    }

    fn block_used(&mut self, used: BlockUse) -> bool {
        match self.switch(used.place) {
            Ok(()) => used.player.show(&format!("Lit {} times", self.times_lit)),
            Err(error) => used.player.say(&format!("The lamp is broken: {error}")),
        }
        true
    }

    // The lamp was lit long enough.
    fn block_timer(&mut self, timer: BlockTimer) {
        // Nothing is lost when that does not work.
        let _ = timer.place.set_look(&Look::PLAIN);
    }

    // Something beside it has changed, which may be its redstone.
    fn block_updated(&mut self, updated: BlockUpdate) {
        if updated.place.is_powered() && !is_lit(updated.place) {
            let _ = self.switch(updated.place);
        }
    }

    // The remote switches the lamp that was used last.
    fn item_used(&mut self, used: ItemUse) -> bool {
        let last = self
            .last
            .filter(|place| place.block() == Some(blocks::LAMP));
        let Some(place) = last else {
            used.player.show("Use a lamp first");
            return true;
        };
        if let Err(error) = self.switch(place) {
            used.player.say(&format!("No signal: {error}"));
        }
        true
    }
}

register!(Lamps);

#[cfg(test)]
mod tests {
    use kubers_mod::testing::Game;

    use super::*;

    const PLACE: Place = Place { x: 0, y: 64, z: 0 };

    #[test]
    fn a_lamp_goes_out_by_itself() {
        let mut game = Game::<Lamps>::new();
        game.place_block(PLACE, &blocks::LAMP);
        assert!(game.use_block(PLACE));
        assert!(is_lit(PLACE));

        game.pass(TIME_LIT);
        assert!(!is_lit(PLACE));
    }

    #[test]
    fn redstone_lights_a_lamp() {
        let mut game = Game::<Lamps>::new();
        game.place_block(PLACE, &blocks::LAMP);
        game.power(PLACE, true);
        assert!(is_lit(PLACE));
    }

    #[test]
    fn the_remote_remembers_its_lamp() {
        let mut game = Game::<Lamps>::new();
        game.use_item(&items::REMOTE, None);
        assert_eq!(game.shown(), ["Use a lamp first"]);

        game.place_block(PLACE, &blocks::LAMP);
        game.use_block(PLACE);
        game.reopen();
        game.use_item(&items::REMOTE, None);
        assert!(!is_lit(PLACE));
    }
}
