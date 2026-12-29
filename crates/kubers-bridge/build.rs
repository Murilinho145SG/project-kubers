//! Compiles what runs inside the game, which has to be Java, and packs it into
//! the two jars that the crate carries: one that `NeoForge` finds its way of
//! loading in, and one that is a mod of its own.

use std::path::{Path, PathBuf};
use std::{env, fs};

use kubers_java::{
    Compiler, Jar, Result, classes_folder, files_in, files_under, game_outlines, shared_sources,
    vendored,
};

/// The classes that `NeoForge` is to have edit others.
const EDITORS: &str = "kubers.bridge.ClassTweaks\nkubers.bridge.GameEdits\nkubers.bridge.GuardedFields\nkubers.bridge.MixinRefit\nkubers.bridge.LostInjections\nkubers.bridge.MarkedSides\n";

fn main() -> Result<()> {
    println!("cargo::rerun-if-changed=java");
    println!("cargo::rerun-if-changed=neoforge.mods.toml");
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let tweaker = vendored("class-tweaker-0.3.0.jar");

    let classes = classes_folder(&out, "classes")?;
    let compiler = Compiler {
        release: "21",
        class_path: &[
            tweaker.clone(),
            vendored("asm-9.11.jar"),
            vendored("asm-tree-9.11.jar"),
            game_outlines(&out)?,
        ],
        strict: true,
    };
    let mut sources = files_under(Path::new("java"), "java")?;
    sources.extend(shared_sources()?);
    compiler.compile(&sources, &classes)?;

    let mut agent = Jar::create(&out.join("bridge.jar"))?;
    agent.add(
        "META-INF/MANIFEST.MF",
        b"Manifest-Version: 1.0\nPremain-Class: kubers.bridge.Agent\n",
    )?;
    agent.add_classes(
        &classes,
        &files_in(&classes.join("kubers/bridge"), "class")?,
    )?;
    agent.add_classes(&classes, &files_in(&classes.join("kubers/sides"), "class")?)?;
    agent.add_library(&tweaker)?;
    agent.add(
        "META-INF/services/net.neoforged.neoforgespi.transformation.ClassProcessor",
        EDITORS.as_bytes(),
    )?;
    agent.finish()?;

    let mut game_part = Jar::create(&out.join("kubers_bridge.jar"))?;
    game_part.add(
        "META-INF/neoforge.mods.toml",
        &fs::read("neoforge.mods.toml")?,
    )?;
    for package in [
        "kubers/bridge/game",
        "net/fabricmc/loader/impl/game/minecraft",
    ] {
        let ours = files_in(&classes.join(package), "class")?;
        game_part.add_classes(&classes, &ours)?;
    }
    game_part.finish()
}
