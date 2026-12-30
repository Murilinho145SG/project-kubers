//! Blocks that hold items.

use kubers_engine::Engine;

use crate::game::{
    CHEST, CHEST_ITEM, DYE, Game, ITEM, LARGE, SMALL, STONE_ITEM, place, take_place,
};
use crate::{open, open_world};

const LEFT_CLICK: [u8; 2] = [0, 0];
/// With the key for sneaking, which hands things over.
const HANDS_OVER: [u8; 2] = [0, 1];
/// The first slot of the hand, below the 27 of a small chest and as many of a bag.
const HAND: u8 = 54;
const LAST_OF_HAND: u8 = HAND + 8;
const NOTHING: u8 = 0;
const HALF_LEFT: u8 = CHEST + 1;
const HALF_RIGHT: u8 = CHEST + 2;

/// Puts a chest on the ground.
fn build_chest(game: &mut Game, x: i64) {
    game.hold(CHEST_ITEM);
    game.build(place(x, -61, 1), 1);
    game.wait("block_changed_ack");
}

/// Opens the chest there, and gives all that is in it, from the number of slots
/// on.
fn look_into(game: &mut Game, x: i64, screen: u8) -> Vec<u8> {
    game.build(place(x, -60, 1), 9);
    game.wait_for("open_screen", |packet| packet[1] == screen);
    game.wait_for("container_set_content", |packet| packet[0] != 0)[2..].to_vec()
}

fn join(engine: &Engine, name: &str) -> Game {
    let mut game = Game::join(engine.address(), name);
    game.wait("level_chunk_with_light");
    game
}

fn is(x: i64, state: u8) -> impl Fn(&[u8]) -> bool {
    move |packet| take_place(packet) == ((x, -60, 1), &[state])
}

#[test]
fn what_one_puts_in_another_takes_out() {
    let world = tempfile::tempdir().unwrap();
    let engine = open_world(world.path(), 10);
    let mut ana = join(&engine, "Ana");
    let mut ben = join(&engine, "Ben");
    build_chest(&mut ana, 2);
    ana.put_in_hand(&[5, STONE_ITEM, 0, 0]);
    let content = look_into(&mut ana, 2, SMALL);
    assert_eq!(content[..28], [&[63][..], &[NOTHING; 27]].concat());
    // The lid is seen by all.
    let lid = |viewers| move |packet: &[u8]| packet[8..] == [1, viewers, 5];
    ben.wait_for("block_event", lid(1));
    look_into(&mut ben, 2, SMALL);

    // The game has done the same: its two slots, and nothing on the mouse.
    let same = [2, 0, 0, 1, STONE_ITEM, 5, 0, 0, 0, HAND, NOTHING, NOTHING];
    ana.click(1, HAND, HANDS_OVER, &same);
    ben.wait_for("container_set_slot", |packet| {
        packet == [1, 2, 0, 0, 5, STONE_ITEM, 0, 0]
    });
    ben.click(2, 0, HANDS_OVER, &[0, NOTHING]);
    // It said nothing of what came of it, and is told.
    ben.wait_for("container_set_slot", |packet| {
        packet == [1, 3, 0, 0, NOTHING]
    });
    ben.wait_for("container_set_slot", |packet| {
        packet == [1, 4, 0, LAST_OF_HAND, 5, STONE_ITEM, 0, 0]
    });
    // What Ana did by herself she was not told, or this would not be the first.
    ana.wait_for("container_set_slot", |packet| {
        assert_eq!(packet, [1, 2, 0, 0, NOTHING]);
        true
    });
    ben.click(4, LAST_OF_HAND, HANDS_OVER, &[0, NOTHING]);
    ana.wait_for("container_set_slot", |packet| packet[4] == 5);
    ana.send("container_close", &[1]);
    ben.wait_for("block_event", lid(1));
    ben.send("container_close", &[1]);
    ben.wait_for("block_event", lid(0));
    engine.close().unwrap();

    let engine = open_world(world.path(), 10);
    let mut eva = join(&engine, "Eva");
    let content = look_into(&mut eva, 2, SMALL);
    assert_eq!(content[1..6], [5, STONE_ITEM, 0, 0, NOTHING]);
    engine.close().unwrap();
}

#[test]
fn a_broken_chest_spills_what_was_in_it() {
    let world = tempfile::tempdir().unwrap();
    let engine = open_world(world.path(), 10);
    let mut ana = join(&engine, "Ana");
    let mut ben = join(&engine, "Ben");
    build_chest(&mut ana, 2);
    ana.put_in_hand(&[5, STONE_ITEM, 0, 0]);
    look_into(&mut ana, 2, SMALL);
    ana.click(1, HAND, HANDS_OVER, &[0, NOTHING]);
    ana.wait("container_set_slot");
    engine.save().unwrap();
    ben.go(8.5, -60.0, 0.5);
    ben.dig(place(2, -60, 1), 1);
    ben.wait_for("add_entity", |packet| packet[17] == ITEM);
    ana.wait_for("container_close", |packet| packet == [1]);
    // A new one has nothing of that, neither now nor the next time.
    ana.go(-3.5, -60.0, 0.5);
    build_chest(&mut ana, 2);
    ana.build(place(2, -60, 1), 9);
    ana.wait("open_screen");
    let is_empty = |packet: &[u8]| packet[0] == 2 && packet[3..30] == [NOTHING; 27];
    ana.wait_for("container_set_content", is_empty);
    engine.close().unwrap();
    let engine = open_world(world.path(), 10);
    let mut eva = join(&engine, "Eva");
    let content = look_into(&mut eva, 2, SMALL);
    assert_eq!(content[1..28], [NOTHING; 27]);
    engine.close().unwrap();
}

#[test]
fn two_chests_become_a_large_one_and_part_again() {
    let engine = open(10);
    let mut ana = join(&engine, "Ana");
    build_chest(&mut ana, 2);
    ana.put_in_hand(&[5, STONE_ITEM, 0, 0]);
    look_into(&mut ana, 2, SMALL);
    ana.click(1, HAND, HANDS_OVER, &[0, NOTHING]);
    ana.wait("container_set_slot");
    ana.send("container_close", &[1]);
    let mut ben = join(&engine, "Ben");
    ben.hold(CHEST_ITEM);
    ben.build(place(1, -61, 1), 1);
    ben.wait_for("block_update", is(1, HALF_LEFT));
    ben.wait_for("block_update", is(2, HALF_RIGHT));
    // The right one comes first, from either side.
    let content = look_into(&mut ben, 1, LARGE);
    assert_eq!(content[..6], [90, 5, STONE_ITEM, 0, 0, NOTHING]);
    ben.send("container_close", &[1]);
    ana.dig(place(1, -60, 1), 2);
    ben.wait_for("block_update", is(1, NOTHING));
    ben.wait_for("block_update", is(2, CHEST));
    let mut eva = join(&engine, "Eva");
    let content = look_into(&mut eva, 2, SMALL);
    assert_eq!(content[..6], [63, 5, STONE_ITEM, 0, 0, NOTHING]);
    engine.close().unwrap();
}

#[test]
fn what_makes_no_sense_stays_with_whoever_put_it_in() {
    let world = tempfile::tempdir().unwrap();
    let engine = open_world(world.path(), 10);
    let mut bad = join(&engine, "Bad");
    build_chest(&mut bad, 2);
    let odd = [1, STONE_ITEM, 1, 0, DYE, 2, 0xaa, 0xbb];
    bad.put_in_hand(&odd);
    look_into(&mut bad, 2, SMALL);
    // One too large to take part, from no slot at all, and in a window that is
    // not there: nothing comes of them.
    bad.click(1, 200, LEFT_CLICK, &[0, NOTHING]);
    bad.send("container_click", &[7, 1, 0, HAND, 0, 1, 0, 0]);
    bad.click(1, HAND, HANDS_OVER, &[0, NOTHING]);
    bad.wait("container_set_slot");
    engine.close().unwrap();
    drop(bad);

    let engine = open_world(world.path(), 10);
    let mut bad = join(&engine, "Bad");
    let mut ben = join(&engine, "Ben");
    // Its own game knows what it is.
    let content = look_into(&mut bad, 2, SMALL);
    assert_eq!(content[1..8], [1, STONE_ITEM, 1, 0, DYE, 0xaa, 0xbb]);
    let content = look_into(&mut ben, 2, SMALL);
    assert_eq!(content[1..6], [1, STONE_ITEM, 1, 0, 0]);
    assert_eq!(engine.players(), ["Bad", "Ben"]);
    engine.close().unwrap();
}

#[test]
fn what_hangs_on_the_mouse_is_not_lost() {
    let world = tempfile::tempdir().unwrap();
    let engine = open_world(world.path(), 10);
    let mut ana = join(&engine, "Ana");
    build_chest(&mut ana, 2);
    ana.put_in_hand(&[5, STONE_ITEM, 0, 0]);
    look_into(&mut ana, 2, SMALL);
    // Half of them, and then the game is gone.
    ana.click(1, HAND, [1, 0], &[0, NOTHING]);
    ana.wait_for("set_cursor_item", |packet| packet == [3, STONE_ITEM, 0, 0]);
    drop(ana);
    engine.close().unwrap();

    let engine = open_world(world.path(), 10);
    let mut ana = Game::join(engine.address(), "Ana");
    // Behind the window, its state and the number of slots.
    ana.wait_for("container_set_content", |packet| {
        packet[..3] == [0, 0, 46] && packet[3 + 36..][..4] == [5, STONE_ITEM, 0, 0]
    });
    engine.close().unwrap();
}
