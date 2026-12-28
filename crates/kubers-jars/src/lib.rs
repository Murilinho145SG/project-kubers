//! Reads a mods folder: opens every jar, the ones bundled inside included,
//! and turns the manifests in them into [`Mod`]s. Also finds which mod
//! holds a class.

mod about;
mod archive;
mod classes;
mod fabric;
mod manifest;
mod neoforge;
mod unpack;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::{fs, io, thread};

use kubers_core::{ForeignJar, Loader, Mod, ModFolder, ModId, Source, UnreadableJar};
use thiserror::Error;

use crate::archive::{Archive, JarError};
use crate::manifest::JarManifest;

/// The mods folder itself could not be read.
#[derive(Debug, Error)]
#[error("cannot read the mods folder {}", path.display())]
pub struct ReadFolderError {
    path: PathBuf,
    source: io::Error,
}

/// What a loader's manifest says, before anything is made of it.
#[derive(Debug, Default)]
struct Declared {
    mods: Vec<Mod>,
    /// Paths of the jars bundled inside this one.
    bundled: Vec<String>,
    /// A language the mods are written in that the loader does not bring.
    language: Option<String>,
}

/// What one jar of the folder holds, bundled jars included.
#[derive(Debug, Default)]
struct JarContents {
    declared: Vec<Declared>,
    /// Whether it teaches the loader a language, such as Kotlin.
    brings_language: bool,
}

#[derive(Debug)]
enum Jar {
    Mods(JarContents),
    Foreign(ForeignJar),
    NotAMod(String),
    Unreadable(UnreadableJar),
}

pub use about::{About, about, icon, logo};
pub use classes::find_holders;
pub use unpack::{UnpackError, unpack};

/// Finds the loaders that a folder's mods are made for, the one that most
/// need first, going only by the mods that leave no choice.
///
/// # Errors
///
/// Fails when the folder itself cannot be listed.
pub fn needed_loaders(folder: &Path) -> Result<Vec<Loader>, ReadFolderError> {
    let jars = list_jars(folder)?;
    let loaders = on_every_core(&jars, |jar| {
        // One that cannot be read has its place in the report on the mods.
        Archive::open(jar).map_or_default(|archive| manifest::loaders(&archive))
    });
    let mut count: BTreeMap<_, usize> = BTreeMap::new();
    for loaders in loaders {
        if let [loader] = loaders[..] {
            *count.entry(loader).or_default() += 1;
        }
    }
    let mut needed: Vec<_> = count.into_iter().collect();
    needed.sort_by_key(|(_, mods)| std::cmp::Reverse(*mods));
    Ok(needed.into_iter().map(|(loader, _)| loader).collect())
}

/// Reads every jar of a mods folder for the loaders whose mods load: the
/// installed one, and any that it has as a guest. A jar made for several is
/// read for the first of them.
///
/// With a guest, identifiers have `_` for every `-`: `NeoForge` allows no
/// other, and mods have to find each other by them.
///
/// Jars that cannot be read are reported in the result, not as an error.
///
/// # Errors
///
/// Fails when the folder itself cannot be listed.
pub fn read_folder(
    folder: &Path,
    installed: Loader,
    guest: Option<Loader>,
) -> Result<ModFolder, ReadFolderError> {
    let jars = list_jars(folder)?;
    let loaders: Vec<_> = [installed].into_iter().chain(guest).collect();
    let mut found = gather(
        on_every_core(&jars, |jar| read_jar(jar, &loaders)),
        installed,
    );
    if guest.is_some() {
        found.mods.iter_mut().for_each(share_names);
    }
    Ok(found)
}

/// Makes a mod answer to the names that mods for another loader can use.
fn share_names(each: &mut Mod) {
    let shared = |id: &ModId| ModId::new(id.as_str().replace('-', "_"));
    each.id = shared(&each.id);
    for id in &mut each.provides {
        *id = shared(id);
    }
    for dependency in &mut each.dependencies {
        dependency.id = shared(&dependency.id);
    }
}

fn list_jars(folder: &Path) -> Result<Vec<PathBuf>, ReadFolderError> {
    let list = || {
        let mut jars = Vec::new();
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            let is_jar = path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("jar"));
            if is_jar && path.is_file() {
                jars.push(path);
            }
        }
        jars.sort();
        Ok(jars)
    };
    list().map_err(|source| ReadFolderError {
        path: folder.to_owned(),
        source,
    })
}

/// Goes through the jars on every core, keeping their order.
fn on_every_core<T: Send>(jars: &[PathBuf], work: impl Fn(&Path) -> T + Sync) -> Vec<T> {
    let workers = thread::available_parallelism().map_or(1, usize::from);
    let share = jars.len().div_ceil(workers).max(1);
    let work = &work;
    thread::scope(|scope| {
        let workers: Vec<_> = jars
            .chunks(share)
            .map(|jars| scope.spawn(move || jars.iter().map(|jar| work(jar)).collect::<Vec<_>>()))
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| {
                worker
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    })
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn gather(jars: Vec<Jar>, loader: Loader) -> ModFolder {
    let mut folder = ModFolder::default();
    let mut declared = Vec::new();
    let mut brings_language = false;
    for jar in jars {
        match jar {
            Jar::Mods(contents) => {
                brings_language |= contents.brings_language;
                declared.extend(contents.declared);
            }
            Jar::Foreign(jar) => folder.foreign.push(jar),
            Jar::NotAMod(file) => folder.not_mods.push(file),
            Jar::Unreadable(jar) => folder.unreadable.push(jar),
        }
    }
    for Declared {
        mut mods, language, ..
    } in declared
    {
        // A jar does not say which language it brings, so having any is
        // taken as having the right one rather than raising a false alarm.
        if let Some(language) = language.filter(|_| !brings_language) {
            for each in &mut mods {
                each.dependencies
                    .push(manifest::requirement(&language, loader));
            }
        }
        folder.mods.extend(mods);
    }
    folder
}

fn read_jar(path: &Path, loaders: &[Loader]) -> Jar {
    let file = file_name(path);
    match try_read_jar(path, &file, loaders) {
        Ok(jar) => jar,
        Err(error) => Jar::Unreadable(UnreadableJar {
            file,
            reason: error.to_string(),
        }),
    }
}

fn try_read_jar(path: &Path, file: &str, among: &[Loader]) -> Result<Jar, JarError> {
    let mut archive = Archive::open(path)?;
    let source = Source {
        file: file.to_owned(),
        inside: Vec::new(),
    };
    let mut contents = JarContents::default();
    let found = read_mods(&mut archive, &source, among, &mut contents)?;

    let loaders = manifest::loaders(&archive);
    Ok(if found {
        Jar::Mods(contents)
    } else if loaders.is_empty() {
        Jar::NotAMod(file.to_owned())
    } else {
        let ids = foreign_ids(&mut archive, &source, &loaders);
        Jar::Foreign(ForeignJar {
            file: file.to_owned(),
            loaders,
            ids,
        })
    })
}

/// Adds what an archive and the ones inside it declare for the loaders,
/// and tells whether there was anything.
fn read_mods(
    archive: &mut Archive,
    source: &Source,
    loaders: &[Loader],
    contents: &mut JarContents,
) -> Result<bool, JarError> {
    let loader = manifest::choose(archive, loaders);
    let JarManifest {
        declared,
        brings_language,
        is_library,
    } = manifest::read(archive, source, loader)?;
    contents.brings_language |= brings_language;

    let mut found = is_library || !declared.mods.is_empty();
    let loaders = manifest::inside(loader, loaders);
    for path in &declared.bundled {
        let mut inner = archive.open_inner(path)?;
        let mut source = source.clone();
        source.inside.push(path.clone());
        read_mods(&mut inner, &source, loaders, contents)?;
        found = true;
    }
    contents.declared.push(declared);
    Ok(found)
}

/// The mods a jar holds for other loaders. Their manifests are only a hint
/// here, so one that cannot be read is no trouble.
fn foreign_ids(archive: &mut Archive, source: &Source, loaders: &[Loader]) -> Vec<ModId> {
    let ids: BTreeSet<_> = loaders
        .iter()
        .filter_map(|loader| manifest::read(archive, source, *loader).ok())
        .flat_map(|manifest| manifest.declared.mods)
        .map(|each| each.id)
        .collect();
    ids.into_iter().collect()
}

#[cfg(test)]
mod tests;
