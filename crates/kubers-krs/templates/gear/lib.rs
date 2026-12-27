//! Tools and armor that do more than the game's own: a sword that slows down, a
//! hammer that breaks nine blocks, and armor that keeps fire away.

use kubers_mod::prelude::*;

/// Blocks that a hammer leaves alone, whatever is around them.
const TOO_HARD: [Block; 3] = [blocks::BEDROCK, blocks::OBSIDIAN, blocks::END_PORTAL_FRAME];

#[item(name(en_us = "Ruby", pt_br = "Rubi"))]
struct Ruby;

/// What the tools and the armor are made of. Iron has a durability of 250, a speed
/// of 6, a damage of 2 and an enchanting of 14; diamond has 1561, 8, 3 and 10.
///
/// How armor looks when it is worn is in assets/{id}/textures/entity/equipment:
/// humanoid/ruby.png, and humanoid_leggings/ruby.png for the leggings.
#[material(
    id = "ruby",
    durability = 900,
    level = Diamond, // breaks what diamond tools do
    speed = 7,
    damage = 3,
    enchanting = 16,
    repair = Ruby, // mends them on an anvil
    // In half shields. Iron lasts 15, diamond 33.
    armor(helmet = 3, chestplate = 7, leggings = 6, boots = 3, lasts = 25),
)]
struct OfRuby;

#[block(
    name(en_us = "Ruby Ore", pt_br = "Minério de rubi"),
    hardness = 3,
    tool = Pickaxe,
    tier = Iron,
    drops = [Loot::of(Ruby).count(1..=2)], // more with fortune
    found(ground = [Stone, Deepslate], heights = -48..=32, veins = 6, size = 6),
)]
struct RubyOre;

/// No whole cube: each box goes from one corner to the other, in sixteenths.
#[block(
    name(en_us = "Ruby Lamp", pt_br = "Lamparina de rubi"),
    sound = Glass,
    light = 14,
    boxes = [[4, 0, 4, 12, 2, 12], [5, 2, 5, 11, 9, 11], [6, 9, 6, 10, 11, 10]],
)]
struct RubyLamp;

#[item(
    name(en_us = "Ruby Sword", pt_br = "Espada de rubi"),
    tooltip(en_us = "Slows down what it hits", pt_br = "Deixa lento quem ela acerta"),
    tool = Sword,
    material = OfRuby,
)]
struct RubySword;

impl ItemEvents for RubySword {
    fn hit(&mut self, e: &Hit) -> Result {
        e.place.particles(particles::CRIMSON_SPORE, 20)?;
        // What died of it needs no slowness, and that is where this ends then.
        e.mob.effect(effects::SLOWNESS, 4, 2)
    }
}

#[item(
    name(en_us = "Ruby Hammer", pt_br = "Marreta de rubi"),
    tooltip(en_us = "Breaks nine blocks at once", pt_br = "Quebra nove blocos de uma vez"),
    tool = Pickaxe,
    material = OfRuby,
    damage = 9,    // with the hand's own, as players see it
    attacks = 0.8, // in a second
)]
struct RubyHammer;

impl ItemEvents for RubyHammer {
    /// Breaks what is of the same kind as the block that the player broke.
    fn mined(&mut self, e: &Mined) -> Result {
        // Sneaking breaks just the one.
        if e.player.is_sneaking() || TOO_HARD.contains(&e.block) {
            return Ok(());
        }
        let mut broken = 0;
        for place in around(e.place, facing(&e.player, e.place)) {
            if place.block().as_ref() == Some(&e.block) {
                place.break_block(!e.player.is_creative())?;
                broken += 1;
            }
        }
        // The game itself takes one for the block in the middle.
        e.player.wear_held(broken);
        Ok(())
    }
}

/// The way that a player looks at a block, more or less: along the longest way
/// from their head to it.
fn facing(player: &Player, block: Place) -> Direction {
    let Some(feet) = player.place() else {
        return Direction::Down;
    };
    let head = feet.offset(0, 1, 0);
    let ways = Direction::ALL.map(|way| (head.toward(way, 1).distance(block), way));
    let nearest = ways
        .into_iter()
        .min_by(|one, other| one.0.total_cmp(&other.0));
    nearest.map_or(Direction::Down, |(_, way)| way)
}

/// The eight places around one, across the way that the player looks.
fn around(place: Place, way: Direction) -> impl Iterator<Item = Place> {
    let steps = (-1..=1).flat_map(|one| (-1..=1).map(move |other| (one, other)));
    steps
        .filter(|step| *step != (0, 0))
        .map(move |(one, other)| match way {
            Direction::Down | Direction::Up => place.offset(one, 0, other),
            Direction::North | Direction::South => place.offset(one, other, 0),
            Direction::West | Direction::East => place.offset(0, one, other),
        })
}

#[item(name(en_us = "Ruby Axe", pt_br = "Machado de rubi"), tool = Axe, material = OfRuby)]
struct RubyAxe;

#[item(name(en_us = "Ruby Helmet", pt_br = "Capacete de rubi"), armor = Helmet, material = OfRuby)]
struct RubyHelmet;

#[item(
    name(en_us = "Ruby Chestplate", pt_br = "Peitoral de rubi"),
    armor = Chestplate,
    material = OfRuby,
)]
struct RubyChestplate;

#[item(name(en_us = "Ruby Leggings", pt_br = "Calças de rubi"), armor = Leggings, material = OfRuby)]
struct RubyLeggings;

#[item(name(en_us = "Ruby Boots", pt_br = "Botas de rubi"), armor = Boots, material = OfRuby)]
struct RubyBoots;

const ARMOR: [Item; 4] = [
    RubyHelmet::ITEM,
    RubyChestplate::ITEM,
    RubyLeggings::ITEM,
    RubyBoots::ITEM,
];

/// Those who wear all of the armor do not burn.
fn keep_fire_away(_: &mut EverySecond) -> Result {
    for player in kubers_mod::players() {
        if ARMOR.iter().all(|piece| player.wears(piece)) {
            player.effect(effects::FIRE_RESISTANCE, 3, 1)?;
        }
    }
    Ok(())
}

/// Where the mod starts: says all that it adds to the game.
#[kubers_mod::main]
fn start(game: &mut Registry) {
    game.block::<RubyOre>();
    game.block::<RubyLamp>().recipe(shaped![
        " R ",
        "RTR",
        "III";
        R = Ruby, T = items::TORCH, I = items::IRON_NUGGET
    ]);
    game.item::<Ruby>()
        .recipe(Recipe::smelt(RubyOre).experience(1));

    game.item::<RubySword>()
        .recipe(shaped!["R", "R", "S"; R = Ruby, S = items::STICK]);
    game.item::<RubyHammer>()
        .recipe(shaped!["RRR", "RSR", " S "; R = Ruby, S = items::STICK]);
    game.item::<RubyAxe>()
        .recipe(shaped!["RR", "RS", " S"; R = Ruby, S = items::STICK]);
    game.item::<RubyHelmet>()
        .recipe(shaped!["RRR", "R R"; R = Ruby]);
    game.item::<RubyChestplate>()
        .recipe(shaped!["R R", "RRR", "RRR"; R = Ruby]);
    game.item::<RubyLeggings>()
        .recipe(shaped!["RRR", "R R", "R R"; R = Ruby]);
    game.item::<RubyBoots>()
        .recipe(shaped!["R R", "R R"; R = Ruby]);

    game.on(keep_fire_away);
}

#[cfg(test)]
mod tests {
    use kubers_mod::testing::Game;

    use super::*;

    /// In front of the player's head, who stands at 0, 64, 0.
    const WALL: Place = Place { x: 0, y: 65, z: 2 };

    /// A wall of stone, and the game that it is in.
    fn with_a_wall() -> Game {
        let game = Game::new(start);
        for place in wall() {
            place.set_block(blocks::STONE).unwrap();
        }
        game
    }

    fn wall() -> impl Iterator<Item = Place> {
        around(WALL, Direction::South).chain([WALL])
    }

    fn is_stone(place: Place) -> bool {
        place.block() == Some(blocks::STONE)
    }

    #[test]
    fn a_hammer_breaks_nine_blocks() {
        let mut game = with_a_wall();
        let behind = WALL.offset(0, 0, 1);
        behind.set_block(blocks::STONE).unwrap();
        game.mine(RubyHammer, WALL);
        assert!(!wall().any(is_stone));
        assert!(is_stone(behind));
        assert_eq!(game.worn(), 8);
    }

    #[test]
    fn a_hammer_breaks_one_block_for_those_who_sneak() {
        let mut game = with_a_wall();
        game.sneak(true);
        game.mine(RubyHammer, WALL);
        assert_eq!(wall().filter(|place| is_stone(*place)).count(), 8);
    }

    #[test]
    fn a_sword_takes_what_it_hits_for_no_more_than_a_hit() {
        let mut game = Game::new(start);
        let pig = WALL.summon(mobs::PIG).unwrap();
        game.hold(RubySword);
        game.hit_mob(&pig, 8.0);
        assert_eq!(pig.health(), 12.0);
        game.hit_mob(&pig, 50.0);
        assert_eq!(pig.place(), None);
    }

    #[test]
    fn only_all_of_the_armor_keeps_fire_away() {
        let mut game = Game::new(start);
        game.dress(&ARMOR[..2]);
        game.pass(20);
        assert!(game.effects().is_empty());
        game.dress(&ARMOR);
        game.pass(20);
        assert_eq!(game.effects(), [effects::FIRE_RESISTANCE.id()]);
    }
}
