//! Creatures: imps that call the others when one is hurt, and leave when they
//! have had enough, piggy banks that give gold for iron, and snails that hide.

use kubers_mod::kit::{Paint, draw};
use kubers_mod::{
    Item, MobDeath, MobHurt, MobThink, MobUse, Mod, Player, WorldError, names, register,
};

// Gives mobs::IMP and all else that mod.toml has.
names!();

const IRON: Item = Item::named("minecraft:iron_ingot");
const NUGGET: Item = Item::named("minecraft:gold_nugget");

/// How far imps hear each other, in blocks.
const CALL: f32 = 16.0;

/// Below this many half hearts, an imp would rather be elsewhere.
const AFRAID: f32 = 5.0;

/// How many nuggets a piggy bank gives for iron, and how likely that is next to
/// the others.
const PAYS: [(u16, u32); 3] = [(70, 4), (25, 9), (5, 27)];

fn call_others(hurt: &MobHurt, by: &Player) {
    for other in hurt.place.mobs(CALL, Some(&mobs::IMP)) {
        // Those that died meanwhile do not come.
        let _ = other.attack(by);
    }
    let _ = hurt.place.play_sound("minecraft:entity.vex.charge");
}

/// Gives whether the player had iron for it.
fn pay(used: &MobUse) -> Result<bool, WorldError> {
    if !used.player.holds(&IRON) {
        return Ok(false);
    }
    used.player.take(&IRON, 1)?;
    let nuggets = draw(&PAYS).copied().unwrap_or(1);
    used.place.drop_item(&NUGGET, nuggets)?;
    used.place.particles("minecraft:heart", 5)?;
    used.place.play_sound("minecraft:block.chain.place")?;
    Ok(true)
}

struct Creatures;

impl Mod for Creatures {
    fn start() -> Self {
        Self
    }

    fn mob_used(&mut self, used: MobUse) -> bool {
        if *used.mob.kind() != mobs::PIGGY_BANK {
            return false;
        }
        pay(&used).unwrap_or_else(|error| {
            used.player.show(&format!("The piggy bank is stuck: {error}"));
            true
        })
    }

    fn mob_hurt(&mut self, hurt: MobHurt) {
        if *hurt.mob.kind() == mobs::IMP
            && let Some(player) = &hurt.by
        {
            call_others(&hurt, player);
        }
        if *hurt.mob.kind() == mobs::SNAIL {
            // One of the animations in snail.animation.json. It has `idle` and `walk`
            // without being told.
            let _ = hurt.mob.play("hide");
        }
    }

    fn mob_thinks(&mut self, thinks: MobThink) {
        let MobThink { mob, place, .. } = thinks;
        if mob.health() < AFRAID {
            // It goes in a puff of smoke, unless it died in this very moment.
            let _ = place.particles("minecraft:large_smoke", 30);
            let _ = mob.remove();
        }
    }

    fn mob_died(&mut self, died: MobDeath) {
        if *died.mob.kind() == mobs::PIGGY_BANK {
            for player in kubers_mod::players() {
                player.show(&"A piggy bank broke!".gold());
            }
        }
    }
}

register!(Creatures);

#[cfg(test)]
mod tests {
    use kubers_mod::Place;
    use kubers_mod::testing::Game;

    use super::*;

    const PLACE: Place = Place { x: 3, y: 64, z: 0 };

    #[test]
    fn imps_come_to_help_each_other() {
        let mut game = Game::<Creatures>::new();
        let [hurt, near, far] =
            [0, 8, 40].map(|away| PLACE.offset(away, 0, 0).summon(&mobs::IMP).unwrap());
        game.hit_mob(&hurt, 2.0);
        assert!(game.is_attacked_by(&near));
        assert!(!game.is_attacked_by(&far));
    }

    #[test]
    fn imps_leave_when_they_have_had_enough() {
        let mut game = Game::<Creatures>::new();
        let imp = PLACE.summon(&mobs::IMP).unwrap();
        game.hit_mob(&imp, 8.0);
        game.pass(20);
        assert!(imp.place().is_some());
        game.hit_mob(&imp, 2.0);
        game.pass(20);
        assert_eq!(imp.place(), None);
    }

    #[test]
    fn snails_hide_when_they_are_hurt() {
        let mut game = Game::<Creatures>::new();
        let snail = PLACE.summon(&mobs::SNAIL).unwrap();
        game.hit_mob(&snail, 1.0);
        assert_eq!(game.played(&snail), ["hide"]);
    }

    #[test]
    fn piggy_banks_pay_for_iron() {
        let mut game = Game::<Creatures>::new();
        let pig = PLACE.summon(&mobs::PIGGY_BANK).unwrap();
        assert!(!game.use_mob(&pig));
        game.player().give(&IRON, 2).unwrap();
        game.hold(&IRON);
        assert!(game.use_mob(&pig));
        assert_eq!(game.player().count(&IRON), 1);
        let [(_, item, nuggets)] = &game.dropped()[..] else {
            panic!("it gave nothing, or too much");
        };
        assert_eq!(*item, NUGGET);
        assert!(PAYS.iter().any(|(_, pays)| pays == nuggets));
    }
}
