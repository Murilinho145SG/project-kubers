//! What the game would do.

use super::{AIR, HEIGHTS, MOST, PLAYER, Timer, World, world};
use crate::player::EntityId;
use crate::wire::Writer;
use crate::{Block, Direction, Item, Place, Player, WorldError};

pub(crate) use super::fluid::{add_fluid, fluid, offer_fluid, request_fluid, use_fluid};
pub(crate) use super::mob::{
    calm_mob, heal_mob, hurt_mob, mob_attack, mob_effect, mob_health, mob_place, mobs_near,
    move_mob, name_mob, play_mob, remove_mob, summon, walk_mob,
};
pub(crate) use super::store::{
    add_energy, contents, energy, extract, insert, offer_energy, offer_item, open_block,
    open_screen, request_item, set_bar, set_text, use_energy,
};

/// Only the game asks in a way that takes this.
pub(crate) fn answer(_: Writer) {}

pub(crate) fn log(text: &str) {
    println!("{text}");
}

pub(crate) fn panicked(text: &str) {
    eprintln!("{text}");
}

pub(crate) fn announce(text: &str) {
    say(PLAYER, text);
}

/// The same ones in every test, so that a test does the same every time.
pub(crate) fn random() -> u32 {
    world(|world| {
        world.drawn = world.drawn.wrapping_add(0x9E37_79B9);
        let mixed = (world.drawn ^ (world.drawn >> 16)).wrapping_mul(0x85EB_CA6B);
        mixed ^ (mixed >> 13)
    })
}

pub(super) fn check(place: Place, name: &str) -> Result<(), WorldError> {
    if !name.contains(':') {
        Err(WorldError::UnknownName)
    } else if !HEIGHTS.contains(&place.y) {
        Err(WorldError::OutOfReach)
    } else {
        Ok(())
    }
}

pub(crate) fn block_at(place: Place) -> Option<Block> {
    HEIGHTS.contains(&place.y).then(|| {
        let there = world(|world| world.blocks.get(&place).cloned());
        there.unwrap_or(AIR)
    })
}

pub(crate) fn set_block(place: Place, block: &Block) -> Result<(), WorldError> {
    check(place, block.id())?;
    world(|world| world.put(place, block));
    Ok(())
}

pub(crate) fn wake_after(place: Place, ticks: u32) -> Result<(), WorldError> {
    let block = block_at(place).ok_or(WorldError::OutOfReach)?;
    if !is_own(place) {
        return Err(WorldError::NotYours);
    }
    world(|world| {
        if !world.timers.iter().any(|timer| timer.place == place) {
            let due = world.now + u64::from(ticks.max(1));
            world.timers.push(Timer { due, place, block });
        }
    });
    Ok(())
}

pub(crate) fn play_sound(place: Place, sound: &str) -> Result<(), WorldError> {
    check(place, sound)?;
    world(|world| world.sounds.push((place, sound.to_owned())));
    Ok(())
}

pub(crate) fn say(_: EntityId, text: &str) {
    world(|world| world.said.push(text.to_owned()));
}

pub(crate) fn show(_: EntityId, text: &str) {
    world(|world| world.shown.push(text.to_owned()));
}

pub(crate) fn player_place(_: EntityId) -> Option<Place> {
    world(|world| world.stands)
}

pub(crate) fn held(player: EntityId) -> Option<Item> {
    world(|world| world.held.clone()).filter(|item| count(player, item) > 0)
}

pub(crate) fn count(_: EntityId, item: &Item) -> u32 {
    world(|world| world.items.get(item).copied().unwrap_or(0))
}

pub(crate) fn give(_: EntityId, item: &Item, count: u32) -> Result<(), WorldError> {
    if !item.id().contains(':') {
        return Err(WorldError::UnknownName);
    }
    if count > MOST {
        return Err(WorldError::TooMany);
    }
    world(|world| *world.items.entry(item.clone()).or_default() += count);
    Ok(())
}

pub(crate) fn take(player: EntityId, item: &Item, count: u32) -> Result<(), WorldError> {
    if !item.id().contains(':') {
        return Err(WorldError::UnknownName);
    }
    let left = self::count(player, item)
        .checked_sub(count)
        .ok_or(WorldError::NotEnough)?;
    world(|world| world.items.insert(item.clone(), left));
    Ok(())
}

pub(crate) fn wears(_: EntityId, item: &Item) -> bool {
    world(|world| world.dressed.contains(item))
}

pub(crate) fn wear_held(_: EntityId, uses: u32) {
    world(|world| world.worn += uses);
}

pub(crate) fn now() -> u64 {
    world(|world| world.now)
}

pub(crate) fn dimension() -> String {
    world(|world| world.dimension.clone())
}

pub(crate) fn is_day() -> bool {
    world(|world| !world.is_night)
}

pub(crate) fn is_raining() -> bool {
    false
}

pub(crate) fn command(command: &str) -> Option<String> {
    world(|world| world.commands.push(command.to_owned()));
    None
}

pub(crate) fn players() -> Vec<Player> {
    vec![super::player()]
}

pub(crate) fn look_at(place: Place) -> Option<String> {
    let look = |world: &mut World| world.looks.get(&place).cloned();
    is_own(place).then(|| world(look).unwrap_or_else(|| "plain".to_owned()))
}

pub(crate) fn set_look(place: Place, look: &str) -> Result<(), WorldError> {
    check(place, ":")?;
    if !is_own(place) {
        return Err(WorldError::NotYours);
    }
    world(|world| world.looks.insert(place, look.to_owned()));
    Ok(())
}

/// Blocks that were not turned with [`Game::turn`](super::Game::turn) have their
/// front in the north.
pub(crate) fn front(place: Place) -> Option<Direction> {
    is_own(place).then(|| {
        let front = world(|world| world.fronts.get(&place).copied());
        front.unwrap_or(Direction::North)
    })
}

pub(crate) fn is_powered(place: Place) -> bool {
    world(|world| world.powered.contains(&place))
}

pub(crate) fn light(_: Place) -> u8 {
    if is_day() { 15 } else { 4 }
}

pub(crate) fn break_block(place: Place, drops: bool) -> Result<(), WorldError> {
    let block = block_at(place).ok_or(WorldError::OutOfReach)?;
    if drops && block != AIR {
        drop_item(place, &block.item(), 1)?;
    }
    world(|world| world.put(place, &AIR));
    Ok(())
}

pub(crate) fn drop_item(place: Place, item: &Item, count: u32) -> Result<(), WorldError> {
    check(place, item.id())?;
    if count > MOST {
        return Err(WorldError::TooMany);
    }
    world(|world| world.dropped.push((place, item.clone(), count)));
    Ok(())
}

pub(crate) fn particles(place: Place, kind: &str, _: u32) -> Result<(), WorldError> {
    check(place, kind)
}

/// Only what is right there goes.
pub(crate) fn explode(place: Place, _: f32) -> Result<(), WorldError> {
    break_block(place, false)
}

pub(crate) fn title(_: EntityId, text: &str, below: &str) {
    world(|world| {
        world.shown.push(text.to_owned());
        if !below.is_empty() {
            world.shown.push(below.to_owned());
        }
    });
}

pub(crate) fn teleport(_: EntityId, place: Place) -> Result<(), WorldError> {
    check(place, ":")?;
    world(|world| world.stands = Some(place));
    Ok(())
}

pub(crate) fn is_sneaking(_: EntityId) -> bool {
    world(|world| world.is_sneaking)
}

pub(crate) fn is_creative(_: EntityId) -> bool {
    false
}

pub(crate) fn health(_: EntityId) -> f32 {
    world(|world| world.health)
}

pub(crate) fn heal(_: EntityId, half_hearts: f32) {
    world(|world| world.health = (world.health + half_hearts).min(20.0));
}

pub(crate) fn hurt(_: EntityId, half_hearts: f32) {
    world(|world| world.health = (world.health - half_hearts).max(0.0));
}

pub(crate) fn effect(_: EntityId, effect: &str, _: u32, _: u8) -> Result<(), WorldError> {
    if !effect.contains(':') {
        return Err(WorldError::UnknownName);
    }
    world(|world| world.effects.push(effect.to_owned()));
    Ok(())
}

pub(crate) fn experience(_: EntityId, points: u32) {
    world(|world| world.experience += points);
}

fn is_own(place: Place) -> bool {
    block_at(place).is_some_and(|block| !block.id().starts_with("minecraft:"))
}
