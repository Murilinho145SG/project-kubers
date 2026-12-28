//! Runs a mod that was built before NeoForge changed its permissions on what
//! came after.

#![expect(clippy::unwrap_used, reason = "a test fails by panicking")]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

use tempfile::TempDir;

const JAR: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/neoforge.jar"));

/// The one of the JDK that builds kubers.
fn tool(name: &str) -> Command {
    let home = env::var_os("JAVA_HOME");
    Command::new(home.map_or_else(
        || name.into(),
        |home| Path::new(&home).join("bin").join(name),
    ))
}

fn vendored(name: &str) -> PathBuf {
    let vendor = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../vendor");
    vendor.join(name).canonicalize().unwrap()
}

fn sources(folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(sources(&path));
        } else {
            files.push(path);
        }
    }
    files
}

fn compile(parts: &[&str], class_path: &[&Path], to: &Path) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/java/permissions");
    let done = tool("javac")
        .args(["-Xlint:-options", "-nowarn", "--release", "21", "-d"])
        .arg(to)
        .arg("-cp")
        .arg(env::join_paths(class_path).unwrap())
        .args(parts.iter().flat_map(|part| sources(&root.join(part))))
        .status()
        .unwrap();
    assert!(done.success());
}

#[test]
fn mods_that_expect_a_player_are_given_one_or_none() {
    let root = TempDir::new().unwrap();
    let path = |name: &str| root.path().join(name);
    compile(&["both", "old"], &[], &path("old"));
    compile(&["both", "new"], &[], &path("new"));
    compile(&["mod"], &[&path("old")], &path("mod"));
    compile(&["run"], &[&path("new"), &path("mod")], &path("run"));
    // As much of an installation as the agent reads.
    fs::create_dir_all(path("installed/libraries")).unwrap();
    fs::write(path("installed/class-path.txt"), "").unwrap();
    fs::write(path("installed/arguments.txt"), "").unwrap();
    fs::write(path("kubers.jar"), JAR).unwrap();

    let class_path = [
        path("new"),
        path("mod"),
        path("run"),
        vendored("asm-9.11.jar"),
        vendored("asm-tree-9.11.jar"),
    ];
    let mut agent = "-javaagent:".to_owned();
    agent += path("kubers.jar").to_str().unwrap();
    agent += "=";
    agent += path("installed").to_str().unwrap();
    let output = tool("java")
        .arg(agent)
        .arg("-cp")
        .arg(env::join_paths(class_path).unwrap())
        .arg("Run")
        .output()
        .unwrap();
    let printed = String::from_utf8(output.stdout).unwrap();
    let expected = "plain player\nplain null\nplain null\n\
        own 7 x player 2\nown 7 x null 2\nown 7 x null 2\n";
    let error = String::from_utf8(output.stderr).unwrap();
    assert_eq!(printed, expected, "{error}");
}
