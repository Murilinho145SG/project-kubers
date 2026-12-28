//! Modrinth's modpacks, `.mrpack` files.

use std::collections::HashMap;

use kubers_core::Loader;
use serde::Deserialize;

use crate::{About, Files, PackError, Wanted, inside};

pub(crate) const LIST: &str = "modrinth.index.json";

/// The only places that these modpacks may take files from.
const PLACES: [&str; 4] = [
    "https://cdn.modrinth.com/",
    "https://github.com/",
    "https://raw.githubusercontent.com/",
    "https://gitlab.com/",
];

const LOADERS: [(&str, Loader); 4] = [
    ("neoforge", Loader::NeoForge),
    ("fabric-loader", Loader::Fabric),
    ("forge", Loader::Forge),
    ("quilt-loader", Loader::Quilt),
];

#[derive(Deserialize)]
struct Index {
    files: Vec<File>,
    dependencies: HashMap<String, String>,
}

#[derive(Deserialize)]
struct File {
    path: String,
    hashes: Hashes,
    env: Option<Sides>,
    downloads: Vec<String>,
    #[serde(rename = "fileSize")]
    size: Option<u64>,
}

#[derive(Deserialize)]
struct Hashes {
    sha1: String,
}

#[derive(Deserialize)]
struct Sides {
    client: String,
}

pub(crate) fn read(list: &[u8]) -> Result<About, PackError> {
    let mut index: Index = serde_json::from_slice(list)?;
    let minecraft = index.dependencies.remove("minecraft");
    let mut loaders = LOADERS.iter();
    let loader = loaders.find(|(name, _)| index.dependencies.contains_key(*name));
    let files = index.files.into_iter().filter_map(want);
    Ok(About {
        minecraft: minecraft.ok_or(PackError::NoGame)?,
        loader: loader.map(|(_, loader)| *loader),
        files: Files::Listed(files.collect::<Result<_, _>>()?),
        folders: vec!["overrides".into(), "client-overrides".into()],
    })
}

/// Gives nothing for what only servers need.
fn want(file: File) -> Option<Result<Wanted, PackError>> {
    let client = file.env.map(|env| env.client);
    if client.as_deref() == Some("unsupported") {
        return None;
    }
    let is_allowed = |url: &String| PLACES.iter().any(|place| url.starts_with(place));
    let Some(url) = file.downloads.iter().find(|url| is_allowed(url)) else {
        let first = file.downloads.into_iter().next();
        return Some(Err(PackError::BadAddress(first.unwrap_or(file.path))));
    };
    let path = match inside(&file.path) {
        Ok(path) => path,
        Err(error) => return Some(Err(error)),
    };
    Some(Ok(Wanted {
        path,
        url: url.clone(),
        sha1: file.hashes.sha1.to_lowercase(),
        size: file.size,
        is_optional: client.as_deref() == Some("optional"),
    }))
}
