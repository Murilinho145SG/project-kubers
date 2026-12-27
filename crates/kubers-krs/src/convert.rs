//! Turns a mod into a jar that `NeoForge` loads, with everything that the game
//! wants to know of blocks and items and an author need not write.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Map, Value as Json, json};
use toml::{Table, Value};

use crate::manifest::{Manifest, Name};
use crate::package::{Package, PackageError, write_zip};
use crate::{data, looks};

/// Writes the jar.
pub(crate) fn convert(package: Package, jar: &Path) -> Result<(), PackageError> {
    let files = contents(package);
    let files = files
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()));
    write_zip(jar, files)
}

/// The files of the jar, by their paths.
pub(crate) fn contents(package: Package) -> BTreeMap<String, Vec<u8>> {
    let toml = neoforge_manifest(&package);
    let described = description(&package).to_string();
    let Package {
        manifest,
        program,
        mut files,
        ..
    } = package;

    let id = &manifest.id;
    let made = looks::files(&manifest, |file| files.contains_key(file));
    for (file, content) in made.into_iter().chain(data::files(&manifest)) {
        // What the author wrote comes first.
        files
            .entry(file)
            .or_insert_with(|| content.to_string().into_bytes());
    }
    let mut names: BTreeMap<&str, Map<String, Json>> = BTreeMap::new();
    for (key, name) in texts(&manifest) {
        for (language, name) in name.by_language() {
            names
                .entry(language)
                .or_default()
                .insert(key.clone(), name.into());
        }
    }
    for (language, mut names) in names {
        let file = format!("assets/{id}/lang/{language}.json");
        if let Some(written) = files.get(&file)
            && let Ok(written) = serde_json::from_slice::<Map<String, Json>>(written)
        {
            names.extend(written);
        }
        files.insert(file, Json::Object(names).to_string().into_bytes());
    }

    files.extend([
        ("META-INF/neoforge.mods.toml".to_owned(), toml.into_bytes()),
        ("krs/mod.json".to_owned(), described.into_bytes()),
        ("krs/mod.wasm".to_owned(), program),
    ]);
    files
}

/// What players read, by what the game calls it.
fn texts(manifest: &Manifest) -> impl Iterator<Item = (String, &Name)> {
    let id = &manifest.id;
    let blocks = manifest
        .blocks
        .iter()
        .map(move |(block, about)| (format!("block.{id}.{block}"), &about.name));
    let items = manifest.items.iter().flat_map(move |(item, about)| {
        let name = (format!("item.{id}.{item}"), &about.name);
        let tooltip = about.tooltip.as_ref();
        let tooltip = tooltip.map(|text| (format!("item.{id}.{item}.tooltip"), text));
        [Some(name), tooltip].into_iter().flatten()
    });
    blocks.chain(items)
}

/// What kubers' part in the game needs to know.
fn description(package: &Package) -> Json {
    let manifest = &package.manifest;
    let blocks: Vec<_> = manifest
        .blocks
        .iter()
        .map(|(id, block)| {
            json!({
                "id": id,
                "hardness": block.hardness,
                "light": block.light,
                "sound": block.sound,
                "front": block.front,
                "needsTool": block.tier.is_some(),
                "looks": block.looks.iter().map(|(id, look)| json!({
                    "id": id,
                    "light": look.light.unwrap_or(block.light),
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    let items: Vec<_> = manifest
        .items
        .iter()
        .map(|(id, item)| {
            json!({
                "id": id,
                "stack": item.stack,
                "usable": item.usable,
                "food": item.food,
                "glint": item.glint,
                "tooltip": item.tooltip.is_some(),
            })
        })
        .collect();
    let commands: Vec<_> = manifest
        .commands
        .iter()
        .map(|(id, command)| json!({"id": id, "op": command.op}))
        .collect();
    json!({
        "id": manifest.id,
        "name": manifest.name,
        "blocks": blocks,
        "items": items,
        "commands": commands,
    })
}

fn neoforge_manifest(package: &Package) -> String {
    let manifest = &package.manifest;
    let table = |entries: &[(&str, &str)]| -> Value {
        let entries = entries
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).into()));
        Value::Table(entries.collect())
    };
    let about = table(&[
        ("modId", &manifest.id),
        ("version", &manifest.version),
        ("displayName", &manifest.name),
        ("description", &manifest.description),
    ]);
    let runs_it = table(&[
        ("modId", "kubers_krs"),
        ("type", "required"),
        ("versionRange", "*"),
        ("ordering", "AFTER"),
        ("side", "BOTH"),
    ]);
    let needs = Table::from_iter([(manifest.id.clone(), vec![runs_it].into())]);
    Table::from_iter([
        ("modLoader".to_owned(), "javafml".into()),
        ("loaderVersion".to_owned(), "*".into()),
        ("license".to_owned(), "Unknown".into()),
        ("mods".to_owned(), vec![about].into()),
        ("dependencies".to_owned(), needs.into()),
    ])
    .to_string()
}
