//! Compiles what installs and starts NeoForge, which has to be Java, and
//! packs it into the jar that the crate carries.

use std::path::{Path, PathBuf};
use std::{env, fs};

use kubers_java::{
    Compiler, Jar, Result, classes_folder, files_in, files_under, game_outlines, vendored,
};

fn main() -> Result<()> {
    println!("cargo::rerun-if-changed=java");
    println!("cargo::rerun-if-changed=locator");
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let classes = classes_folder(&out, "classes")?;
    let compiler = Compiler {
        release: "21",
        // The game brings the first, NeoForge the others.
        class_path: &["gson-2.14.0.jar", "asm-9.11.jar", "asm-tree-9.11.jar"].map(vendored),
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
    for (side, main) in [("client", "client/main"), ("server", "server")] {
        let main = fs::read(classes.join(format!("net/minecraft/{main}/Main.class")))?;
        jar.add(&format!("kubers/neoforge/{side}-main"), &main)?;
    }
    jar.finish()?;

    // Apart, for it only fits versions of NeoForge that it has been tried with.
    let locator = classes_folder(&out, "locator")?;
    let compiler = Compiler {
        release: "21",
        class_path: &[classes, game_outlines(&out)?],
        strict: true,
    };
    compiler.compile(&files_under(Path::new("locator"), "java")?, &locator)?;
    let mut jar = Jar::create(&out.join("locator.jar"))?;
    jar.add_classes(&locator, &files_under(&locator, "class")?)?;
    jar.add(
        "META-INF/services/net.neoforged.neoforgespi.locating.IModFileCandidateLocator",
        b"kubers.neoforge.locator.ExtraMods\n",
    )?;
    jar.finish()
}
