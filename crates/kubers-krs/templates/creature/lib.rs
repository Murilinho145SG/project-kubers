//! Creatures: imps that call the others when one is hurt, and leave when they
//! have had enough, piggy banks that give gold for iron, and snails that hide.

use kubers_mod::kit::{Paint, draw};
use kubers_mod::prelude::*;

/// How far imps hear each other, in blocks.
const CALL: f32 = 16.0;

/// Below this many half hearts, an imp would rather be elsewhere.
const AFRAID: f32 = 5.0;

/// How many nuggets a piggy bank gives for iron, and how likely that is next to
/// the others.
const PAYS: [(u16, u32); 3] = [(70, 4), (25, 9), (5, 27)];

/// Its picture is assets/{id}/textures/entity/imp.png, laid out like that of the
/// game's creature with the same body. For the body of a player, any skin will do.
#[mob(
    name(en_us = "Imp", pt_br = "Diabrete"),
    monster, // goes for players, where it is dark
    body = Player,
    size = 0.6,
    health = 14, // in half hearts, as the damage
    damage = 3,
    speed = 0.3, // a zombie has 0.23
    experience = 6,
    sounds = mobs::VEX,
    drops = [Loot::of(items::BLAZE_POWDER).count(0..=2)],
    found(biomes = biomes::IS_OVERWORLD, often = 40, group = 2..=3),
)]
struct Imp;

impl MobEvents for Imp {
    /// Calls the others, who go for the player.
    fn hurt(&mut self, e: &MobHurt) -> Result {
        let Some(player) = &e.by else {
            return Ok(());
        };
        for other in e.place.mobs(CALL, Some(Imp::MOB)) {
            other.attack(player)?;
        }
        e.place.play_sound(sounds::ENTITY_VEX_CHARGE)
    }

    /// Once a second.
    fn think(&mut self, e: &Think) -> Result {
        if e.mob.health() < AFRAID {
            e.place.particles(particles::LARGE_SMOKE, 30)?;
            e.mob.remove()?;
        }
        Ok(())
    }
}

#[mob(
    name(en_us = "Piggy Bank", pt_br = "Porquinho cofre"),
    animal, // stays, and has young when it is fed
    body = Pig,
    health = 10,
    food = items::GOLDEN_CARROT,
    drops = [Loot::of(items::GOLD_NUGGET).count(3..=9)],
    found(biomes = biomes::IS_FOREST, often = 6),
)]
struct PiggyBank {
    /// How much iron this one has got. Each has its own, kept with the world.
    iron: u32,
}

impl PiggyBank {
    fn pay(&mut self, e: &MobUsed) -> Result {
        e.player.take(items::IRON_INGOT, 1)?;
        self.iron += 1;
        let nuggets = draw(&PAYS).copied().unwrap_or(1);
        e.place.drop_item(items::GOLD_NUGGET, nuggets)?;
        e.place.particles(particles::HEART, 5)?;
        e.place.play_sound(sounds::BLOCK_CHAIN_PLACE)
    }
}

impl MobEvents for PiggyBank {
    fn used(&mut self, e: &MobUsed) -> Action {
        if e.player.holds(items::IRON_INGOT) {
            self.pay(e).into()
        } else {
            Action::Pass
        }
    }

    /// It gives back what it got.
    fn died(&mut self, e: &Died) -> Result {
        if self.iron > 0 {
            e.place.drop_item(items::IRON_INGOT, self.iron)?;
        }
        for player in kubers_mod::players() {
            player.show(&"A piggy bank broke!".gold());
        }
        Ok(())
    }
}

/// Its body is made in Blockbench, as a "Bedrock Entity" with box UV. Exported, it
/// is in assets/{id}/bodies: snail.geo.json, and snail.animation.json with how it
/// moves.
#[mob(
    name(en_us = "Snail", pt_br = "Caracol"),
    animal,
    body = Own,
    room = (0.5, 0.5), // how wide and high it is, in blocks
    health = 6,
    speed = 0.1,
    experience = 1,
    food = items::KELP,
    found(biomes = biomes::IS_FOREST, often = 6, group = 1..=2),
)]
struct Snail;

impl MobEvents for Snail {
    fn hurt(&mut self, e: &MobHurt) -> Result {
        // One of the animations in snail.animation.json. It has `idle` and `walk`
        // without being told.
        e.mob.play("hide")
    }
}

/// Where the mod starts: says all that it adds to the game. The items that bring
/// creatures come with them.
#[kubers_mod::main]
fn start(game: &mut Registry) {
    game.mob::<Imp>();
    game.mob::<PiggyBank>()
        .recipe(shapeless![items::EGG, items::GOLD_INGOT, items::PINK_DYE]);
    game.mob::<Snail>();
}

#[cfg(test)]
mod tests {
    use kubers_mod::testing::Game;

    use super::*;

    const PLACE: Place = Place { x: 3, y: 64, z: 0 };

    #[test]
    fn imps_come_to_help_each_other() {
        let mut game = Game::new(start);
        let [hurt, near, far] =
            [0, 8, 40].map(|away| PLACE.offset(away, 0, 0).summon(Imp::MOB).unwrap());
        game.hit_mob(&hurt, 2.0);
        assert!(game.is_attacked_by(&near));
        assert!(!game.is_attacked_by(&far));
    }

    #[test]
    fn imps_leave_when_they_have_had_enough() {
        let mut game = Game::new(start);
        let imp = PLACE.summon(Imp::MOB).unwrap();
        game.hit_mob(&imp, 8.0);
        game.pass(20);
        assert!(imp.place().is_some());
        game.hit_mob(&imp, 2.0);
        game.pass(20);
        assert_eq!(imp.place(), None);
    }

    #[test]
    fn snails_hide_when_they_are_hurt() {
        let mut game = Game::new(start);
        let snail = PLACE.summon(Snail::MOB).unwrap();
        game.hit_mob(&snail, 1.0);
        assert_eq!(game.played(&snail), ["hide"]);
    }

    #[test]
    fn piggy_banks_pay_for_iron_and_keep_it() {
        let mut game = Game::new(start);
        let pig = PLACE.summon(PiggyBank::MOB).unwrap();
        assert!(!game.use_mob(&pig));
        game.player().give(items::IRON_INGOT, 2).unwrap();
        game.hold(items::IRON_INGOT);
        assert!(game.use_mob(&pig));
        assert_eq!(game.player().count(items::IRON_INGOT), 1);
        let [(_, item, nuggets)] = &game.dropped()[..] else {
            panic!("it gave nothing, or too much");
        };
        assert_eq!(*item, items::GOLD_NUGGET);
        assert!(PAYS.iter().any(|(_, pays)| pays == nuggets));

        // It remembers what it got when the world is opened again.
        game.reopen();
        game.hit_mob(&pig, 50.0);
        assert_eq!(game.dropped(), [(PLACE, items::IRON_INGOT, 1)]);
    }
}
