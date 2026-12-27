//! Makes a `.krs` file out of a mod's folder.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{fs, io};

use serde_json::Value as Json;
use thiserror::Error;

use crate::manifest;
use crate::package::{FOLDERS, Package, PackageError};

/// The kind of machine that mods are compiled for, which is none in
/// particular.
const TARGET: &str = "wasm32-unknown-unknown";

/// A mod could not be built.
#[derive(Debug, Error)]
pub enum BuildError {
    /// One of the mod's files could not be read.
    #[error("cannot read {}", path.display())]
    Read {
        /// The file.
        path: PathBuf,
        /// What went wrong.
        source: io::Error,
    },
    /// Rust is not installed.
    #[error("cannot run cargo, which comes with Rust")]
    Cargo(#[source] io::Error),
    /// The mod does not compile. Cargo has said why.
    #[error(
        "the mod does not compile; if Rust lacks {TARGET}, \
         `rustup target add {TARGET}` gets it"
    )]
    Compile,
    /// What came out is no program for the game to run.
    #[error("the mod is no library of the kind \"cdylib\", which its Cargo.toml has to say")]
    NotALibrary,
    /// What the mod is made of does not fit together.
    #[error("the mod cannot be packed")]
    Package(#[from] PackageError),
}

/// Compiles the mod in a folder and packs it, giving the file made.
///
/// # Errors
///
/// Fails when the mod does not compile, or lacks something.
pub fn build(folder: &Path) -> Result<PathBuf, BuildError> {
    let text = read(&folder.join(manifest::PATH))?;
    let text = String::from_utf8_lossy(&text).into_owned();
    // Before compiling, which takes longer to say what is wrong.
    manifest::parse(&text).map_err(PackageError::Manifest)?;

    let program = compile(folder)?;
    let mut files = BTreeMap::new();
    for name in FOLDERS {
        if folder.join(name).is_dir() {
            gather(folder, name, &mut files)?;
        }
    }
    let package = Package::new(text, read(&program)?, files)?;
    let about = &package.manifest;
    // Beside what Cargo makes.
    let target = program
        .ancestors()
        .find(|parent| parent.ends_with(TARGET))
        .and_then(Path::parent)
        .unwrap_or(folder);
    let packed = target.join(format!("{}-{}.krs", about.id, about.version));
    package.write(&packed)?;
    Ok(packed)
}

/// Compiles the mod, giving its program.
fn compile(folder: &Path) -> Result<PathBuf, BuildError> {
    let output = Command::new("cargo")
        .args(["build", "--release", "--target", TARGET])
        .arg("--message-format=json-render-diagnostics")
        .current_dir(folder)
        .stderr(Stdio::inherit())
        .output()
        .map_err(BuildError::Cargo)?;
    if !output.status.success() {
        return Err(BuildError::Compile);
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<Json>(line).ok())
        .filter_map(|message| message.get("filenames")?.as_array().cloned())
        .flatten()
        .filter_map(|file| file.as_str().map(PathBuf::from))
        // The mod itself comes after what it depends on.
        .rfind(|file| {
            file.extension()
                .is_some_and(|extension| extension == "wasm")
        })
        .ok_or(BuildError::NotALibrary)
}

/// Adds the files in a folder by their paths, which have `/` everywhere.
fn gather(
    root: &Path,
    folder: &str,
    files: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), BuildError> {
    let path = root.join(folder);
    let failed = |source| BuildError::Read {
        path: path.clone(),
        source,
    };
    for entry in fs::read_dir(&path).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let name = format!("{folder}/{}", entry.file_name().to_string_lossy());
        if entry.path().is_dir() {
            gather(root, &name, files)?;
        } else {
            files.insert(name, read(&entry.path())?);
        }
    }
    Ok(())
}

fn read(path: &Path) -> Result<Vec<u8>, BuildError> {
    fs::read(path).map_err(|source| BuildError::Read {
        path: path.to_owned(),
        source,
    })
}
