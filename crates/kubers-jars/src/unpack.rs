//! Takes bundled jars out of the ones around them, for the game to open.

use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::{fs, io};

use kubers_core::{Mod, Source};
use thiserror::Error;

use crate::archive::{Archive, JarError};

/// A bundled jar could not be taken out.
#[derive(Debug, Error)]
#[error("cannot unpack a mod from {file}: {reason}")]
pub struct UnpackError {
    file: String,
    reason: JarError,
}

/// Gives each mod with a jar on disk that holds it: its own in the mods
/// folder, or a copy in `into`, which is kept from one time to the next and
/// holds nothing else.
///
/// # Errors
///
/// Fails when a jar cannot be read, or the copy not be written.
pub fn unpack(
    folder: &Path,
    mods: Vec<Mod>,
    into: &Path,
) -> Result<Vec<(Mod, PathBuf)>, UnpackError> {
    let mut used = HashSet::new();
    let mut unpacked = Vec::new();
    for each in mods {
        let jar = if each.source.is_bundled() {
            let jar = take_out(folder, &each.source, into).map_err(|reason| UnpackError {
                file: each.source.file.clone(),
                reason,
            })?;
            used.extend(jar.file_name().map(OsString::from));
            jar
        } else {
            folder.join(&each.source.file)
        };
        unpacked.push((each, jar));
    }
    remove_others(into, &used);
    Ok(unpacked)
}

fn take_out(folder: &Path, source: &Source, into: &Path) -> Result<PathBuf, JarError> {
    let mut archive = Archive::open(&folder.join(&source.file))?;
    let (last, around) = source
        .inside
        .split_last()
        .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
    for path in around {
        archive = archive.open_inner(path)?;
    }
    let missing = || JarError::Entry {
        path: last.clone(),
        source: io::ErrorKind::NotFound.into(),
    };
    let checksum = archive.checksum(last)?.ok_or_else(missing)?;
    // Only the name: the jar has no say in which folder this ends up in.
    let name = Path::new(last).file_stem().unwrap_or_default();
    let copy = into.join(format!("{}-{checksum:08x}.jar", name.to_string_lossy()));
    if !copy.exists() {
        let bytes = archive.read(last)?.ok_or_else(missing)?;
        fs::create_dir_all(into)?;
        // Never leaves half a jar under the name that says it is whole.
        let unfinished = copy.with_extension("new");
        fs::write(&unfinished, bytes)?;
        fs::rename(unfinished, &copy)?;
    }
    Ok(copy)
}

/// Copies from mods that are gone only take up room, so one that stays
/// behind does no harm.
fn remove_others(folder: &Path, used: &HashSet<OsString>) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        if !used.contains(&entry.file_name()) {
            let _ = fs::remove_file(entry.path());
        }
    }
}
