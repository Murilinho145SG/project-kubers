//! Gets mods ready for kubers' own engine, which runs their programs itself.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use kubers_core::{KrsBlock, KrsCommand, KrsItem, KrsMod, KrsQuestion};

use crate::PrepareError;
use crate::bodies;
use crate::changes;
use crate::data;
use crate::manifest::Manifest;
use crate::package::Package;
use crate::screen::plain;

/// Reads mods for kubers' own engine.
///
/// # Errors
///
/// Fails when a mod cannot be used, or needs what that engine does not have yet.
pub fn for_engine(files: &[PathBuf]) -> Result<Vec<KrsMod>, PrepareError> {
    let mut mods: Vec<(String, KrsMod)> = Vec::new();
    for path in files {
        let file = file_name(path);
        let broken = |source| PrepareError::Mod {
            file: file.clone(),
            source,
        };
        let package = Package::read(path).map_err(broken)?;
        if let Some(what) = beyond_the_engine(&package.manifest) {
            return Err(PrepareError::Beyond { file, what });
        }
        let id = &package.manifest.id;
        if let Some((first, _)) = mods.iter().find(|(_, other)| other.id == *id) {
            return Err(PrepareError::Twice {
                first: first.clone(),
                second: file,
            });
        }
        mods.push((file, read(package)));
    }
    // The game goes by the names too, not by those of the files.
    mods.sort_by(|(_, one), (_, other)| one.id.cmp(&other.id));
    Ok(mods.into_iter().map(|(_, it)| it).collect())
}

fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

/// Something of a mod that kubers' own engine cannot do yet.
fn beyond_the_engine(manifest: &Manifest) -> Option<&'static str> {
    (!manifest.hooks.is_empty()).then_some("hooks in the game's own code")
}

/// What blocks leave when they break, by their whole names.
fn loot(manifest: &Manifest) -> BTreeMap<String, String> {
    let mut files = data::files(manifest);
    files.extend(changes::files(manifest));
    let tables = files.into_iter().filter_map(|(path, table)| {
        let (of, name) = path
            .strip_prefix("data/")?
            .strip_suffix(".json")?
            .split_once("/loot_table/blocks/")?;
        Some((format!("{of}:{name}"), table.to_string()))
    });
    tables.collect()
}

fn read(package: Package) -> KrsMod {
    let Package {
        manifest,
        program,
        files,
        ..
    } = package;
    let loot = loot(&manifest);
    let resistances = manifest.changes.resistances();
    let blocks = manifest.blocks.iter().map(|(id, block)| KrsBlock {
        id: id.clone(),
        // As in the game, where both are one number for blocks of mods.
        resistance: block.hardness,
        has_front: block.front,
        looks: block.looks.keys().cloned().collect(),
        storage: plain::storage(&manifest, id, block),
    });
    let blocks = blocks.collect();
    let screens = plain::screens(&manifest);
    let fluids = manifest.fluids.iter();
    let (fluids, buckets): (Vec<_>, Vec<_>) = fluids.map(|(id, fluid)| fluid.plain(id)).unzip();
    let mobs = manifest.mobs.iter().map(|(id, mob)| {
        let animations = bodies::animation_names(&manifest.id, id, &files);
        mob.plain(&manifest, id, animations)
    });
    let (mobs, eggs): (Vec<_>, Vec<_>) = mobs.unzip();
    let items = manifest.items.iter().map(|(id, item)| KrsItem {
        id: id.clone(),
        blow: item.blow(&manifest),
        stack: item.stacks_to(),
        is_usable: item.usable,
        is_food: item.food.is_some(),
    });
    let items = items.chain(buckets).chain(eggs).collect();
    let asks = manifest.asks.into_iter().map(KrsQuestion::from).collect();
    let commands = manifest.commands.into_iter();
    let commands = commands.map(|(id, command)| KrsCommand {
        id,
        is_for_operators: command.op,
    });
    KrsMod {
        blocks,
        screens,
        fluids,
        mobs,
        items,
        commands: commands.collect(),
        id: manifest.id,
        name: manifest.name,
        loot,
        resistances,
        asks,
        program,
    }
}
