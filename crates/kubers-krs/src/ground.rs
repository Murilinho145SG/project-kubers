//! Blocks that lie in the ground of new parts of the world, such as ores.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Value as Json, json};

use crate::manifest::Manifest;

/// Where a block is found.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Found {
    /// What it takes the place of.
    #[serde(rename = "in")]
    inside: Vec<Ground>,
    /// From how far down to how far up.
    heights: [i16; 2],
    /// How many veins there are in each piece of the world, 16 blocks wide.
    #[serde(default = "few")]
    veins: u8,
    /// How many blocks a vein has at most: iron has 9.
    #[serde(default = "as_iron")]
    size: u8,
    /// Where in the world, if not everywhere there is such ground: a biome, or a
    /// tag of some.
    biomes: Option<String>,
}

fn few() -> u8 {
    8
}

fn as_iron() -> u8 {
    9
}

/// The game's kinds of ground.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Ground {
    Stone,
    Deepslate,
    Netherrack,
    EndStone,
}

impl Ground {
    fn json(self) -> Json {
        let tag = |tag| json!({"predicate_type": "minecraft:tag_match", "tag": tag});
        let block = |block| json!({"predicate_type": "minecraft:block_match", "block": block});
        match self {
            Self::Stone => tag("minecraft:stone_ore_replaceables"),
            Self::Deepslate => tag("minecraft:deepslate_ore_replaceables"),
            Self::Netherrack => block("minecraft:netherrack"),
            Self::EndStone => block("minecraft:end_stone"),
        }
    }

    fn biomes(self) -> &'static str {
        match self {
            Self::Stone | Self::Deepslate => "#minecraft:is_overworld",
            Self::Netherrack => "#minecraft:is_nether",
            Self::EndStone => "#minecraft:is_end",
        }
    }
}

impl Found {
    pub(crate) fn check(&self) -> Result<(), String> {
        let Some(first) = self.inside.first() else {
            return Err("it is in no ground; in = [\"stone\"] says which".to_owned());
        };
        let is_far = |ground: &Ground| ground.biomes() != first.biomes();
        if self.inside.iter().any(is_far) {
            return Err("those grounds are in different worlds".to_owned());
        }
        if self.heights[0] > self.heights[1] {
            return Err("heights go from the lower to the higher".to_owned());
        }
        // The game refuses more.
        if !(1..=64).contains(&self.size) || self.veins == 0 {
            return Err("a vein has from 1 to 64 blocks, and there is at least one".to_owned());
        }
        let is_name = |name: &String| name.trim_start_matches('#').contains(':');
        if self.biomes.as_ref().is_some_and(|name| !is_name(name)) {
            return Err("biomes are called like \"minecraft:desert\"".to_owned());
        }
        Ok(())
    }
}

/// All the files that the game wants for it, by their paths.
pub(crate) fn files(manifest: &Manifest) -> BTreeMap<String, Json> {
    let id = &manifest.id;
    let mut files = BTreeMap::new();
    for (block, about) in &manifest.blocks {
        let Some(found) = &about.found else {
            continue;
        };
        let full = format!("{id}:{block}");
        let targets = found
            .inside
            .iter()
            .map(|ground| json!({"target": ground.json(), "state": {"Name": full}}));
        let [low, high] = found.heights;
        let biomes = found.biomes.as_deref();
        let biomes = biomes.or_else(|| found.inside.first().map(|ground| ground.biomes()));
        files.extend([
            (
                format!("data/{id}/worldgen/configured_feature/{block}.json"),
                json!({
                    "type": "minecraft:ore",
                    "config": {
                        "size": found.size,
                        "discard_chance_on_air_exposure": 0.0,
                        "targets": targets.collect::<Vec<_>>(),
                    },
                }),
            ),
            (
                format!("data/{id}/worldgen/placed_feature/{block}.json"),
                json!({
                    "feature": full,
                    "placement": [
                        {"type": "minecraft:count", "count": found.veins},
                        {"type": "minecraft:in_square"},
                        {"type": "minecraft:height_range", "height": {
                            "type": "minecraft:uniform",
                            "min_inclusive": {"absolute": low},
                            "max_inclusive": {"absolute": high},
                        }},
                        {"type": "minecraft:biome"},
                    ],
                }),
            ),
            (
                format!("data/{id}/neoforge/biome_modifier/{block}.json"),
                json!({
                    "type": "neoforge:add_features",
                    "biomes": biomes,
                    "features": full,
                    "step": "underground_ores",
                }),
            ),
        ]);
    }
    files
}
