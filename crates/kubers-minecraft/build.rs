//! Compiles what asks the game for facts that its own reports leave out, which
//! has to be Java.

use std::env;
use std::path::PathBuf;

use kubers_java::{Compiler, Jar, Result, classes_folder, files_under, game_outlines};

fn main() -> Result<()> {
    println!("cargo::rerun-if-changed=java");
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let classes = classes_folder(&out, "classes")?;
    let compiler = Compiler {
        // What the game itself needs since 26.1 is newer still.
        release: "21",
        class_path: &[game_outlines(&out)?],
        strict: true,
    };
    compiler.compile(&files_under("java".as_ref(), "java")?, &classes)?;
    let mut jar = Jar::create(&out.join("facts.jar"))?;
    jar.add_classes(&classes, &files_under(&classes, "class")?)?;
    jar.finish()
}
