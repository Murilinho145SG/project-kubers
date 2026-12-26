//! Fabric's `fabric.mod.json`.

use std::collections::BTreeMap;

use kubers_core::{Dependency, DependencyKind, Mod, ModId, Side, Source};
use kubers_version::{Scheme, VersionRange};
use serde::Deserialize;

use crate::Declared;
use crate::archive::{Archive, JarError};
use crate::manifest::JarManifest;

pub(crate) const PATH: &str = "fabric.mod.json";

#[derive(Deserialize)]
struct Manifest {
    id: String,
    version: String,
    name: Option<String>,
    #[serde(default)]
    environment: Option<String>,
    #[serde(default)]
    provides: Vec<String>,
    #[serde(default)]
    jars: Vec<BundledJar>,
    #[serde(default)]
    depends: BTreeMap<String, Predicates>,
    #[serde(default)]
    breaks: BTreeMap<String, Predicates>,
    #[serde(default)]
    conflicts: BTreeMap<String, Predicates>,
}

#[derive(Deserialize)]
struct BundledJar {
    file: String,
}

/// One predicate, or several of which any may hold.
#[derive(Deserialize)]
#[serde(untagged)]
enum Predicates {
    One(String),
    Any(Vec<String>),
}

impl Predicates {
    fn range(&self) -> VersionRange {
        let texts = match self {
            Self::One(text) => std::slice::from_ref(text),
            Self::Any(texts) => texts,
        };
        // A predicate that makes no sense says nothing the mod can be held to.
        texts
            .iter()
            .map(|text| VersionRange::parse(Scheme::Fabric, text).ok())
            .reduce(|a, b| Some(a?.union(b?)))
            .flatten()
            .unwrap_or_else(|| VersionRange::any(Scheme::Fabric))
    }
}

pub(crate) fn read(archive: &mut Archive, source: &Source) -> Result<JarManifest, JarError> {
    let Some(text) = archive.read_text(PATH)? else {
        return Ok(JarManifest::default());
    };
    let manifest: Manifest =
        serde_json::from_str(&escape_controls(&text)).map_err(|error| JarError::Manifest {
            path: PATH,
            reason: error.to_string(),
        })?;

    let related = |to: &BTreeMap<String, Predicates>, kind: DependencyKind| {
        to.iter()
            .map(|(id, predicates)| Dependency {
                id: ModId::new(id),
                range: predicates.range(),
                kind: kind.clone(),
                side: None,
            })
            .collect::<Vec<_>>()
    };
    let dependencies = [
        related(&manifest.depends, DependencyKind::Required),
        related(
            &manifest.breaks,
            DependencyKind::Incompatible { reason: None },
        ),
        related(&manifest.conflicts, DependencyKind::Discouraged),
    ]
    .concat();

    Ok(JarManifest {
        declared: Declared {
            mods: vec![Mod {
                name: manifest.name.unwrap_or_else(|| manifest.id.clone()),
                id: ModId::new(manifest.id),
                version: manifest.version,
                source: source.clone(),
                provides: manifest.provides.into_iter().map(ModId::new).collect(),
                dependencies,
                side: match manifest.environment.as_deref() {
                    Some("client") => Some(Side::Client),
                    Some("server") => Some(Side::Server),
                    _ => None,
                },
            }],
            bundled: manifest.jars.into_iter().map(|jar| jar.file).collect(),
            language: None,
        },
        ..JarManifest::default()
    })
}

/// Escapes line breaks and tabs inside strings: JSON forbids them, but
/// Fabric's parser lets them through and mods in the wild rely on it.
fn escape_controls(json: &str) -> String {
    let mut escaped = String::with_capacity(json.len());
    let (mut in_string, mut after_backslash) = (false, false);
    for character in json.chars() {
        match character {
            '\n' if in_string => escaped.push_str("\\n"),
            '\r' if in_string => escaped.push_str("\\r"),
            '\t' if in_string => escaped.push_str("\\t"),
            _ => escaped.push(character),
        }
        if character == '"' && !after_backslash {
            in_string = !in_string;
        }
        after_backslash = character == '\\' && !after_backslash;
    }
    escaped
}
