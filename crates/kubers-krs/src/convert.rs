//! Turns a mod into a jar that `NeoForge` loads, with everything that the game
//! wants to know of a block and an author need not write.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Map, Value as Json, json};
use toml::{Table, Value};

use crate::package::{Package, PackageError, write_zip};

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
    let mut names: BTreeMap<&str, Map<String, Json>> = BTreeMap::new();
    for (block, about) in &manifest.blocks {
        for (language, name) in about.name.by_language() {
            names
                .entry(language)
                .or_default()
                .insert(format!("block.{id}.{block}"), name.into());
        }
        for (file, content) in looks(id, block) {
            // What the author wrote comes first.
            files
                .entry(file)
                .or_insert_with(|| content.to_string().into_bytes());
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

/// A cube with the same picture on every side, that drops itself.
fn looks(id: &str, block: &str) -> [(String, Json); 4] {
    let model = format!("{id}:block/{block}");
    [
        (
            format!("assets/{id}/blockstates/{block}.json"),
            json!({"variants": {"": {"model": model}}}),
        ),
        (
            format!("assets/{id}/models/block/{block}.json"),
            json!({"parent": "minecraft:block/cube_all", "textures": {"all": model}}),
        ),
        (
            format!("assets/{id}/items/{block}.json"),
            json!({"model": {"type": "minecraft:model", "model": model}}),
        ),
        (
            format!("data/{id}/loot_table/blocks/{block}.json"),
            json!({"type": "minecraft:block", "pools": [{
                "rolls": 1,
                "entries": [{"type": "minecraft:item", "name": format!("{id}:{block}")}],
                "conditions": [{"condition": "minecraft:survives_explosion"}],
            }]}),
        ),
    ]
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
            })
        })
        .collect();
    json!({"id": manifest.id, "name": manifest.name, "blocks": blocks})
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
