//! Blocks that hold a surprise, good or bad, and clovers to make them with.

use kubers_mod::announce;
use kubers_mod::kit::{Paint, draw};
use kubers_mod::prelude::*;

#[block(
    name(en_us = "Lucky Block", pt_br = "Bloco da sorte"),
    hardness = 0.3,
    sound = Wood,
    light = 6,
    drops = [], // nothing by itself: `broken` sees to that
)]
struct Lucky;

#[item(
    name(en_us = "Clover", pt_br = "Trevo"),
    tooltip(en_us = "Monsters have some", pt_br = "Os monstros têm alguns")
)]
struct Clover;

/// What can be in a block.
#[derive(Debug, Clone)]
enum Surprise {
    Items(Item, u32),
    Effect(Effect),
    Experience(u32),
    Mob(MobKind),
    Explosion,
    Jackpot,
}

/// The number says how likely each is, next to the others.
const SURPRISES: [(u16, Surprise); 9] = [
    (20, Surprise::Items(items::IRON_INGOT, 6)),
    (20, Surprise::Items(items::GOLDEN_CARROT, 8)),
    (10, Surprise::Items(items::DIAMOND, 2)),
    (15, Surprise::Experience(60)),
    (10, Surprise::Effect(effects::REGENERATION)),
    (10, Surprise::Mob(mobs::CHICKEN)),
    (8, Surprise::Mob(mobs::ZOMBIE)),
    (5, Surprise::Explosion),
    (2, Surprise::Jackpot),
];

/// Out of a hundred monsters, how many have a clover.
const CLOVERS: u16 = 20;

const MONSTERS: [MobKind; 4] = [mobs::ZOMBIE, mobs::SKELETON, mobs::SPIDER, mobs::CREEPER];

impl Surprise {
    fn happen(self, place: Place, player: &Player) -> Result {
        match self {
            Self::Items(item, count) => place.drop_item(item, count)?,
            Self::Effect(effect) => player.effect(effect, 20, 2)?,
            Self::Experience(points) => player.experience(points),
            Self::Mob(mob) => {
                place.summon(mob)?;
            }
            Self::Explosion => {
                player.title(&"Oh no".red(), "");
                place.offset(0, 1, 0).explode(2.0)?;
            }
            Self::Jackpot => {
                place.drop_item(items::DIAMOND_BLOCK, 3)?;
                player.title(&"JACKPOT".gold().bold(), "What luck!");
                announce(&format!("{} hit the jackpot!", player.name().yellow()));
            }
        }
        place.particles(particles::HAPPY_VILLAGER, 20)?;
        place.play_sound(sounds::ENTITY_PLAYER_LEVELUP)
    }
}

impl BlockEvents for Lucky {
    fn broken(&mut self, e: &Broken) -> Result {
        match draw(&SURPRISES) {
            Some(surprise) => surprise.clone().happen(e.place, &e.player),
            None => Ok(()),
        }
    }
}

fn drop_clover(e: &mut Killed) -> Result {
    let has_clover = *draw(&[(CLOVERS, true), (100 - CLOVERS, false)]).unwrap_or(&false);
    if MONSTERS.contains(&e.mob) && has_clover {
        e.place.drop_item(Clover, 1)?;
    }
    Ok(())
}

/// Where the mod starts: says all that it adds to the game.
#[kubers_mod::main]
fn start(game: &mut Registry) {
    game.block::<Lucky>().recipe(shaped![
        "GGG",
        "GCG",
        "GGG";
        G = items::GOLD_NUGGET, C = Clover
    ]);
    game.item::<Clover>();
    game.on(drop_clover);
}

#[cfg(test)]
mod tests {
    use kubers_mod::testing::Game;

    use super::*;

    const PLACE: Place = Place { x: 0, y: 64, z: 0 };

    #[test]
    fn every_surprise_works() {
        let mut game = Game::new(start);
        for (_, what) in SURPRISES {
            assert_eq!(what.happen(PLACE, &game.player()), Ok(()));
        }
        assert_eq!(game.experience(), 60);
        assert_eq!(PLACE.mobs(1.0, None).len(), 2);
        assert_eq!(game.said().len(), 1);
    }

    #[test]
    fn some_monsters_have_clovers() {
        let mut game = Game::new(start);
        for _ in 0..200 {
            game.kill(mobs::ZOMBIE, PLACE);
        }
        let clovers = game.dropped().len();
        assert!((1..200).contains(&clovers), "{clovers}");

        game.kill(mobs::COW, PLACE);
        assert_eq!(game.dropped(), []);
    }
}
