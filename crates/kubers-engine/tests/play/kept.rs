//! What the world remembers of its players.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;

use crate::game::{DAMAGE, DYE, Game, STONE_ITEM};
use crate::open_world;

/// The slot of the first of the nine, among those of a player.
const HAND: usize = 36;

fn file_of_ana(world: &Path) -> PathBuf {
    let folder = world.join("players/data");
    let mut files = fs::read_dir(folder).unwrap();
    files.next().unwrap().unwrap().path()
}

fn read(path: &Path) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut file = GzDecoder::new(File::open(path).unwrap());
    file.read_to_end(&mut bytes).unwrap();
    bytes
}

fn write(path: &Path, bytes: &[u8]) {
    let mut file = GzEncoder::new(File::create(path).unwrap(), Compression::default());
    file.write_all(bytes).unwrap();
    file.finish().unwrap();
}

/// Text as the game's files have it.
fn text(text: &str) -> Vec<u8> {
    let length = u16::try_from(text.len()).unwrap().to_be_bytes();
    [&length, text.as_bytes()].concat()
}

/// Puts one text in the place of another.
fn swap(bytes: &[u8], old: &[u8], new: &[u8]) -> Vec<u8> {
    let at = bytes.windows(old.len()).position(|part| part == old);
    let at = at.unwrap();
    [&bytes[..at], new, &bytes[at + old.len()..]].concat()
}

/// Waits for what the player carries, in packets, with `slots` empty ones first.
fn wait_for_hand(game: &mut Game, stack: &[u8]) {
    // The window and its state, how many slots there are, and the empty ones.
    let mut all = vec![0, 0, 46];
    all.extend([0; HAND]);
    all.extend(stack);
    game.wait_for("container_set_content", |packet| {
        assert!(packet.starts_with(&all), "{packet:?}");
        true
    });
}

#[test]
fn players_come_back_to_where_they_were_with_what_they_had() {
    let world = tempfile::tempdir().unwrap();
    let engine = open_world(world.path(), 10);
    let mut ana = Game::join(engine.address(), "Ana");
    ana.put_in_hand(&[3, STONE_ITEM, 2, 0, DAMAGE, 1, 7, DYE, 2, 0xaa, 0xbb]);
    ana.go(20.5, -60.0, 9.5);
    ana.chat("done");
    ana.hear("done");
    engine.close().unwrap();
    drop(ana);
    let file = read(&file_of_ana(world.path()));
    let damage = [&[3][..], &text("minecraft:damage"), &[0, 0, 0, 7]].concat();
    assert!(file.windows(damage.len()).any(|part| part == damage));

    let engine = open_world(world.path(), 10);
    let mut ana = Game::join(engine.address(), "Ana");
    assert!((ana.at[0] - 20.5).abs() < 0.01 && (ana.at[2] - 9.5).abs() < 0.01);
    let special = [DAMAGE, 7, DYE, 0xaa, 0xbb];
    wait_for_hand(&mut ana, &[&[3, STONE_ITEM, 2, 0], &special[..]].concat());

    // Coming in twice takes over from oneself, whatever was saved.
    ana.hold(STONE_ITEM);
    ana.chat("done");
    ana.hear("done");
    let mut again = Game::join(engine.address(), "Ana");
    wait_for_hand(&mut again, &[1, STONE_ITEM, 0, 0]);
    engine.close().unwrap();
}

#[test]
fn what_nobody_knows_stays_in_the_file() {
    let world = tempfile::tempdir().unwrap();
    let engine = open_world(world.path(), 10);
    let mut ana = Game::join(engine.address(), "Ana");
    ana.put_in_hand(&[1, STONE_ITEM, 1, 0, DAMAGE, 1, 7]);
    ana.chat("done");
    ana.hear("done");
    engine.close().unwrap();
    drop(ana);

    // As if the item were of a mod that is gone, and of a kind it knows nothing of.
    let path = file_of_ana(world.path());
    let known = read(&path);
    let odd = swap(&known, &text("minecraft:stone"), &text("gone:thing"));
    let odd = swap(&odd, &text("minecraft:damage"), &text("gone:charge"));
    write(&path, &odd);
    let engine = open_world(world.path(), 10);
    let mut ana = Game::join(engine.address(), "Ana");
    wait_for_hand(&mut ana, &[0]);
    // Another item takes its place.
    ana.hold(STONE_ITEM);
    ana.chat("done");
    ana.hear("done");
    engine.close().unwrap();
    drop(ana);
    let file = read(&path);
    for name in ["gone:thing", "gone:charge", "kubers:aside"] {
        let name = text(name);
        assert!(file.windows(name.len()).any(|part| part == name));
    }

    // Known again, but with something special that is not.
    let odd = swap(&known, &text("minecraft:damage"), &text("gone:charge"));
    write(&path, &odd);
    let engine = open_world(world.path(), 10);
    let mut ana = Game::join(engine.address(), "Ana");
    // Its game gets that in the one kind that is for anything, and gives it back.
    let hand = std::cell::RefCell::new(Vec::new());
    ana.wait_for("container_set_content", |packet| {
        hand.borrow_mut().extend_from_slice(&packet[3 + HAND..]);
        true
    });
    let hand = hand.into_inner();
    assert_eq!(hand[..5], [1, STONE_ITEM, 1, 0, 0]);
    // Behind it are nine empty slots, and nothing between two of them.
    let data = &hand[5..hand.len() - 10];
    let length = u8::try_from(data.len()).unwrap();
    ana.put_in_hand(&[&[2, STONE_ITEM, 1, 0, 0, length], data].concat());
    ana.chat("done");
    ana.hear("done");
    engine.close().unwrap();
    let file = read(&path);
    let kept = [&[3][..], &text("gone:charge"), &[0, 0, 0, 7]].concat();
    assert!(file.windows(kept.len()).any(|part| part == kept));
    let own = text("kubers:of_file");
    assert!(!file.windows(own.len()).any(|part| part == own));
}

#[test]
fn a_file_that_cannot_be_read_is_not_written_over() {
    let world = tempfile::tempdir().unwrap();
    let engine = open_world(world.path(), 10);
    drop(Game::join(engine.address(), "Ana"));
    engine.close().unwrap();
    let path = file_of_ana(world.path());
    fs::write(&path, "not a file of the game").unwrap();
    let engine = open_world(world.path(), 10);
    let mut ana = Game::join(engine.address(), "Ana");
    ana.hold(STONE_ITEM);
    engine.close().unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"not a file of the game");
}
