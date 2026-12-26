//! Compiles the part of kubers that runs inside the game, which has to be
//! Java, and packs it into the jar that the crate carries.

use std::path::{Path, PathBuf};
use std::{env, fs};

use kubers_java::{Compiler, Jar, Result, classes_folder, files_in, vendored};

/// Every Java can load this one, so that an old one can be told apart
/// instead of refusing to start the game.
const ENTRY: &str = "java/kubers/boost/Agent.java";

fn main() -> Result<()> {
    println!("cargo::rerun-if-changed=java");
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let classes = classes_folder(&out, "classes")?;
    let asm = vendored("asm-9.11.jar");

    let mut shared = files_in(Path::new("java/kubers/boost"), "java")?;
    shared.retain(|path| path != Path::new(ENTRY));
    let edits = files_in(Path::new("java/kubers/boost/edit"), "java")?;
    let libraries = [asm.clone()];
    for (release, sources) in [("8", vec![ENTRY.into()]), ("21", shared), ("21", edits)] {
        let compiler = Compiler {
            release,
            class_path: &libraries,
            strict: true,
        };
        compiler.compile(&sources, &classes)?;
    }

    let editor = out.join("editor.jar");
    let mut jar = Jar::create(&editor)?;
    jar.add_classes(
        &classes,
        &files_in(&classes.join("kubers/boost/edit"), "class")?,
    )?;
    jar.add_library(&asm)?;
    jar.finish()?;

    let mut jar = Jar::create(&out.join("boost.jar"))?;
    jar.add(
        "META-INF/MANIFEST.MF",
        b"Manifest-Version: 1.0\nPremain-Class: kubers.boost.Agent\nCan-Retransform-Classes: true\n",
    )?;
    jar.add_classes(&classes, &files_in(&classes.join("kubers/boost"), "class")?)?;
    jar.add("editor.jar", &fs::read(editor)?)?;
    jar.finish()
}
