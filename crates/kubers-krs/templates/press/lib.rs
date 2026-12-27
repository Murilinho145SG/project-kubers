//! A press: an apple and a bucket of water become a bucket of juice, step by step.

use kubers_mod::prelude::*;

/// How many steps an apple takes.
const STEPS: u32 = 8;

/// The block, with what it holds, what its screen shows and what it remembers. Its
/// pictures are press.png, press_front.png and press_top.png in
/// assets/{id}/textures/block.
#[block(
    name(en_us = "Press", pt_br = "Prensa"),
    hardness = 2,
    sound = Wood,
    tool = Axe,
    front,     // turns to the player who places it
    ticks = 5, // calls `tick` every so often; a second has 20
)]
struct Press {
    #[slot(input, at = (56, 35), only = [items::APPLE])]
    fruit: Slot,
    // Buckets and the pipes of all mods fill and empty tanks.
    #[tank(input, at = (30, 18), holds = 4 * BUCKET, only = [fluids::WATER])]
    water: Tank,
    #[tank(output, at = (116, 18), holds = 4 * BUCKET)]
    juice: Tank,
    #[bar(at = (82, 35))]
    progress: Bar,
    /// How far this press is. Each has its own, kept with the world.
    done: u32,
}

/// A fluid comes with its bucket, and players can pour it out. Its pictures are
/// juice.png among the blocks, and juice_bucket.png among the items.
#[fluid(name(en_us = "Apple Juice", pt_br = "Suco de maçã"), light = 3)]
struct Juice;

impl Press {
    fn has_all(&self) -> bool {
        self.fruit.has(items::APPLE) && self.water.amount(fluids::WATER) >= BUCKET
    }
}

impl BlockEvents for Press {
    fn tick(&mut self, e: &Tick) -> Result {
        if !self.has_all() {
            self.done = 0;
        } else if self.done < STEPS {
            self.done += 1;
        } else {
            // Ends here when the tank is full, and then nothing is used up.
            self.juice.add(Juice, BUCKET)?;
            self.water.take(fluids::WATER, BUCKET)?;
            self.fruit.take(items::APPLE, 1)?;
            self.done = 0;
            e.place.play_sound(sounds::BLOCK_HONEY_BLOCK_BREAK)?;
        }
        self.progress.set(self.done, STEPS);
        Ok(())
    }
}

/// Where the mod starts: says all that it adds to the game.
#[kubers_mod::main]
fn start(game: &mut Registry) {
    game.fluid::<Juice>();
    game.block::<Press>().recipe(shaped![
        "PSP",
        "B B",
        "PPP";
        P = tags::PLANKS, S = items::PISTON, B = items::BUCKET
    ]);
}

#[cfg(test)]
mod tests {
    use kubers_mod::testing::Game;

    use super::*;

    const PLACE: Place = Place { x: 0, y: 64, z: 0 };

    #[test]
    fn apples_and_water_become_juice() {
        let mut game = Game::new(start);
        game.place_block(PLACE, Press::BLOCK);
        let press = Press::at(PLACE).unwrap();
        game.put_in(&press.fruit, items::APPLE, 3);
        assert_eq!(game.pour(&press.water, fluids::LAVA, BUCKET), 0);
        assert_eq!(game.pour(&press.water, fluids::WATER, 2500), 2500);
        game.pass(400);
        assert_eq!(press.juice.amount(Juice), 2 * BUCKET);
        assert_eq!(press.water.amount(fluids::WATER), 500);
        assert_eq!(press.fruit.count(items::APPLE), 1);
    }

    #[test]
    fn a_full_press_goes_on_when_juice_is_taken() {
        let mut game = Game::new(start);
        game.place_block(PLACE, Press::BLOCK);
        let press = Press::at(PLACE).unwrap();
        game.put_in(&press.fruit, items::APPLE, 6);
        for _ in 0..3 {
            game.pour(&press.water, fluids::WATER, 2 * BUCKET);
            game.pass(200);
        }
        assert_eq!(press.juice.amount(Juice), 4 * BUCKET);
        game.draw(&press.juice, Juice, BUCKET);
        game.pass(200);
        assert_eq!(press.juice.amount(Juice), 4 * BUCKET);
        assert_eq!(press.fruit.count(items::APPLE), 1);
    }
}
