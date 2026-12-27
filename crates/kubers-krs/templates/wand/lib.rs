//! A wand with two spells, and a pie that does more than fill the stomach.

use kubers_mod::kit::{Cooldowns, connected};
use kubers_mod::prelude::*;

/// How many blocks the wand mines at once.
const MOST: usize = 32;

/// In seconds.
const WAIT: u32 = 5;

/// How long players have to wait until their next spell.
static WAITS: Saved<Cooldowns<Player>> = Saved::new("waits");

/// Its picture is assets/{id}/textures/item/wand.png.
#[item(
    name(en_us = "Miner's Wand", pt_br = "Varinha do minerador"),
    tooltip(en_us = "Use it on ore, or in the air", pt_br = "Use em um minério, ou no ar"),
    stack = 1,
    glint, // shines like something enchanted
)]
struct Wand;

/// Mines the whole vein that the ore there belongs to.
fn mine(ore: Place, player: &Player) -> Result {
    let vein = connected(ore, MOST);
    for place in &vein {
        place.break_block(true)?;
        place.particles(particles::ENCHANT, 10)?;
    }
    player.show(&format!("{} at once!", vein.len()));
    ore.play_sound(sounds::BLOCK_AMETHYST_BLOCK_BREAK)
}

/// Has the player run faster for a while.
fn hurry(player: &Player) -> Result {
    player.effect(effects::SPEED, 10, 2)?;
    player.effect(effects::JUMP_BOOST, 10, 1)
}

fn is_ore(place: Place) -> bool {
    place
        .block()
        .is_some_and(|block| block.id().ends_with("_ore"))
}

impl ItemEvents for Wand {
    fn used(&mut self, e: &ItemUsed) -> Action {
        if e.place.is_some_and(|place| !is_ore(place)) {
            // As if the wand were a stick.
            return Action::Pass;
        }
        if let Err(left) = WAITS.get().try_use(e.player.clone(), WAIT) {
            e.player.show(&format!("The wand rests for {left} seconds"));
            return Action::Done;
        }
        match e.place {
            Some(ore) => mine(ore, &e.player).into(),
            None => hurry(&e.player).into(),
        }
    }
}

#[item(
    name(en_us = "Berry Pie", pt_br = "Torta de frutas"),
    food(hunger = 6, saturation = 7.2, always)
)]
struct Pie;

impl ItemEvents for Pie {
    fn eaten(&mut self, e: &Eaten) -> Result {
        e.player.heal(4.0);
        e.player.show("Delicious!");
        Ok(())
    }
}

/// Where the mod starts: says all that it adds to the game.
#[kubers_mod::main]
fn start(game: &mut Registry) {
    game.item::<Wand>()
        .recipe(shaped![" D", "S "; D = items::DIAMOND, S = items::STICK]);
    game.item::<Pie>().recipe(shapeless![
        items::WHEAT,
        items::SUGAR,
        items::SWEET_BERRIES,
        items::SWEET_BERRIES
    ]);
}

#[cfg(test)]
mod tests {
    use kubers_mod::testing::Game;

    use super::*;

    const PLACE: Place = Place { x: 0, y: 12, z: 0 };

    #[test]
    fn the_wand_mines_a_whole_vein() {
        let mut game = Game::new(start);
        let vein = [PLACE, PLACE.offset(1, 0, 0), PLACE.offset(2, 1, 0)];
        let other = PLACE.offset(9, 0, 0);
        for place in vein.into_iter().chain([other]) {
            place.set_block(blocks::DIAMOND_ORE).unwrap();
        }
        assert!(game.use_item(Wand, Some(PLACE)));
        assert!(!vein.into_iter().any(is_ore));
        assert!(is_ore(other));
        assert_eq!(game.dropped().len(), 3);

        // It has to rest first.
        game.use_item(Wand, Some(other));
        assert!(is_ore(other));
        game.pass(WAIT * 20);
        game.use_item(Wand, Some(other));
        assert!(!is_ore(other));
    }

    #[test]
    fn in_the_air_the_wand_makes_players_fast() {
        let mut game = Game::new(start);
        game.use_item(Wand, None);
        assert_eq!(
            game.effects(),
            [effects::SPEED.id(), effects::JUMP_BOOST.id()]
        );
    }

    #[test]
    fn pie_heals() {
        let mut game = Game::new(start);
        game.player().hurt(10.0);
        game.eat(Pie);
        assert!(game.player().health() > 13.0);
    }
}
