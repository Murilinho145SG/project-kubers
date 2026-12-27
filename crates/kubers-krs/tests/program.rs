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
use zip::ZipArchive;

/// The one of the JDK that builds kubers.
fn tool(name: &str) -> PathBuf {
    env::var_os("JAVA_HOME").map_or_else(
        || name.into(),
        |home| Path::new(&home).join("bin").join(name),
    )
}

/// Compiles what tries things in Java into a folder, with a mod's program beside
/// it, and gives the class path to run it with.
fn compile_tries(game: &Path) -> OsString {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let built = build(&here.join("tests/mod")).unwrap();
    assert_eq!(built.file_name().unwrap(), "tryout-1.0.krs");

    let mods = prepare(game, Path::new(".kubers"), &[built], &BTreeMap::new()).unwrap();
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
    let wasm = game.join("mod.wasm");
    fs::write(&wasm, program).unwrap();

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
    class_path
}

/// Runs one of them, and gives what it printed.
fn try_out(class_path: &OsStr, name: &str, arguments: &[&Path]) -> String {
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
    let class_path = compile_tries(game.path());
    let wasm = game.path().join("mod.wasm");
    let printed = try_out(&class_path, "kubers.krs.TryProgram", &[&wasm]);

    let long = "long".repeat(30);
    let place = "Place { x: -1, y: 5, z: 70000 }";
    let parts = include_str!("java/parts.txt");
    let expected = format!(
        "log started\n\
         said use 1 of Some(Block(\"a:long\"))\ntrue\n\
         said use 2 of Some(Block(\"a:{long}\"))\ntrue\n\
         said use 3 of None\ntrue\n\
         set minecraft:stone\nset no such\ntrue\n\
         false\n\
         ERROR: on purpose (src/lib.rs:147)\n\
         log started\n\
         said use 1 of Some(Block(\"a:long\"))\ntrue\n\
         TOO_SLOW: it took more than 5 seconds\n\
         interrupted: false\n\
         log started\n\
         said use 1 of Some(Block(\"a:long\"))\ntrue\n\
         shown Zoë at Some(Place {{ x: 1, y: -2, z: 3 }}) holds None of 7\n\
         give 3 minecraft:stick\ntake 2147483647\nwake after 20\nsound a:bell\ntrue\n\
         announced Zoë placed tryout:box\ntrue\n\
         announced broken at {place}\ntrue\n\
         announced tryout:box woke at {place}\ntrue\n\
         announced tryout:rod on Some({place})\ntrue\n\
         announced tryout:rod on None\nfalse\n\
         announced 1099511627776 a:moon true false Ok(()) Err(\"no bad\") [\"Zoë\", \"Rui\"]\n\
         announced Some(Look(\"lit\")) Some(East) None true 15\n\
         look plain\nbreak, drops true\ndrop 9 minecraft:stick\n\
         4 particles minecraft:heart\nexplode 2.5\n\
         announced true false 7.5\ntitle Big over small\n\
         teleport to Place[x=1, y=5, z=0]\nheal 1.5\nhurt 0.0\n\
         minecraft:speed 2 for 30\nexperience 11\ntrue\n\
         announced Zoë ate tryout:pie\ntrue\n\
         announced Zoë on tryout:box\ntrue\n\
         announced tryout:box updated at {place}\ntrue\n\
         announced /home with \"of Zoë\"\ntrue\n\
         announced hello Zoë\ntrue\n\
         announced Zoë killed minecraft:zombie\ntrue\n\
         announced a second\ntrue\n\
         {parts}\
         saved 6 uses\n\
         said use 7 of Some(Block(\"a:long\"))\ntrue\n\
         ERROR: on purpose (src/lib.rs:147)\n\
         to save: null\n\
         log started\n\
         said use 7 of Some(Block(\"a:long\"))\ntrue\n\
         log started\n\
         said use 8 of Some(Block(\"a:long\"))\ntrue\n\
         CANNOT_START\n\
         said use 9 of Some(Block(\"a:long\"))\ntrue\n\
         log started\n\
         said use 1 of Some(Block(\"a:long\"))\ntrue\n\
         log started\n\
         CANNOT_START: no uses (src/lib.rs:133)\n\
         to save: null\n"
    );
    assert_eq!(printed, expected);

    // The same class path does for hooks, which takes long to make.
    let printed = try_out(&class_path, "kubers.krs.hooks.TryHooks", &[]);
    assert_eq!(printed, include_str!("java/hooks.txt"));
}
