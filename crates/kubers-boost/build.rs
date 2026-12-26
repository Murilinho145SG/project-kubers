//! Compiles the part of kubers that runs inside the game, which has to be
//! Java, and packs it into the jar that the crate carries.

use std::env;
use std::error::Error;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

/// Every Java can load this one, so that an old one can be told apart
/// instead of refusing to start the game.
const ENTRY: &str = "java/kubers/boost/Agent.java";

const ASM: &str = "vendor/asm-9.11.jar";

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=java");
    println!("cargo::rerun-if-changed={ASM}");
    println!("cargo::rerun-if-env-changed=JAVA_HOME");

    let out = PathBuf::from(env::var("OUT_DIR")?);
    let classes = out.join("classes");
    if classes.exists() {
        fs::remove_dir_all(&classes)?;
    }
    fs::create_dir_all(&classes)?;

    let mut shared = files("java/kubers/boost", "java")?;
    shared.retain(|path| path != Path::new(ENTRY));
    compile("8", &[ENTRY.into()], &classes)?;
    compile("21", &shared, &classes)?;
    compile("21", &files("java/kubers/boost/edit", "java")?, &classes)?;

    let editor = out.join("editor.jar");
    let mut jar = ZipWriter::new(File::create(&editor)?);
    add_classes(&mut jar, &classes, "kubers/boost/edit")?;
    let mut asm = ZipArchive::new(File::open(ASM)?)?;
    for index in 0..asm.len() {
        let file = asm.by_index_raw(index)?;
        // Its module declaration means nothing outside a jar of its own.
        if file.name()?.starts_with("org/") && !file.is_dir() {
            jar.raw_copy_file(file)?;
        }
    }
    jar.finish()?;

    let mut jar = ZipWriter::new(File::create(out.join("boost.jar"))?);
    add(
        &mut jar,
        "META-INF/MANIFEST.MF",
        b"Manifest-Version: 1.0\nPremain-Class: kubers.boost.Agent\nCan-Retransform-Classes: true\n",
    )?;
    add_classes(&mut jar, &classes, "kubers/boost")?;
    add(&mut jar, "editor.jar", &fs::read(editor)?)?;
    jar.finish()?;
    Ok(())
}

fn compile(release: &str, sources: &[PathBuf], classes: &Path) -> Result<(), Box<dyn Error>> {
    let javac = env::var_os("JAVA_HOME")
        .map_or_else(|| "javac".into(), |home| Path::new(&home).join("bin/javac"));
    let status = Command::new(&javac)
        .args(["-Xlint:all,-options", "-Werror", "--release", release, "-d"])
        .arg(classes)
        .arg("-cp")
        .arg(env::join_paths([classes, Path::new(ASM)])?)
        .args(sources)
        .status()
        .map_err(|error| format!("building kubers needs a JDK, 21 or newer: {error}"))?;
    if !status.success() {
        return Err("javac failed; building kubers needs a JDK, 21 or newer".into());
    }
    Ok(())
}

/// The files right inside a folder, not those further down.
fn files(folder: impl AsRef<Path>, extension: &str) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for file in fs::read_dir(folder)? {
        let path = file?.path();
        if path.extension().is_some_and(|found| found == extension) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

fn add(jar: &mut ZipWriter<File>, name: &str, bytes: &[u8]) -> Result<(), Box<dyn Error>> {
    jar.start_file(name, SimpleFileOptions::default())?;
    jar.write_all(bytes)?;
    Ok(())
}

fn add_classes(
    jar: &mut ZipWriter<File>,
    classes: &Path,
    package: &str,
) -> Result<(), Box<dyn Error>> {
    for class in files(classes.join(package), "class")? {
        let name = class.file_name().unwrap_or_default().to_string_lossy();
        add(jar, &format!("{package}/{name}"), &fs::read(&class)?)?;
    }
    Ok(())
}
