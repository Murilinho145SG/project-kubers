//! Fluids in the world, those of the game and those of mods.

use crate::game::{
    BUCKET, FIRST_OF_MODS, Game, STATES_OF_MODS, WATER_BUCKET, WATER_STATE, place, take_place,
};
use crate::mods::open_with;
use crate::works::{MILL, made_up};

/// The bucket comes behind the items of the two blocks, and the fluid behind the
/// blocks themselves.
const JUICE_BUCKET: u8 = FIRST_OF_MODS + 2;
const JUICE: u8 = STATES_OF_MODS + 2;
const DOWN: f32 = 90.0;

/// Waits until something is in a place.
fn wait_for_block(game: &mut Game, at: (i64, i64, i64), state: u8) {
    game.wait_for("block_update", |packet| {
        let (place, rest) = take_place(packet);
        place == at && rest == [state]
    });
}

fn feet(game: &Game) -> (i64, i64, i64) {
    #[expect(clippy::cast_possible_truncation, reason = "nobody is that far away")]
    let [x, y, z] = game.at.map(|at| at.floor() as i64);
    (x, y, z)
}

#[test]
fn what_is_poured_out_flows_and_is_taken_up_again() {
    for (bucket, state) in [(WATER_BUCKET, WATER_STATE), (JUICE_BUCKET, JUICE)] {
        let world = tempfile::tempdir().unwrap();
        let engine = open_with(world.path(), made_up());
        let mut ana = Game::join(engine.address(), "Ana");
        ana.wait("level_chunk_with_light");
        let (x, y, z) = feet(&ana);
        ana.hold(bucket);
        ana.use_item(DOWN, 1);
        wait_for_block(&mut ana, (x, y, z), state);
        wait_for_block(&mut ana, (x + 1, y, z), state + 1);
        wait_for_block(&mut ana, (x + 2, y, z), state + 2);
        ana.hold(BUCKET);
        ana.use_item(DOWN, 2);
        wait_for_block(&mut ana, (x, y, z), 0);
        // The full one comes beside the empty one.
        ana.wait_for("container_set_slot", |packet| {
            packet.ends_with(&[1, bucket, 0, 0])
        });
        wait_for_block(&mut ana, (x + 1, y, z), 0);
        engine.close().unwrap();
    }
}

#[test]
fn a_fluid_flows_on_after_the_server_was_closed() {
    let world = tempfile::tempdir().unwrap();
    let engine = open_with(world.path(), made_up());
    let mut ana = Game::join(engine.address(), "Ana");
    ana.wait("level_chunk_with_light");
    let (x, y, z) = feet(&ana);
    ana.hold(JUICE_BUCKET);
    ana.use_item(DOWN, 1);
    wait_for_block(&mut ana, (x + 1, y, z), JUICE + 1);
    engine.close().unwrap();
    drop(ana);
    let engine = open_with(world.path(), made_up());
    let mut ana = Game::join(engine.address(), "Ana");
    wait_for_block(&mut ana, (x + 7, y, z), JUICE + 7);
    engine.close().unwrap();
}

#[test]
fn a_bucket_of_a_mod_goes_into_a_tank() {
    let world = tempfile::tempdir().unwrap();
    let engine = open_with(world.path(), made_up());
    let mut ana = Game::join(engine.address(), "Ana");
    ana.wait("level_chunk_with_light");
    let [x, y, z] = MILL.map(i64::from);
    ana.hold(FIRST_OF_MODS);
    ana.build(place(x, y - 1, z), 1);
    ana.hold(JUICE_BUCKET);
    ana.build(place(x, y, z), 2);
    ana.command("tank");
    ana.hear("works:juice");
    ana.hear("tank +1000");
    engine.close().unwrap();
}

#[test]
fn a_game_that_looks_nowhere_is_let_go() {
    let world = tempfile::tempdir().unwrap();
    let engine = open_with(world.path(), made_up());
    let mut ana = Game::join(engine.address(), "Ana");
    ana.use_item(f32::NAN, 1);
    ana.wait("disconnect");
    engine.close().unwrap();
}
