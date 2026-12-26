//! Compiles the part of kubers that runs inside the game, which has to be
//! Java, and packs it into the jar that the crate carries.

use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use zip::ZipWriter;
use zip::write::SimpleFileOptions;

/// Every Java can load this one, so that an old one can be told apart
/// instead of refusing to start the game.
const ENTRY: &str = "java/kubers/boost/Agent.java";

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=java");
    println!("cargo::rerun-if-env-changed=JAVA_HOME");

    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    let classes = out.join("classes");
    if classes.exists() {
        fs::remove_dir_all(&classes)?;
    }
    fs::create_dir_all(&classes)?;

    let mut sources = Vec::new();
    for file in fs::read_dir("java/kubers/boost")? {
        let path = file?.path();
        if path != Path::new(ENTRY) {
            sources.push(path);
        }
    }
    compile("8", &[ENTRY.into()], &classes)?;
    compile("24", &sources, &classes)?;
    pack(&classes.join("kubers/boost"), &out.join("boost.jar"))
}

fn compile(release: &str, sources: &[PathBuf], classes: &Path) -> Result<(), Box<dyn Error>> {
    let javac = std::env::var_os("JAVA_HOME")
        .map_or_else(|| "javac".into(), |home| Path::new(&home).join("bin/javac"));
    let status = Command::new(&javac)
        .args(["-Xlint:all,-options", "-Werror", "--release", release, "-d"])
        .arg(classes)
        .args(sources)
        .status()
        .map_err(|error| format!("building kubers needs a JDK, 24 or newer: {error}"))?;
    if !status.success() {
        return Err("javac failed; building kubers needs a JDK, 24 or newer".into());
    }
    Ok(())
}

fn pack(classes: &Path, jar: &Path) -> Result<(), Box<dyn Error>> {
    let mut jar = ZipWriter::new(File::create(jar)?);
    jar.start_file("META-INF/MANIFEST.MF", SimpleFileOptions::default())?;
    jar.write_all(b"Manifest-Version: 1.0\nPremain-Class: kubers.boost.Agent\n")?;
    for class in fs::read_dir(classes)? {
        let class = class?;
        let name = format!("kubers/boost/{}", class.file_name().to_string_lossy());
        jar.start_file(name, SimpleFileOptions::default())?;
        jar.write_all(&fs::read(class.path())?)?;
    }
    jar.finish()?;
    Ok(())
}
