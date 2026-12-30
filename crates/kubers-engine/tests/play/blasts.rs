//! Explosions that a made-up mod sets off.

use std::path::Path;

use kubers_core::{KrsCommand, KrsMod};
use kubers_engine::Engine;
use tempfile::TempDir;

use crate::game::{Game, ITEM, STONE_ITEM, place, take_place};
use crate::mobs;
use crate::mods::open_with;

/// Opens a server with a mod that does what its commands say.
pub(crate) fn open() -> (TempDir, Engine) {
    let world = tempfile::tempdir().unwrap();
    let engine = open_at(world.path());
    (world, engine)
}

pub(crate) fn open_at(world: &Path) -> Engine {
    let command = |id: &str| KrsCommand {
        id: id.to_owned(),
        is_for_operators: false,
    };
    open_with(
        world,
        KrsMod {
            commands: ["boom", "run"].map(command).into(),
            program: wat::parse_str(include_str!("doer.wat")).unwrap(),
            loot: [("minecraft:stone".to_owned(), mobs::LEAVES.to_owned())].into(),
            ..mobs::made_up(Vec::new())
        },
    )
}

fn fly(game: &mut Game, is_flying: bool) {
    game.send("player_abilities", &[if is_flying { 2 } else { 0 }]);
}

/// What an explosion adds to the player's motion.
fn wait_for_push(game: &mut Game) -> Option<[f64; 3]> {
    let packet = game.wait_for("explode", |_| true);
    // Behind where it was, how strong, and how many blocks.
    let push = &packet[3 * 8 + 4 + 4..];
    (push[0] == 1).then(|| crate::game::take_at(&push[1..]))
}

#[test]
fn it_breaks_what_is_weak_and_leaves_what_is_strong() {
    let (_world, engine) = open();
    let mut ana = Game::join(engine.address(), "Ana");
    ana.wait("level_chunk_with_light");
    ana.command("boom 4");
    let mut lowest = 0;
    // The ground right below goes down to the bedrock, which stays.
    while lowest > -63 {
        let packet = ana.wait_for("block_update", |_| true);
        let ((_, y, _), state) = take_place(&packet);
        assert_eq!(state, [0]);
        lowest = lowest.min(y);
    }
    ana.command("boom 9");
    ana.wait("explode");
    // Nothing of what came of it is about bedrock.
    ana.command("run nothing");
    ana.wait_for("system_chat", |_| true);
    ana.dig(place(3, -64, 0), 7);
    ana.wait_for("block_update", |packet| {
        let ((_, y, _), state) = take_place(packet);
        assert!(y > -64 || state == [0]);
        y == -64
    });
    engine.close().unwrap();
}

#[test]
fn it_pushes_who_is_near_and_does_not_fly() {
    let (_world, engine) = open();
    let mut ana = Game::join(engine.address(), "Ana");
    ana.wait("level_chunk_with_light");
    ana.go(1.5, -60.0, 0.5);
    ana.command("boom 2");
    let push = wait_for_push(&mut ana).unwrap();
    // To the west and up, and to neither side.
    assert!(
        push[0] < -0.1 && push[1] > 0.0 && push[2].abs() < 1e-6,
        "{push:?}"
    );
    fly(&mut ana, true);
    ana.command("boom 2");
    assert_eq!(wait_for_push(&mut ana), None);
    fly(&mut ana, false);
    ana.go(9.5, -60.0, 0.5);
    ana.command("boom 2");
    assert_eq!(wait_for_push(&mut ana), None);
    engine.close().unwrap();
}

#[test]
fn it_hurts_creatures() {
    let (_world, engine) = open();
    let (mut ana, ox) = mobs::join_with_ox(&engine);
    ana.command("boom 1");
    ana.wait_for("damage_event", |packet| packet[0] == ox);
    ana.command("boom 9");
    ana.wait_for("entity_event", |packet| packet == [0, 0, 0, ox, 3]);
    engine.close().unwrap();
}

#[test]
fn it_destroys_what_lies_around_but_not_what_it_leaves_itself() {
    let (_world, engine) = open();
    let mut ana = Game::join(engine.address(), "Ana");
    ana.wait("level_chunk_with_light");
    ana.hold(STONE_ITEM);
    ana.build(place(3, -61, 1), 1);
    ana.wait_for("block_changed_ack", |packet| packet == [1]);
    ana.command("boom 4");
    let first = ana.wait_for("add_entity", |packet| packet[17] == ITEM)[0];
    ana.command("boom 6");
    ana.wait_for("remove_entities", |packet| packet[1..].contains(&first));
    engine.close().unwrap();
}
