//! Runs the `kubers` command on instances like the ones launchers make.

#![expect(
    clippy::unwrap_used,
    reason = "helpers of a test may panic as tests do"
)]

use std::fs::{self, File};
use std::io::Write;
use std::process::{Command, Output};

use tempfile::TempDir;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

fn instance(mods: &[(&str, &str)]) -> TempDir {
    let folder = TempDir::new().unwrap();
    fs::write(
        folder.path().join("mmc-pack.json"),
        r#"{"components":[{"uid":"net.minecraft","version":"1.21.1"},
            {"uid":"net.neoforged","version":"21.1.224"}]}"#,
    )
    .unwrap();
    let jars = folder.path().join("minecraft/mods");
    fs::create_dir_all(&jars).unwrap();
    for (name, manifest) in mods {
        let mut jar = ZipWriter::new(File::create(jars.join(name)).unwrap());
        jar.start_file("META-INF/neoforge.mods.toml", SimpleFileOptions::default())
            .unwrap();
        jar.write_all(manifest.as_bytes()).unwrap();
        jar.finish().unwrap();
    }
    folder
}

fn check(folder: &TempDir) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kubers"))
        .args(["check", "--lang", "en"])
        .arg(folder.path())
        .output()
        .unwrap()
}

const ADDON: &str =
    "[[mods]]\nmodId='addon'\n[[dependencies.addon]]\nmodId='create'\nversionRange='[6.0,)'";

#[test]
fn a_missing_mod_fails_and_says_which() {
    let output = check(&instance(&[("addon.jar", ADDON)]));
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(
        text.contains("Download \"create\", version: 6.0 or newer"),
        "{text}"
    );
}

#[test]
fn a_sound_set_passes() {
    let create = "[[mods]]\nmodId='create'\nversion='6.0.8'";
    let output = check(&instance(&[("addon.jar", ADDON), ("create.jar", create)]));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

/// An instance of plain Minecraft with a mod of each kind.
fn plain_with_both_kinds(minecraft: &str) -> TempDir {
    let folder = TempDir::new().unwrap();
    let pack = format!(r#"{{"components":[{{"uid":"net.minecraft","version":"{minecraft}"}}]}}"#);
    fs::write(folder.path().join("mmc-pack.json"), pack).unwrap();
    let jars = folder.path().join("minecraft/mods");
    fs::create_dir_all(&jars).unwrap();
    for (name, path, manifest) in [
        (
            "powah.jar",
            "META-INF/neoforge.mods.toml",
            "[[mods]]\nmodId='powah'",
        ),
        (
            "api.jar",
            "META-INF/neoforge.mods.toml",
            "[[mods]]\nmodId='fabric_api'",
        ),
        (
            "drawers.jar",
            "fabric.mod.json",
            r#"{"schemaVersion":1,"id":"big-drawers","version":"1"}"#,
        ),
    ] {
        let mut jar = ZipWriter::new(File::create(jars.join(name)).unwrap());
        jar.start_file(path, SimpleFileOptions::default()).unwrap();
        jar.write_all(manifest.as_bytes()).unwrap();
        jar.finish().unwrap();
    }
    folder
}

#[test]
fn mods_of_both_kinds_go_together_where_that_was_tried() {
    let text = |minecraft| {
        let output = check(&plain_with_both_kinds(minecraft));
        String::from_utf8(output.stdout).unwrap()
    };
    let mixed = text("26.1.2");
    assert!(mixed.contains("+ Fabric · 3 mods"), "{mixed}");
    let apart = text("26.2");
    assert!(!apart.contains("+ Fabric"), "{apart}");
    assert!(apart.contains("· NeoForge "), "{apart}");
}
