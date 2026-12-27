//! Compiles what runs the mods inside the game, which has to be Java, and packs
//! it into the two jars that the crate carries: the mod that runs the others, and
//! what puts their hooks into the game's methods.

use std::path::{Path, PathBuf};
use std::{env, fs};

use kubers_java::{
    Compiler, Jar, Result, classes_folder, files_in, files_under, game_outlines, vendored,
};

/// The parts of Chicory, the WebAssembly machine.
const CHICORY: [&str; 4] = [
    "chicory-compiler-1.7.5.jar",
    "chicory-log-1.7.5.jar",
    "chicory-runtime-1.7.5.jar",
    "chicory-wasm-1.7.5.jar",
];

fn main() -> Result<()> {
    for path in [
        "java",
        "lang",
        "neoforge.mods.toml",
        "accesstransformer.cfg",
    ] {
        println!("cargo::rerun-if-changed={path}");
    }
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let chicory = CHICORY.map(vendored);
    // The game brings the first two.
    let mut class_path = vec![
        vendored("gson-2.14.0.jar"),
        vendored("log4j-api-2.26.0.jar"),
        vendored("asm-9.11.jar"),
        vendored("asm-tree-9.11.jar"),
        game_outlines(&out)?,
    ];
    class_path.extend(chicory.clone());

    let classes = classes_folder(&out, "classes")?;
    let compiler = Compiler {
        release: "21",
        class_path: &class_path,
        strict: true,
    };
    compiler.compile(&files_under(Path::new("java"), "java")?, &classes)?;

    let mut jar = Jar::create(&out.join("kubers_krs.jar"))?;
    jar.add(
        "META-INF/neoforge.mods.toml",
        &fs::read("neoforge.mods.toml")?,
    )?;
    // Has the game let go of what the mods' changes are written to.
    jar.add(
        "META-INF/accesstransformer.cfg",
        &fs::read("accesstransformer.cfg")?,
    )?;
    let hooks = classes.join("kubers/krs/hooks");
    let (hooks, ours): (Vec<_>, Vec<_>) = files_under(&classes, "class")?
        .into_iter()
        .partition(|class| class.starts_with(&hooks));
    jar.add_classes(&classes, &ours)?;
    for file in files_in(Path::new("lang"), "json")? {
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        jar.add(&format!("assets/kubers_krs/lang/{name}"), &fs::read(&file)?)?;
    }
    // Its ASM is not added: NeoForge has the same.
    for library in &chicory {
        jar.add_library(library)?;
    }
    jar.finish()?;

    // Apart, for NeoForge edits classes before there is any mod.
    let mut agent = Jar::create(&out.join("hooks.jar"))?;
    agent.add(
        "META-INF/MANIFEST.MF",
        b"Manifest-Version: 1.0\nPremain-Class: kubers.krs.hooks.Agent\n",
    )?;
    agent.add(
        "META-INF/services/net.neoforged.neoforgespi.transformation.ClassProcessor",
        b"kubers.krs.hooks.HookEdits\n",
    )?;
    agent.add_classes(&classes, &hooks)?;
    agent.finish()
}
