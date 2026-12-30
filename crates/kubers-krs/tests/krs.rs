//! Builds a mod, prepares it the way the launcher does, and runs its program.

#![expect(clippy::unwrap_used, reason = "a test fails by panicking")]

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::slice;

use kubers_core::KrsUse;
use kubers_krs::{CreateError, KrsMods, PrepareError, Sdk, Starter, Workshop, build, create, find};
use serde_json::{Value as Json, json};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

const MANIFEST: &str = "id = \"lamps\"\nname = \"Lamps\"\nversion = \"1\"\n\
    [blocks.lamp]\nname = { en_us = \"Lamp\", pt_br = \"Luminaria\" }\nlight = 15\n\
    [items.wick]\nname = \"Wick\"\nstack = 16\nusable = true\n";
const TEXTURE: &str = "assets/lamps/textures/block/lamp.png";
const ITEM_TEXTURE: &str = "assets/lamps/textures/item/wick.png";

/// What a mod's program says of it when it is built, written with fewer brackets.
fn json(manifest: &str) -> String {
    let manifest: Json = toml::from_str(manifest).unwrap();
    manifest.to_string()
}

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

fn library() -> PathBuf {
    let library = Path::new(env!("CARGO_MANIFEST_DIR")).join("../kubers-mod");
    library.canonicalize().unwrap()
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
            ("mod.json", &json(MANIFEST)),
            ("mod.wasm", "\0asm"),
            (TEXTURE, "picture"),
            (ITEM_TEXTURE, "picture"),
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
    assert!(names.contains("assets/lamps/items/wick.json"));
    assert!(english.contains(r#""item.lamps.wick":"Wick""#));
    let about = text(jar, "krs/mod.json");
    let about: Json = serde_json::from_str(&about).unwrap();
    assert_eq!(about["items"][0]["stack"], 16);
    assert_eq!(about["items"][0]["usable"], true);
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
fn what_needs_no_program_comes_from_the_manifest() {
    let game = tempfile::tempdir().unwrap();
    let file = game.path().join("ovens.krs");
    let manifest = r####"
        id = "ovens"
        name = "Ovens"
        version = "1"

        [blocks.oven]
        name = "Oven"
        front = true
        light = 1
        looks.lit.light = 13
        looks.cold = {}
        tool = "pickaxe"
        tier = "iron"
        drops = [
            { item = "minecraft:brick", count = [1, 4] },
            { item = "pie", chance = 0.25 },
        ]

        [items.pie]
        name = "Pie"
        tooltip = { en_us = "Still hot", pt_br = "Ainda quente" }
        glint = true
        food = { hunger = 6, saturation = 7.5 }

        [[recipes]]
        makes = "oven"
        shape = ["###", "# #"]
        where = { "#" = "minecraft:brick" }

        [[recipes]]
        makes = "pie"
        count = 2
        from = ["minecraft:wheat", "#minecraft:eggs"]

        [[recipes]]
        makes = "pie"
        smelt = "minecraft:pumpkin"
        seconds = 5
        experience = 0.5

        [commands.bake]
        op = true
    "####;
    let picture = |name: &str| format!("assets/ovens/textures/block/{name}.png");
    let pictures = ["oven", "oven_front", "oven_lit_front", "oven_top"].map(picture);
    let manifest = json(manifest);
    let mut files = vec![("mod.json", &*manifest), ("mod.wasm", "\0asm")];
    files.extend(pictures.iter().map(|name| (name.as_str(), "picture")));
    files.push(("assets/ovens/textures/item/pie.png", "picture"));
    krs(&file, &files);
    let mods = prepare(game.path(), &[file]).unwrap();
    let json = |name: &str| -> Json { serde_json::from_str(&text(&mods.jars()[0], name)).unwrap() };

    let states = json("assets/ovens/blockstates/oven.json");
    let states = states["variants"].as_object().unwrap();
    assert_eq!(states.len(), 12);
    let east = &states["facing=east,look=lit"];
    assert_eq!(*east, json!({"model": "ovens:block/oven_lit", "y": 90}));
    let lit = json("assets/ovens/models/block/oven_lit.json");
    for (side, picture) in [
        ("north", "oven_lit_front"),
        ("up", "oven_top"),
        ("down", "oven_top"),
        ("east", "oven"),
    ] {
        assert_eq!(lit["textures"][side], format!("ovens:block/{picture}"));
    }

    let drops = json("data/ovens/loot_table/blocks/oven.json");
    assert_eq!(drops["pools"][0]["entries"][0]["name"], "minecraft:brick");
    assert_eq!(drops["pools"][1]["entries"][0]["name"], "ovens:pie");
    let tag = json!({"values": ["ovens:oven"]});
    for name in ["mineable/pickaxe", "needs_iron_tool"] {
        assert_eq!(json(&format!("data/minecraft/tags/block/{name}.json")), tag);
    }

    let shaped = json("data/ovens/recipe/oven_1.json");
    assert_eq!(shaped["key"], json!({"#": "minecraft:brick"}));
    let mixed = json("data/ovens/recipe/pie_1.json");
    assert_eq!(mixed["result"], json!({"id": "ovens:pie", "count": 2}));
    assert_eq!(mixed["ingredients"][1], "#minecraft:eggs");
    assert_eq!(json("data/ovens/recipe/pie_2.json")["cookingtime"], 100);

    let about = json("krs/mod.json");
    let looks = json!([{"id": "cold", "light": 1}, {"id": "lit", "light": 13}]);
    assert_eq!(about["blocks"][0]["looks"], looks);
    assert_eq!(about["items"][0]["food"]["hunger"], 6);
    assert_eq!(about["commands"], json!([{"id": "bake", "op": true}]));
    let texts = json("assets/ovens/lang/pt_br.json");
    assert_eq!(texts["item.ovens.pie.tooltip"], "Ainda quente");
}

#[test]
fn the_engine_is_told_what_blocks_hold_and_show() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("mills.krs");
    let manifest = r##"
        id = "mills"
        name = "Mills"
        version = "1"
        [items.flour]
        name = "Flour"
        [blocks.stone]
        name = "Stone"
        [blocks.mill]
        name = "Mill"
        energy = { holds = 500, gives = 5 }
        slots.a = { kind = "input", size = [2, 1], takes = ["flour", "#minecraft:coals"] }
        slots.b = { at = [8, 40], kind = "output" }
        tanks.c = { at = [100, 8], holds = 4000, takes = ["minecraft:water", "dough"] }
        screen.bars.done = { at = [60, 20] }
        screen.buttons.go = { at = [60, 50], name = "Go" }
        [materials.crust]
        damage = 3
        durability = 9
        [items.crust_sword]
        name = "Crust Sword"
        material = "crust"
        tool = "sword"
        [mobs.miller]
        name = "Miller"
        kind = "animal"
        body = "cow"
        size = 0.5
        food = "flour"
        [fluids.dough]
        name = "Dough"
        thick = true
        [screens.note]
        title = "Note"
        texts.line = { at = [8, 20] }
    "##;
    let picture = |name: &str| format!("assets/mills/textures/{name}.png");
    let pictures = [
        "block/stone",
        "block/mill",
        "block/dough",
        "item/flour",
        "item/crust_sword",
        "entity/miller",
        "item/dough_bucket",
    ]
    .map(picture);
    let manifest = json(manifest);
    let mut files = vec![("mod.json", &*manifest), ("mod.wasm", "\0asm")];
    files.extend(pictures.iter().map(|name| (name.as_str(), "picture")));
    krs(&file, &files);

    let mods = kubers_krs::for_engine(&[file]).unwrap();
    let [mill, stone] = &mods[0].blocks[..] else {
        panic!("{:?}", mods[0].blocks);
    };
    assert_eq!(stone.storage, None);
    let storage = mill.storage.as_ref().unwrap();
    let slots = storage.slots.iter();
    let slots: Vec<_> = slots.map(|it| (&*it.id, it.count, it.usage)).collect();
    assert_eq!(slots, [("a", 2, KrsUse::Input), ("b", 1, KrsUse::Output)]);
    let takes = storage.slots[0].takes.as_ref().unwrap();
    assert_eq!(*takes, ["mills:flour", "#minecraft:coals"]);
    assert_eq!(storage.tanks[0].holds, 4000);
    let takes = storage.tanks[0].takes.as_ref().unwrap();
    assert_eq!(*takes, ["minecraft:water", "mills:dough"]);
    let [dough] = &mods[0].fluids[..] else {
        panic!("{:?}", mods[0].fluids);
    };
    assert_eq!((&*dough.id, dough.is_thick), ("dough", true));
    let [miller] = &mods[0].mobs[..] else {
        panic!("{:?}", mods[0].mobs);
    };
    assert_eq!((miller.room, miller.is_monster), ([0.45, 0.7], false));
    assert_eq!(miller.food.as_deref(), Some("mills:flour"));
    assert_eq!(miller.sounds, "minecraft:cow");
    // Its bucket and the egg come behind the other items.
    let items = mods[0].items.iter().map(|it| (&*it.id, it.stack));
    let items: Vec<_> = items.collect();
    let last = [(&*dough.bucket, 1), (&*miller.egg, 64)];
    assert_eq!(
        items,
        [&[("crust_sword", 1), ("flour", 64)][..], &last].concat()
    );
    // As with one of the game that is made of diamond.
    let blow = mods[0].items[0].blow.unwrap();
    assert!((blow.damage - 7.0).abs() < 0.01 && (blow.pace - 1.6).abs() < 0.01);
    let energy = storage.energy.unwrap();
    assert_eq!((energy.holds, energy.takes, energy.gives), (500, 500, 5));
    let screen = storage.screen.as_ref().unwrap();
    assert!(screen.shows_inventory);
    assert_eq!((&*screen.bars[0], &*screen.buttons[0]), ("done", "go"));
    let [note] = &mods[0].screens[..] else {
        panic!("{:?}", mods[0].screens);
    };
    assert_eq!((&*note.id, &*note.texts[0]), ("note", "line"));
    assert!(!note.shows_inventory);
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
    let item_picture = (ITEM_TEXTURE, "picture");
    let manifest = &json(MANIFEST);
    let why_not = attempt(&[program, ("mod.toml", "of before")]);
    assert!(why_not.contains("older kubers"), "{why_not}");
    let why_not = attempt(&[
        ("mod.json", r#"{"id": "lamps", "name": "", "version": 1}"#),
        program,
    ]);
    assert!(why_not.contains("version: "), "{why_not}");
    let why_not = attempt(&[("mod.json", manifest), program]);
    assert!(why_not.contains(TEXTURE), "{why_not}");
    let why_not = attempt(&[("mod.json", manifest), program, picture]);
    assert!(why_not.contains(ITEM_TEXTURE), "{why_not}");
    let why_not = attempt(&[("mod.json", manifest), ("mod.wasm", "MZ"), picture]);
    assert!(why_not.contains("WebAssembly"), "{why_not}");
    fs::write(&file, "no zip").unwrap();
    let error = prepare(game.path(), slice::from_ref(&file)).unwrap_err();
    assert!(why(&error).contains("damaged"), "{}", why(&error));

    krs(
        &file,
        &[("mod.json", manifest), program, picture, item_picture],
    );
    let copy = game.path().join("copy.krs");
    fs::copy(&file, &copy).unwrap();
    let error = prepare(game.path(), &[copy, file.clone()]).unwrap_err();
    let why_not = why(&error);
    assert!(why_not.contains("copy.krs and lamps.krs"), "{why_not}");

    let create = game.path().join("own.krs");
    let manifest = "id = \"create\"\nname = \"Mine\"\nversion = \"1\"";
    krs(&create, &[("mod.json", &json(manifest)), program]);
    let error = prepare(game.path(), &[create]).unwrap_err().to_string();
    assert!(error.contains("create.jar and own.krs"), "{error}");
}

#[test]
fn what_is_wrong_with_a_start_function_is_said() {
    let game = tempfile::tempdir().unwrap();
    let folder = game.path().join("trial");
    create(&folder, &Starter::ALL[0], Sdk::Folder(&library())).unwrap();
    let attempt = |program: &str| {
        let program = format!("use kubers_mod::prelude::*;\n{program}");
        fs::write(folder.join("src/lib.rs"), program).unwrap();
        why(&build(&folder).unwrap_err())
    };
    let started = |does: &str| {
        attempt(&format!(
            "#[item]\nstruct Bolt;\n#[kubers_mod::main]\nfn start(game: &mut Registry) {{ {does} }}"
        ))
    };
    for (does, why_not) in [
        ("panic!(\"no {}\", 1 + 1)", "no 2 (src/lib.rs:5)"),
        (
            "game.remove_recipe(\"a:b\"); kubers_mod::announce(\"hi\")",
            "only says what",
        ),
        ("loop { game.remove_recipe(\"a:b\"); }", "start function"),
        (
            "game.recipe(items::STICK, shapeless![Bolt])",
            "\"bolt\", which the start function",
        ),
    ] {
        let said = started(does);
        assert!(said.contains(why_not), "{said}");
    }
    let said = attempt("pub fn start(_: &mut Registry) {}");
    assert!(said.contains("#[kubers_mod::main]"), "{said}");
}

#[test]
fn a_mod_being_worked_on_gets_to_the_game() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let game = tempfile::tempdir().unwrap();
    let folder = game.path().join("trial");
    fs::create_dir_all(folder.join("src")).unwrap();
    let cargo = fs::read_to_string(here.join("tests/mod/Cargo.toml")).unwrap();
    let library = library();
    let cargo = cargo.replace("../../../kubers-mod", library.to_str().unwrap());
    fs::write(folder.join("Cargo.toml"), cargo).unwrap();
    // One without blocks, which need pictures.
    let program = "#[kubers_mod::main]\nfn start(_: &mut kubers_mod::Registry) {}\n";
    fs::write(folder.join("src/lib.rs"), program).unwrap();
    fs::create_dir_all(folder.join("assets/tryout")).unwrap();
    let texts = folder.join("assets/tryout/texts.json");
    fs::write(&texts, "old").unwrap();

    // The version that is there goes by another name.
    let mods = game.path().join("mods");
    fs::create_dir(&mods).unwrap();
    let there = mods.join("first.krs");
    let manifest = json("id = \"tryout\"\nname = \"Tryout\"\nversion = \"2\"");
    krs(&there, &[("mod.json", &manifest), ("mod.wasm", "\0asm")]);

    let mut workshop = Workshop::new(folder.clone(), mods, &game.path().join(".kubers"));
    assert_eq!(workshop.update().unwrap(), there);
    let offered = game.path().join(".kubers/krs/reload/tryout");
    let signal = game.path().join(".kubers/krs/reload/changed.txt");
    let first = fs::read_to_string(&signal).unwrap();
    let program = fs::read(offered.join("krs/mod.wasm")).unwrap();
    assert!(program.starts_with(b"\0asm"));
    assert!(offered.join("assets/tryout/texts.json").exists());

    let waiting = std::thread::spawn(move || {
        workshop.wait_for_change();
        workshop
    });
    fs::remove_file(&texts).unwrap();
    let mut workshop = waiting.join().unwrap();
    workshop.update().unwrap();
    assert!(!offered.join("assets/tryout/texts.json").exists());
    assert_ne!(fs::read_to_string(&signal).unwrap(), first);

    // A mistake changes nothing for the game.
    fs::write(folder.join("src/lib.rs"), "mistake").unwrap();
    let last = fs::read_to_string(&signal).unwrap();
    workshop.update().unwrap_err();
    assert_eq!(fs::read_to_string(&signal).unwrap(), last);

    // Opening the game starts from the mods folder.
    prepare(game.path(), &[there]).unwrap();
    assert!(!offered.exists());
}

/// Runs a mod's own tests and builds it. With one `target`, what all mods are made
/// with is compiled once.
fn try_mod(place: &Path, target: &Path) -> PathBuf {
    let tested = Command::new("cargo")
        .args(["test", "--quiet"])
        .current_dir(place)
        .env("RUSTFLAGS", "-D warnings")
        .env("CARGO_TARGET_DIR", target)
        .output()
        .unwrap();
    assert!(tested.status.success(), "{}: {tested:?}", place.display());
    build(place).unwrap()
}

#[test]
fn every_starter_works_as_it_is() {
    let folder = tempfile::tempdir().unwrap();
    let library = library();
    let sdk = Sdk::Folder(&library);
    let mut built = Vec::new();
    for starter in Starter::ALL {
        let name = starter.name();
        let place = folder.path().join(format!("my_{name}"));
        create(&place, starter, sdk).unwrap();
        built.push(try_mod(&place, &folder.path().join("target")));
    }

    // So does the first mod that the guide makes, out of the simplest.
    let place = folder.path().join("my_gifts");
    create(&place, &Starter::ALL[0], sdk).unwrap();
    let guide = include_str!("../../../docs/making-mods.md");
    let (_, steps) = guide.split_once("## Your first mod\n").unwrap();
    let shown = |start: &str| {
        steps
            .split_once(start)
            .unwrap()
            .1
            .split_once("```")
            .unwrap()
            .0
    };
    fs::write(place.join("src/lib.rs"), shown("```rust,ignore\n")).unwrap();
    let pictures = place.join("assets/my_gifts/textures/block");
    fs::copy(pictures.join("lamp.png"), pictures.join("gift.png")).unwrap();
    let gifts = try_mod(&place, &folder.path().join("target"));
    assert_eq!(gifts.file_name().unwrap(), "my_gifts-0.1.0.krs");
    built.push(gifts);

    // All of them at once, too.
    prepare(folder.path(), &built).unwrap();
}

#[test]
fn a_new_mod_takes_the_place_of_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let sdk = Sdk::Repository("https://example.com/kubers");
    let starter = &Starter::ALL[0];
    let place = folder.path().join("big_lamps");
    create(&place, starter, sdk).unwrap();
    let cargo = fs::read_to_string(place.join("Cargo.toml")).unwrap();
    assert!(cargo.contains("git = \"https://example.com/kubers\""));
    assert!(cargo.contains("name = \"big_lamps\"") && cargo.contains(starter.about()));

    let again = create(&place, starter, sdk).unwrap_err();
    assert!(matches!(again, CreateError::Exists(_)), "{again}");
    let error = create(&folder.path().join("Big-Lamps"), starter, sdk).unwrap_err();
    assert!(error.to_string().contains("\"Big-Lamps\""), "{error}");
    assert!(!folder.path().join("Big-Lamps").exists());
}
