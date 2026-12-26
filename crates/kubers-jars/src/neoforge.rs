//! NeoForge's `neoforge.mods.toml`, and Forge's `mods.toml` it grew from.

use kubers_core::{Dependency, DependencyKind, Loader, Mod, ModId, Side, Source};
use kubers_version::{Scheme, VersionRange};
use serde::Deserialize;
use toml::{Table, Value};

use crate::Declared;
use crate::archive::{Archive, JarError};
use crate::manifest::JarManifest;

pub(crate) const PATH: &str = "META-INF/neoforge.mods.toml";
pub(crate) const FORGE_PATH: &str = "META-INF/mods.toml";
const BUNDLED_PATH: &str = "META-INF/jarjar/metadata.json";
const LANGUAGE_SERVICE: &str =
    "META-INF/services/net.neoforged.neoforgespi.language.IModLanguageLoader";

/// The languages the loader understands by itself.
const BUILT_IN_LANGUAGES: [&str; 3] = ["javafml", "lowcodefml", "minecraft"];

#[derive(Deserialize)]
struct Bundled {
    #[serde(default)]
    jars: Vec<BundledJar>,
}

#[derive(Deserialize)]
struct BundledJar {
    path: String,
}

pub(crate) fn read(
    archive: &mut Archive,
    source: &Source,
    loader: Loader,
) -> Result<JarManifest, JarError> {
    let path = if loader == Loader::Forge {
        FORGE_PATH
    } else {
        PATH
    };
    let mut declared = Declared::default();
    let attributes = archive.attributes()?;

    if let Some(text) = archive.read_text(path)? {
        let manifest: Table = text
            .parse()
            .map_err(|error: toml::de::Error| malformed(path, error.message()))?;
        // The build tool writes the real version in the jar's attributes.
        let jar_version = attributes.get("Implementation-Version").map(String::as_str);
        declared.mods = read_mods(&manifest, source, loader, jar_version)
            .ok_or_else(|| malformed(path, "a mod has no modId"))?;
        declared.language = manifest
            .get("modLoader")
            .and_then(Value::as_str)
            .filter(|language| !BUILT_IN_LANGUAGES.contains(language))
            .map(str::to_owned);
    }

    if let Some(text) = archive.read_text(BUNDLED_PATH)? {
        let bundled: Bundled = serde_json::from_str(&text)
            .map_err(|error| malformed(BUNDLED_PATH, &error.to_string()))?;
        declared.bundled = bundled.jars.into_iter().map(|jar| jar.path).collect();
    }

    Ok(JarManifest {
        declared,
        brings_language: archive.contains(LANGUAGE_SERVICE),
        is_library: attributes.contains_key("FMLModType"),
    })
}

fn malformed(path: &'static str, reason: &str) -> JarError {
    JarError::Manifest {
        path,
        reason: reason.to_owned(),
    }
}

/// Reads the `[[mods]]`, or `None` when one lacks its identifier.
fn read_mods(
    manifest: &Table,
    source: &Source,
    loader: Loader,
    jar_version: Option<&str>,
) -> Option<Vec<Mod>> {
    tables(manifest.get("mods"))
        .map(|table| {
            let id = text(table, "modId")?;
            let version = text(table, "version").unwrap_or_else(|| "1".to_owned());
            Some(Mod {
                name: text(table, "displayName").unwrap_or_else(|| id.clone()),
                version: version.replace("${file.jarVersion}", jar_version.unwrap_or("0.0NONE")),
                loader,
                source: source.clone(),
                provides: read_provides(manifest, &id),
                dependencies: read_dependencies(manifest, &id),
                side: None,
                id: ModId::new(id),
            })
        })
        .collect()
}

/// The identifiers that Fabric mods know a mod by, which the port of
/// Fabric's API to `NeoForge` came up with.
fn read_provides(manifest: &Table, id: &str) -> Vec<ModId> {
    manifest
        .get("modproperties")
        .and_then(|properties| properties.get(id)?.get("fabric:provides")?.as_array())
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(ModId::new)
        .collect()
}

fn read_dependencies(manifest: &Table, id: &str) -> Vec<Dependency> {
    let dependencies = match manifest.get("dependencies") {
        Some(Value::Table(by_mod)) => by_mod.get(id),
        // Some mods write `[[dependencies]]`, leaving out whose they are.
        list => list,
    };
    tables(dependencies).filter_map(read_dependency).collect()
}

fn read_dependency(table: &Table) -> Option<Dependency> {
    let kind = text(table, "type").unwrap_or_default().to_lowercase();
    // A range that makes no sense says nothing the mod can be held to.
    let range = text(table, "versionRange")
        .and_then(|range| VersionRange::parse(Scheme::Maven, &range).ok())
        .unwrap_or_else(|| VersionRange::any(Scheme::Maven));
    Some(Dependency {
        id: ModId::new(text(table, "modId")?),
        range,
        kind: match kind.as_str() {
            "optional" => DependencyKind::Optional,
            "incompatible" => DependencyKind::Incompatible {
                reason: text(table, "reason"),
            },
            "discouraged" => DependencyKind::Discouraged,
            // NeoForge takes a missing type as required, and no longer reads
            // the `mandatory` older mods still carry.
            _ => DependencyKind::Required,
        },
        side: match text(table, "side")
            .unwrap_or_default()
            .to_lowercase()
            .as_str()
        {
            "client" => Some(Side::Client),
            "server" => Some(Side::Server),
            _ => None,
        },
    })
}

fn tables(value: Option<&Value>) -> impl Iterator<Item = &Table> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_table)
}

fn text(table: &Table, key: &str) -> Option<String> {
    table
        .get(key)
        .and_then(Value::as_str)
        .map(|text| text.trim().to_owned())
}
