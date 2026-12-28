//! What a jar tells players of its mod: its name, its picture and the like.

use std::path::{Path, PathBuf};

use kubers_core::{DependencyKind, Loader, Source};
use kubers_version::VersionRange;
use serde_json::Value as Json;
use toml::{Table, Value};

use crate::archive::Archive;
use crate::{fabric, file_name, manifest, neoforge, on_every_core};

/// What a mod says of itself. Of a jar with several mods this is the first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct About {
    /// Its name.
    pub name: String,
    /// Its version.
    pub version: String,
    /// Who made it, as they wrote it.
    pub author: String,
    /// What it does, as they wrote it.
    pub text: String,
    /// The loaders that it is made for.
    pub loaders: Vec<Loader>,
    /// The versions of Minecraft that it asks for, if it does.
    pub minecraft: Option<VersionRange>,
}

/// Reads what each of these jars tells of its mod, whatever loader that is
/// for. One that tells nothing, or cannot be read, has none.
#[must_use]
pub fn about(jars: &[PathBuf]) -> Vec<Option<About>> {
    on_every_core(jars, read)
}

/// Gives the file of the small picture that a jar's mod is shown with, if it
/// has one. It is as the author made it, and may not be a picture at all.
#[must_use]
pub fn icon(jar: &Path) -> Option<Vec<u8>> {
    picture(jar, Manifest::icon)
}

/// Gives the file of the logo of a jar's mod, as [`icon`] does. It may have
/// any form, and is often a wide banner.
#[must_use]
pub fn logo(jar: &Path) -> Option<Vec<u8>> {
    picture(jar, Manifest::logo)
}

fn picture(jar: &Path, which: fn(&Manifest) -> Option<String>) -> Option<Vec<u8>> {
    let mut archive = Archive::open(jar).ok()?;
    let path = which(&Manifest::of(&mut archive)?)?;
    archive.read(path.trim_start_matches(['.', '/'])).ok()?
}

fn read(jar: &Path) -> Option<About> {
    let mut archive = Archive::open(jar).ok()?;
    let loaders = manifest::loaders(&archive);
    let source = Source {
        file: file_name(jar),
        inside: Vec::new(),
    };
    let mut mods = loaders.iter().filter_map(|loader| {
        let read = manifest::read(&mut archive, &source, *loader).ok()?;
        read.declared.mods.into_iter().next()
    });
    let own = mods.next()?;
    let told = Manifest::of(&mut archive);
    let told = told.as_ref();
    let mut asked = own
        .dependencies
        .into_iter()
        .filter(|asked| asked.id.as_str() == "minecraft" && asked.kind == DependencyKind::Required);
    Some(About {
        name: own.name,
        version: own.version,
        author: told.and_then(Manifest::author).unwrap_or_default(),
        text: told.and_then(Manifest::text).unwrap_or_default(),
        loaders,
        minecraft: asked
            .next()
            .map(|asked| asked.range)
            .filter(|range| !range.is_any()),
    })
}

/// The parts of a manifest that only players read.
enum Manifest {
    NeoForge(Table),
    Fabric(Json),
}

impl Manifest {
    fn of(archive: &mut Archive) -> Option<Self> {
        for path in [neoforge::PATH, neoforge::FORGE_PATH] {
            if let Some(text) = archive.read_text(path).ok().flatten() {
                return text.parse().ok().map(Self::NeoForge);
            }
        }
        let text = archive.read_text(fabric::PATH).ok()??;
        kubers_manifest::parse(&text).ok().map(Self::Fabric)
    }

    fn logo(&self) -> Option<String> {
        let Self::NeoForge(table) = self else {
            return None;
        };
        Some(of_first_mod(table, "logoFile")?.as_str()?.to_owned())
    }

    fn icon(&self) -> Option<String> {
        match self {
            Self::NeoForge(table) => Some(of_first_mod(table, "iconFile")?.as_str()?.to_owned()),
            Self::Fabric(manifest) => match manifest.get("icon")? {
                Json::String(path) => Some(path.clone()),
                // One for each size, of which the largest looks best.
                Json::Object(sizes) => {
                    let largest = sizes
                        .iter()
                        .max_by_key(|(size, _)| size.parse().unwrap_or(0_u32));
                    Some(largest?.1.as_str()?.to_owned())
                }
                _ => None,
            },
        }
    }

    fn text(&self) -> Option<String> {
        let text = match self {
            Self::NeoForge(table) => of_first_mod(table, "description")?.as_str(),
            Self::Fabric(manifest) => manifest.get("description")?.as_str(),
        };
        Some(text?.trim().to_owned())
    }

    fn author(&self) -> Option<String> {
        let names: Vec<&str> = match self {
            Self::NeoForge(table) => match of_first_mod(table, "authors")? {
                Value::Array(names) => names.iter().filter_map(Value::as_str).collect(),
                name => name.as_str().into_iter().collect(),
            },
            Self::Fabric(manifest) => {
                let people = manifest.get("authors")?.as_array()?.iter();
                // Each is a name, or has one beside ways to reach them.
                people
                    .filter_map(|each| each.get("name").unwrap_or(each).as_str())
                    .collect()
            }
        };
        Some(names.join(", ").trim().to_owned())
    }
}

/// What the first mod of a file says. It may stand with the mod, or once for
/// the whole file.
fn of_first_mod<'a>(manifest: &'a Table, key: &str) -> Option<&'a Value> {
    let first = manifest.get("mods").and_then(|mods| mods.get(0));
    first
        .and_then(|first| first.get(key))
        .or_else(|| manifest.get(key))
}
