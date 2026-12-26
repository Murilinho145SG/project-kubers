//! Compiles what installs and starts NeoForge, which has to be Java, and
//! packs it into the jar that the crate carries.

use std::path::{Path, PathBuf};
use std::{env, fs};

use kubers_java::{Compiler, Jar, Result, classes_folder, files_in, files_under, vendored};

fn main() -> Result<()> {
    println!("cargo::rerun-if-changed=java");
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let classes = classes_folder(&out, "classes")?;
    let compiler = Compiler {
        release: "21",
        // The game brings it.
        class_path: &[vendored("gson-2.14.0.jar")],
        strict: true,
    };
    compiler.compile(&files_under(Path::new("java"), "java")?, &classes)?;

    let mut jar = Jar::create(&out.join("neoforge.jar"))?;
    jar.add(
        "META-INF/MANIFEST.MF",
        b"Manifest-Version: 1.0\nPremain-Class: kubers.neoforge.Agent\n",
    )?;
    let ours = files_in(&classes.join("kubers/neoforge"), "class")?;
    jar.add_classes(&classes, &ours)?;
    // Not under its own name: Java must never find it by itself.
    let main = fs::read(classes.join("net/minecraft/client/main/Main.class"))?;
    jar.add("kubers/neoforge/client-main", &main)?;
    jar.finish()
}
