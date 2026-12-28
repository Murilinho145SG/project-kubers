//! Compiles the part that runs inside the game, which has to be Java: the way
//! in, and what edits the game, apart because it brings an ASM of its own.

use std::env;
use std::path::{Path, PathBuf};

use kubers_java::{Compiler, Jar, Result, classes_folder, files_in, vendored};

fn main() -> Result<()> {
    println!("cargo::rerun-if-changed=java");
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let classes = classes_folder(&out, "classes")?;
    let asm = vendored("asm-9.11.jar");
    let libraries = [asm.clone()];
    // Every Java can load the way in, so that an old one can be told apart
    // instead of refusing to start the game.
    for (release, folder) in [("8", "java/kubers/skins"), ("17", "java/kubers/skins/edit")] {
        let compiler = Compiler {
            release,
            class_path: &libraries,
            strict: true,
        };
        compiler.compile(&files_in(Path::new(folder), "java")?, &classes)?;
    }

    let mut jar = Jar::create(&out.join("editor.jar"))?;
    jar.add_classes(
        &classes,
        &files_in(&classes.join("kubers/skins/edit"), "class")?,
    )?;
    jar.add_library(&asm)?;
    jar.finish()?;

    let mut jar = Jar::create(&out.join("agent.jar"))?;
    jar.add(
        "META-INF/MANIFEST.MF",
        b"Manifest-Version: 1.0\nPremain-Class: kubers.skins.Agent\n",
    )?;
    jar.add_classes(&classes, &files_in(&classes.join("kubers/skins"), "class")?)?;
    jar.finish()
}
