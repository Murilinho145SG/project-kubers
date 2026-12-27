//! Two machines: a generator that burns coal for energy, and a crusher that uses
//! it to make twice as much out of ore.

use std::collections::BTreeMap;

use kubers_mod::{
    Block, BlockBreak, BlockTimer, ContentsChange, Item, Look, Mod, Place, WorldError, names,
    recall, register, remember,
};
use serde::{Deserialize, Serialize};

// Gives blocks::CRUSHER and all else that mod.toml has.
names!();

/// What goes in, what comes out, and how many of that. Add more lines for more,
/// and the ores to `takes` in mod.toml.
static WORKS: [(Item, Item, u32); 3] = [
    (Item::named("minecraft:raw_iron"), items::IRON_DUST, 2),
    (Item::named("minecraft:raw_gold"), items::GOLD_DUST, 2),
    (
        Item::named("minecraft:cobblestone"),
        Item::named("minecraft:gravel"),
        1,
    ),
];

/// How long a step of either machine takes, in ticks: there are 20 in a second.
const STEP: u32 = 10;

/// How many steps the crusher needs for one ore, and how much energy for each.
const STEPS: u32 = 10;
const USES: u32 = 200;

/// How many steps a piece of coal burns, and how much energy each gives.
const BURNS: u32 = 80;
const GIVES: u32 = 400;

/// How far the machines are, by where they stand. The game itself keeps what is
/// in them.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Machines {
    /// The steps that crushers have done.
    done: BTreeMap<Place, u32>,
    /// The steps that generators will still burn.
    burning: BTreeMap<Place, u32>,
}

impl Machines {
    /// One step of a crusher. When there is nothing to do it does not ask to be
    /// woken again: that comes with the next item.
    fn crush(&mut self, place: Place) -> Result<(), WorldError> {
        use blocks::crusher::{WORKING, bars, slots, texts};

        let is_there = |(ore, ..): &&(Item, Item, u32)| place.stored(&slots::ORE, ore) > 0;
        let Some((ore, product, count)) = WORKS.iter().find(is_there) else {
            self.done.remove(&place);
            place.set_bar(&bars::PROGRESS, 0, STEPS)?;
            place.set_text(&texts::STATUS, "")?;
            return place.set_look(&Look::PLAIN);
        };

        let done = self.done.entry(place).or_default();
        if *done < STEPS {
            if place.use_energy(USES).is_err() {
                place.set_text(&texts::STATUS, "Needs energy")?;
                place.set_look(&Look::PLAIN)?;
                return place.wake_after(20);
            }
            *done += 1;
            place.set_look(&WORKING)?;
        } else if place.insert(&slots::PRODUCT, product, *count).is_ok() {
            place.extract(&slots::ORE, ore, 1)?;
            place.play_sound("minecraft:block.grindstone.use")?;
            *done = 0;
        } else {
            place.set_text(&texts::STATUS, "Full")?;
            return place.set_look(&Look::PLAIN);
        }
        place.set_bar(&bars::PROGRESS, *done, STEPS)?;
        place.set_text(&texts::STATUS, "Working")?;
        place.wake_after(STEP)
    }

    /// One step of a generator.
    fn burn(&mut self, place: Place) -> Result<(), WorldError> {
        use blocks::generator::{BURNING, bars, slots};

        let left = self.burning.entry(place).or_default();
        if *left == 0 {
            let mut fuel = place.contents(&slots::FUEL).into_iter().flatten();
            let Some(coal) = fuel.next() else {
                self.burning.remove(&place);
                return place.set_look(&Look::PLAIN);
            };
            if place.add_energy(GIVES)? < GIVES {
                // It is full, so the coal is kept for later.
                place.set_look(&Look::PLAIN)?;
                return place.wake_after(20);
            }
            place.extract(&slots::FUEL, &coal.item, 1)?;
            *left = BURNS - 1;
            place.set_look(&BURNING)?;
        } else {
            *left -= 1;
            place.add_energy(GIVES)?;
        }
        place.set_bar(&bars::FIRE, *left, BURNS)?;
        place.wake_after(STEP)
    }

    fn go_on(&mut self, block: &Block, place: Place) {
        // The game tells only of blocks that are there, so all is within reach.
        let _ = if *block == blocks::CRUSHER {
            self.crush(place)
        } else {
            self.burn(place)
        };
    }
}

impl Mod for Machines {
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

    // Players and pipes put something in, or took it out. One that works
    // already goes on as it was.
    fn contents_changed(&mut self, changed: ContentsChange) {
        let _ = changed.place.wake_after(1);
    }

    fn block_timer(&mut self, timer: BlockTimer) {
        self.go_on(&timer.block, timer.place);
    }

    fn block_broken(&mut self, broken: BlockBreak) {
        self.done.remove(&broken.place);
        self.burning.remove(&broken.place);
    }
}

register!(Machines);

#[cfg(test)]
mod tests {
    use kubers_mod::testing::Game;

    use super::blocks::{crusher, generator};
    use super::*;

    const PLACE: Place = Place { x: 0, y: 64, z: 0 };
    const RAW_IRON: Item = Item::named("minecraft:raw_iron");
    const COAL: Item = Item::named("minecraft:coal");

    #[test]
    fn ore_becomes_twice_as_much_dust() {
        let mut game = Game::<Machines>::new();
        game.place_block(PLACE, &blocks::CRUSHER);
        game.charge(PLACE, 10_000);
        assert_eq!(game.put_in(PLACE, &crusher::slots::ORE, &RAW_IRON, 3), 3);
        game.pass(STEP * 3);
        assert_eq!(PLACE.look(), Some(crusher::WORKING));
        assert_eq!(game.bar(PLACE, &crusher::bars::PROGRESS), 300);

        // Closing the world does not stop it.
        game.reopen();
        game.pass(STEP * STEPS * 4);
        assert_eq!(PLACE.stored(&crusher::slots::PRODUCT, &items::IRON_DUST), 6);
        assert_eq!(PLACE.stored(&crusher::slots::ORE, &RAW_IRON), 0);
        assert_eq!(PLACE.energy(), Some(10_000 - 3 * STEPS * USES));
        assert_eq!(PLACE.look(), Some(Look::PLAIN));
    }

    #[test]
    fn a_crusher_waits_for_energy() {
        let mut game = Game::<Machines>::new();
        game.place_block(PLACE, &blocks::CRUSHER);
        game.put_in(PLACE, &crusher::slots::ORE, &RAW_IRON, 1);
        game.pass(200);
        assert_eq!(game.text(PLACE, &crusher::texts::STATUS), "Needs energy");
        game.charge(PLACE, STEPS * USES);
        game.pass(200);
        assert_eq!(PLACE.stored(&crusher::slots::PRODUCT, &items::IRON_DUST), 2);
    }

    #[test]
    fn coal_becomes_energy() {
        let mut game = Game::<Machines>::new();
        game.place_block(PLACE, &blocks::GENERATOR);
        game.put_in(PLACE, &generator::slots::FUEL, &COAL, 1);
        game.pass(STEP * 10);
        assert_eq!(PLACE.look(), Some(generator::BURNING));
        assert_eq!(PLACE.energy(), Some(10 * GIVES));
    }
}
