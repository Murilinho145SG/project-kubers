//! Installs and starts a stand-in for NeoForge, from files that a launcher
//! would have already.

#![expect(clippy::unwrap_used, reason = "a test fails by panicking")]

use std::env;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use sha2::{Digest, Sha256};
use tempfile::TempDir;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

const JAR: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/neoforge.jar"));

/// Nothing is there, so a test that gets this far fails.
const NOWHERE: &str = "https://localhost:1/releases";
const INSTALLER: &str = "net/neoforged/neoforge/1/neoforge-1-installer.jar";
const LOADER: &str = "net/neoforged/loader/1/loader-1.jar";
const TOOL: &str = "net/neoforged/tool/1/tool-1-fat.jar";

struct Launcher {
    root: TempDir,
    checksum: String,
}

impl Launcher {
    fn new() -> Self {
        Self::with_loader_checksum(None)
    }

    fn with_loader_checksum(checksum: Option<&str>) -> Self {
        let root = TempDir::new().unwrap();
        let path = |of: &str| root.path().join(of);
        for part in ["game", "loader", "tool"] {
            compile(part, &path(part));
        }
        let libraries = path("libraries");
        jar(&path("libraries/game.jar"), &path("game"), None);
        jar(&libraries.join(LOADER), &path("loader"), None);
        jar(&libraries.join(TOOL), &path("tool"), Some("Tool"));

        let listed = |path: &str, checksum: Option<&str>| {
            let known = sha1(&libraries.join(path));
            let checksum = checksum.unwrap_or(&known);
            format!(
                r#"{{"downloads":{{"artifact":
                    {{"path":"{path}","url":"{NOWHERE}/{path}","sha1":"{checksum}"}}}}}}"#
            )
        };
        let version = format!(
            r#"{{"arguments":{{"game":["--fml.version","1"]}},"libraries":[{}]}}"#,
            listed(LOADER, checksum)
        );
        let profile = format!(
            r#"{{"data":{{"BINPATCH":{{"client":"/data/changes","server":"/data/changes"}},
                    "PATCHED":{{"client":"[net.neoforged:patched:1]",
                        "server":"[net.neoforged:patched-server:1]"}}}},
                "processors":[{{"jar":"net.neoforged:tool:1:fat",
                    "args":["--task","PROCESS_MINECRAFT_JAR"]}}],
                "libraries":[{},{}]}}"#,
            listed(LOADER, checksum),
            listed(TOOL, None)
        );
        let installer = libraries.join(INSTALLER);
        fs::create_dir_all(installer.parent().unwrap()).unwrap();
        let mut zip = ZipWriter::new(File::create(&installer).unwrap());
        for (name, text) in [
            ("version.json", version.as_str()),
            ("install_profile.json", &profile),
            ("data/changes", "changes"),
        ] {
            zip.start_file(name, SimpleFileOptions::default()).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
        fs::write(root.path().join("kubers.jar"), JAR).unwrap();
        let checksum = Sha256::digest(fs::read(installer).unwrap());
        Self {
            checksum: format!("{checksum:x}"),
            root,
        }
    }

    fn java(&self) -> Command {
        let gson = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../vendor/gson-2.14.0.jar");
        let game = self.root.path().join("libraries/game.jar");
        let mut java = Command::new(tool("java"));
        java.current_dir(self.root.path());
        java.env("CLASSPATH", env::join_paths([gson, game]).unwrap());
        java
    }

    fn install(&self, side: &str) -> Output {
        let class_path = env::join_paths([
            self.root.path().join("kubers.jar"),
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../vendor/gson-2.14.0.jar"),
            self.root.path().join("libraries/game.jar"),
        ]);
        self.java()
            .arg("-cp")
            .arg(class_path.unwrap())
            .arg("kubers.neoforge.Install")
            .args([&format!("{NOWHERE}/{INSTALLER}"), &self.checksum])
            .args(["installed", side])
            .output()
            .unwrap()
    }
}

/// The one of the JDK that builds kubers.
fn tool(name: &str) -> PathBuf {
    env::var_os("JAVA_HOME").map_or_else(
        || name.into(),
        |home| Path::new(&home).join("bin").join(name),
    )
}

fn compile(part: &str, classes: &Path) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/java")
        .join(part);
    let main = match part {
        "game" => [
            "net/minecraft/client/main/Main.java",
            "net/minecraft/server/Main.java",
        ]
        .as_slice(),
        "loader" => &[
            "net/neoforged/fml/startup/Client.java",
            "net/neoforged/fml/startup/Server.java",
        ],
        _ => &["Tool.java"],
    };
    let done = Command::new(tool("javac"))
        .args(["-Xlint:-options", "--release", "21", "-d"])
        .arg(classes)
        .args(main.iter().map(|main| root.join(main)))
        .status()
        .unwrap();
    assert!(done.success());
}

fn jar(path: &Path, classes: &Path, main: Option<&str>) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut command = Command::new(tool("jar"));
    match main {
        Some(main) => command.args(["cfe"]).arg(path).arg(main),
        None => command.arg("cf").arg(path),
    };
    let done = command.arg("-C").arg(classes).arg(".").status().unwrap();
    assert!(done.success());
}

fn sha1(path: &Path) -> String {
    use sha1::Sha1;
    format!("{:x}", Sha1::digest(fs::read(path).unwrap()))
}

#[test]
fn a_dedicated_server_gets_its_own_neoforge() {
    let launcher = Launcher::new();
    let output = launcher.install("server");
    assert!(output.status.success(), "{output:?}");
    let patched = "installed/libraries/net/neoforged/patched-server/1/patched-server-1.jar";
    assert!(launcher.root.path().join(patched).exists());

    let output = launcher
        .java()
        .arg("-javaagent:kubers.jar=installed")
        .args(["net.minecraft.server.Main", "nogui"])
        .output()
        .unwrap();
    let printed = String::from_utf8(output.stdout).unwrap();
    assert_eq!(printed, "NeoForge server nogui --fml.version 1\n");
}

#[test]
fn neoforge_is_installed_and_starts_in_the_games_place() {
    let launcher = Launcher::new();
    let output = launcher.install("client");
    assert!(output.status.success(), "{output:?}");
    let patched = "installed/libraries/net/neoforged/patched/1/patched-1.jar";
    let patched = fs::read_to_string(launcher.root.path().join(patched)).unwrap();
    assert_eq!(patched, "game with changes");

    let output = launcher
        .java()
        .arg("-javaagent:kubers.jar=installed")
        .args(["net.minecraft.client.main.Main", "--username", "me"])
        .output()
        .unwrap();
    let printed = String::from_utf8(output.stdout).unwrap();
    assert_eq!(printed, "NeoForge --username me --fml.version 1\n");
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(
        error.contains("\"main\" java.lang.IllegalStateException: thrown as it is"),
        "{error}"
    );
}

#[test]
fn a_file_that_is_not_what_it_should_be_is_never_used() {
    let launcher = Launcher::with_loader_checksum(Some("0000"));
    let output = launcher.install("client");
    assert!(!output.status.success());
    // It looks for a better one, and says what it lacks.
    let printed = String::from_utf8(output.stdout).unwrap();
    assert!(
        printed.starts_with("cannot download") && printed.contains(LOADER),
        "{printed}"
    );
    assert!(
        !launcher
            .root
            .path()
            .join("installed/class-path.txt")
            .exists()
    );
}
