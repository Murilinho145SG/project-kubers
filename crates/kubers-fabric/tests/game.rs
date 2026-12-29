//! Loads mods into a stand-in for the game, built from `tests/game`.

#![expect(clippy::unwrap_used, reason = "a test fails by panicking")]

use std::env;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use kubers_core::{Loader, Mod, ModId, Side, Source};
use tempfile::TempDir;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

/// What the game brings that the loader needs.
const LIBRARIES: [&str; 2] = ["gson-2.14.0.jar", "log4j-api-2.26.0.jar"];

const EXAMPLE: &str = r#"{"schemaVersion":1,"id":"example","version":"1.0.0",
    "accessWidener":"example.accesswidener","mixins":["example.mixins.json"],
    "depends":{"fabricloader":">=0.19.0"},
    "entrypoints":{
        "preLaunch":["example.Early"],
        "main":[{"adapter":"default","value":"example.Example"}],
        "client":["example.Example::client"],
        "server":["example.Example::server"]}}"#;

const MIXINS: &str = r#"{"required":true,"package":"example.mixin",
    "compatibilityLevel":"JAVA_21","client":["MinecraftMixin"],
    "injectors":{"defaultRequire":1}}"#;

struct Game {
    root: TempDir,
    mods: Vec<(Mod, PathBuf)>,
}

impl Game {
    fn new() -> Self {
        let root = TempDir::new().unwrap();
        fs::create_dir(root.path().join("play")).unwrap();
        let game = Self {
            root,
            mods: Vec::new(),
        };
        // For the loader's jar, which the mods are compiled against.
        game.prepare(Side::Client);
        compile("tests/game", &game.classes("game"), &[]);
        let loader = game.root.path().join("play/.kubers/loader.jar");
        let [_, log] = LIBRARIES.map(vendored);
        let against = [game.classes("game"), loader, log];
        compile("tests/mod", &game.classes("mod"), &against);
        game
    }

    fn classes(&self, of: &str) -> PathBuf {
        self.root.path().join(of)
    }

    fn prepare(&self, side: Side) -> Vec<OsString> {
        let play = self.root.path().join("play");
        let own = Path::new(".kubers");
        kubers_fabric::prepare(&play, own, "26.3", side, &self.mods)
            .unwrap()
            .options()
    }

    /// Adds a mod, which came inside another when `inside` says how.
    fn add(&mut self, id: &str, inside: &[&str], files: &[(&str, &[u8])]) {
        let jar = self.root.path().join(format!("{id}.jar"));
        let mut zip = ZipWriter::new(File::create(&jar).unwrap());
        for (name, bytes) in files {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap();
        let described = Mod {
            id: ModId::new(id),
            name: id.into(),
            version: "1.0.0".into(),
            loader: Loader::Fabric,
            source: Source {
                file: "example.jar".into(),
                inside: inside.iter().map(|&path| path.into()).collect(),
            },
            provides: Vec::new(),
            dependencies: Vec::new(),
            side: None,
        };
        self.mods.push((described, jar));
    }

    /// Runs the game, giving whether it ended well and what it printed.
    fn run(&self, side: Side) -> (bool, String, String) {
        let main = match side {
            Side::Client => "net.minecraft.client.main.Main",
            Side::Server => "net.minecraft.server.Main",
        };
        let class_path = LIBRARIES.map(vendored).into_iter();
        let output = Command::new(tool("java"))
            .current_dir(self.root.path().join("play"))
            .args(self.prepare(side))
            .arg("-cp")
            .arg(env::join_paths(class_path.chain([self.classes("game")])).unwrap())
            .args([main, "--gameDir", "."])
            .output()
            .unwrap();
        (
            output.status.success(),
            String::from_utf8(output.stdout).unwrap(),
            String::from_utf8(output.stderr).unwrap(),
        )
    }
}

/// The one of the JDK that builds kubers.
fn tool(name: &str) -> PathBuf {
    env::var_os("JAVA_HOME").map_or_else(
        || name.into(),
        |home| Path::new(&home).join("bin").join(name),
    )
}

fn vendored(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../vendor")
        .join(name)
}

fn compile(sources: &str, classes: &Path, against: &[PathBuf]) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(sources);
    let done = Command::new(tool("javac"))
        .args(["-proc:none", "-Xlint:-options", "--release", "21", "-d"])
        .arg(classes)
        .arg("-cp")
        .arg(env::join_paths(against).unwrap())
        .args(java_files(&root))
        .status()
        .unwrap();
    assert!(done.success());
}

fn java_files(folder: &Path) -> Vec<PathBuf> {
    let paths = fs::read_dir(folder).unwrap().map(|it| it.unwrap().path());
    paths
        .flat_map(|path| {
            if path.is_dir() {
                java_files(&path)
            } else {
                vec![path]
            }
        })
        .collect()
}

/// A game with a mod that uses all that the loader offers.
fn game_with_example() -> Game {
    let mut game = Game::new();
    let class = |name: &str| fs::read(game.classes("mod").join(name)).unwrap();
    let files = [
        class("example/Example.class"),
        class("example/Early.class"),
        class("example/mixin/MinecraftMixin.class"),
        class("example/Drawn.class"),
    ];
    game.add(
        "example",
        &[],
        &[
            ("fabric.mod.json", EXAMPLE.as_bytes()),
            ("example.mixins.json", MIXINS.as_bytes()),
            (
                "example.accesswidener",
                b"accessWidener v2 official\naccessible method \
                net/minecraft/client/Minecraft secret ()Ljava/lang/String;\n",
            ),
            ("example/Example.class", &files[0]),
            ("example/Early.class", &files[1]),
            ("example/mixin/MinecraftMixin.class", &files[2]),
            ("example/Drawn.class", &files[3]),
        ],
    );
    game.add(
        "inner",
        &["META-INF/jars/inner.jar"],
        &[
            (
                "fabric.mod.json",
                br#"{"schemaVersion":1,"id":"inner","version":"2.1"}"#,
            ),
            ("words.txt", b"hello"),
        ],
    );
    game
}

#[test]
fn a_dedicated_server_starts_its_mods_before_it_closes_the_registries() {
    let (ended_well, printed, errors) = game_with_example().run(Side::Server);
    assert!(ended_well, "{errors}");
    assert_eq!(
        printed,
        "before the game of Knot/Fabric\n\
         registries are there\n\
         for one side: door, drawn=false\n\
         main folder=play\n\
         log is among the mods: true\n\
         inner is known by Fabric's class\n\
         inner 2.1 in example says true\n\
         server on SERVER\n\
         registries close\n\
         reading server.properties\n"
    );
}

#[test]
fn a_mod_gets_all_it_asks_for_without_fabric_loader() {
    let (ended_well, printed, errors) = game_with_example().run(Side::Client);
    assert!(ended_well, "{errors}");
    assert_eq!(
        printed,
        "before the game of Knot/Fabric\n\
         game starts\n\
         for one side: draw drawnAt picture, drawn=true\n\
         main folder=play\n\
         log is among the mods: true\n\
         inner is known by Fabric's class\n\
         inner 2.1 in example says true\n\
         client secret=told\n\
         all mods started\n\
         Backend library: main\n\
         greeting=mixed plain\n\
         brand=kubers,fabric\n"
    );
}

#[test]
fn all_mods_that_fail_are_named_at_once() {
    let mut game = Game::new();
    let class = fs::read(game.classes("mod").join("example/Example.class")).unwrap();
    let drawn = fs::read(game.classes("mod").join("example/Drawn.class")).unwrap();
    for id in ["first", "second"] {
        let manifest = format!(
            r#"{{"schemaVersion":1,"id":"{id}","version":"1",
                "entrypoints":{{"main":["example.Example::broken"]}}}}"#
        );
        game.add(
            id,
            &[],
            &[
                ("fabric.mod.json", manifest.as_bytes()),
                ("example/Example.class", &class),
                ("example/Drawn.class", &drawn),
            ],
        );
    }
    let (ended_well, _, errors) = game.run(Side::Client);
    assert!(!ended_well);
    for id in ["first", "second"] {
        assert!(errors.contains(&format!("provided by '{id}'")), "{errors}");
    }
}
