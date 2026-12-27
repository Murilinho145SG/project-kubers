//! Runs a mod's program the way the game does, with Java and without the game.

#![expect(clippy::unwrap_used, reason = "a test fails by panicking")]

use std::collections::BTreeMap;
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

use kubers_krs::{build, prepare};
use serde_json::Value as Json;
use zip::ZipArchive;

/// The one of the JDK that builds kubers.
fn tool(name: &str) -> PathBuf {
    env::var_os("JAVA_HOME").map_or_else(
        || name.into(),
        |home| Path::new(&home).join("bin").join(name),
    )
}

/// A file in a zip.
fn read(zip: &Path, name: &str) -> Vec<u8> {
    let mut zip = ZipArchive::new(File::open(zip).unwrap()).unwrap();
    let mut bytes = Vec::new();
    let mut file = zip.by_name(name).unwrap();
    file.read_to_end(&mut bytes).unwrap();
    bytes
}

/// Compiles what tries things in Java into a folder, with a mod's program beside
/// it. Gives the class path to run it with, and the names of the mod's hooks.
fn compile_tries(game: &Path) -> (OsString, Vec<String>) {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let built = build(&here.join("tests/mod")).unwrap();
    assert_eq!(built.file_name().unwrap(), "tryout-0.1.0.krs");

    let mods = prepare(
        game,
        Path::new(".kubers"),
        std::slice::from_ref(&built),
        &BTreeMap::new(),
    )
    .unwrap();
    let [jar, game_part] = mods.jars() else {
        panic!("{mods:?}");
    };
    fs::write(game.join("mod.wasm"), read(jar, "krs/mod.wasm")).unwrap();
    let about: Json = serde_json::from_slice(&read(&built, "mod.json")).unwrap();
    let hooks = about["hooks"].as_object().unwrap().iter();
    let hooks: BTreeMap<_, _> = hooks
        .map(|(id, hook)| (hook["method"].as_str(), id.as_str()))
        .collect();
    let names = hooks.into_values().map(str::to_owned).collect();

    let classes = game.join("classes");
    let vendor = here.join("../../vendor");
    let asm = ["asm", "asm-analysis", "asm-commons", "asm-tree", "asm-util"]
        .map(|part| vendor.join(format!("{part}-9.11.jar")));
    let hooks = game_part.with_file_name("hooks.jar");
    let class_path = [classes.clone(), game_part.clone(), hooks];
    let class_path = class_path.into_iter().chain(asm);
    let class_path = env::join_paths(class_path).unwrap();
    let compiled = Command::new(tool("javac"))
        .args(["-Xlint:-options", "--release", "21", "-d"])
        .arg(&classes)
        .arg("-cp")
        .arg(&class_path)
        .args(
            ["TryParts", "TryProgram", "game/Hooks", "hooks/TryHooks"].map(|name| {
                let file = format!("tests/java/kubers/krs/{name}.java");
                here.join(file)
            }),
        )
        .status()
        .unwrap();
    assert!(compiled.success());
    (class_path, names)
}

/// Runs one of them, and gives what it printed.
fn try_out(class_path: &OsStr, name: &str, arguments: &[&str]) -> String {
    let output = Command::new(tool("java"))
        .args(["-Dstdout.encoding=UTF-8", "-cp"])
        .arg(class_path)
        .arg(name)
        .args(arguments)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn a_program_runs_and_outlives_its_errors() {
    let game = tempfile::tempdir().unwrap();
    let (class_path, hooks) = compile_tries(game.path());
    let wasm = game.path().join("mod.wasm");
    let mut arguments = vec![wasm.to_str().unwrap()];
    // In the order of the methods: back, more and none.
    arguments.extend(hooks.iter().map(String::as_str));
    let printed = try_out(&class_path, "kubers.krs.TryProgram", &arguments);

    // What goes wrong within the library is told with where that is.
    let library = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../kubers-mod")
        .canonicalize()
        .unwrap();
    let printed = printed.replace(library.to_str().unwrap(), "kubers-mod");
    let expected = include_str!("java/program.txt").replace("{long}", &"long".repeat(30));
    assert_eq!(printed, expected);

    // The same class path does for hooks, which takes long to make.
    let printed = try_out(&class_path, "kubers.krs.hooks.TryHooks", &[]);
    assert_eq!(printed, include_str!("java/hooks.txt"));
}
