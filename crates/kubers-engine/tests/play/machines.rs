//! Blocks of mods that hold something and have screens.

use std::path::Path;

use kubers_engine::Engine;

use crate::game::{
    BUCKET, CHEST_ITEM, FIRST_OF_MODS, Game, LARGE, STONE_ITEM, WATER, WATER_BUCKET, place,
    put_string,
};
use crate::mods::open_with;
use crate::works::{CELL, MILL, made_up};

const MILL_ITEM: u8 = FIRST_OF_MODS;
const CELL_ITEM: u8 = MILL_ITEM + 1;
/// The kind of screen that mods have comes behind those of the game.
const SCREEN: u8 = LARGE + 1;
/// The slots of the mill, and the hand behind them and the bag.
const IN: u8 = 0;
const OUT: u8 = 1;
const HAND: u8 = 2 + 27;
const LEFT_CLICK: [u8; 2] = [0, 0];
const HANDS_OVER: [u8; 2] = [0, 1];
const NOTHING: u8 = 0;

fn open(world: &Path) -> Engine {
    open_with(world, made_up())
}

fn at([x, y, z]: [i32; 3]) -> [u8; 8] {
    place(x.into(), y.into(), z.into())
}

fn build(game: &mut Game, item: u8, [x, y, z]: [i32; 3]) {
    game.hold(item);
    game.build(at([x, y - 1, z]), 1);
    game.wait("block_changed_ack");
}

fn join_with_mill(engine: &Engine) -> Game {
    let mut game = Game::join(engine.address(), "Ana");
    game.wait("level_chunk_with_light");
    build(&mut game, MILL_ITEM, MILL);
    game
}

/// Has the mod do something, and hears what came of it.
fn has(game: &mut Game, command: &str, says: &str) {
    game.command(command);
    game.hear(&format!("{command} {says}"));
}

/// Waits for a screen of the mod, and gives what stands behind its number.
fn wait_for_screen(game: &mut Game, window: u8) -> Vec<u8> {
    let mut name = Vec::new();
    put_string(&mut name, "neoforge:advanced_open_screen");
    name.extend([window, SCREEN]);
    let packet = game.wait_for("custom_payload", |packet| packet.starts_with(&name));
    packet[name.len()..].to_vec()
}

fn press(game: &mut Game, window: u8, button: u8) {
    game.send("container_button_click", &[window, button]);
}

#[test]
fn a_screen_shows_what_its_block_holds() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let mut ana = join_with_mill(&engine);
    has(&mut ana, "load", "+0700");
    ana.put_in_hand(&[5, STONE_ITEM, 0, 0]);
    ana.build(at(MILL), 2);
    let shown = wait_for_screen(&mut ana, 1);
    assert!(String::from_utf8_lossy(&shown).contains("block.works.mill"));
    // Whose it is, which one, and one text that nobody has written yet.
    assert!(
        shown.ends_with(b"\x0d\x05works\x04mill\x01\x00"),
        "{shown:?}"
    );
    let content = ana.wait_for("container_set_content", |packet| packet[0] == 1);
    assert_eq!(content[2..5], [2 + 27 + 9, NOTHING, NOTHING]);
    let [high, low] = 700_u16.to_be_bytes();
    ana.wait_for("container_set_data", |packet| {
        packet == [1, 0, 1, high, low]
    });

    // The slot that only gives takes nothing, and the other does.
    let on_mouse = [1, STONE_ITEM, 5, 0, 0];
    let taken = [&[1, 0, HAND, NOTHING][..], &on_mouse].concat();
    ana.click(1, HAND, LEFT_CLICK, &taken);
    ana.click(1, OUT, LEFT_CLICK, &[&[0][..], &on_mouse].concat());
    ana.click(1, IN, LEFT_CLICK, &[0, NOTHING]);
    ana.wait_for("container_set_slot", |packet| {
        assert_eq!(packet, [1, 2, 0, IN, 5, STONE_ITEM, 0, 0]);
        true
    });
    ana.hear("changed");
    has(&mut ana, "used", "+0000");
    ana.wait_for("container_set_slot", |packet| {
        packet[3..] == [IN, 3, STONE_ITEM, 0, 0]
    });
    ana.command("look");
    ana.hear("minecraft:stone");
    ana.hear("look +0003");
    has(&mut ana, "make", "+0000");
    ana.wait_for("container_set_slot", |packet| {
        packet[3..] == [OUT, 3, STONE_ITEM, 0, 0]
    });
    // Too many, and slots that are not there.
    has(&mut ana, "many", "+0006");
    has(&mut ana, "none", "+0003");
    ana.click(4, OUT, HANDS_OVER, &[0, NOTHING]);
    ana.wait_for("container_set_slot", |packet| packet[3..] == [OUT, NOTHING]);

    let [high, low] = 500_u16.to_be_bytes();
    ana.command("barr");
    ana.wait_for("container_set_data", |packet| {
        packet == [1, 0, 0, high, low]
    });
    ana.command("text");
    let mut text = Vec::new();
    put_string(&mut text, "kubers_krs:new_text");
    text.extend(b"\x01\x00\x01\x04Busy");
    ana.wait_for("custom_payload", |packet| packet == text);
    has(&mut ana, "nope", "+0003");
    // A button that is not there is none.
    press(&mut ana, 1, 7);
    press(&mut ana, 1, 0);
    ana.hear("pressed");
    engine.close().unwrap();
}

#[test]
fn what_a_machine_holds_outlives_the_server_and_goes_with_its_block() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let mut ana = join_with_mill(&engine);
    has(&mut ana, "load", "+0700");
    has(&mut ana, "pour", "+0000");
    has(&mut ana, "make", "+0000");
    has(&mut ana, "text", "+0000");
    engine.close().unwrap();
    drop(ana);

    let engine = open(world.path());
    let mut ana = Game::join(engine.address(), "Ana");
    ana.wait("level_chunk_with_light");
    has(&mut ana, "left", "+0700");
    ana.command("tank");
    ana.hear("minecraft:water");
    ana.hear("tank +0900");
    ana.command("open");
    let shown = wait_for_screen(&mut ana, 1);
    assert!(shown.ends_with(b"\x04mill\x01\x01\x04Busy"), "{shown:?}");
    let content = ana.wait_for("container_set_content", |packet| packet[0] == 1);
    assert_eq!(content[3..8], [NOTHING, 3, STONE_ITEM, 0, 0]);
    let mut ben = Game::join(engine.address(), "Ben");
    ben.wait("level_chunk_with_light");
    // Far enough away not to take up what comes out.
    ben.go(8.5, -60.0, 0.5);
    ben.dig(at(MILL), 3);
    ben.wait_for("set_entity_data", |packet| {
        packet[1..5] == [8, 7, 3, STONE_ITEM]
    });
    ana.wait_for("container_close", |packet| packet == [1]);
    build(&mut ana, MILL_ITEM, MILL);
    has(&mut ana, "left", "+0000");
    has(&mut ana, "tank", "+0000");
    engine.close().unwrap();
}

#[test]
fn pipes_put_items_only_where_they_may() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let mut ana = join_with_mill(&engine);
    has(&mut ana, "pipe", "+0064");
    ana.hear("changed");
    // Out of what only takes in comes nothing.
    has(&mut ana, "suck", "+0000");
    has(&mut ana, "make", "+0000");
    has(&mut ana, "suck", "+0003");
    engine.close().unwrap();
}

#[test]
fn cables_bring_no_more_energy_than_goes_in_at_once() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let mut ana = join_with_mill(&engine);
    has(&mut ana, "wire", "+0100");
    // The mod itself does as it likes.
    has(&mut ana, "load", "+0700");
    has(&mut ana, "load", "+0200");
    has(&mut ana, "burn", "+0000");
    has(&mut ana, "burn", "+0004");
    has(&mut ana, "left", "+0400");
    engine.close().unwrap();
}

#[test]
fn a_tank_takes_what_fits_from_pipes_and_all_or_nothing_from_its_mod() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let mut ana = join_with_mill(&engine);
    has(&mut ana, "hose", "+2500");
    has(&mut ana, "pour", "+0006");
    has(&mut ana, "draw", "+0000");
    has(&mut ana, "draw", "+0000");
    has(&mut ana, "draw", "+0004");
    engine.close().unwrap();
}

#[test]
fn cells_give_their_energy_to_what_is_beside_them() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let mut ana = join_with_mill(&engine);
    build(&mut ana, CELL_ITEM, CELL);
    ana.build(at(MILL), 2);
    wait_for_screen(&mut ana, 1);
    has(&mut ana, "cell", "+0070");
    // Thirty in a tick, and what is left in the last one.
    for energy in [30, 60, 70] {
        ana.wait_for("container_set_data", |packet| {
            packet[..3] == [1, 0, 1] && {
                assert_eq!(packet[3..], [0, energy]);
                true
            }
        });
    }
    has(&mut ana, "rest", "+0000");
    has(&mut ana, "left", "+0070");
    engine.close().unwrap();
}

#[test]
fn buckets_are_filled_and_emptied_at_tanks() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let mut ana = join_with_mill(&engine);
    for (item, holds) in [
        (WATER_BUCKET, "tank +1000"),
        (WATER_BUCKET, "tank +2000"),
        // It would not go in whole. The screen opens instead.
        (WATER_BUCKET, "tank +2000"),
        (BUCKET, "tank +1000"),
    ] {
        ana.hold(item);
        ana.build(at(MILL), 2);
        ana.wait("block_changed_ack");
        ana.command("tank");
        ana.hear("minecraft:water");
        ana.hear(holds);
    }
    // Which fluid it is stands behind the bar and the two halves of the energy.
    ana.hold(STONE_ITEM);
    ana.build(at(MILL), 3);
    ana.wait_for("container_set_data", |packet| {
        packet[1..] == [0, 3, 0, WATER]
    });
    engine.close().unwrap();
}

#[test]
fn a_screen_of_no_block_stays_until_it_is_closed() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let mut ana = Game::join(engine.address(), "Ana");
    ana.wait("level_chunk_with_light");
    has(&mut ana, "open", "+0003");
    ana.command("note");
    let shown = wait_for_screen(&mut ana, 1);
    assert!(String::from_utf8_lossy(&shown).contains("screen.works.note"));
    assert!(shown.ends_with(b"\x04note\x01\x01\x05Hello"), "{shown:?}");
    let content = ana.wait_for("container_set_content", |packet| packet[0] == 1);
    assert_eq!(content[2..], [0, NOTHING]);
    // A slot that it does not have changes nothing.
    ana.click(1, 0, HANDS_OVER, &[0, NOTHING]);
    press(&mut ana, 1, 0);
    ana.hear("pressed");
    ana.send("container_close", &[1]);
    // It is closed, so nothing was pressed: the next thing heard is another.
    press(&mut ana, 1, 0);
    build(&mut ana, CHEST_ITEM, MILL);
    ana.command("left");
    ana.wait_for("system_chat", |packet| {
        let said = String::from_utf8_lossy(packet);
        assert!(!said.contains("pressed"));
        said.contains("left -0001")
    });
    engine.close().unwrap();
}
