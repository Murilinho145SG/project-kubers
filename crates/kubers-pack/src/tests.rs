use std::io::Write;

use tempfile::TempDir;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use super::*;

fn pack(files: &[(&str, &str)]) -> (TempDir, PathBuf) {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("pack");
    let mut zip = ZipWriter::new(File::create(&path).unwrap());
    for (name, text) in files {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    (folder, path)
}

fn index(path: &str, url: &str) -> String {
    format!(
        r#"{{"dependencies": {{"minecraft": "26.1.2", "fabric-loader": "0.20.1"}}, "files": [
            {{"path": "{path}", "hashes": {{"sha1": "AB"}}, "downloads": ["{url}"],
              "env": {{"client": "optional", "server": "required"}}, "fileSize": 3}},
            {{"path": "mods/server.jar", "hashes": {{"sha1": "cd"}}, "downloads": [],
              "env": {{"client": "unsupported", "server": "required"}}}}]}}"#
    )
}

const GOOD: &str = "https://cdn.modrinth.com/data/a.jar";

#[test]
fn modrinths_modpacks_say_what_a_player_needs() {
    let index = index("mods/a.jar", GOOD);
    let (folder, path) = pack(&[
        ("modrinth.index.json", &index),
        ("overrides/config/a.toml", "both"),
        ("overrides/options.txt", "both"),
        ("client-overrides/options.txt", "client"),
        ("server-overrides/server.txt", "server"),
    ]);
    let mut pack = Pack::open(&path).unwrap();
    assert_eq!(pack.minecraft(), "26.1.2");
    assert_eq!(pack.loader(), Some(Loader::Fabric));
    let wanted = Wanted {
        path: "mods/a.jar".into(),
        url: GOOD.into(),
        sha1: "ab".into(),
        size: Some(3),
        is_optional: true,
    };
    assert_eq!(*pack.files(), Files::Listed(vec![wanted]));

    let game = folder.path().join("game");
    pack.unpack(&game).unwrap();
    let read = |name: &str| fs::read_to_string(game.join(name)).ok();
    assert_eq!(read("config/a.toml").unwrap(), "both");
    assert_eq!(read("options.txt").unwrap(), "client");
    assert_eq!(read("server.txt"), None);
}

#[test]
fn curseforges_modpacks_name_their_files_by_number() {
    let list = r#"{"minecraft": {"version": "26.1.2", "modLoaders": [
            {"id": "neoforge-26.1.2.100", "primary": true}]},
        "files": [{"projectID": 1, "fileID": 7, "required": true},
            {"projectID": 2, "fileID": 8, "required": false}],
        "overrides": "ours"}"#;
    let (folder, path) = pack(&[("manifest.json", list), ("ours/config/a.toml", "a")]);
    let mut pack = Pack::open(&path).unwrap();
    assert_eq!(pack.minecraft(), "26.1.2");
    assert_eq!(pack.loader(), Some(Loader::NeoForge));
    let files = [(7, false), (8, true)].map(|(id, is_optional)| Numbered { id, is_optional });
    assert_eq!(*pack.files(), Files::Numbered(files.to_vec()));
    pack.unpack(folder.path()).unwrap();
    assert!(folder.path().join("config/a.toml").is_file());
}

#[test]
fn nothing_leaves_the_games_folder() {
    for path in ["../a.jar", "/a.jar", "mods/../../a", "C:/a.jar", ""] {
        let (_folder, file) = pack(&[("modrinth.index.json", &index(path, GOOD))]);
        let opened = Pack::open(&file);
        assert!(matches!(opened, Err(PackError::BadPath(_))), "{path}");
    }
    let index = index("mods/a.jar", GOOD);
    let (folder, file) = pack(&[
        ("modrinth.index.json", &index),
        ("overrides/../../evil.txt", ""),
    ]);
    let unpacked = Pack::open(&file)
        .unwrap()
        .unpack(&folder.path().join("game"));
    assert!(matches!(unpacked, Err(PackError::BadPath(_))));
    assert!(!folder.path().join("evil.txt").exists());
}

#[test]
fn files_only_come_from_where_modrinth_allows() {
    for url in [
        "https://example.com/a.jar",
        "http://cdn.modrinth.com/a.jar",
        "https://github.com.example.com/a.jar",
    ] {
        let (_folder, file) = pack(&[("modrinth.index.json", &index("mods/a.jar", url))]);
        assert!(matches!(Pack::open(&file), Err(PackError::BadAddress(_))));
    }
}

#[test]
fn other_files_are_no_modpacks() {
    let (_folder, file) = pack(&[("fabric.mod.json", "{}")]);
    assert!(matches!(Pack::open(&file), Err(PackError::Unknown)));
}
