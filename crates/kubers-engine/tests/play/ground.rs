//! Items that lie around.

use std::thread::sleep;
use std::time::Duration;

use crate::game::{DAMAGE, DYE, Game, ITEM, STONE_ITEM, take_at};
use crate::{open, open_world};

/// What says that a player's hand has that now.
fn has_in_hand(stack: &[u8]) -> impl Fn(&[u8]) -> bool {
    // The window, its state and the slot.
    let told = [&[0, 0, 0, 36], stack].concat();
    move |packet| packet == told
}

/// Waits for an item to appear, and gives its number, and where it is.
fn wait_for_item(game: &mut Game) -> (u8, [f64; 3]) {
    // Behind the number and the name of what appears comes its kind.
    let packet = game.wait_for("add_entity", |packet| packet[17] == ITEM);
    (packet[0], take_at(&packet[18..]))
}

#[test]
fn what_one_throws_another_takes_up() {
    let engine = open(10);
    let mut ana = Game::join(engine.address(), "Ana");
    let mut ben = Game::join(engine.address(), "Ben");
    ana.go(8.5, -60.0, 0.5);
    ben.go(-8.5, -60.0, 0.5);
    ana.put_in_hand(&[3, STONE_ITEM, 1, 0, DAMAGE, 1, 7]);
    ana.throw();
    let (item, at) = wait_for_item(&mut ben);
    assert!((at[0] - 8.5).abs() < 1.0 && at[1] > -60.0, "{at:?}");
    let stack = [3, STONE_ITEM, 1, 0, DAMAGE, 7];
    ben.wait_for("set_entity_data", |packet| packet[3..].starts_with(&stack));
    // It comes to rest on the ground.
    let landed = ben.wait_for("entity_position_sync", |packet| {
        packet[0] == item && packet.last() == Some(&1)
    });
    let [x, y, z] = take_at(&landed[1..]);
    assert!((y + 60.0).abs() < 0.001, "{y}");

    ana.go(30.5, -60.0, 0.5);
    ben.go(x, y, z);
    ben.wait_for("container_set_slot", has_in_hand(&stack));
    // The game knows itself by none.
    ben.wait_for("take_item_entity", |packet| packet == [item, 0, 3]);
    ben.wait_for("remove_entities", |packet| packet == [1, item]);
    ana.wait_for("take_item_entity", |packet| {
        packet[0] == item && packet[1] != 0
    });
    engine.close().unwrap();
}

#[test]
fn what_lies_around_is_there_the_next_time() {
    let world = tempfile::tempdir().unwrap();
    let engine = open_world(world.path(), 10);
    let mut ana = Game::join(engine.address(), "Ana");
    ana.put_in_hand(&[5, STONE_ITEM, 0, 0]);
    ana.throw();
    let (item, _) = wait_for_item(&mut ana);
    // Once it lies still, for it has to be found where it appears later on.
    ana.wait_for("entity_position_sync", |packet| {
        packet[0] == item && packet.last() == Some(&1)
    });
    // Saved with it there and by closing, but it is there only once.
    engine.save().unwrap();
    engine.close().unwrap();
    drop(ana);

    let engine = open_world(world.path(), 10);
    let mut ben = Game::join(engine.address(), "Ben");
    let (_, [x, _, z]) = wait_for_item(&mut ben);
    ben.go(x, -60.0, z);
    ben.wait_for("container_set_slot", has_in_hand(&[5, STONE_ITEM, 0, 0]));
    engine.close().unwrap();

    let engine = open_world(world.path(), 10);
    let mut ana = Game::join(engine.address(), "Ana");
    let mut eva = Game::join(engine.address(), "Eva");
    // Were there anything, it would have come before the walk of another.
    eva.go(1.5, -60.0, 0.5);
    let is_other = |packet: &[u8]| packet[17] != ITEM;
    ana.wait_for("add_entity", |packet| {
        assert!(is_other(packet));
        true
    });
    ana.wait("move_entity_pos_rot");
    engine.close().unwrap();
}

#[test]
fn nobody_gets_nonsense_from_what_others_throw() {
    let engine = open(10);
    let mut bad = Game::join(engine.address(), "Bad");
    let mut ben = Game::join(engine.address(), "Ben");
    bad.go(8.5, -60.0, 0.5);
    ben.go(-8.5, -60.0, 0.5);
    // Something that the engine cannot check, and a wear that is below none.
    let wear = [DAMAGE, 5, 0xff, 0xff, 0xff, 0xff, 0x0f];
    let odd = [&[1, STONE_ITEM, 2, 0, DYE, 2, 0xaa, 0xbb], &wear[..]].concat();
    bad.put_in_hand(&odd);
    bad.throw();
    let told = ben.wait_for("set_entity_data", |_| true);
    // One kind alone, which may hold anything.
    assert_eq!(told[3..8], [1, STONE_ITEM, 1, 0, 0]);
    let name = b"kubers:of_other";
    assert!(told.windows(name.len()).any(|part| part == name));

    // An item that there is not is gone.
    bad.put_in_hand(&[1, 99, 0, 0]);
    bad.throw();
    bad.put_in_hand(&[2, STONE_ITEM, 0, 0]);
    bad.throw();
    let told = ben.wait_for("set_entity_data", |_| true);
    assert_eq!(told[3..], [2, STONE_ITEM, 0, 0, 0xff]);
    sleep(Duration::from_millis(100));
    assert_eq!(engine.players(), ["Bad", "Ben"]);
    engine.close().unwrap();
}
