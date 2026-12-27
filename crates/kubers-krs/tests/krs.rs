//! Builds a mod, prepares it the way the launcher does, and runs its program.

#![expect(clippy::unwrap_used, reason = "a test fails by panicking")]

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::slice;

use kubers_krs::{KrsMods, PrepareError, build, find};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

const MANIFEST: &str = "id = \"lamps\"\nname = \"Lamps\"\nversion = \"1\"\n\
    [blocks.lamp]\nname = { en_us = \"Lamp\", pt_br = \"Luminaria\" }\nlight = 15\n";
const TEXTURE: &str = "assets/lamps/textures/block/lamp.png";

fn krs(path: &Path, files: &[(&str, &str)]) {
    let mut zip = ZipWriter::new(File::create(path).unwrap());
    for (name, text) in files {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

fn prepare(game: &Path, files: &[PathBuf]) -> Result<KrsMods, PrepareError> {
    let others = BTreeMap::from([("create".to_owned(), "create.jar".to_owned())]);
    kubers_krs::prepare(game, Path::new(".kubers"), files, &others)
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

/// Everything that is wrong, down to its cause.
fn why(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut cause = error.source();
    while let Some(error) = cause {
        text = format!("{text}: {error}");
        cause = error.source();
    }
    text
}

#[test]
fn a_mod_becomes_one_for_neoforge() {
    let game = tempfile::tempdir().unwrap();
    let file = game.path().join("lamps.krs");
    krs(
        &file,
        &[
            ("mod.toml", MANIFEST),
            ("mod.wasm", "\0asm"),
            (TEXTURE, "picture"),
            ("assets/lamps/models/block/lamp.json", "the author's"),
            ("assets/lamps/lang/en_us.json", r#"{"lamps.more": "More"}"#),
            ("net/minecraft/Evil.class", "code"),
        ],
    );
    fs::write(game.path().join("other.jar"), "").unwrap();
    let files = find(game.path()).unwrap();
    assert_eq!(files, [file]);

    let mods = prepare(game.path(), &files).unwrap();
    let [jar, _game_part] = mods.jars() else {
        panic!("{mods:?}");
    };
    assert!(text(jar, "META-INF/neoforge.mods.toml").contains("lamps"));
    assert_eq!(text(jar, TEXTURE), "picture");
    assert_eq!(
        text(jar, "assets/lamps/models/block/lamp.json"),
        "the author's"
    );
    let english = text(jar, "assets/lamps/lang/en_us.json");
    assert!(english.contains("More") && english.contains(r#""block.lamps.lamp":"Lamp""#));
    assert!(text(jar, "assets/lamps/lang/pt_br.json").contains("Luminaria"));
    let names: BTreeSet<_> = ZipArchive::new(File::open(jar).unwrap())
        .unwrap()
        .file_names()
        .map(|name| name.unwrap().into_owned())
        .collect();
    assert!(names.contains("assets/lamps/blockstates/lamp.json"));
    assert!(names.contains("data/lamps/loot_table/blocks/lamp.json"));
    assert!(
        !names.contains("net/minecraft/Evil.class"),
        "mods bring no Java"
    );
    // What the game's part goes by, which looks from the game's folder.
    let list = fs::read_to_string(game.path().join(".kubers/krs/mods.txt")).unwrap();
    assert_eq!(list, jar.display().to_string());
}

#[test]
fn what_is_wrong_with_a_mod_is_said() {
    let game = tempfile::tempdir().unwrap();
    let file = game.path().join("lamps.krs");
    let attempt = |files: &[(&str, &str)]| {
        krs(&file, files);
        let error = prepare(game.path(), slice::from_ref(&file)).unwrap_err();
        let why = why(&error);
        assert!(why.contains("lamps.krs"), "{why}");
        why
    };
    let program = ("mod.wasm", "\0asm");
    let picture = (TEXTURE, "picture");
    let why_not = attempt(&[program]);
    assert!(why_not.contains("mod.toml"), "{why_not}");
    let why_not = attempt(&[("mod.toml", MANIFEST), program]);
    assert!(why_not.contains(TEXTURE), "{why_not}");
    let why_not = attempt(&[("mod.toml", MANIFEST), ("mod.wasm", "MZ"), picture]);
    assert!(why_not.contains("WebAssembly"), "{why_not}");
    fs::write(&file, "no zip").unwrap();
    let error = prepare(game.path(), slice::from_ref(&file)).unwrap_err();
    assert!(why(&error).contains("damaged"), "{}", why(&error));

    krs(&file, &[("mod.toml", MANIFEST), program, picture]);
    let copy = game.path().join("copy.krs");
    fs::copy(&file, &copy).unwrap();
    let error = prepare(game.path(), &[copy, file.clone()]).unwrap_err();
    let why_not = why(&error);
    assert!(why_not.contains("copy.krs and lamps.krs"), "{why_not}");

    let create = game.path().join("own.krs");
    let manifest = "id = \"create\"\nname = \"Mine\"\nversion = \"1\"";
    krs(&create, &[("mod.toml", manifest), program]);
    let error = prepare(game.path(), &[create]).unwrap_err().to_string();
    assert!(error.contains("create.jar and own.krs"), "{error}");
}

/// The one of the JDK that builds kubers.
fn tool(name: &str) -> PathBuf {
    env::var_os("JAVA_HOME").map_or_else(
        || name.into(),
        |home| Path::new(&home).join("bin").join(name),
    )
}

#[test]
fn a_program_runs_and_outlives_its_errors() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let built = build(&here.join("tests/mod")).unwrap();
    assert_eq!(built.file_name().unwrap(), "tryout-1.0.krs");

    let game = tempfile::tempdir().unwrap();
    let mods = prepare(game.path(), &[built]).unwrap();
    let [jar, game_part] = mods.jars() else {
        panic!("{mods:?}");
    };
    let mut program = Vec::new();
    ZipArchive::new(File::open(jar).unwrap())
        .unwrap()
        .by_name("krs/mod.wasm")
        .unwrap()
        .read_to_end(&mut program)
        .unwrap();
    let wasm = game.path().join("mod.wasm");
    fs::write(&wasm, program).unwrap();

    let classes = game.path().join("classes");
    let vendor = here.join("../../vendor");
    let asm = ["asm", "asm-analysis", "asm-commons", "asm-tree", "asm-util"]
        .map(|part| vendor.join(format!("{part}-9.11.jar")));
    let class_path = [classes.clone(), game_part.clone()].into_iter().chain(asm);
    let class_path = env::join_paths(class_path).unwrap();
    let compiled = Command::new(tool("javac"))
        .args(["-Xlint:-options", "--release", "21", "-d"])
        .arg(&classes)
        .arg("-cp")
        .arg(&class_path)
        .arg(here.join("tests/java/kubers/krs/TryProgram.java"))
        .status()
        .unwrap();
    assert!(compiled.success());
    let output = Command::new(tool("java"))
        .arg("-cp")
        .arg(&class_path)
        .arg("kubers.krs.TryProgram")
        .arg(&wasm)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");

    let long = "long".repeat(30);
    let expected = format!(
        "log started\n\
         said use 1 of Some(\"a:long\")\ntrue\n\
         said use 2 of Some(\"a:{long}\")\ntrue\n\
         said use 3 of None\ntrue\n\
         set minecraft:stone\nset no such\ntrue\n\
         false\n\
         ERROR: on purpose (src/lib.rs:25)\n\
         log started\n\
         said use 1 of Some(\"a:long\")\ntrue\n\
         TOO_SLOW: it took more than 5 seconds\n\
         interrupted: false\n\
         log started\n\
         said use 1 of Some(\"a:long\")\ntrue\n"
    );
    assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
}
