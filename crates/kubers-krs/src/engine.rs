//! Gets mods ready for kubers' own engine, which runs their programs itself.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use kubers_core::{KrsBlock, KrsCommand, KrsItem, KrsMod, KrsQuestion};

use crate::PrepareError;
use crate::changes;
use crate::data;
use crate::manifest::{Block, Manifest};
use crate::package::Package;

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
        let Package {
            manifest, program, ..
        } = Package::read(path).map_err(broken)?;
        if let Some(what) = beyond_the_engine(&manifest) {
            return Err(PrepareError::Beyond { file, what });
        }
        if let Some((first, _)) = mods.iter().find(|(_, other)| other.id == manifest.id) {
            return Err(PrepareError::Twice {
                first: first.clone(),
                second: file,
            });
        }
        mods.push((file, read(manifest, program)));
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
    let holds = |block: &Block| {
        !block.slots.is_empty()
            || !block.tanks.is_empty()
            || block.energy.is_some()
            || block.screen.is_some()
    };
    [
        (
            manifest.blocks.values().any(holds) || !manifest.screens.is_empty(),
            "blocks that hold something, or screens",
        ),
        (!manifest.mobs.is_empty(), "creatures"),
        (!manifest.fluids.is_empty(), "fluids"),
        (!manifest.hooks.is_empty(), "hooks in the game's own code"),
    ]
    .into_iter()
    .find_map(|(is_there, what)| is_there.then_some(what))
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

fn read(manifest: Manifest, program: Vec<u8>) -> KrsMod {
    let loot = loot(&manifest);
    let asks = manifest.asks.into_iter().map(KrsQuestion::from).collect();
    let blocks = manifest.blocks.into_iter().map(|(id, block)| KrsBlock {
        id,
        has_front: block.front,
        looks: block.looks.into_keys().collect(),
    });
    let items = manifest.items.into_iter().map(|(id, item)| KrsItem {
        id,
        stack: item.stack,
        is_usable: item.usable,
        is_food: item.food.is_some(),
    });
    let commands = manifest.commands.into_iter();
    let commands = commands.map(|(id, command)| KrsCommand {
        id,
        is_for_operators: command.op,
    });
    KrsMod {
        blocks: blocks.collect(),
        items: items.collect(),
        commands: commands.collect(),
        id: manifest.id,
        name: manifest.name,
        loot,
        asks,
        program,
    }
}
