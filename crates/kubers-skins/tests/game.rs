//! Runs the agent inside a stand-in for the game, built from `tests/game`.

use std::io::Cursor;
use std::path::Path;
use std::process::Command;

use image::{ImageFormat, Rgba, RgbaImage};
use kubers_skins::Skins;

const PLAYER: &str = "b50ad385-829d-3141-a216-7e7d7539ba7f";

#[test]
fn only_the_player_gets_the_skin_and_only_when_there_is_none() {
    let folder = tempfile::tempdir().unwrap();
    let game = folder.path().join("game");
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/game");
    let done = Command::new("javac")
        .args(["-Xlint:-options", "--release", "17", "-d"])
        .arg(&game)
        .arg("-sourcepath")
        .arg(&sources)
        .arg(sources.join("Game.java"))
        .status()
        .unwrap();
    assert!(done.success());

    let mut png = Cursor::new(Vec::new());
    let skin = RgbaImage::from_pixel(64, 64, Rgba([9, 9, 9, 255]));
    skin.write_to(&mut png, ImageFormat::Png).unwrap();
    // A folder that would have to be written differently in an address.
    let mut skins = Skins::open(&folder.path().join("my skins é")).unwrap();
    let skin = skins.add("Gray", png.get_ref()).unwrap();
    let account = PLAYER.replace('-', "");
    let assets = folder.path().join("assets");
    assert!(skins.dress(&account, &assets).unwrap().is_empty());
    skins.wear(&account, Some(&skin.id)).unwrap();
    skins.change(&skin.id, "Gray", true).unwrap();

    let output = Command::new("java")
        .args(skins.dress(&account, &assets).unwrap())
        .arg("-cp")
        .arg(&game)
        .args(["Game", PLAYER])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let printed = String::from_utf8(output.stdout.clone()).unwrap();
    let lines: Vec<_> = printed.lines().collect();
    let [own, other, bought] = lines[..] else {
        panic!("{output:?}");
    };
    let address = format!("texture/{}\"", skin.id);
    assert!(own.contains(&address) && own.contains("slim"), "{output:?}");
    assert_eq!([other, bought], ["none", "bought"], "{output:?}");
    // It is where the game would keep it, so that it is never downloaded.
    let kept = std::fs::read_dir(assets.join("skins")).unwrap();
    assert_eq!(kept.count(), 1);
}
