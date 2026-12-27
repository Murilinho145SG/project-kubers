//! Blocks that hold a surprise, good or bad, and clovers to make them with.

use kubers_mod::kit::{Paint, draw};
use kubers_mod::{
    BlockBreak, Item, MobKill, Mod, Place, Player, WorldError, announce, command, names, register,
};

// Gives blocks::LUCKY and all else that mod.toml has.
names!();

/// What can be in a block.
#[derive(Debug, Clone, Copy)]
enum Surprise {
    Items(&'static str, u32),
    Effect(&'static str),
    Experience(u32),
    Mob(&'static str),
    Explosion,
    Jackpot,
}

/// The number says how likely each is, next to the others.
const SURPRISES: [(u16, Surprise); 9] = [
    (20, Surprise::Items("minecraft:iron_ingot", 6)),
    (20, Surprise::Items("minecraft:golden_carrot", 8)),
    (10, Surprise::Items("minecraft:diamond", 2)),
    (15, Surprise::Experience(60)),
    (10, Surprise::Effect("minecraft:regeneration")),
    (10, Surprise::Mob("minecraft:chicken")),
    (8, Surprise::Mob("minecraft:zombie")),
    (5, Surprise::Explosion),
    (2, Surprise::Jackpot),
];

/// Out of a hundred monsters, how many have a clover.
const CLOVERS: u16 = 20;

const MONSTERS: [&str; 4] = [
    "minecraft:zombie",
    "minecraft:skeleton",
    "minecraft:spider",
    "minecraft:creeper",
];

fn surprise(what: Surprise, place: Place, player: &Player) -> Result<(), WorldError> {
    match what {
        Surprise::Items(item, count) => place.drop_item(&Item::named(item), count)?,
        Surprise::Effect(effect) => player.effect(effect, 20, 2)?,
        Surprise::Experience(points) => player.experience(points),
        Surprise::Mob(mob) => {
            let Place { x, y, z } = place;
            // For what the library has no function for, there are the game's
            // own commands.
            if let Err(error) = command(&format!("summon {mob} {x} {y} {z}")) {
                player.say(&error);
            }
        }
        Surprise::Explosion => {
            player.title(&"Oh no".red(), "");
            place.offset(0, 1, 0).explode(2.0)?;
        }
        Surprise::Jackpot => {
            place.drop_item(&Item::named("minecraft:diamond_block"), 3)?;
            player.title(&"JACKPOT".gold().bold(), "What luck!");
            announce(&format!("{} hit the jackpot!", player.name().yellow()));
        }
    }
    place.particles("minecraft:happy_villager", 20)?;
    place.play_sound("minecraft:entity.player.levelup")
}

struct Lucky;

impl Mod for Lucky {
    fn start() -> Self {
        Self
    }

    fn block_broken(&mut self, broken: BlockBreak) {
        if let Some(what) = draw(&SURPRISES)
            && let Err(error) = surprise(*what, broken.place, &broken.player)
        {
            broken
                .player
                .say(&format!("The surprise got lost: {error}"));
        }
    }

    fn mob_killed(&mut self, killed: MobKill) {
        let has_clover = *draw(&[(CLOVERS, true), (100 - CLOVERS, false)]).unwrap_or(&false);
        if MONSTERS.contains(&killed.mob.as_str()) && has_clover {
            // Someone who has left the place does without.
            let _ = killed.place.drop_item(&items::CLOVER, 1);
        }
    }
}

register!(Lucky);

#[cfg(test)]
mod tests {
    use kubers_mod::testing::Game;

    use super::*;

    const PLACE: Place = Place { x: 0, y: 64, z: 0 };

    #[test]
    fn every_surprise_works() {
        let mut game = Game::<Lucky>::new();
        for (_, what) in SURPRISES {
            assert_eq!(surprise(what, PLACE, &game.player()), Ok(()), "{what:?}");
        }
        assert_eq!(game.experience(), 60);
        assert_eq!(game.commands().len(), 2);
        assert_eq!(game.said().len(), 1);
    }

    #[test]
    fn some_monsters_have_clovers() {
        let mut game = Game::<Lucky>::new();
        for _ in 0..200 {
            game.kill("minecraft:zombie", PLACE);
        }
        let clovers = game.dropped().len();
        assert!((1..200).contains(&clovers), "{clovers}");

        game.kill("minecraft:cow", PLACE);
        assert_eq!(game.dropped(), []);
    }
}
