//! What a mod makes different about things that are there without it: items,
//! blocks and creatures of the game or of other mods, and their recipes.

use std::collections::{BTreeMap, BTreeSet};

use kubers_core::KrsQuestion;
use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};

use crate::data::{Drop, loot_of_block, loot_of_mob};
use crate::manifest::{Food, Manifest};

/// All of it, by whole names.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Changes {
    #[serde(default)]
    items: BTreeMap<String, Item>,
    #[serde(default)]
    blocks: BTreeMap<String, Block>,
    #[serde(default)]
    mobs: BTreeMap<String, Mob>,
    /// Recipes that are not to be there any more.
    #[serde(default)]
    without_recipes: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Item {
    stack: Option<u8>,
    durability: Option<u16>,
    food: Option<Food>,
    glint: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Block {
    /// How long it takes to break. Below 0 it cannot be broken, as bedrock.
    hardness: Option<f32>,
    /// How well it stands explosions: stone has 6, obsidian 1200.
    resistance: Option<f32>,
    light: Option<u8>,
    #[serde(skip_serializing)]
    drops: Option<Vec<Drop>>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Mob {
    health: Option<f32>,
    damage: Option<f32>,
    speed: Option<f32>,
    size: Option<f32>,
    #[serde(skip_serializing)]
    drops: Option<Vec<Drop>>,
}

impl Changes {
    /// How well blocks stand explosions now, by their whole names.
    pub(crate) fn resistances(&self) -> BTreeMap<String, f32> {
        let blocks = self.blocks.iter();
        blocks
            .filter_map(|(id, block)| Some((id.clone(), block.resistance?)))
            .collect()
    }
}

/// Something that a mod may have a say in.
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Question {
    Break,
    Place,
    Use,
    Hurt,
    Spawn,
    Chat,
}

impl From<Question> for KrsQuestion {
    fn from(question: Question) -> Self {
        match question {
            Question::Break => Self::Break,
            Question::Place => Self::Place,
            Question::Use => Self::Use,
            Question::Hurt => Self::Hurt,
            Question::Spawn => Self::Spawn,
            Question::Chat => Self::Chat,
        }
    }
}

/// Whether a number that need not be there is within bounds.
fn is_within(number: Option<f32>, low: f32, high: f32) -> bool {
    number.is_none_or(|number| (low..=high).contains(&number))
}

impl Item {
    fn check(&self) -> Result<(), String> {
        if self.stack.is_some_and(|stack| !(1..=99).contains(&stack)) {
            return Err("stack goes from 1 to 99".to_owned());
        }
        if self.durability == Some(0) {
            return Err("durability is at least 1".to_owned());
        }
        if self.durability.is_some() && self.stack.is_some_and(|stack| stack > 1) {
            return Err("what wears out does not stack".to_owned());
        }
        if !is_within(self.food.as_ref().map(|food| food.saturation), 0.0, 100.0) {
            return Err("its saturation makes no sense".to_owned());
        }
        Ok(())
    }
}

impl Block {
    fn check(&self, manifest: &Manifest) -> Result<(), String> {
        if !is_within(self.hardness, -1.0, 1e6) || !is_within(self.resistance, 0.0, 1e7) {
            return Err("its hardness or resistance makes no sense".to_owned());
        }
        if self.light.is_some_and(|light| light > 15) {
            return Err("its light is over 15".to_owned());
        }
        let mut drops = self.drops.iter().flatten();
        drops.try_for_each(|drop| drop.check(manifest))
    }
}

impl Mob {
    fn check(&self, manifest: &Manifest) -> Result<(), String> {
        // As far as the game goes.
        if !is_within(self.health, 1.0, 1024.0) {
            return Err("health goes from 1 to 1024".to_owned());
        }
        if !is_within(self.damage, 0.0, 2048.0) || !is_within(self.speed, 0.0, 2.0) {
            return Err("damage goes from 0 to 2048, and speed from 0 to 2".to_owned());
        }
        if !is_within(self.size, 0.0625, 16.0) {
            return Err("size goes from 0.0625 to 16".to_owned());
        }
        let mut drops = self.drops.iter().flatten();
        drops.try_for_each(|drop| drop.check(manifest))
    }
}

impl Changes {
    fn names(&self) -> impl Iterator<Item = &String> {
        let recipes = self.without_recipes.iter();
        let names = self.items.keys().chain(self.blocks.keys());
        names.chain(self.mobs.keys()).chain(recipes)
    }

    /// The other mods whose things are changed. Files of this one have to come
    /// after theirs.
    pub(crate) fn others(&self) -> BTreeSet<&str> {
        let of = self.names().filter_map(|name| name.split_once(':'));
        of.map(|(of, _)| of)
            .filter(|of| *of != "minecraft")
            .collect()
    }

    /// For kubers' part in the game: what is no matter of files.
    pub(crate) fn json(&self) -> Json {
        json!({"items": self.items, "blocks": self.blocks, "mobs": self.mobs})
    }
}

pub(crate) fn check(manifest: &Manifest) -> Result<(), String> {
    let changes = &manifest.changes;
    for name in changes.names() {
        manifest.full_name(name)?;
        let of = name.split_once(':').map(|(of, _)| of);
        if of.is_none_or(|of| of == manifest.id) {
            return Err(format!(
                "\"{name}\" is the mod's own, so what it is like is told at its struct, not with game.change"
            ));
        }
    }
    let named = |name: &String| {
        let name = name.clone();
        move |error| format!("the changes of \"{name}\": {error}")
    };
    for (name, item) in &changes.items {
        item.check().map_err(named(name))?;
    }
    for (name, block) in &changes.blocks {
        block.check(manifest).map_err(named(name))?;
    }
    for (name, mob) in &changes.mobs {
        mob.check(manifest).map_err(named(name))?;
    }
    Ok(())
}

/// The files that take the place of others, by their paths.
pub(crate) fn files(manifest: &Manifest) -> BTreeMap<String, Json> {
    let changes = &manifest.changes;
    // Whole names have a `:`, for they have been checked.
    let path = |name: &str, folder: &str| {
        let (of, name) = name.split_once(':').unwrap_or_default();
        format!("data/{of}/{folder}/{name}.json")
    };
    let blocks = changes.blocks.iter().filter_map(|(name, block)| {
        let drops = block.drops.as_ref()?;
        let loot = loot_of_block(manifest, drops, false);
        Some((path(name, "loot_table/blocks"), loot))
    });
    let mobs = changes.mobs.iter().filter_map(|(name, mob)| {
        let drops = mob.drops.as_ref()?;
        Some((
            path(name, "loot_table/entities"),
            loot_of_mob(manifest, drops),
        ))
    });
    let recipes = changes.without_recipes.iter().map(|name| {
        // NeoForge passes over a file with a condition that is never met.
        let never = json!({"neoforge:conditions": [{"type": "neoforge:never"}]});
        (path(name, "recipe"), never)
    });
    blocks.chain(mobs).chain(recipes).collect()
}

#[cfg(test)]
mod tests {
    use super::files;
    use crate::manifest;

    const HARD: &str = r#"
        id = "hard"
        name = "Hard"
        version = "1"
        asks = ["break", "hurt"]
        [changes]
        without_recipes = ["minecraft:tnt"]
        [changes.mobs."minecraft:zombie"]
        health = 60
        drops = [{ item = "minecraft:bone" }]
        [changes.blocks."create:cogwheel"]
        hardness = 9
        [changes.items."minecraft:ender_pearl"]
        stack = 64
    "#;

    #[test]
    fn what_others_have_is_changed() {
        let manifest = manifest::parse_toml(HARD).expect("it is right");
        let files = files(&manifest);
        let zombie = &files["data/minecraft/loot_table/entities/zombie.json"];
        assert_eq!(zombie["pools"][0]["entries"][0]["name"], "minecraft:bone");
        assert!(files.contains_key("data/minecraft/recipe/tnt.json"));
        assert_eq!(files.len(), 2);
        let told = manifest.changes.json();
        assert_eq!(told["items"]["minecraft:ender_pearl"]["stack"], 64);
        assert_eq!(
            manifest.changes.others().into_iter().collect::<Vec<_>>(),
            ["create"]
        );
    }

    #[test]
    fn what_cannot_be_changed_so_is_said() {
        for (wrong, by, what) in [
            ("minecraft:ender_pearl", "pearl", "\"pearl\""),
            ("stack = 64", "stack = 100", "99"),
            ("health = 60", "health = 0", "minecraft:zombie"),
            ("[\"break\"", "[\"brake\"", "brake"),
        ] {
            let error = manifest::parse_toml(&HARD.replacen(wrong, by, 1)).expect_err(what);
            assert!(error.contains(what), "{error}");
        }
    }
}
