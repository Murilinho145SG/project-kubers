//! The Java that Mojang publishes for each version of the game.

use std::collections::HashMap;
use std::env::consts::{ARCH, OS};
use std::path::{Path, PathBuf};
use std::{fs, io};

use kubers_net::{Download, Net, Progress};
use serde::Deserialize;

use crate::MinecraftError;
use crate::version::File;

const ALL: &str = "https://launchermeta.mojang.com/v1/products/java-runtime/\
                   2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";
/// Written once all of a Java is there.
const DONE: &str = ".kubers-done";

type All = HashMap<String, HashMap<String, Vec<Runtime>>>;

#[derive(Deserialize)]
struct Runtime {
    manifest: File,
}

#[derive(Deserialize)]
struct Files {
    files: HashMap<String, Entry>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Entry {
    Directory,
    Link {
        target: String,
    },
    File {
        downloads: Raw,
        #[serde(default)]
        executable: bool,
    },
}

#[derive(Deserialize)]
struct Raw {
    raw: File,
}

/// Mojang's name for this computer, if it has Java for it.
fn platform() -> Option<&'static str> {
    Some(match (OS, ARCH) {
        ("linux", "x86_64") => "linux",
        ("linux", "x86") => "linux-i386",
        ("macos", "x86_64") => "mac-os",
        ("macos", "aarch64") => "mac-os-arm64",
        ("windows", "x86_64") => "windows-x64",
        ("windows", "x86") => "windows-x86",
        ("windows", "aarch64") => "windows-arm64",
        _ => return None,
    })
}

/// Gets a Java ready and gives its program.
pub(crate) fn prepare(
    net: &Net,
    folder: &Path,
    component: &str,
    progress: &Progress,
) -> Result<PathBuf, MinecraftError> {
    let home = folder.join(component);
    let program = home.join(match OS {
        "macos" => "jre.bundle/Contents/Home/bin/java",
        "windows" => "bin/java.exe",
        _ => "bin/java",
    });
    if home.join(DONE).is_file() {
        return Ok(program);
    }
    let none = || MinecraftError::NoJava(component.to_owned());
    let platform = platform().ok_or_else(none)?;
    let all: All = net.json(ALL, &[])?;
    let runtime = all
        .get(platform)
        .and_then(|all| all.get(component)?.first());
    let files: Files = net.json(&runtime.ok_or_else(none)?.manifest.url, &[])?;

    let mut downloads = Vec::new();
    let mut executables = Vec::new();
    let mut links = Vec::new();
    for (name, entry) in files.files {
        // It must not lead out of the folder, whoever wrote it.
        let path = crate::inside(&home, &name)?;
        match entry {
            Entry::Directory => fs::create_dir_all(&path).map_err(MinecraftError::file(&path))?,
            Entry::Link { target } => links.push((path, target)),
            Entry::File {
                downloads: Raw { raw },
                executable,
            } => {
                if executable {
                    executables.push(path.clone());
                }
                downloads.push(Download {
                    url: raw.url,
                    path,
                    sha1: Some(raw.sha1),
                    size: Some(raw.size),
                });
            }
        }
    }
    net.fetch(downloads, progress)?;
    for path in executables {
        allow_to_run(&path).map_err(MinecraftError::file(&path))?;
    }
    for (path, target) in links {
        link(&target, &path).map_err(MinecraftError::file(&path))?;
    }
    let done = home.join(DONE);
    fs::write(&done, "").map_err(MinecraftError::file(&done))?;
    Ok(program)
}

#[cfg(unix)]
fn allow_to_run(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
#[expect(clippy::unnecessary_wraps, reason = "it can fail on other systems")]
fn allow_to_run(_: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(unix)]
fn link(target: &str, path: &Path) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    match std::os::unix::fs::symlink(target, path) {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        result => result,
    }
}

/// Mojang has links only in the Java for other systems.
#[cfg(not(unix))]
#[expect(clippy::unnecessary_wraps, reason = "it can fail on other systems")]
fn link(_: &str, _: &Path) -> io::Result<()> {
    Ok(())
}
