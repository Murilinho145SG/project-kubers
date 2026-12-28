use std::io::Write;

use kubers_core::{DependencyKind, Side};
use tempfile::TempDir;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use super::*;

fn jar(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = ZipWriter::new(io::Cursor::new(Vec::new()));
    for (path, contents) in files {
        zip.start_file(*path, SimpleFileOptions::default()).unwrap();
        zip.write_all(contents).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn read(loader: Loader, jars: &[(&str, Vec<u8>)]) -> ModFolder {
    let folder = TempDir::new().unwrap();
    for (name, bytes) in jars {
        fs::write(folder.path().join(name), bytes).unwrap();
    }
    read_folder(folder.path(), loader, None).unwrap()
}

fn neoforge(manifest: &str) -> Vec<u8> {
    jar(&[(neoforge::PATH, manifest.as_bytes())])
}

#[test]
fn neoforge_mods_take_their_version_from_the_jar() {
    let folder = read(
        Loader::NeoForge,
        &[(
            "a.jar",
            jar(&[
                (
                    "META-INF/MANIFEST.MF",
                    b"Manifest-Version: 1.0\r\nImplementation-Version: 1.2.\r\n 3\r\n\r\n",
                ),
                (
                    neoforge::PATH,
                    br#"
                    modLoader = "javafml"
                    [[mods]]
                    modId = "addon"
                    displayName = "Addon"
                    version = "${file.jarVersion}"
                    [[dependencies.addon]]
                    modId = "create"
                    versionRange = "[6.0,)"
                    side = "CLIENT"
                    [[dependencies.addon]]
                    modId = "rival"
                    type = "INCOMPATIBLE"
                    "#,
                ),
            ]),
        )],
    );
    let [addon] = folder.mods.as_slice() else {
        panic!("{folder:?}")
    };
    assert_eq!(
        (addon.name.as_str(), addon.version.as_str()),
        ("Addon", "1.2.3")
    );
    let [create, rival] = addon.dependencies.as_slice() else {
        panic!("{addon:?}")
    };
    assert_eq!(
        (&create.kind, create.side),
        (&DependencyKind::Required, Some(Side::Client))
    );
    assert!(!create.range.contains("5.1"));
    assert_eq!(rival.kind, DependencyKind::Incompatible { reason: None });
}

#[test]
fn dependencies_without_an_owner_belong_to_the_mod() {
    let folder = read(
        Loader::NeoForge,
        &[(
            "a.jar",
            neoforge("[[mods]]\nmodId='a'\n[[dependencies]]\nmodId='b'"),
        )],
    );
    assert_eq!(folder.mods[0].dependencies[0].id.as_str(), "b");
}

#[test]
fn bundled_mods_are_found_at_any_depth() {
    let inner = neoforge("[[mods]]\nmodId='inner'");
    let metadata = br#"{"jars":[{"path":"lib.jar"}]}"#;
    let middle = jar(&[
        (("META-INF/jarjar/metadata.json"), metadata),
        ("lib.jar", &inner),
    ]);
    let outer = jar(&[
        (("META-INF/jarjar/metadata.json"), metadata),
        ("lib.jar", &middle),
    ]);
    let folder = read(Loader::NeoForge, &[("outer.jar", outer)]);

    assert_eq!(folder.mods[0].id.as_str(), "inner");
    assert_eq!(
        folder.mods[0].source,
        Source {
            file: "outer.jar".into(),
            inside: vec!["lib.jar".into(), "lib.jar".into()],
        }
    );
    assert!(folder.not_mods.is_empty());
}

#[test]
fn a_language_nobody_brings_becomes_a_requirement() {
    let kotlin = || neoforge("modLoader='kotlinforforge'\n[[mods]]\nmodId='a'");
    let alone = read(Loader::NeoForge, &[("a.jar", kotlin())]);
    assert_eq!(alone.mods[0].dependencies[0].id.as_str(), "kotlinforforge");

    let provider = jar(&[
        ("META-INF/MANIFEST.MF", b"FMLModType: LIBRARY\n"),
        (
            "META-INF/services/net.neoforged.neoforgespi.language.IModLanguageLoader",
            b"x",
        ),
    ]);
    let both = read(
        Loader::NeoForge,
        &[("a.jar", kotlin()), ("kff.jar", provider)],
    );
    assert!(both.mods[0].dependencies.is_empty());
    assert!(both.not_mods.is_empty());
}

#[test]
fn fabric_mods_are_read_even_with_raw_line_breaks() {
    let manifest = "{\"id\":\"a\",\"version\":\"1.0\",\"description\":\"two\nlines\",\
        \"environment\":\"client\",\"provides\":[\"old_a\"],\
        \"depends\":{\"b\":[\"1.x\",\">=3\"]},\"breaks\":{\"c\":\"<2\"}}";
    let folder = read(
        Loader::Fabric,
        &[("a.jar", jar(&[(fabric::PATH, manifest.as_bytes())]))],
    );
    let a = &folder.mods[0];
    assert_eq!((a.name.as_str(), a.side), ("a", Some(Side::Client)));
    assert_eq!(a.provides[0].as_str(), "old_a");
    let range = &a.dependencies[0].range;
    assert!(range.contains("1.9") && !range.contains("2.0") && range.contains("3.1"));
}

#[test]
fn jars_that_are_not_for_this_loader_are_told_apart() {
    let fabric = jar(&[(fabric::PATH, br#"{"id":"a","version":"1"}"#)]);
    let folder = read(
        Loader::NeoForge,
        &[
            ("fabric.jar", fabric),
            ("broken.jar", b"<html>404</html>".to_vec()),
            ("other.jar", jar(&[("readme.txt", b"hi")])),
            ("notes.txt", b"not a jar".to_vec()),
        ],
    );
    assert_eq!(folder.foreign[0].loaders, [Loader::Fabric]);
    assert_eq!(folder.foreign[0].ids[0].as_str(), "a");
    assert_eq!(folder.unreadable[0].file, "broken.jar");
    assert_eq!(folder.not_mods, ["other.jar"]);
}

#[test]
fn classes_are_traced_to_their_mod_even_from_a_bundled_library() {
    let library = jar(&[("com/lib/Api.class", b"")]);
    let outer = jar(&[
        (neoforge::PATH, b"[[mods]]\nmodId='outer'"),
        (
            "META-INF/jarjar/metadata.json",
            br#"{"jars":[{"path":"lib.jar"}]}"#,
        ),
        ("lib.jar", &library),
        ("com/outer/Main.class", b""),
    ]);
    let folder = TempDir::new().unwrap();
    fs::write(folder.path().join("outer.jar"), outer).unwrap();

    let wanted = [
        "com.outer.Main",
        "com.lib.Api",
        "com.lib.Gone",
        "com.other.X",
        "NoPackage",
    ];
    let wanted = wanted.map(str::to_owned).into();
    let holders = find_holders(folder.path(), &[Loader::NeoForge], &wanted).unwrap();

    let found = |class: &str| {
        holders
            .get(class)
            .map(|found| (found.holder.id.as_str(), found.has_class))
    };
    assert_eq!(found("com.outer.Main"), Some(("outer", true)));
    assert_eq!(found("com.lib.Api"), Some(("outer", true)));
    assert!(holders["com.lib.Api"].holder.source.is_bundled());
    assert_eq!(found("com.lib.Gone"), Some(("outer", false)));
    assert_eq!(holders.len(), 3);
}

#[test]
fn bundled_mods_are_unpacked_once_and_cleaned_up_after() {
    let manifest =
        |id: &str, more: &str| format!(r#"{{"schemaVersion":1,"id":"{id}","version":"1"{more}}}"#);
    let inner = jar(&[("fabric.mod.json", manifest("inner", "").as_bytes())]);
    // The name tries to get out of the folder.
    let path = "../../inner.jar";
    let jars = format!(r#","jars":[{{"file":"{path}"}}]"#);
    let outer = jar(&[
        ("fabric.mod.json", manifest("outer", &jars).as_bytes()),
        (path, &inner),
    ]);
    let folder = TempDir::new().unwrap();
    fs::write(folder.path().join("outer.jar"), outer).unwrap();
    let into = folder.path().join("own/mods");
    fs::create_dir_all(&into).unwrap();
    fs::write(into.join("gone-00000000.jar"), "").unwrap();

    let mods = || {
        read_folder(folder.path(), Loader::Fabric, None)
            .unwrap()
            .mods
    };
    let unpacked = unpack(folder.path(), mods(), &into).unwrap();
    let find = |id: &str| {
        let (_, jar) = unpacked
            .iter()
            .find(|(it, _)| it.id.as_str() == id)
            .unwrap();
        jar.clone()
    };
    assert_eq!(find("outer"), folder.path().join("outer.jar"));
    assert_eq!(find("inner").parent(), Some(into.as_path()));
    assert_eq!(fs::read(find("inner")).unwrap(), inner);
    assert_eq!(fs::read_dir(&into).unwrap().count(), 1);
    assert_eq!(unpack(folder.path(), mods(), &into).unwrap(), unpacked);
}

#[test]
fn the_loaders_that_mods_need_are_found() {
    let folder = TempDir::new().unwrap();
    let write = |name: &str, manifests: &[&str]| {
        let files: Vec<_> = manifests.iter().map(|&path| (path, &b"{}"[..])).collect();
        fs::write(folder.path().join(name), jar(&files)).unwrap();
    };
    assert_eq!(needed_loaders(folder.path()).unwrap(), []);
    // Made for both, so it says nothing.
    for name in ["a.jar", "b.jar"] {
        write(name, &["fabric.mod.json", "META-INF/neoforge.mods.toml"]);
    }
    assert_eq!(needed_loaders(folder.path()).unwrap(), []);
    write("c.jar", &["META-INF/neoforge.mods.toml"]);
    assert_eq!(needed_loaders(folder.path()).unwrap(), [Loader::NeoForge]);
    write("d.jar", &["fabric.mod.json"]);
    write("e.jar", &["fabric.mod.json"]);
    assert_eq!(
        needed_loaders(folder.path()).unwrap(),
        [Loader::Fabric, Loader::NeoForge]
    );
}

#[test]
fn mods_of_two_loaders_are_read_side_by_side() {
    let guest = |id: &str, more: &str| {
        let manifest = format!(r#"{{"id":"{id}","version":"1.0.0"{more}}}"#);
        manifest.into_bytes()
    };
    let inner = jar(&[(fabric::PATH, &guest("some-library", ""))]);
    let folder = TempDir::new().unwrap();
    let write = |name: &str, bytes: Vec<u8>| fs::write(folder.path().join(name), bytes).unwrap();
    write(
        "guest.jar",
        jar(&[
            (
                fabric::PATH,
                &guest(
                    "guest",
                    r#","depends":{"fabric-api":"*"},"jars":[{"file":"inner.jar"}]"#,
                ),
            ),
            ("inner.jar", &inner),
        ]),
    );
    write(
        "api.jar",
        neoforge(
            r#"
            [[mods]]
            modId = "fabric_api"
            [modproperties.fabric_api]
            "fabric:provides" = ["fabric-api-base"]
            "#,
        ),
    );
    // One made for both is the installed loader's.
    write(
        "both.jar",
        jar(&[
            (fabric::PATH, &guest("both", "")),
            (neoforge::PATH, b"[[mods]]\nmodId = \"both\""),
        ]),
    );

    let found = read_folder(folder.path(), Loader::NeoForge, Some(Loader::Fabric)).unwrap();
    assert!(found.foreign.is_empty());
    let mut mods: Vec<_> = found
        .mods
        .iter()
        .map(|each| (each.id.as_str(), each.loader))
        .collect();
    mods.sort_unstable();
    assert_eq!(
        mods,
        [
            ("both", Loader::NeoForge),
            ("fabric_api", Loader::NeoForge),
            ("guest", Loader::Fabric),
            ("some_library", Loader::Fabric),
        ]
    );
    let find = |id: &str| found.mods.iter().find(|each| each.id.as_str() == id);
    assert_eq!(
        find("guest").unwrap().dependencies[0].id.as_str(),
        "fabric_api"
    );
    assert_eq!(
        find("fabric_api").unwrap().provides,
        [ModId::new("fabric_api_base")]
    );
}

#[test]
fn pictures_are_found_where_the_manifest_says() {
    let folder = TempDir::new().unwrap();
    let pictures_of = |files: &[(&str, &[u8])]| {
        let path = folder.path().join("a.jar");
        fs::write(&path, jar(files)).unwrap();
        (icon(&path), logo(&path))
    };
    let neoforge = b"[[mods]]\nmodId = \"a\"\nlogoFile = \"a.png\"\niconFile = \"i.png\"";
    let found = pictures_of(&[(neoforge::PATH, neoforge), ("a.png", b"a"), ("i.png", b"i")]);
    assert_eq!(found, (Some(b"i".to_vec()), Some(b"a".to_vec())));
    let fabric = br#"{"icon": {"16": "s.png", "128": "./l.png"}}"#;
    let found = pictures_of(&[(fabric::PATH, fabric), ("s.png", b"s"), ("l.png", b"l")]);
    assert_eq!(found, (Some(b"l".to_vec()), None));
    let none = pictures_of(&[(neoforge::PATH, b"[[mods]]")]);
    assert_eq!(none, (None, None));
}

#[test]
fn jars_tell_players_of_their_mods() {
    let folder = TempDir::new().unwrap();
    let neoforge = br#"
        authors = "Ana"
        [[mods]]
        modId = "a"
        displayName = "Mod A"
        version = "2.0"
        description = " Adds things. "
        [[dependencies.a]]
        modId = "minecraft"
        versionRange = "[26.4,)"
    "#;
    let fabric = br#"{"schemaVersion": 1, "id": "b", "version": "1.0", "authors": ["Ana", {"name": "Bia"}]}"#;
    let files: [(&str, Vec<u8>); 3] = [
        // One that is turned off tells as much.
        ("a.jar.disabled", jar(&[(neoforge::PATH, neoforge)])),
        ("b.jar", jar(&[(fabric::PATH, fabric)])),
        ("c.jar", b"broken".to_vec()),
    ];
    let paths: Vec<_> = files
        .into_iter()
        .map(|(name, bytes)| {
            let path = folder.path().join(name);
            fs::write(&path, bytes).unwrap();
            path
        })
        .collect();
    let told = about(&paths);
    let [Some(a), Some(b), None] = &told[..] else {
        panic!("{told:?}");
    };
    assert_eq!((&*a.name, &*a.version, &*a.author), ("Mod A", "2.0", "Ana"));
    assert_eq!(
        (&*a.text, &a.loaders[..]),
        ("Adds things.", &[Loader::NeoForge][..])
    );
    assert!(a.minecraft.as_ref().unwrap().contains("26.4.1"));
    assert_eq!((&*b.name, &*b.author), ("b", "Ana, Bia"));
    assert_eq!(
        (&b.loaders[..], &b.minecraft),
        (&[Loader::Fabric][..], &None)
    );
}
