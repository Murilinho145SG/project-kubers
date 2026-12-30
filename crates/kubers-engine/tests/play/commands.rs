//! The game's commands, which a made-up mod runs. It says "done", or what went
//! wrong.

use kubers_engine::Engine;
use tempfile::TempDir;

use crate::blasts::{open, open_at};
use crate::game::{Game, ITEM, STONE_ITEM, take_at, take_place, take_var};
use crate::mobs;

fn join() -> (TempDir, Engine, Game) {
    let (world, engine) = open();
    let mut ana = Game::join(engine.address(), "Ana");
    ana.wait("level_chunk_with_light");
    (world, engine, ana)
}

/// What is said of a command that went well.
const DONE: &str = "done";

impl Game {
    /// Runs some of them, and hears of each in turn what is said of it.
    fn run(&mut self, commands: &[(&str, &str)]) {
        let all: Vec<_> = commands.iter().map(|(command, _)| *command).collect();
        self.command(&format!("run {}", all.join(";")));
        for (command, says) in commands {
            self.wait_for("system_chat", |packet| {
                let said = String::from_utf8_lossy(packet);
                assert!(said.contains(says), "{command}: {said}");
                true
            });
        }
    }

    /// Runs one that goes well, and gives the packet that comes of it. What is said
    /// of it may come before that or after.
    fn see(&mut self, command: &str, name: &str, is_it: impl Fn(&[u8]) -> bool) -> Vec<u8> {
        self.command(&format!("run {command}"));
        let mut seen = None;
        let mut is_done = false;
        self.wait_for_any(&[name, "system_chat"], |there, packet| {
            if there == name && seen.is_none() && is_it(packet) {
                seen = Some(packet.to_vec());
            } else if there == "system_chat" {
                is_done |= String::from_utf8_lossy(packet).contains(DONE);
            }
            is_done && seen.is_some()
        });
        seen.unwrap()
    }
}

#[test]
fn players_are_given_things_and_lose_them() {
    let (_world, engine, mut ana) = join();
    let holds = |count| move |packet: &[u8]| packet[4..] == [count, STONE_ITEM, 0, 0];
    ana.see("give @a stone 5", "container_set_slot", holds(5));
    ana.see("clear @p stone 2", "container_set_slot", holds(3));
    ana.run(&[
        ("clear Ana minecraft:stone 0", DONE),
        ("clear @a", DONE),
        ("clear @a", "No items were found on player Ana"),
        (
            "give @a stone 6401",
            "Can't give more than 6400 of minecraft:stone",
        ),
        ("give Ben stone", "No player was found"),
        ("give @e stone", "Only players may be affected"),
        (
            "give @a nothing",
            "Unknown item 'minecraft:nothing'\ngive @a nothing<--[HERE]",
        ),
        ("give @a", "Unknown or incomplete command"),
        ("give @a stone 1 2", "Incorrect argument for command"),
    ]);
    engine.close().unwrap();
}

#[test]
fn players_are_put_elsewhere() {
    let (_world, engine, mut ana) = join();
    let packet = ana.see("tp @a 3 -59.5 ~2", "player_position", |_| true);
    // From where the world begins, not from where Ana is.
    assert_eq!(take_at(&packet[1..]), [3.5, -59.5, 2.5]);
    let command = "execute as Ana at @s run tp @s ~1 ~ ~";
    let packet = ana.see(command, "player_position", |_| true);
    assert_eq!(take_at(&packet[1..]), [4.5, -59.5, 2.5]);
    ana.run(&[
        ("tp @a 0 5000 0", "Invalid position for teleport"),
        ("tp 1 2 3", "An entity is required"),
        ("execute as Ben run tp 1 2 3", DONE),
    ]);
    engine.close().unwrap();
}

#[test]
fn blocks_are_set_and_filled() {
    let (_world, engine, mut ana) = join();
    let command = "setblock 2 -60 2 chest[facing=west]";
    let packet = ana.see(command, "block_update", |_| true);
    let (at, state) = take_place(&packet);
    assert_eq!(at, (2, -60, 2));
    assert_ne!(state, [0]);
    ana.run(&[
        (command, "Could not set"),
        ("setblock 2 -60 2 stone keep", "Could not set"),
        (
            "setblock 2 -60 2 chest[facing=up]",
            "does not accept 'up' for facing property",
        ),
        ("setblock 9999 -60 2 stone", "not loaded"),
        (
            "execute if block 2 -60 2 chest run setblock 2 -60 2 air",
            DONE,
        ),
        (
            "execute unless block 2 -60 2 air run setblock 2 -60 2 bedrock",
            DONE,
        ),
        ("execute if block 2 -60 2 stone", "Test failed"),
    ]);
    // Hollow, so that only the middle one stays empty.
    let command = "fill 4 -60 4 6 -58 6 stone hollow";
    ana.command(&format!("run {command}"));
    for _ in 0..26 {
        let packet = ana.wait_for("block_update", |packet| take_place(packet).0.0 > 2);
        assert_ne!(take_place(&packet).0, (5, -59, 5));
    }
    ana.hear(DONE);
    ana.run(&[
        (command, "No blocks were filled"),
        (
            "fill 4 -60 4 6 -58 6 stone keep extra",
            "Incorrect argument",
        ),
        (
            "fill 0 -60 0 15 100 15 stone",
            "(maximum 32768, but specified 41216)",
        ),
    ]);
    engine.close().unwrap();
}

#[test]
fn filling_a_lot_at_once_makes_nobody_leave() {
    let (_world, engine, mut ana) = join();
    ana.run(&[("fill 0 -60 0 15 60 15 stone", DONE)]);
    ana.run(&[("fill 0 -60 0 15 60 15 air replace stone", DONE)]);
    ana.run(&[("fill 0 -60 0 15 60 15 air", "No blocks were filled")]);
    engine.close().unwrap();
}

#[test]
fn creatures_and_items_are_found_and_killed() {
    let (_world, engine) = open();
    let (mut ana, ox) = mobs::join_with_ox(&engine);
    ana.run(&[
        (
            "execute if entity @e[type=farm:ox,limit=1,sort=nearest,distance=..20]",
            DONE,
        ),
        (
            "execute if entity @e[type=!farm:ox,type=!player]",
            "Test failed",
        ),
        ("kill @e[type=farm:cow]", "Invalid or unknown entity type"),
        ("kill @e[distance=2..1]", "Min cannot be bigger than max"),
        ("kill @x", "Unknown selector type '@x'"),
        ("damage Ana 1", "Target is invulnerable"),
    ]);
    let command = "damage @e[type=farm:ox,limit=1] 1";
    ana.see(command, "damage_event", |packet| packet[0] == ox);
    // What it leaves may be seen before its end is.
    let is_item = |packet: &[u8]| packet[17] == ITEM;
    let item = ana.see("kill @e[type=farm:ox]", "add_entity", is_item)[0];
    ana.run(&[("kill @e[type=farm:ox]", "No entity was found")]);
    ana.see("kill @e[type=item]", "remove_entities", |packet| {
        packet[1..].contains(&item)
    });
    let comes = |packet: &[u8]| packet[17] != ITEM;
    ana.see("summon farm:ox 2 -60 0.5", "add_entity", comes);
    engine.close().unwrap();
}

#[test]
fn players_are_shown_things() {
    let (_world, engine, mut ana) = join();
    let says =
        |words: &'static str| move |packet: &[u8]| String::from_utf8_lossy(packet).contains(words);
    ana.see("say Hello all", "system_chat", says("[Server] Hello all"));
    ana.see(
        "execute as @a run say Hello",
        "system_chat",
        says("[Ana] Hello"),
    );
    let incoming = says("commands.message.display.incoming");
    ana.see("tell Ana psst", "system_chat", incoming);
    let command = r#"tellraw @a {"text":"Red","color":"red"}"#;
    ana.see(command, "system_chat", says("§cRed"));
    let command = r#"title @a title "Big words""#;
    ana.see(command, "set_title_text", says("Big words"));
    ana.see("title @a times 1s 20 0", "set_titles_animation", |packet| {
        packet == [0, 0, 0, 20, 0, 0, 0, 20, 0, 0, 0, 0]
    });
    ana.see(
        "playsound mypack:boo master @a",
        "sound",
        says("mypack:boo"),
    );
    ana.run(&[(
        "playsound mypack:boo master @a 900 0 900",
        "The sound is too far away",
    )]);
    engine.close().unwrap();
}

#[test]
fn the_time_of_day_is_changed_and_kept() {
    let (world, engine, mut ana) = join();
    let day = |ana: &mut Game, command: &str| {
        let packet = ana.see(command, "set_time", |_| true);
        // Behind the time, that there is one clock and which one.
        take_var(&mut &packet[10..]).unwrap() % 24_000
    };
    assert_eq!(day(&mut ana, "time set 500"), 500);
    assert_eq!(day(&mut ana, "time set midnight"), 18_000);
    engine.close().unwrap();
    drop(ana);

    let engine = open_at(world.path());
    let mut ana = Game::join(engine.address(), "Ana");
    let late = day(&mut ana, "time add 0");
    assert!((18_000..19_000).contains(&late), "{late}");
    ana.run(&[
        ("time query daytime", DONE),
        (
            "time set never",
            "Time marker minecraft:never does not exist",
        ),
    ]);
    engine.close().unwrap();
}

#[test]
fn what_is_not_there_yet_is_said() {
    let (_world, engine, mut ana) = join();
    let missing = [
        "gamerule keepInventory true",
        "weather thunder",
        "kill Ana",
        "summon pig",
        "give @a stone[max_stack_size=1]",
        "tp @a ^ ^ ^1",
        "execute as @a rotated 0 0 run say hi",
    ];
    ana.run(&missing.map(|command| (command, "This server does not have")));
    ana.run(&[
        ("weather clear", DONE),
        ("/list", DONE),
        ("say", "Unknown or incomplete command"),
    ]);
    engine.close().unwrap();
}
