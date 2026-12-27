//! Tools and armor that do more than the game's own: a sword that slows down, a
//! hammer that breaks nine blocks, and armor that keeps fire away.

use kubers_mod::{
    Direction, ItemHit, ItemMine, Mod, Place, Player, WorldError, names, players, register,
};

// Gives items::SWORD and all else that mod.toml has.
names!();

/// Blocks that a hammer leaves alone, whatever is around them.
const TOO_HARD: [&str; 3] = [
    "minecraft:bedrock",
    "minecraft:obsidian",
    "minecraft:end_portal_frame",
];

/// The way that a player looks at a block, more or less: along the longest way
/// from their head to it.
fn facing(player: &Player, block: Place) -> Direction {
    let Some(feet) = player.place() else {
        return Direction::Down;
    };
    let head = feet.offset(0, 1, 0);
    let ways = Direction::ALL.map(|way| (head.toward(way, 1).distance(block), way));
    let nearest = ways.into_iter().min_by(|one, other| one.0.total_cmp(&other.0));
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

/// Breaks what is of the same kind as the block that the player broke.
fn hammer(mined: &ItemMine) -> Result<(), WorldError> {
    let mut broken = 0;
    if !TOO_HARD.contains(&mined.block.id()) {
        for place in around(mined.place, facing(&mined.player, mined.place)) {
            if place.block().as_ref() == Some(&mined.block) {
                place.break_block(!mined.player.is_creative())?;
                broken += 1;
            }
        }
    }
    // The game itself takes one for the block in the middle.
    mined.player.wear_held(broken);
    Ok(())
}

struct Gear;

impl Mod for Gear {
    fn start() -> Self {
        Self
    }

    fn item_hit(&mut self, hit: ItemHit) {
        if hit.item == items::SWORD {
            // What died of it needs no slowness.
            let _ = hit.mob.effect("minecraft:slowness", 4, 2);
            let _ = hit.place.particles("minecraft:crimson_spore", 20);
        }
    }

    fn item_mined(&mut self, mined: ItemMine) {
        // Sneaking breaks just the one.
        if mined.item == items::HAMMER
            && !mined.player.is_sneaking()
            && let Err(error) = hammer(&mined)
        {
            mined.player.show(&format!("The hammer slipped: {error}"));
        }
    }

    fn every_second(&mut self) {
        let armor = [
            items::HELMET,
            items::CHESTPLATE,
            items::LEGGINGS,
            items::BOOTS,
        ];
        for player in players() {
            if armor.iter().all(|piece| player.wears(piece)) {
                // Those who have left do without.
                let _ = player.effect("minecraft:fire_resistance", 3, 1);
            }
        }
    }
}

register!(Gear);

#[cfg(test)]
mod tests {
    use kubers_mod::testing::Game;
    use kubers_mod::{Block, MobKind};

    use super::*;

    const STONE: Block = Block::named("minecraft:stone");
    /// In front of the player's head, who stands at 0, 64, 0.
    const WALL: Place = Place { x: 0, y: 65, z: 2 };

    fn wall() -> impl Iterator<Item = Place> {
        around(WALL, Direction::South).chain([WALL])
    }

    #[test]
    fn a_hammer_breaks_nine_blocks() {
        let mut game = Game::<Gear>::new();
        for place in wall() {
            game.place_block(place, &STONE);
        }
        let behind = WALL.offset(0, 0, 1);
        game.place_block(behind, &STONE);
        game.mine(&items::HAMMER, WALL);
        assert!(wall().all(|place| place.block() != Some(STONE)));
        assert_eq!(behind.block(), Some(STONE));
        assert_eq!(game.worn(), 8);
    }

    #[test]
    fn a_hammer_breaks_one_block_for_those_who_sneak() {
        let mut game = Game::<Gear>::new();
        for place in wall() {
            game.place_block(place, &STONE);
        }
        game.sneak(true);
        game.mine(&items::HAMMER, WALL);
        assert_eq!(wall().filter(|place| place.block() == Some(STONE)).count(), 8);
    }

    #[test]
    fn a_sword_takes_what_it_hits_for_no_more_than_a_hit() {
        let mut game = Game::<Gear>::new();
        let pig = WALL.summon(&MobKind::named("minecraft:pig")).unwrap();
        game.hold(&items::SWORD);
        game.hit_mob(&pig, 8.0);
        assert_eq!(pig.health(), 12.0);
        game.hit_mob(&pig, 50.0);
        assert_eq!(pig.place(), None);
    }

    #[test]
    fn only_all_of_the_armor_keeps_fire_away() {
        let mut game = Game::<Gear>::new();
        game.dress(&[items::HELMET, items::BOOTS]);
        game.pass(20);
        assert!(game.effects().is_empty());
        game.dress(&[
            items::HELMET,
            items::CHESTPLATE,
            items::LEGGINGS,
            items::BOOTS,
        ]);
        game.pass(20);
        assert_eq!(game.effects(), ["minecraft:fire_resistance"]);
    }
}
