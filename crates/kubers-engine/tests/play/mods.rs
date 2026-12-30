//! Mods made for kubers on a server, with a made-up version of the game and a
//! made-up mod.

use std::net::{Ipv4Addr, SocketAddr};
use std::path::Path;
use std::time::{Duration, Instant};

use kubers_core::{KrsBlock, KrsCommand, KrsItem, KrsMod, KrsQuestion};
use kubers_engine::{Catalog, Engine, Settings};

use crate::game::{CHEST_ITEM, FIRST_OF_MODS, Game, STATES_OF_MODS, STONE_ITEM, place, take_place};
use crate::reports;

/// What the mod adds comes behind all that the game has.
const BOX_ITEM: u8 = FIRST_OF_MODS;
const BOX: u8 = STATES_OF_MODS;
const BOX_LIT: u8 = BOX + 1;
const BOX_LEAVES: &str = r#"{"pools": [{"rolls": 1, "entries": [{
    "type": "minecraft:item", "name": "try:box"}]}]}"#;
const TOP: (i64, i64, i64) = (2, -60, 1);

fn made_up() -> KrsMod {
    let command = |id: &str| KrsCommand {
        id: id.to_owned(),
        is_for_operators: id == "rule",
    };
    KrsMod {
        id: "try".to_owned(),
        name: "Tryout".to_owned(),
        blocks: vec![KrsBlock {
            id: "box".to_owned(),
            has_front: false,
            looks: vec!["lit".to_owned()],
            resistance: 1.5,
            storage: None,
        }],
        fluids: Vec::new(),
        screens: Vec::new(),
        items: vec![KrsItem {
            id: "rod".to_owned(),
            stack: 1,
            is_usable: true,
            is_food: false,
            blow: None,
        }],
        mobs: Vec::new(),
        resistances: [].into(),
        loot: [("try:box".to_owned(), BOX_LEAVES.to_owned())].into(),
        commands: ["fail", "spin", "break", "put", "take", "rule"]
            .map(command)
            .into(),
        asks: vec![KrsQuestion::Break, KrsQuestion::Chat],
        program: wat::parse_str(include_str!("try.wat")).unwrap(),
    }
}

fn open(world: &Path) -> Engine {
    open_with(world, made_up())
}

/// Opens a server with one mod.
pub(crate) fn open_with(world: &Path, it: KrsMod) -> Engine {
    let folder = tempfile::tempdir().unwrap();
    let mods = vec![it];
    let catalog = Catalog::read(&reports::sources(folder.path(), "26.1.2"), &mods).unwrap();
    let settings = Settings {
        name: "Test".to_owned(),
        address: SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
        world: world.to_owned(),
        operators: world.join("ops.json"),
        operator_level: 4,
        most_players: 10,
        view_distance: 4,
        mods,
        note: |_| {},
    };
    Engine::open(catalog, settings).unwrap()
}

/// Joins, and puts the mod's block on the ground.
fn join_with_box(engine: &Engine) -> Game {
    let mut game = Game::join(engine.address(), "Ana");
    game.wait("level_chunk_with_light");
    game.hold(BOX_ITEM);
    game.build(place(TOP.0, TOP.1 - 1, TOP.2), 1);
    game.wait_for("block_update", is_now(BOX));
    game
}

fn is_now(state: u8) -> impl Fn(&[u8]) -> bool {
    move |packet| take_place(packet) == (TOP, &[state])
}

fn use_box(game: &mut Game) {
    game.build(place(TOP.0, TOP.1, TOP.2), 2);
}

#[test]
fn only_games_with_kubers_come_in() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let mut plain = Game::knock(engine.address(), 775, "Plain").unwrap();
    let refusal = plain.configure(false).unwrap_err();
    assert!(refusal.contains("kubers"), "{refusal}");
    Game::join(engine.address(), "Ana");
    engine.close().unwrap();
}

#[test]
fn a_block_does_what_its_mod_says() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let mut ana = join_with_box(&engine);
    use_box(&mut ana);
    ana.hear("used 1");
    ana.wait_for("block_update", is_now(BOX_LIT));
    ana.hear("timer");
    ana.dig(place(TOP.0, TOP.1, TOP.2), 3);
    ana.wait_for("block_update", is_now(0));
    ana.hear("gone");
    engine.close().unwrap();
}

#[test]
fn what_a_mod_remembers_and_waits_for_outlives_the_server() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let mut ana = join_with_box(&engine);
    use_box(&mut ana);
    ana.hear("used 1");
    // Well before the time is up.
    engine.close().unwrap();
    drop(ana);

    let engine = open(world.path());
    let mut ana = Game::join(engine.address(), "Ana");
    ana.hear("timer");
    use_box(&mut ana);
    ana.hear("used 2");
    engine.close().unwrap();
}

#[test]
fn a_mod_has_a_say_in_what_players_do() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let mut ana = Game::join(engine.address(), "Ana");
    ana.wait("level_chunk_with_light");
    let bedrock = (0, -64, 0);
    ana.dig(place(bedrock.0, bedrock.1, bedrock.2), 1);
    ana.wait_for("block_update", |packet| {
        let (at, state) = take_place(packet);
        at == bedrock && state != [0]
    });
    ana.chat("xylophone");
    ana.chat("hello");
    ana.wait_for("system_chat", |packet| {
        let said = String::from_utf8_lossy(packet);
        assert!(!said.contains("xylophone"));
        said.contains("!ello")
    });
    engine.close().unwrap();
}

#[test]
fn a_mod_that_fails_starts_afresh_and_the_server_goes_on() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let mut ana = join_with_box(&engine);
    ana.command("rule");
    ana.hear("operators");
    ana.command("none");
    ana.hear("Unknown or incomplete command");
    use_box(&mut ana);
    ana.hear("used 1");
    engine.save().unwrap();
    use_box(&mut ana);
    ana.hear("used 2");
    ana.command("fail");
    ana.hear("kubers_krs.error");
    // As it was when the world was saved.
    use_box(&mut ana);
    ana.hear("used 2");

    // One that never ends is stopped, and only whoever waits for it notices.
    let mut ben = Game::join(engine.address(), "Ben");
    let mut eva = Game::join(engine.address(), "Eva");
    eva.wait("add_entity");
    eva.wait("add_entity");
    ana.command("spin");
    let begun = Instant::now();
    ben.go(3.5, -60.0, 0.5);
    eva.wait("move_entity_pos_rot");
    assert!(begun.elapsed() < Duration::from_secs(4));
    ana.hear("kubers_krs.too_slow");
    use_box(&mut ana);
    ana.hear("used 2");
    engine.close().unwrap();
}

#[test]
fn what_a_mod_breaks_and_drops_lies_around() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let mut ana = join_with_box(&engine);
    use_box(&mut ana);
    ana.hear("used 1");
    // Far enough away not to take it up.
    ana.go(8.5, -60.0, 0.5);
    ana.command("break");
    let mut left = std::collections::HashMap::new();
    while left != [(BOX_ITEM, 1), (STONE_ITEM, 40)].into() {
        // Behind the number of what it is: where that stands, its form, how many
        // there are, and of what.
        let packet = ana.wait_for("set_entity_data", |_| true);
        assert_eq!(packet[1..3], [8, 7]);
        *left.entry(packet[4]).or_default() += packet[3];
        assert!(left.values().sum::<u8>() <= 41, "{left:?}");
    }
    engine.close().unwrap();
}

#[test]
fn a_mod_puts_items_into_chests_and_takes_them_out() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let mut ana = join_with_box(&engine);
    ana.hold(CHEST_ITEM);
    // Beside the box, where the mod looks for it.
    ana.build(place(TOP.0 + 1, TOP.1 - 1, TOP.2), 2);
    ana.wait_for("block_changed_ack", |packet| packet == [2]);
    use_box(&mut ana);
    ana.hear("used 1");
    ana.build(place(TOP.0 + 1, TOP.1, TOP.2), 3);
    ana.wait("container_set_content");
    ana.command("put");
    ana.wait_for("container_set_slot", |packet| {
        packet == [1, 2, 0, 0, 40, STONE_ITEM, 0, 0]
    });
    // All of them, though it wants more.
    ana.command("take");
    ana.wait_for("container_set_slot", |packet| packet == [1, 3, 0, 0, 0]);
    engine.close().unwrap();
}
