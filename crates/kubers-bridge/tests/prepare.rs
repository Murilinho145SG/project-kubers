//! Prepares Fabric mods the way the launcher does.

#![expect(clippy::unwrap_used, reason = "a test fails by panicking")]

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use kubers_bridge::prepare;
use kubers_core::{Loader, Mod, ModId, Side, Source};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

fn jar(path: &Path, files: &[(&str, &str)]) {
    let mut jar = ZipWriter::new(File::create(path).unwrap());
    for (name, text) in files {
        jar.start_file(*name, SimpleFileOptions::default()).unwrap();
        jar.write_all(text.as_bytes()).unwrap();
    }
    jar.finish().unwrap();
}

fn text(jar: &Path, name: &str) -> String {
    let mut jar = ZipArchive::new(File::open(jar).unwrap()).unwrap();
    let mut text = String::new();
    jar.by_name(name)
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    text
}

fn drawers() -> Mod {
    Mod {
        id: ModId::new("big_drawers"),
        name: "Big Drawers".into(),
        version: "2.0".into(),
        loader: Loader::Fabric,
        source: Source {
            file: "drawers.jar".into(),
            inside: Vec::new(),
        },
        provides: Vec::new(),
        dependencies: Vec::new(),
        side: None,
    }
}

fn converted(game: &Path) -> Vec<PathBuf> {
    fs::read_dir(game.join(".kubers/bridge/mods"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect()
}

const MANIFEST: &str = r#"{"id": "big-drawers", "version": "2.0",
    "mixins": ["m.json"], "accessWidener": "d.accesswidener"}"#;

/// What a mod for both loaders has, with files that only one of them gets.
const PACK: &str = r#"{"pack": {"min_format": 84, "max_format": 84},
    "fabric:overlays": {"entries": []}, "neoforge:overlays": {"entries": []}}"#;

#[test]
fn a_fabric_mod_becomes_one_for_neoforge() {
    let game = tempfile::tempdir().unwrap();
    let original = game.path().join("drawers.jar");
    jar(
        &original,
        &[
            ("fabric.mod.json", MANIFEST),
            (
                "m.json",
                r#"{"required": true, "package": "drawers.mixin", "mixins": ["Hopper"]}"#,
            ),
            ("pack.mcmeta", PACK),
            ("drawers/Drawer.class", "code"),
            (
                "drawers/Screen.class",
                "code Lnet/fabricmc/api/Environment; code",
            ),
            ("META-INF/SIGNER.RSA", "signature"),
            ("META-INF/jars/library.jar", "bundled"),
        ],
    );
    let before = fs::read(&original).unwrap();
    let run = |mods: &[(Mod, PathBuf)]| {
        let bridge = prepare(game.path(), Path::new(".kubers"), Side::Client, mods).unwrap();
        // One is what runs the mods.
        assert_eq!(bridge.jars().len(), mods.len() + 1);
        fs::read_to_string(game.path().join(".kubers/bridge/plan.txt")).unwrap()
    };

    let plan = run(&[(drawers(), original.clone())]);
    for line in [
        "open d.accesswidener",
        "mixins drawers.mixin",
        "call big_drawers big-drawers",
        "side CLIENT",
        "marked drawers/Screen",
    ] {
        assert!(plan.lines().any(|each| each == line), "{line} in {plan}");
    }
    assert!(!plan.contains("marked drawers/Drawer"), "{plan}");
    let jars = converted(game.path());
    let [jar] = &jars[..] else {
        panic!("{jars:?}");
    };
    assert!(text(jar, "META-INF/neoforge.mods.toml").contains("big_drawers"));
    let config = text(jar, "m.json");
    assert!(config.contains(r#""defaultRequire":0"#));
    assert!(config.contains(r#""required":false"#));
    let pack = text(jar, "pack.mcmeta");
    assert!(pack.contains("fabric:overlays") && !pack.contains("neoforge:overlays"));
    assert_eq!(text(jar, "drawers/Drawer.class"), "code");
    let names = ZipArchive::new(File::open(jar).unwrap()).unwrap();
    assert!(names.index_for_name("META-INF/SIGNER.RSA").is_none());
    assert!(names.index_for_name("META-INF/jars/library.jar").is_none());
    assert_eq!(fs::read(&original).unwrap(), before, "the player's file");

    // Taken out of the folder, the mod leaves nothing behind.
    assert!(!run(&[]).contains("big_drawers"));
    assert_eq!(converted(game.path()).len(), 0);
}

#[test]
fn a_broken_jar_is_named() {
    let game = tempfile::tempdir().unwrap();
    let broken = game.path().join("drawers.jar");
    fs::write(&broken, "no jar").unwrap();
    let mods = [(drawers(), broken)];
    let error = prepare(game.path(), Path::new(".kubers"), Side::Client, &mods).unwrap_err();
    assert!(error.to_string().contains("Big Drawers"), "{error}");
}
