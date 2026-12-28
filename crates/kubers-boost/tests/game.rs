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
        Self::build_with(&[])
    }

    /// Builds the game with some of its files changed, as a mod would.
    fn build_with(changed: &[&Path]) -> Self {
        let classes = TempDir::new().unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/game");
        let done = Command::new("javac")
            .args(["-Xlint:-options", "--release", "21", "-d"])
            .arg(classes.path())
            .arg("-sourcepath")
            .arg(&root)
            .arg(root.join("Game.java"))
            .args(changed)
            .status()
            .unwrap();
        assert!(done.success());
        Self { classes }
    }

    /// Gives what the game printed without the agent, and with it, having
    /// made sure that every Java around agrees.
    fn run(&self, arguments: &[&str]) -> [String; 2] {
        let printed = self.run_on("java", arguments);
        for java in javas() {
            assert_eq!(self.run_on(&java, arguments), printed, "{java}");
        }
        printed
    }

    fn run_on(&self, java: &str, arguments: &[&str]) -> [String; 2] {
        // With fewer than three, kubers has nothing to share the work with.
        let cores = "-XX:ActiveProcessorCount=4";
        let mut command: Vec<OsString> = vec![java.into(), cores.into()];
        command.extend(["-cp".into(), self.classes.path().into(), "Game".into()]);
        command.extend(arguments.iter().map(OsString::from));
        let boost = Boost::prepare().unwrap();
        let mut boosted = command.clone();
        boosted.splice(1..1, boost.options());
        [command, boosted].map(|command| {
            let output = Command::new(&command[0])
                .args(&command[1..])
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
            String::from_utf8(output.stdout).unwrap()
        })
    }
}

/// The one in use, and what others are around that can run the game.
fn javas() -> Vec<String> {
    let homes = fs::read_dir("/usr/lib/jvm").into_iter().flatten().flatten();
    let installed = homes
        .map(|home| home.path())
        .filter(|home| !home.is_symlink() && home.join("bin/java").exists())
        .filter(|home| release(home).is_some_and(|release| release >= 21))
        .map(|home| home.join("bin/java").to_str().unwrap().to_owned());
    ["java".to_owned()].into_iter().chain(installed).collect()
}

/// Which Java is in a folder: 21 for one that calls itself `21.0.10`.
fn release(home: &Path) -> Option<u32> {
    let about = fs::read_to_string(home.join("release")).ok()?;
    let (_, version) = about.split_once("JAVA_VERSION=\"")?;
    version.split(['.', '"']).next()?.parse().ok()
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
fn textures_get_the_same_places_for_less_looking() {
    let [plain, boosted] = Game::build().run(&["stitch"]);
    let (places, looked) = plain.split_once("looked=").unwrap();
    let (boosted_places, boosted_looked) = boosted.split_once("looked=").unwrap();
    // Some find no room, which has to be so with kubers too.
    assert!(!places.starts_with("refused=0 "));
    assert_eq!(places, boosted_places);
    let [looked, boosted_looked] =
        [looked, boosted_looked].map(|looked| looked.trim().parse::<u64>().unwrap());
    assert!(boosted_looked * 5 < looked, "{boosted_looked} of {looked}");
}

#[test]
fn a_block_tells_its_shape_once_for_what_the_game_keeps() {
    let [plain, boosted] = Game::build().run(&["support"]);
    let later = "VoxelShape[nth=101]\nVoxelShape[nth=102]\n";
    assert_eq!(plain, format!("supporting=18\nasked=18\n{later}"));
    assert_eq!(boosted, format!("supporting=18\nasked=1\n{later}"));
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
fn mods_see_the_same_mods_for_less_work() {
    let game = Game::build();
    for java in javas() {
        let [plain, boosted] = game.run_on(&java, &["modules"]);
        let (graph, _) = plain.split_once("frugal=").unwrap();
        assert!(
            graph.contains("named=[java.base, mod0, mod1, mod10,"),
            "{graph}"
        );
        // Java itself is frugal from some version on.
        assert_eq!(boosted, format!("{graph}frugal=true\n"), "{java}");
    }
}

#[test]
fn threads_reading_the_games_data_do_not_trip_over_each_other() {
    let [plain, boosted] = Game::build().run(&["listen"]);
    assert_eq!(plain, "lost=true\n");
    assert_eq!(boosted, "lost=false\n");
}

#[test]
fn blocks_that_another_mod_leaves_for_later_are_not_prepared() {
    // What ModernFix does: the loop finds no states to go through.
    let file = "NeoForgeRegistryCallbacks.java";
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/game/net/neoforged/neoforge/registries")
        .join(file);
    let source = fs::read_to_string(source).unwrap();
    let lazy = source
        .replace(
            "block.getStateDefinition().getPossibleStates()",
            "none(block.getStateDefinition())",
        )
        .replace(
            "        public void onBake",
            "        private static com.google.common.collect.ImmutableList<BlockStateBase> none(Object of) {
            return com.google.common.collect.ImmutableList.of();
        }

        public void onBake",
        );
    let folder = TempDir::new().unwrap();
    let changed = folder.path().join(file);
    fs::write(&changed, lazy).unwrap();

    let [plain, boosted] = Game::build_with(&[&changed]).run(&["one"]);
    assert!(plain.starts_with("ready=false\n"), "{plain}");
    assert_eq!(plain, boosted);
}

#[test]
fn the_loader_asks_about_one_class_without_listing_them_all() {
    let [plain, boosted] = Game::build().run(&["access"]);
    assert_eq!(plain, "true false false\nbuilt=2\n");
    assert_eq!(boosted, "true false false\nbuilt=0\n");
}
