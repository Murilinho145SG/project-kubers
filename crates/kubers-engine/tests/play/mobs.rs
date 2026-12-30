//! Creatures of mods, with a made-up one.

use std::path::Path;
use std::thread::sleep;
use std::time::Duration;

use kubers_core::{KrsBlow, KrsCommand, KrsItem, KrsMob, KrsMod, KrsQuestion};
use kubers_engine::Engine;

use crate::game::{FIRST_OF_MODS, Game, ITEM, STONE_ITEM, place, take_at};
use crate::mods::open_with;

const EGG: u8 = FIRST_OF_MODS;
const CLUB: u8 = EGG + 1;
/// Its number comes behind that of players.
const OX: u8 = 4;
pub(crate) const LEAVES: &str = r#"{"pools": [{"rolls": 1, "entries": [{
    "type": "minecraft:item", "name": "minecraft:stone"}]}]}"#;
/// Where games keep the health and whether it is a child, each with its form.
const HEALTH: [u8; 2] = [9, 3];
const IS_CHILD: [u8; 2] = [16, 8];

pub(crate) fn made_up(asks: Vec<KrsQuestion>) -> KrsMod {
    let item = |id: &str, blow| KrsItem {
        id: id.to_owned(),
        stack: 1,
        is_usable: false,
        is_food: false,
        blow,
    };
    let command = |id: &str| KrsCommand {
        id: id.to_owned(),
        is_for_operators: false,
    };
    KrsMod {
        id: "farm".to_owned(),
        name: "Farm".to_owned(),
        blocks: Vec::new(),
        fluids: Vec::new(),
        screens: Vec::new(),
        items: vec![
            item("ox_egg", None),
            item(
                "club",
                Some(KrsBlow {
                    damage: 6.0,
                    pace: 4.0,
                }),
            ),
        ],
        mobs: vec![KrsMob {
            id: "ox".to_owned(),
            egg: "ox_egg".to_owned(),
            is_monster: false,
            room: [0.9, 1.4],
            health: 10.0,
            damage: 0.0,
            speed: 0.2,
            food: Some("minecraft:stone".to_owned()),
            sounds: "minecraft:cow".to_owned(),
            animations: Vec::new(),
            thinks: false,
            loot: LEAVES.to_owned(),
        }],
        loot: [].into(),
        resistances: [].into(),
        commands: ["name", "wipe"].map(command).into(),
        asks,
        program: wat::parse_str(include_str!("mobs.wat")).unwrap(),
    }
}

fn open(world: &Path) -> Engine {
    open_with(world, made_up(Vec::new()))
}

/// Waits for a creature to appear, and gives its number and where it is.
fn wait_for_ox(game: &mut Game) -> (u8, [f64; 3]) {
    let packet = game.wait_for("add_entity", |packet| packet[17] == OX);
    (packet[0], take_at(&packet[18..]))
}

pub(crate) fn join_with_ox(engine: &Engine) -> (Game, u8) {
    let mut game = Game::join(engine.address(), "Ana");
    game.wait("level_chunk_with_light");
    game.hold(EGG);
    game.build(place(2, -61, 1), 1);
    let (ox, at) = wait_for_ox(&mut game);
    assert!(
        (at[0] - 2.5).abs() < 0.3 && (at[2] - 1.5).abs() < 0.3,
        "{at:?}"
    );
    (game, ox)
}

fn hit(game: &mut Game, ox: u8) {
    // Until a blow is at its strongest again, and the last one is forgotten.
    sleep(Duration::from_millis(700));
    game.send("attack", &[ox]);
}

fn use_it(game: &mut Game, ox: u8) {
    // With the first hand, in the middle of it and not sneaking.
    game.send("interact", &[ox, 0, 0, 0]);
}

/// Waits until its health is that.
fn wait_for_health(game: &mut Game, ox: u8, health: f32) {
    let told = [&HEALTH[..], &health.to_be_bytes()].concat();
    game.wait_for("set_entity_data", |packet| {
        packet[0] == ox && packet.windows(told.len()).any(|part| part == told)
    });
}

fn says_child(packet: &[u8], is_child: bool) -> bool {
    let told = [IS_CHILD[0], IS_CHILD[1], is_child.into()];
    packet.windows(3).any(|part| part == told)
}

#[test]
fn blows_take_its_health_until_it_dies_and_leaves_something() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let (mut ana, ox) = join_with_ox(&engine);
    // Those of its mod's own tool do six half hearts.
    ana.hold(CLUB);
    hit(&mut ana, ox);
    ana.wait_for("damage_event", |packet| packet[0] == ox);
    wait_for_health(&mut ana, ox, 4.0);
    hit(&mut ana, ox);
    ana.wait_for("entity_event", |packet| packet == [0, 0, 0, ox, 3]);
    ana.wait_for("entity_event", |packet| packet == [0, 0, 0, ox, 60]);
    ana.wait_for("remove_entities", |packet| packet.contains(&ox));
    engine.close().unwrap();
}

#[test]
fn its_mod_gets_to_know_what_happens_to_it_in_order() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let (mut ana, ox) = join_with_ox(&engine);
    ana.hold(CLUB);
    // Hurt, and what did it. Then killed, died, gone, and the same again.
    for told in [&[16, 19][..], &[11, 17, 29, 19]] {
        hit(&mut ana, ox);
        for number in told {
            ana.hear(&format!("event {number}"));
        }
    }
    engine.close().unwrap();
}

#[test]
fn what_it_leaves_lies_around() {
    let world = tempfile::tempdir().unwrap();
    let mut farm = made_up(vec![KrsQuestion::Hurt]);
    // Each blow drives it further away, and after a few it is out of reach.
    farm.mobs[0].health = 4.0;
    let engine = open_with(world.path(), farm);
    let (mut ana, ox) = join_with_ox(&engine);
    ana.hold(CLUB);
    // The mod makes two of the six half hearts.
    hit(&mut ana, ox);
    wait_for_health(&mut ana, ox, 2.0);
    hit(&mut ana, ox);
    let left = ana.wait_for("add_entity", |packet| packet[17] == ITEM);
    let told = ana.wait_for("set_entity_data", |packet| packet[0] == left[0]);
    assert_eq!(told[3..5], [1, STONE_ITEM]);
    engine.close().unwrap();
}

#[test]
fn it_is_there_the_next_time_with_its_name_and_health() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let (mut ana, ox) = join_with_ox(&engine);
    ana.command("name");
    ana.wait_for("set_entity_data", |packet| {
        packet[0] == ox && packet.windows(3).any(|part| part == b"Bob")
    });
    ana.hold(CLUB);
    hit(&mut ana, ox);
    wait_for_health(&mut ana, ox, 4.0);
    // Saved twice, but it is there only once.
    engine.save().unwrap();
    engine.close().unwrap();
    drop(ana);

    let engine = open(world.path());
    let mut ben = Game::join(engine.address(), "Ben");
    let (ox, _) = wait_for_ox(&mut ben);
    let told = ben.wait_for("set_entity_data", |packet| packet[0] == ox);
    assert!(told.windows(3).any(|part| part == b"Bob"));
    let health = [&HEALTH[..], &4.0_f32.to_be_bytes()].concat();
    assert!(told.windows(6).any(|part| part == health));
    ben.command("wipe");
    ben.hear("event 29");
    ben.wait_for("remove_entities", |packet| packet == [1, ox]);
    engine.close().unwrap();
    drop(ben);

    let engine = open(world.path());
    let mut ana = Game::join(engine.address(), "Ana");
    let mut eva = Game::join(engine.address(), "Eva");
    eva.go(1.5, -60.0, 0.5);
    ana.wait_for("add_entity", |packet| {
        assert_ne!(packet[17], OX);
        true
    });
    ana.wait("move_entity_pos_rot");
    engine.close().unwrap();
}

#[test]
fn two_that_are_fed_have_a_child() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let (mut ana, one) = join_with_ox(&engine);
    ana.build(place(2, -61, 1), 2);
    let (other, _) = wait_for_ox(&mut ana);
    ana.hold(STONE_ITEM);
    for ox in [one, other] {
        use_it(&mut ana, ox);
        ana.hear("event 15");
        ana.wait_for("entity_event", |packet| packet == [0, 0, 0, ox, 18]);
    }
    let (child, _) = wait_for_ox(&mut ana);
    let told = ana.wait_for("set_entity_data", |packet| packet[0] == child);
    assert!(says_child(&told, true));
    // An egg brings another child to its parent.
    ana.hold(EGG);
    use_it(&mut ana, one);
    let (child, _) = wait_for_ox(&mut ana);
    let told = ana.wait_for("set_entity_data", |packet| packet[0] == child);
    assert!(says_child(&told, true));
    engine.close().unwrap();
}

#[test]
fn it_comes_to_who_has_its_food() {
    let world = tempfile::tempdir().unwrap();
    let engine = open(world.path());
    let (mut ana, ox) = join_with_ox(&engine);
    ana.hold(STONE_ITEM);
    ana.go(9.5, -60.0, 1.5);
    // Steps are told as how far it went, so what counts is that all add up.
    let mut east = 0.0;
    while east < 3.0 {
        let step = ana.wait_for("move_entity_pos_rot", |packet| packet[0] == ox);
        east += f64::from(i16::from_be_bytes([step[1], step[2]])) / 4096.0;
    }
    engine.close().unwrap();
}
