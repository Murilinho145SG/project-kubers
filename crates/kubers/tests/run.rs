//! Runs games that are really shell scripts through the `kubers` command,
//! the way a launcher would.

#![cfg(target_os = "linux")]
#![expect(
    clippy::unwrap_used,
    reason = "helpers of a test may panic as tests do"
)]

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use tempfile::TempDir;

fn kubers(folder: &Path, script: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_kubers"));
    command
        .current_dir(folder)
        .args(["run", "--lang", "en", "--", "sh", "-c", script]);
    command
}

/// The exit code and what was printed.
fn play(folder: &TempDir, script: &str) -> (i32, String) {
    let output = kubers(folder.path(), script).output().unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stdout).unwrap(),
    )
}

#[test]
fn a_game_that_ends_well_is_left_alone() {
    let (code, output) = play(&TempDir::new().unwrap(), "echo playing");
    assert_eq!((code, output.as_str()), (0, "playing\n"));
}

#[test]
fn a_game_whose_own_mods_cannot_load_stays_closed() {
    let folder = TempDir::new().unwrap();
    fs::create_dir(folder.path().join("minecraft")).unwrap();
    let game = folder.path().join("minecraft");
    fs::create_dir(game.join("mods")).unwrap();
    fs::write(game.join("mods/lamps.krs"), "").unwrap();
    let instance = |components: &str| {
        let pack = format!(r#"{{"components": [{components}]}}"#);
        fs::write(folder.path().join("mmc-pack.json"), pack).unwrap();
        let output = kubers(&game, "echo playing").output().unwrap();
        let text = String::from_utf8(output.stdout).unwrap();
        assert_eq!(output.status.code(), Some(1), "{text}");
        assert!(!text.contains("playing"), "{text}");
        text
    };
    let old = r#"{"uid": "net.minecraft", "version": "1.21.1"}"#;
    let text = instance(old);
    assert!(text.contains(".krs mods on Minecraft 1.21.1"), "{text}");
    let modded = format!(r#"{old}, {{"uid": "net.neoforged", "version": "21.1.224"}}"#);
    let text = instance(&modded);
    assert!(text.contains("without a mod loader"), "{text}");
}

#[test]
fn a_crash_report_is_explained_whatever_the_exit_code() {
    let script = "mkdir -p crash-reports; printf 'Description: x\\n\\n\
        java.lang.OutOfMemoryError: Java heap space\\n\\tat a.B.c(B.java)\\n' \
        > crash-reports/crash-1.txt; exit $CODE";
    for code in [0, 255] {
        let folder = TempDir::new().unwrap();
        let output = kubers(folder.path(), script)
            .env("CODE", code.to_string())
            .output()
            .unwrap();
        let text = String::from_utf8(output.stdout).unwrap();
        assert_eq!(output.status.code(), Some(code));
        assert!(
            text.contains("ran out of memory") && text.contains("crash-1.txt"),
            "{text}"
        );
    }
}

#[test]
fn a_crash_of_a_server_is_explained_as_one() {
    let folder = TempDir::new().unwrap();
    kubers_server::Server::create(folder.path(), "26.1.2", kubers_server::Engine::Java).unwrap();
    let reports = folder.path().join("crash-reports");
    fs::create_dir(&reports).unwrap();
    let report = "Description: x\n\njava.lang.RuntimeException: Could not execute entrypoint stage \
        'main' due to errors, provided by 'farm' at 'a.Farm'!\n\tat a.B.c(B.java)\n\
        Caused by: java.lang.NoClassDefFoundError: net/minecraft/client/player/LocalPlayer\n\
        \tat a.Farm.start(Farm.java)\n";
    fs::write(reports.join("crash-1.txt"), report).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kubers"))
        .args(["explain", "--lang", "en"])
        .arg(reports.join("crash-1.txt"))
        .output()
        .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("a server does not have"), "{text}");
}

#[test]
fn an_error_printed_before_any_report_is_explained() {
    let script = "echo 'Exception in thread \"main\" java.lang.UnsupportedClassVersionError: A has \
        been compiled by a more recent version (class file version 69.0)' >&2; exit 1";
    let (code, output) = play(&TempDir::new().unwrap(), script);
    assert_eq!(code, 1);
    assert!(output.contains("needs Java 25"), "{output}");
}

#[test]
fn the_game_goes_when_the_launcher_kills_kubers() {
    let folder = TempDir::new().unwrap();
    let mut launched = kubers(folder.path(), "echo $$ > pid; exec sleep 60")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let pid_file = folder.path().join("pid");
    let wait_for = |done: &dyn Fn() -> bool| {
        (0..100).any(|_| {
            thread::sleep(Duration::from_millis(50));
            done()
        })
    };
    assert!(wait_for(
        &|| fs::read_to_string(&pid_file).is_ok_and(|pid| pid.ends_with('\n'))
    ));
    let pid = fs::read_to_string(&pid_file).unwrap();
    let game = Path::new("/proc").join(pid.trim());
    assert!(game.exists());

    launched.kill().unwrap();
    launched.wait().unwrap();
    assert!(wait_for(&|| !game.exists()), "the game outlived kubers");
}

#[test]
fn a_game_missing_its_own_files_blames_no_mod() {
    let folder = TempDir::new().unwrap();
    for (script, is_blamed) in [("exit 1", true), ("exit 0", false)] {
        let output = kubers(folder.path(), script)
            .args(["java", "-cp", "/no/such/minecraft.jar", "Main"])
            .output()
            .unwrap();
        let text = String::from_utf8(output.stdout).unwrap();
        assert_eq!(text.contains("minecraft.jar"), is_blamed, "{text}");
    }
}
