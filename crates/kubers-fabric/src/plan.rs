//! What the part of the loader that runs in the game is told to load.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use kubers_core::{Mod, Side};
use kubers_version::Scheme;
use serde::Serialize;

use crate::{MIXIN_EXTRAS_VERSION, MIXIN_EXTRAS_WAYS, PrepareError, VERSION};

#[derive(Debug, Serialize)]
pub(crate) struct Plan<'a> {
    minecraft: &'a str,
    loader: &'a str,
    side: &'a str,
    mods: Vec<PlannedMod<'a>>,
}

#[derive(Debug, Serialize)]
struct PlannedMod<'a> {
    jar: &'a str,
    /// The version of Mixin whose ways it was made for.
    mixin: &'a str,
    /// The mod whose jar it came in, and where in there.
    #[serde(skip_serializing_if = "Option::is_none")]
    parent: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    location: Option<&'a str>,
}

impl<'a> Plan<'a> {
    pub(crate) fn new(
        minecraft: &'a str,
        side: Side,
        mods: &'a [(Mod, PathBuf)],
        extras: &'a Path,
    ) -> Result<Self, PrepareError> {
        let mut planned = Vec::new();
        let mut extras = Some(extras);
        for (each, jar) in mods {
            if each.id.as_str() == "mixinextras" {
                let order = Scheme::Fabric.compare(&each.version, MIXIN_EXTRAS_VERSION);
                if order == Some(Ordering::Less) {
                    continue;
                }
                extras = None;
            }
            let location = each.source.inside.last();
            planned.push(PlannedMod {
                jar: text(jar)?,
                mixin: kubers_manifest::mixin_version(each),
                parent: location.map(|_| parent(each, mods)),
                location: location.map(String::as_str),
            });
        }
        if let Some(jar) = extras {
            planned.push(PlannedMod {
                jar: text(jar)?,
                mixin: MIXIN_EXTRAS_WAYS,
                parent: Some("fabricloader"),
                location: Some("META-INF/jars/mixinextras.jar"),
            });
        }
        Ok(Self {
            minecraft,
            loader: VERSION,
            side: match side {
                Side::Client => "CLIENT",
                Side::Server => "SERVER",
            },
            mods: planned,
        })
    }

    pub(crate) fn to_json(&self) -> String {
        serde_json::json!(self).to_string()
    }
}

/// The mod whose jar another came in, or the file when no mod is known.
fn parent<'a>(of: &'a Mod, mods: &'a [(Mod, PathBuf)]) -> &'a str {
    let source = &of.source;
    let around = &source.inside[..source.inside.len().saturating_sub(1)];
    mods.iter()
        .map(|(each, _)| each)
        .find(|each| each.source.file == source.file && each.source.inside == around)
        .map_or(&source.file, |each| each.id.as_str())
}

fn text(path: &Path) -> Result<&str, PrepareError> {
    path.to_str()
        .ok_or_else(|| PrepareError::Path(path.to_owned()))
}
