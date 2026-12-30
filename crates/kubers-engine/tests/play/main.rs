//! Players on a server, with a made-up version of the game: its real files may
//! not be in the repository, and the engine takes all numbers from them.

#![expect(clippy::unwrap_used, reason = "a test fails by panicking")]

mod blasts;
mod chests;
mod commands;
mod fluids;
mod game;
mod ground;
mod kept;
mod machines;
mod mobs;
mod mods;
mod operators;
mod reports;
mod works;

use std::net::{Ipv4Addr, SocketAddr};
use std::path::Path;
use std::time::Duration;

use game::{Game, STONE_ITEM, STONE_STATE, place, take_place};
use kubers_engine::{Catalog, Engine, Settings};

fn open(most_players: usize) -> Engine {
    open_world(tempfile::tempdir().unwrap().path(), most_players)
}

fn open_world(world: &Path, most_players: usize) -> Engine {
    let folder = tempfile::tempdir().unwrap();
    let catalog = Catalog::read(&reports::sources(folder.path(), "26.1.2"), &[]).unwrap();
    let settings = Settings {
        name: "Test".to_owned(),
        address: SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
        world: world.to_owned(),
        operators: world.join("ops.json"),
        operator_level: 4,
        most_players,
        view_distance: 4,
        mods: Vec::new(),
        note: |_| {},
    };
    Engine::open(catalog, settings).unwrap()
}

#[test]
fn the_list_of_servers_shows_it() {
    let engine = open(7);
    let status = Game::ask(engine.address());
    assert!(status.contains(r#""text":"Test""#), "{status}");
    assert!(status.contains(r#""max":7"#), "{status}");
    assert!(status.contains(r#""protocol":775"#), "{status}");
    engine.close().unwrap();
}

#[test]
fn only_its_own_version_is_taken() {
    let folder = tempfile::tempdir().unwrap();
    let error = Catalog::read(&reports::sources(folder.path(), "1.21"), &[]).unwrap_err();
    assert!(error.to_string().contains("not 1.21"), "{error}");
}

#[test]
fn those_who_cannot_play_are_told_why() {
    let engine = open(1);
    let refusal = |protocol, name| Game::knock(engine.address(), protocol, name).unwrap_err();
    assert!(refusal(774, "Old").contains("Minecraft 26.1.2"));
    assert!(refusal(775, "no name").contains("name"));
    let _first = Game::join(engine.address(), "First");
    assert!(refusal(775, "Second").contains("full"));
    engine.close().unwrap();
}

#[test]
fn players_get_the_world_and_see_each_other() {
    let engine = open(10);
    let mut ana = Game::join(engine.address(), "Ana");
    // All columns up to one further than is seen.
    for _ in 0..11 * 11 {
        ana.wait("level_chunk_with_light");
        ana.say_batches_arrived();
    }
    let mut ben = Game::join(engine.address(), "Ben");
    assert_eq!(engine.players(), ["Ana", "Ben"]);
    ana.wait("add_entity");
    ben.wait("add_entity");

    ben.go(3.5, -60.0, 0.5);
    ana.wait("move_entity_pos_rot");
    // Too far for a step.
    ben.go(40.5, -60.0, 0.5);
    ana.wait("entity_position_sync");
    ben.go(4000.5, -60.0, 0.5);
    ana.wait("remove_entities");
    ben.go(3.5, -60.0, 0.5);
    ana.wait("add_entity");

    ben.chat("hello");
    ana.hear("<Ben> hello");
    drop(ben);
    ana.wait("player_info_remove");
    engine.close().unwrap();
    ana.wait("disconnect");
}

#[test]
fn what_one_builds_and_digs_all_see() {
    let engine = open(10);
    let mut ana = Game::join(engine.address(), "Ana");
    let mut ben = Game::join(engine.address(), "Ben");
    for game in [&mut ana, &mut ben] {
        game.wait("level_chunk_with_light");
    }
    let told = |state: u8| {
        move |packet: &[u8]| {
            let (at, rest) = take_place(packet);
            at == (2, -60, 1) && rest == [state]
        }
    };
    ben.hold(STONE_ITEM);
    ben.build(place(2, -61, 1), 1);
    ana.wait_for("block_update", told(STONE_STATE));
    ben.wait("block_changed_ack");
    ben.dig(place(2, -60, 1), 2);
    ana.wait_for("block_update", told(0));
    ben.wait_for("block_changed_ack", |packet| packet == [2]);

    // Out of reach: it stays, and the game is told what is there.
    ben.dig(place(12, -61, 1), 3);
    ben.wait_for("block_update", |packet| {
        take_place(packet).0 == (12, -61, 1) && take_place(packet).1 != [0]
    });
    ben.wait_for("block_changed_ack", |packet| packet == [3]);
    engine.close().unwrap();
}

#[test]
fn one_name_plays_only_once() {
    let engine = open(10);
    let mut first = Game::join(engine.address(), "Ana");
    let _second = Game::join(engine.address(), "Ana");
    first.wait_for("disconnect", |packet| {
        String::from_utf8_lossy(packet).contains("somewhere else")
    });
    assert_eq!(engine.players(), ["Ana"]);
    engine.close().unwrap();
}

#[test]
fn nonsense_ends_only_the_game_that_sent_it() {
    let engine = open(10);
    let mut ana = Game::join(engine.address(), "Ana");
    for (name, x) in [("Nan", f64::NAN), ("Far", 1e300)] {
        let mut bad = Game::join(engine.address(), name);
        bad.go(x, -60.0, 0.5);
        bad.wait("disconnect");
    }
    let mut cut = Game::join(engine.address(), "Cut");
    cut.send("player_action", &[]);
    cut.wait("disconnect");
    Game::shout(engine.address(), &[0xff; 64]);
    std::thread::sleep(Duration::from_millis(100));
    ana.chat("still here");
    ana.hear("still here");
    assert_eq!(engine.players(), ["Ana"]);
    engine.close().unwrap();
}

#[test]
fn what_was_built_is_there_the_next_time() {
    let world = tempfile::tempdir().unwrap();
    let engine = open_world(world.path(), 10);
    let mut ana = Game::join(engine.address(), "Ana");
    ana.wait("level_chunk_with_light");
    ana.hold(STONE_ITEM);
    ana.build(place(2, -61, 1), 1);
    ana.wait("block_changed_ack");
    // Saved with somebody there, changed again, and saved by closing.
    engine.save().unwrap();
    ana.dig(place(3, -61, 1), 2);
    ana.wait_for("block_changed_ack", |packet| packet == [2]);
    engine.close().unwrap();

    let engine = open_world(world.path(), 10);
    let mut ana = Game::join(engine.address(), "Ana");
    // Nothing is told about digging in the air but that it came to nothing, and
    // then what is there.
    for (x, y, state, order) in [(3, -61, 0, 1), (2, -60, STONE_STATE, 2)] {
        ana.go(f64::from(x) + 20.5, -60.0, 1.5);
        ana.dig(place(x.into(), y.into(), 1), order);
        ana.wait_for("block_update", |packet| {
            take_place(packet) == ((x.into(), y.into(), 1), &[state])
        });
    }
    engine.close().unwrap();
}
