//! `CurseForge`'s modpacks.

use kubers_core::Loader;
use serde::Deserialize;

use crate::{About, Files, Numbered, PackError};

pub(crate) const LIST: &str = "manifest.json";

#[derive(Deserialize)]
struct Manifest {
    minecraft: Minecraft,
    #[serde(default)]
    files: Vec<File>,
    overrides: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Minecraft {
    version: String,
    #[serde(default)]
    mod_loaders: Vec<ModLoader>,
}

#[derive(Deserialize)]
struct ModLoader {
    /// Its name and version, with a dash between.
    id: String,
}

#[derive(Deserialize)]
struct File {
    #[serde(rename = "fileID")]
    id: u64,
    #[serde(default = "yes")]
    required: bool,
}

fn yes() -> bool {
    true
}

pub(crate) fn read(list: &[u8]) -> Result<About, PackError> {
    let manifest: Manifest = serde_json::from_slice(list)?;
    let loader = manifest.minecraft.mod_loaders.iter().find_map(|loader| {
        let name = loader.id.split('-').next()?;
        Some(match name {
            "neoforge" => Loader::NeoForge,
            "fabric" => Loader::Fabric,
            "forge" => Loader::Forge,
            "quilt" => Loader::Quilt,
            _ => return None,
        })
    });
    let files = manifest.files.into_iter().map(|file| Numbered {
        id: file.id,
        is_optional: !file.required,
    });
    Ok(About {
        minecraft: manifest.minecraft.version,
        loader,
        files: Files::Numbered(files.collect()),
        folders: vec![manifest.overrides.unwrap_or_else(|| "overrides".into())],
    })
}
