//! Who may use the game's commands, and what they and others are told.

use std::fs;
use std::sync::mpsc;
use std::time::Duration;

use kubers_engine::Engine;
use tempfile::TempDir;

use crate::blasts::open;
use crate::game::{Game, STONE_ITEM};

fn join(engine: &Engine, name: &str) -> Game {
    let mut game = Game::join(engine.address(), name);
    game.wait("level_chunk_with_light");
    game
}

fn open_with_operator() -> (TempDir, Engine, Game) {
    let (world, engine) = open();
    engine.command("op Ana");
    let ana = join(&engine, "Ana");
    (world, engine, ana)
}

fn has(packet: &[u8], text: &str) -> bool {
    packet
        .windows(text.len())
        .any(|part| part == text.as_bytes())
}

#[test]
fn only_operators_change_the_world() {
    let (_world, engine) = open();
    let mut ana = join(&engine, "Ana");
    for refused in ["give Ana stone", "op Ana", "execute run op Ana", "stop"] {
        ana.command(refused);
        ana.hear("Only operators");
    }
    ana.command("tell @a hi");
    ana.hear("Selector not allowed");
    ana.command("tell Ana hi");
    ana.hear("commands.message.display.incoming");
    ana.command("list");
    ana.hear("commands.list.players");

    engine.command("op ana");
    // As the game tells its player that they may do everything.
    ana.wait_for("entity_event", |packet| packet == [0, 0, 0, 0, 24 + 4]);
    ana.command("give @s stone 3");
    ana.wait_for("container_set_slot", |packet| {
        packet[4..] == [3, STONE_ITEM, 0, 0]
    });
    ana.hear("commands.give.success.single");
    ana.command("deop Ana");
    ana.wait_for("entity_event", |packet| packet == [0, 0, 0, 0, 24]);
    ana.command("give @s stone 3");
    ana.hear("Only operators");
    engine.close().unwrap();
}

#[test]
fn an_operator_stays_one_and_others_hear_of_what_they_do() {
    let (world, engine, mut ana) = open_with_operator();
    let written = fs::read_to_string(world.path().join("ops.json")).unwrap();
    assert!(written.contains("\"Ana\""), "{written}");
    let mut eva = join(&engine, "Eva");
    ana.command("op Eva");
    eva.wait_for("entity_event", |packet| packet == [0, 0, 0, 0, 28]);
    ana.command("give Eva stone");
    let told = eva.wait_for("system_chat", |packet| has(packet, "commands.give"));
    assert!(has(&told, "chat.type.admin") && has(&told, "Ana"));
    ana.command("op Eva");
    ana.hear("already is an operator");
    ana.command("bossbar list");
    ana.hear("does not have the command bossbar yet");
    ana.command("nonsense");
    ana.hear("Unknown or incomplete command");
    engine.close().unwrap();
}

#[test]
fn games_know_the_commands_that_their_player_may_use() {
    let (_world, engine) = open();
    let mut ana = Game::join(engine.address(), "Ana");
    engine.command("op Ana");
    let all = ana.wait_for("commands", |_| true);
    assert!(has(&all, "give") && has(&all, "save-all"));
    // What the engine lacks is not offered.
    assert!(!has(&all, "bossbar") && !has(&all, "store"));
    // Several players: the number of that kind of argument, then what it takes.
    assert!(has(&all, "targets\u{6}\u{2}"));
    // One that can end there, with a least number and no greatest.
    assert!(has(&all, "count\u{3}\u{1}\0\0\0\u{1}"));
    engine.command("deop Ana");
    let few = ana.wait_for("commands", |_| true);
    assert!(has(&few, "list") && has(&few, "boom") && !has(&few, "give"));
    engine.close().unwrap();
}

#[test]
fn operators_send_players_home_and_end_the_server() {
    let (_world, engine, mut ana) = open_with_operator();
    let mut eva = join(&engine, "Eva");
    ana.command("kick Eva Good night");
    let told = eva.wait_for("disconnect", |_| true);
    assert!(has(&told, "Good night"));
    ana.hear("commands.kick.success");
    ana.command("save-all");
    ana.hear("commands.save.success");
    let (say, said) = mpsc::channel();
    engine
        .when_asked_to_end(move || say.send(()).unwrap())
        .unwrap();
    ana.command("stop");
    said.recv_timeout(Duration::from_secs(5)).unwrap();
    engine.close().unwrap();
}
