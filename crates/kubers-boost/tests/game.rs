//! Runs the agent inside a stand-in for the game, built from `tests/game`.

#![expect(clippy::unwrap_used, reason = "a test fails by panicking")]

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use kubers_boost::Boost;
use tempfile::TempDir;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

struct Game {
    classes: TempDir,
}

impl Game {
    fn build() -> Self {
        let classes = TempDir::new().unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/game");
        let done = Command::new("javac")
            .args(["-Xlint:-options", "--release", "24", "-d"])
            .arg(classes.path())
            .arg("-sourcepath")
            .arg(&root)
            .arg(root.join("Game.java"))
            .status()
            .unwrap();
        assert!(done.success());
        Self { classes }
    }

    /// Gives what the game printed without the agent, and with it.
    fn run(&self, arguments: &[&str]) -> [String; 2] {
        let mut command: Vec<OsString> = vec!["java".into(), "-cp".into()];
        command.push(self.classes.path().into());
        command.push("Game".into());
        command.extend(arguments.iter().map(OsString::from));
        let boost = Boost::prepare().unwrap();
        [command.clone(), boost.add_to(&command)].map(|command| {
            let output = Command::new(&command[0])
                .args(&command[1..])
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
            String::from_utf8(output.stdout).unwrap()
        })
    }
}

fn zip(folder: &Path) -> PathBuf {
    let path = folder.join("mod.jar");
    let mut zip = ZipWriter::new(File::create(&path).unwrap());
    zip.add_directory("data/mod/tags/", SimpleFileOptions::default())
        .unwrap();
    for name in [
        "data/mod/tags/z.json",
        "data/mod/tags/block/b.json",
        "data/mod/tags/a.json",
        "data/mod/tags/block/a.json",
        "data/mod/tagsoup/a.json",
        "data/mod/recipe/a.json",
        "data/other/tags/a.json",
        "overlay/data/mod/tags/a.json",
        "Main.class",
    ] {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(b"{}").unwrap();
    }
    zip.finish().unwrap();
    path
}

#[test]
fn the_same_files_are_found_by_looking_at_fewer() {
    let game = Game::build();
    let file = zip(game.classes.path());
    let [plain, boosted] = game.run(&["list", file.to_str().unwrap()]);
    let (found, looked) = plain.split_once("looked=").unwrap();
    let (boosted_found, boosted_looked) = boosted.split_once("looked=").unwrap();
    assert!(found.contains("[tags/z.json, tags/block/b.json, tags/a.json, tags/block/a.json]"));
    assert_eq!(found, boosted_found);
    assert_eq!((looked.trim(), boosted_looked.trim()), ("80", "8"));
}

#[test]
fn mods_share_the_work_but_none_runs_alongside_itself() {
    let [plain, boosted] = Game::build().run(&["minecraft", "one", "two"]);
    assert_eq!(plain, "ready=true\nclashes=[] false\nalone=true\n");
    assert_eq!(boosted, "ready=true\nclashes=[] false\nalone=false\n");
}

#[test]
fn a_mod_that_fails_does_so_just_as_without_kubers() {
    let [plain, boosted] = Game::build().run(&["one", "broken"]);
    assert_eq!(plain, "error=broken on main\n");
    assert_eq!(plain, boosted);
}

#[test]
fn an_old_java_still_opens_the_game() {
    // Only where one is around to try.
    let Some(java) = fs::read_dir("/usr/lib/jvm").ok().and_then(|folder| {
        let mut homes = folder.flatten().filter(|home| {
            home.file_name().to_string_lossy().contains("21")
                && home.path().join("bin/java").exists()
        });
        Some(homes.next()?.path().join("bin/java"))
    }) else {
        return;
    };
    let command = [java.into(), OsString::from("-version")];
    let boost = Boost::prepare().unwrap();
    let command = boost.add_to(&command);
    let output = Command::new(&command[0])
        .args(&command[1..])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(!String::from_utf8_lossy(&output.stderr).contains("kubers"));
}

#[test]
fn the_loader_asks_about_one_class_without_listing_them_all() {
    let [plain, boosted] = Game::build().run(&["access"]);
    assert_eq!(plain, "true false false\nbuilt=2\n");
    assert_eq!(boosted, "true false false\nbuilt=0\n");
}
