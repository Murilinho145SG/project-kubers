//! A press: an apple and a bucket of water become a bucket of juice, step by step.

use std::collections::BTreeMap;

use kubers_mod::{
    BUCKET, BlockBreak, BlockTimer, ContentsChange, Fluid, Item, Mod, Place, WorldError, names,
    recall, register, remember,
};
use serde::{Deserialize, Serialize};

// Gives blocks::PRESS, fluids::JUICE and all else that mod.toml has.
names!();

const APPLE: Item = Item::named("minecraft:apple");

/// How many steps an apple takes, and how long each is, in ticks.
const STEPS: u32 = 8;
const STEP: u32 = 5;

/// How far the presses are. The game itself keeps what is in them.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Presses {
    done: BTreeMap<Place, u32>,
}

impl Presses {
    /// One step. When there is nothing to do it does not ask to be woken again:
    /// that comes when something is put in or taken out.
    fn press(&mut self, place: Place) -> Result<(), WorldError> {
        use blocks::press::{bars, slots, tanks};

        let water = place.fluid(&tanks::WATER);
        let has_water = water.is_some_and(|water| water.amount >= BUCKET);
        if place.stored(&slots::FRUIT, &APPLE) == 0 || !has_water {
            self.done.remove(&place);
            return place.set_bar(&bars::PROGRESS, 0, STEPS);
        }
        let done = self.done.entry(place).or_default();
        if *done < STEPS {
            *done += 1;
        } else {
            // Fails when the tank is full, and then nothing is used up.
            place.add_fluid(&tanks::JUICE, &fluids::JUICE, BUCKET)?;
            place.use_fluid(&tanks::WATER, &Fluid::WATER, BUCKET)?;
            place.extract(&slots::FRUIT, &APPLE, 1)?;
            place.play_sound("minecraft:block.honey_block.break")?;
            *done = 0;
        }
        place.set_bar(&bars::PROGRESS, *done, STEPS)?;
        place.wake_after(STEP)
    }
}

impl Mod for Presses {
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

    fn contents_changed(&mut self, changed: ContentsChange) {
        let _ = changed.place.wake_after(1);
    }

    fn block_timer(&mut self, timer: BlockTimer) {
        // A press that is full waits until some juice is taken out.
        let _ = self.press(timer.place);
    }

    fn block_broken(&mut self, broken: BlockBreak) {
        self.done.remove(&broken.place);
    }
}

register!(Presses);

#[cfg(test)]
mod tests {
    use kubers_mod::testing::Game;

    use super::blocks::press::{slots, tanks};
    use super::*;

    const PLACE: Place = Place { x: 0, y: 64, z: 0 };

    fn amount(tank: &kubers_mod::Tank) -> u32 {
        PLACE.fluid(tank).map_or(0, |fluid| fluid.amount)
    }

    #[test]
    fn apples_and_water_become_juice() {
        let mut game = Game::<Presses>::new();
        game.place_block(PLACE, &blocks::PRESS);
        game.put_in(PLACE, &slots::FRUIT, &APPLE, 3);
        assert_eq!(game.pour(PLACE, &tanks::WATER, &Fluid::LAVA, BUCKET), 0);
        assert_eq!(game.pour(PLACE, &tanks::WATER, &Fluid::WATER, 2500), 2500);
        game.pass(400);
        assert_eq!(amount(&tanks::JUICE), 2 * BUCKET);
        assert_eq!(amount(&tanks::WATER), 500);
        assert_eq!(PLACE.stored(&slots::FRUIT, &APPLE), 1);
    }

    #[test]
    fn a_full_press_goes_on_when_juice_is_taken() {
        let mut game = Game::<Presses>::new();
        game.place_block(PLACE, &blocks::PRESS);
        game.put_in(PLACE, &slots::FRUIT, &APPLE, 6);
        for _ in 0..3 {
            game.pour(PLACE, &tanks::WATER, &Fluid::WATER, 2 * BUCKET);
            game.pass(200);
        }
        assert_eq!(amount(&tanks::JUICE), 4 * BUCKET);
        game.draw(PLACE, &tanks::JUICE, &fluids::JUICE, BUCKET);
        game.pass(200);
        assert_eq!(amount(&tanks::JUICE), 4 * BUCKET);
        assert_eq!(PLACE.stored(&slots::FRUIT, &APPLE), 1);
    }
}
