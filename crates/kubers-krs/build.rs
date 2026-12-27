//! Compiles what runs the mods inside the game, which has to be Java, and packs
//! it into the jar that the crate carries.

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
    for path in ["java", "lang", "neoforge.mods.toml"] {
        println!("cargo::rerun-if-changed={path}");
    }
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let chicory = CHICORY.map(vendored);
    // The game brings the first two.
    let mut class_path = vec![
        vendored("gson-2.14.0.jar"),
        vendored("log4j-api-2.26.0.jar"),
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
    jar.add_classes(&classes, &files_under(&classes, "class")?)?;
    for file in files_in(Path::new("lang"), "json")? {
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        jar.add(&format!("assets/kubers_krs/lang/{name}"), &fs::read(&file)?)?;
    }
    // Its ASM is not added: NeoForge has the same.
    for library in &chicory {
        jar.add_library(library)?;
    }
    jar.finish()
}
