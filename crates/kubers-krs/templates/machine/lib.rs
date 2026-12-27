//! Two machines: a generator that burns coal for energy, and a crusher that uses
//! it to make twice as much out of ore.

use kubers_mod::prelude::*;

/// What goes in, what comes out, and how many of that. Add more lines for more, and
/// the ores to `only` below.
static WORKS: [(Item, Item, u32); 3] = [
    (items::RAW_IRON, IronDust::ITEM, 2),
    (items::RAW_GOLD, GoldDust::ITEM, 2),
    (items::COBBLESTONE, items::GRAVEL, 1),
];

/// How long a step of either machine takes, in ticks: there are 20 in a second.
const STEP: u32 = 10;

/// How many steps the crusher needs for one ore, and how much energy for each.
const STEPS: u32 = 10;
const USES: u32 = 200;

/// How many steps a piece of coal burns, and how much energy each gives.
const BURNS: u32 = 80;
const GIVES: u32 = 400;

/// Its pictures are in assets/{id}/textures/block: crusher.png for all sides, and
/// crusher_top.png and crusher_front.png for those that differ.
/// crusher_working_front.png is the front while it works.
#[block(
    name(en_us = "Crusher", pt_br = "Triturador"),
    hardness = 3.5,
    sound = Metal,
    front,         // turns to the player who places it
    tool = Pickaxe, // breaks it faster
    tier = Stone,  // the least that the tool has to be made of
    ticks = STEP,
)]
struct Crusher {
    // Pipes and hoppers put items in an input and take them out of an output,
    // whatever mod they are from.
    #[slot(input, at = (56, 35), only = [items::RAW_IRON, items::RAW_GOLD, items::COBBLESTONE])]
    ore: Slot,
    #[slot(output, at = (116, 35))]
    product: Slot,
    #[energy(holds = 10_000, takes = 200)]
    energy: Energy,
    #[bar(at = (80, 35))]
    progress: Bar,
    #[bar(at = (8, 18), fills = Up, shows_energy)]
    power: Bar,
    #[label(at = (56, 60))]
    status: Label,
    #[look(light = 7)]
    working: Look,
    /// The steps that this one has done, kept with the world.
    done: u32,
}

impl Crusher {
    /// One step. Gives what to write on the screen, and whether it works.
    fn work(&mut self, place: Place) -> Result<(&'static str, bool)> {
        let Some((ore, product, count)) = WORKS.iter().find(|(ore, ..)| self.ore.has(ore)) else {
            self.done = 0;
            return Ok(("", false));
        };
        if self.done < STEPS {
            if self.energy.take(USES).is_err() {
                return Ok(("Needs energy", false));
            }
            self.done += 1;
        } else if self.product.add(product, *count).is_ok() {
            self.ore.take(ore, 1)?;
            self.done = 0;
            place.play_sound(sounds::BLOCK_GRINDSTONE_USE)?;
        } else {
            return Ok(("Full", false));
        }
        Ok(("Working", true))
    }
}

impl BlockEvents for Crusher {
    fn tick(&mut self, e: &Tick) -> Result {
        let (status, is_working) = self.work(e.place)?;
        self.status.set(status);
        self.working.show_if(is_working);
        self.progress.set(self.done, STEPS);
        Ok(())
    }
}

#[block(
    name(en_us = "Generator", pt_br = "Gerador"),
    hardness = 3.5,
    sound = Metal,
    front,
    tool = Pickaxe,
    tier = Stone,
    ticks = STEP,
)]
struct Generator {
    #[slot(input, at = (80, 45), only = [tags::COALS])]
    fuel: Slot,
    // To all around it, each tick.
    #[energy(holds = 20_000, takes = 0, gives = 200)]
    energy: Energy,
    #[bar(at = (80, 26), size = (16, 14), fills = Up, color = 0xE8871E)]
    fire: Bar,
    #[bar(at = (8, 18), fills = Up, shows_energy)]
    power: Bar,
    #[look(light = 12)]
    burning: Look,
    /// The steps that the last coal will still burn.
    left: u32,
}

impl BlockEvents for Generator {
    fn tick(&mut self, _: &Tick) -> Result {
        if self.left > 0 {
            self.left -= 1;
            self.energy.add(GIVES);
        } else if let Some(coal) = self.fuel.first()
            // When it is full, the coal is kept for later.
            && self.energy.add(GIVES) == GIVES
        {
            self.fuel.take(coal.item, 1)?;
            self.left = BURNS - 1;
        }
        self.burning.show_if(self.left > 0);
        self.fire.set(self.left, BURNS);
        Ok(())
    }
}

/// Its picture is assets/{id}/textures/item/iron_dust.png.
#[item(name(en_us = "Iron Dust", pt_br = "Pó de ferro"))]
struct IronDust;

#[item(name(en_us = "Gold Dust", pt_br = "Pó de ouro"))]
struct GoldDust;

/// Where the mod starts: says all that it adds to the game.
#[kubers_mod::main]
fn start(game: &mut Registry) {
    game.block::<Crusher>().recipe(shaped![
        "III",
        "FPF",
        "CCC";
        I = items::IRON_INGOT, F = items::FLINT, P = items::PISTON,
        C = tags::STONE_CRAFTING_MATERIALS
    ]);
    game.block::<Generator>().recipe(shaped![
        "III",
        "RFR",
        "CCC";
        I = items::IRON_INGOT, R = items::REDSTONE, F = items::FURNACE,
        C = tags::STONE_CRAFTING_MATERIALS
    ]);
    game.item::<IronDust>();
    game.item::<GoldDust>();
    game.recipe(items::IRON_INGOT, Recipe::smelt(IronDust).experience(0.7));
    game.recipe(items::GOLD_INGOT, Recipe::smelt(GoldDust).experience(1));
}

#[cfg(test)]
mod tests {
    use kubers_mod::testing::Game;

    use super::*;

    const PLACE: Place = Place { x: 0, y: 64, z: 0 };

    #[test]
    fn ore_becomes_twice_as_much_dust() {
        let mut game = Game::new(start);
        game.place_block(PLACE, Crusher::BLOCK);
        let crusher = Crusher::at(PLACE).unwrap();
        game.charge(PLACE, 10_000);
        assert_eq!(game.put_in(&crusher.ore, items::RAW_IRON, 3), 3);
        game.pass(STEP * 3);
        assert!(crusher.working.is_shown());
        assert_eq!(game.bar(&crusher.progress), 300);

        // Closing the world does not stop it.
        game.reopen();
        game.pass(STEP * STEPS * 4);
        assert_eq!(crusher.product.count(IronDust), 6);
        assert_eq!(crusher.ore.count(items::RAW_IRON), 0);
        assert_eq!(crusher.energy.amount(), 10_000 - 3 * STEPS * USES);
        assert!(!crusher.working.is_shown());
    }

    #[test]
    fn a_crusher_waits_for_energy() {
        let mut game = Game::new(start);
        game.place_block(PLACE, Crusher::BLOCK);
        let crusher = Crusher::at(PLACE).unwrap();
        game.put_in(&crusher.ore, items::RAW_IRON, 1);
        game.pass(200);
        assert_eq!(game.text(&crusher.status), "Needs energy");
        game.charge(PLACE, STEPS * USES);
        game.pass(200);
        assert_eq!(crusher.product.count(IronDust), 2);
    }

    #[test]
    fn coal_becomes_energy() {
        let mut game = Game::new(start);
        game.place_block(PLACE, Generator::BLOCK);
        let generator = Generator::at(PLACE).unwrap();
        game.put_in(&generator.fuel, items::COAL, 1);
        game.pass(STEP * 10);
        assert!(generator.burning.is_shown());
        assert_eq!(generator.energy.amount(), 10 * GIVES);
    }
}
