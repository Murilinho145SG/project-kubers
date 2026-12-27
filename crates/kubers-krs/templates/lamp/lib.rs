//! A lamp that players switch by hand, by redstone, or with a remote from afar.
//! It goes out by itself after a while.

use kubers_mod::prelude::*;
use serde::{Deserialize, Serialize};

/// In ticks, of which the game has 20 in a second.
const TIME_LIT: u32 = 20 * 30;

/// Its picture is assets/{id}/textures/block/lamp.png. Another look has its name at
/// the end: lamp_lit.png.
#[block(name(en_us = "Lamp", pt_br = "Lâmpada"), hardness = 0.5, sound = Glass)]
struct Lamp {
    #[look(light = 15)]
    lit: Look,
}

/// Its picture is assets/{id}/textures/item/remote.png.
#[item(
    name(en_us = "Remote", pt_br = "Controle"),
    tooltip(en_us = "Switches the last lamp", pt_br = "Liga a última lâmpada"),
    stack = 1
)]
struct Remote;

/// What the whole mod remembers, kept with the world.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Memory {
    times_lit: u32,
    last: Option<Place>,
}

static MEMORY: Saved<Memory> = Saved::new("memory");

impl Lamp {
    fn switch(&self, place: Place) -> Result {
        let mut memory = MEMORY.get();
        memory.last = Some(place);
        if self.lit.is_shown() {
            self.lit.hide();
        } else {
            self.lit.show();
            memory.times_lit += 1;
            // Has `tick` called when that is over.
            place.wake_after(TIME_LIT)?;
        }
        place.play_sound(sounds::BLOCK_LEVER_CLICK)
    }
}

impl BlockEvents for Lamp {
    fn used(&mut self, e: &Used) -> Action {
        let switched = self.switch(e.place);
        let times = MEMORY.get().times_lit;
        e.player.show(&format!("Lit {times} times"));
        switched.into()
    }

    // It was lit long enough.
    fn tick(&mut self, _: &Tick) -> Result {
        self.lit.hide();
        Ok(())
    }

    // Something beside it has changed, which may be its redstone.
    fn updated(&mut self, e: &Updated) -> Result {
        if e.place.is_powered() && !self.lit.is_shown() {
            self.switch(e.place)?;
        }
        Ok(())
    }
}

impl ItemEvents for Remote {
    fn used(&mut self, e: &ItemUsed) -> Action {
        let last = MEMORY.get().last;
        // The lamp may be gone by now.
        match last.and_then(|place| Some((place, Lamp::at(place)?))) {
            Some((place, lamp)) => lamp.switch(place).into(),
            None => {
                e.player.show("Use a lamp first");
                Action::Done
            }
        }
    }
}

/// Where the mod starts: says all that it adds to the game.
#[kubers_mod::main]
fn start(game: &mut Registry) {
    game.block::<Lamp>().recipe(
        shaped![
            " G ",
            "GTG",
            " G ";
            G = items::GLASS, T = items::GLOWSTONE_DUST
        ]
        .count(4),
    );
    game.item::<Remote>().recipe(shapeless![
        items::IRON_INGOT,
        items::REDSTONE,
        items::STONE_BUTTON
    ]);
}

#[cfg(test)]
mod tests {
    use kubers_mod::testing::Game;

    use super::*;

    const PLACE: Place = Place { x: 0, y: 64, z: 0 };

    fn is_lit() -> bool {
        Lamp::at(PLACE).unwrap().lit.is_shown()
    }

    #[test]
    fn a_lamp_goes_out_by_itself() {
        let mut game = Game::new(start);
        game.place_block(PLACE, Lamp::BLOCK);
        assert!(game.use_block(PLACE));
        assert!(is_lit());

        game.pass(TIME_LIT);
        assert!(!is_lit());
    }

    #[test]
    fn redstone_lights_a_lamp() {
        let mut game = Game::new(start);
        game.place_block(PLACE, Lamp::BLOCK);
        game.power(PLACE, true);
        assert!(is_lit());
    }

    #[test]
    fn the_remote_remembers_its_lamp() {
        let mut game = Game::new(start);
        game.use_item(Remote, None);
        assert_eq!(game.shown(), ["Use a lamp first"]);

        game.place_block(PLACE, Lamp::BLOCK);
        game.use_block(PLACE);
        game.reopen();
        game.use_item(Remote, None);
        assert!(!is_lit());
    }
}
