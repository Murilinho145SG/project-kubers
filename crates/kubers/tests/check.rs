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
