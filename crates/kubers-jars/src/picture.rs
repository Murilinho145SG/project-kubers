//! The picture that a mod brings of itself.

use std::path::Path;

use serde_json::Value;

use crate::archive::Archive;
use crate::{fabric, neoforge};

/// Gives the file of the picture that a jar's mod is shown with, if it has
/// one. It is as the author made it, and may not be a picture at all.
#[must_use]
pub fn picture(jar: &Path) -> Option<Vec<u8>> {
    let mut archive = Archive::open(jar).ok()?;
    let path = of_neoforge(&mut archive).or_else(|| of_fabric(&mut archive))?;
    archive.read(path.trim_start_matches(['.', '/'])).ok()?
}

fn of_neoforge(archive: &mut Archive) -> Option<String> {
    let text = archive.read_text(neoforge::PATH).ok()??;
    let manifest: toml::Table = text.parse().ok()?;
    let first = manifest.get("mods").and_then(|mods| mods.get(0));
    // It may stand with the mod, or once for the whole file.
    let logo = first.and_then(|first| first.get("logoFile"));
    let logo = logo.or_else(|| manifest.get("logoFile"))?;
    Some(logo.as_str()?.to_owned())
}

fn of_fabric(archive: &mut Archive) -> Option<String> {
    let text = archive.read_text(fabric::PATH).ok()??;
    let manifest: Value = serde_json::from_str(&text).ok()?;
    match manifest.get("icon")? {
        Value::String(path) => Some(path.clone()),
        // One for each size, of which the largest looks best.
        Value::Object(sizes) => {
            let largest = sizes
                .iter()
                .max_by_key(|(size, _)| size.parse().unwrap_or(0_u32));
            Some(largest?.1.as_str()?.to_owned())
        }
        _ => None,
    }
}
