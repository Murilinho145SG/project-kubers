//! A wand with two spells, and a pie that does more than fill the stomach.

use kubers_mod::kit::{Cooldowns, connected};
use kubers_mod::{ItemEat, ItemUse, Mod, Place, Player, WorldError, names, register};

// Gives items::WAND and all else that mod.toml has.
names!();

/// How many blocks the wand mines at once.
const MOST: usize = 32;

/// In seconds.
const WAIT: u32 = 5;

/// How long players have to wait. That need not be kept with the world, so this
/// mod has no `save`.
struct Wands {
    waits: Cooldowns<Player>,
}

/// Mines the whole vein that the ore there belongs to.
fn mine(ore: Place, player: &Player) -> Result<(), WorldError> {
    let vein = connected(ore, MOST);
    for place in &vein {
        place.break_block(true)?;
        place.particles("minecraft:enchant", 10)?;
    }
    player.show(&format!("{} at once!", vein.len()));
    ore.play_sound("minecraft:block.amethyst_block.break")
}

/// Has the player run faster for a while.
fn hurry(player: &Player) -> Result<(), WorldError> {
    player.effect("minecraft:speed", 10, 2)?;
    player.effect("minecraft:jump_boost", 10, 1)
}

fn is_ore(place: Place) -> bool {
    place
        .block()
        .is_some_and(|block| block.id().ends_with("_ore"))
}

impl Mod for Wands {
    fn start() -> Self {
        Self {
            waits: Cooldowns::default(),
        }
    }

    fn item_used(&mut self, used: ItemUse) -> bool {
        let ItemUse { player, place, .. } = used;
        if place.is_some_and(|place| !is_ore(place)) {
            // As if the wand were a stick.
            return false;
        }
        if let Err(left) = self.waits.try_use(player.clone(), WAIT) {
            player.show(&format!("The wand rests for {left} seconds"));
            return true;
        }
        let done = match place {
            Some(ore) => mine(ore, &player),
            None => hurry(&player),
        };
        if let Err(error) = done {
            player.say(&format!("The spell failed: {error}"));
        }
        true
    }

    fn item_eaten(&mut self, eaten: ItemEat) {
        if eaten.item == items::PIE {
            eaten.player.heal(4.0);
            eaten.player.show("Delicious!");
        }
    }
}

register!(Wands);

#[cfg(test)]
mod tests {
    use kubers_mod::Block;
    use kubers_mod::testing::Game;

    use super::*;

    const ORE: Block = Block::named("minecraft:diamond_ore");
    const PLACE: Place = Place { x: 0, y: 12, z: 0 };

    #[test]
    fn the_wand_mines_a_whole_vein() {
        let mut game = Game::<Wands>::new();
        let vein = [PLACE, PLACE.offset(1, 0, 0), PLACE.offset(2, 1, 0)];
        let other = PLACE.offset(9, 0, 0);
        for place in vein.into_iter().chain([other]) {
            game.place_block(place, &ORE);
        }
        assert!(game.use_item(&items::WAND, Some(PLACE)));
        assert!(vein.iter().all(|place| !is_ore(*place)));
        assert!(is_ore(other));
        assert_eq!(game.dropped().len(), 3);

        // It has to rest first.
        game.use_item(&items::WAND, Some(other));
        assert!(is_ore(other));
        game.pass(WAIT * 20);
        game.use_item(&items::WAND, Some(other));
        assert!(!is_ore(other));
    }

    #[test]
    fn in_the_air_the_wand_makes_players_fast() {
        let mut game = Game::<Wands>::new();
        game.use_item(&items::WAND, None);
        assert_eq!(game.effects(), ["minecraft:speed", "minecraft:jump_boost"]);
    }

    #[test]
    fn pie_heals() {
        let mut game = Game::<Wands>::new();
        game.player().hurt(10.0);
        game.eat(&items::PIE);
        assert!(game.player().health() > 13.0);
    }
}
