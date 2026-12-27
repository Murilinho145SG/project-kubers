//! A machine: players put ore in, it works for a while, and gives back twice as
//! much.

use std::collections::BTreeMap;

use kubers_mod::{
    BlockBreak, BlockTimer, BlockUse, Item, Look, Mod, Place, Player, WorldError, names, recall,
    register, remember,
};
use serde::{Deserialize, Serialize};

// Gives blocks::CRUSHER and all else that mod.toml has.
names!();

/// What goes in, what comes out, and how many of that. Add more lines for more.
static WORKS: [(Item, Item, u32); 2] = [
    (Item::named("minecraft:raw_iron"), items::IRON_DUST, 2),
    (
        Item::named("minecraft:cobblestone"),
        Item::named("minecraft:gravel"),
        1,
    ),
];

/// In ticks, of which the game has 20 in a second.
const STEP: u32 = 20;
const STEPS: u32 = 5;

/// What the machines are working on, by where they stand.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Crushers {
    jobs: BTreeMap<Place, Job>,
}

#[derive(Serialize, Deserialize)]
struct Job {
    ore: Item,
    steps_left: u32,
}

impl Crushers {
    fn begin(&mut self, place: Place, player: &Player) -> Result<(), WorldError> {
        let held = player.held();
        let Some((ore, ..)) = WORKS.iter().find(|(ore, ..)| held.as_ref() == Some(ore)) else {
            player.show("The crusher takes raw iron or cobblestone");
            return Ok(());
        };
        place.wake_after(STEP)?;
        player.take(ore, 1)?;
        let job = Job {
            ore: ore.clone(),
            steps_left: STEPS,
        };
        self.jobs.insert(place, job);
        place.set_look(&blocks::crusher::WORKING)
    }

    fn go_on(&mut self, place: Place) -> Result<(), WorldError> {
        let Some(job) = self.jobs.get_mut(&place) else {
            return Ok(());
        };
        job.steps_left -= 1;
        if job.steps_left > 0 {
            place.particles("minecraft:smoke", 6)?;
            place.play_sound("minecraft:block.grindstone.use")?;
            return place.wake_after(STEP);
        }
        let done = WORKS.iter().find(|(ore, ..)| *ore == job.ore);
        self.jobs.remove(&place);
        place.set_look(&Look::PLAIN)?;
        if let Some((_, product, count)) = done {
            // Comes out in front.
            let out = place.front().map_or(place, |front| place.toward(front, 1));
            out.drop_item(product, *count)?;
        }
        Ok(())
    }
}

impl Mod for Crushers {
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
        if let Some(job) = self.jobs.get(&used.place) {
            let seconds = job.steps_left * STEP / 20;
            used.player.show(&format!("Done in {seconds} seconds"));
        } else if let Err(error) = self.begin(used.place, &used.player) {
            used.player.say(&format!("The crusher is stuck: {error}"));
        }
        true
    }

    fn block_timer(&mut self, timer: BlockTimer) {
        // The game wakes only blocks that are there, so all is within reach.
        let _ = self.go_on(timer.place);
    }

    // Gives back what was in it.
    fn block_broken(&mut self, broken: BlockBreak) {
        if let Some(job) = self.jobs.remove(&broken.place) {
            let _ = broken.place.drop_item(&job.ore, 1);
        }
    }
}

register!(Crushers);

#[cfg(test)]
mod tests {
    use kubers_mod::Direction;
    use kubers_mod::testing::Game;

    use super::*;

    const PLACE: Place = Place { x: 0, y: 64, z: 0 };
    const RAW_IRON: Item = Item::named("minecraft:raw_iron");

    fn started() -> Game<Crushers> {
        let mut game = Game::new();
        game.place_block(PLACE, &blocks::CRUSHER);
        game.turn(PLACE, Direction::East);
        assert_eq!(game.player().give(&RAW_IRON, 3), Ok(()));
        game.hold(&RAW_IRON);
        game.use_block(PLACE);
        game
    }

    #[test]
    fn ore_becomes_twice_as_much_dust() {
        let mut game = started();
        assert_eq!(game.player().count(&RAW_IRON), 2);
        assert_eq!(PLACE.look(), Some(blocks::crusher::WORKING));

        // Closing the world does not stop it.
        game.reopen();
        game.pass(STEP * STEPS);
        assert_eq!(PLACE.look(), Some(Look::PLAIN));
        let front = PLACE.offset(1, 0, 0);
        assert_eq!(game.dropped(), [(front, items::IRON_DUST, 2)]);
    }

    #[test]
    fn a_broken_crusher_gives_the_ore_back() {
        let mut game = started();
        game.break_block(PLACE);
        assert_eq!(game.dropped(), [(PLACE, RAW_IRON, 1)]);
        game.pass(STEP * STEPS);
        assert_eq!(game.dropped(), []);
    }
}
