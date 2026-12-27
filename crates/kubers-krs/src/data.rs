//! What a mod adds to the rules of the world: recipes, and what blocks drop. The
//! game has files of its own for these, which are made here out of what the mod says that there is.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use serde_json::{Value as Json, json};

use crate::manifest::{Block, Manifest, Tier, Tool, whole_name};

/// A way to make something.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Recipe {
    pub(crate) makes: String,
    #[serde(default = "one")]
    count: u8,
    /// How the ingredients lie on a crafting table, a letter each.
    shape: Option<Vec<String>>,
    /// What the letters stand for.
    #[serde(default, rename = "where")]
    letters: BTreeMap<char, String>,
    /// The ingredients, when it does not matter how they lie.
    from: Option<Vec<String>>,
    /// What goes in a furnace.
    smelt: Option<String>,
    /// How long that takes.
    #[serde(default = "ten")]
    seconds: u16,
    /// What the player learns from it.
    #[serde(default)]
    experience: f32,
}

fn one() -> u8 {
    1
}

fn ten() -> u16 {
    10
}

/// Something that a block leaves.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Drop {
    item: String,
    #[serde(default)]
    count: Count,
    /// How likely it is, up to 1.
    #[serde(default = "always")]
    chance: f32,
}

/// How many: always as many, or from the one to the other.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(untagged)]
enum Count {
    Always(u8),
    Between([u8; 2]),
}

impl Default for Count {
    fn default() -> Self {
        Self::Always(1)
    }
}

impl Count {
    fn json(self) -> Json {
        match self {
            Self::Always(count) => json!(count),
            Self::Between([min, max]) => {
                json!({"type": "minecraft:uniform", "min": min, "max": max})
            }
        }
    }
}

fn always() -> f32 {
    1.0
}

impl Drop {
    pub(crate) fn check(&self, manifest: &Manifest) -> Result<(), String> {
        manifest.full_name(&self.item)?;
        if !(self.chance > 0.0 && self.chance <= 1.0) {
            return Err("a chance goes from 0 to 1".to_owned());
        }
        match self.count {
            Count::Between([low, high]) if low > high => {
                Err("a count goes from the smaller to the larger number".to_owned())
            }
            _ => Ok(()),
        }
    }

    /// What a creature leaves. Tools with looting get more of it.
    pub(crate) fn pool_of_mob(&self, manifest: &Manifest) -> Json {
        json!({
            "rolls": 1,
            "entries": [{
                "type": "minecraft:item",
                "name": manifest.full_name(&self.item).unwrap_or_default(),
                "functions": [
                    {"function": "minecraft:set_count", "count": self.count.json()},
                    {
                        "function": "minecraft:enchanted_count_increase",
                        "enchantment": "minecraft:looting",
                        "count": {"type": "minecraft:uniform", "min": 0, "max": 1},
                    },
                ],
            }],
            "conditions": [
                {"condition": "minecraft:random_chance", "chance": self.chance},
            ],
        })
    }

    /// Ores leave more to tools with fortune, and nothing but themselves to
    /// those with silk touch.
    fn pool(&self, manifest: &Manifest, is_ore: bool) -> Json {
        let mut functions =
            vec![json!({"function": "minecraft:set_count", "count": self.count.json()})];
        let mut conditions = vec![
            json!({"condition": "minecraft:survives_explosion"}),
            json!({"condition": "minecraft:random_chance", "chance": self.chance}),
        ];
        if is_ore {
            functions.push(json!({
                "function": "minecraft:apply_bonus",
                "enchantment": "minecraft:fortune",
                "formula": "minecraft:ore_drops",
            }));
            conditions.push(json!({"condition": "minecraft:inverted", "term": with_silk_touch()}));
        }
        json!({
            "rolls": 1,
            "entries": [{
                "type": "minecraft:item",
                "name": manifest.full_name(&self.item).unwrap_or_default(),
                "functions": functions,
            }],
            "conditions": conditions,
        })
    }
}

impl Recipe {
    pub(crate) fn check(&self, manifest: &Manifest) -> Result<(), String> {
        manifest.full_name(&self.makes)?;
        if !(1..=99).contains(&self.count) {
            return Err("it makes from 1 to 99".to_owned());
        }
        match (&self.shape, &self.from, &self.smelt) {
            (Some(shape), None, None) => self.check_shape(shape),
            (None, Some(from), None) if (1..=9).contains(&from.len()) => Ok(()),
            (None, Some(_), None) => Err("it takes from 1 to 9 ingredients".to_owned()),
            (None, None, Some(_)) => Ok(()),
            _ => Err("it needs one of these: shape, from or smelt".to_owned()),
        }?;
        self.ingredients()
            .try_for_each(|name| ingredient(manifest, name).map(drop))
    }

    fn check_shape(&self, shape: &[String]) -> Result<(), String> {
        let width = shape.first().map_or(0, |row| row.chars().count());
        let is_even = shape.iter().all(|row| row.chars().count() == width);
        if !(1..=3).contains(&shape.len()) || !(1..=3).contains(&width) || !is_even {
            return Err("its shape has up to 3 rows, all as long, of up to 3 letters".to_owned());
        }
        let used: BTreeSet<char> = shape.iter().flat_map(|row| row.chars()).collect();
        let is_letter = |letter: &&char| **letter != ' ';
        if let Some(letter) = used
            .iter()
            .filter(is_letter)
            .find(|letter| !self.letters.contains_key(letter))
        {
            return Err(format!("it does not say what \"{letter}\" is"));
        }
        // The game refuses these.
        match self
            .letters
            .keys()
            .find(|letter| !used.contains(letter) || **letter == ' ')
        {
            Some(letter) => Err(format!(
                "it says what \"{letter}\" is, which its shape does not have"
            )),
            None if used.iter().all(|letter| *letter == ' ') => {
                Err("its shape is empty".to_owned())
            }
            None => Ok(()),
        }
    }

    fn ingredients(&self) -> impl Iterator<Item = &String> {
        let from = self.from.iter().flatten();
        self.letters.values().chain(from).chain(&self.smelt)
    }

    fn json(&self, manifest: &Manifest) -> Json {
        let named = |name: &String| ingredient(manifest, name).unwrap_or_default();
        let result = json!({
            "id": manifest.full_name(&self.makes).unwrap_or_default(),
            "count": self.count,
        });
        if let Some(shape) = &self.shape {
            let key: BTreeMap<_, _> = self
                .letters
                .iter()
                .map(|(letter, name)| (letter.to_string(), named(name)))
                .collect();
            json!({
                "type": "minecraft:crafting_shaped",
                "category": "misc",
                "pattern": shape,
                "key": key,
                "result": result,
            })
        } else if let Some(smelt) = &self.smelt {
            json!({
                "type": "minecraft:smelting",
                "category": "misc",
                "ingredient": named(smelt),
                "cookingtime": u32::from(self.seconds) * 20,
                "experience": self.experience,
                "result": result,
            })
        } else {
            let from: Vec<_> = self.from.iter().flatten().map(named).collect();
            json!({
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "ingredients": from,
                "result": result,
            })
        }
    }
}

/// An item, or with a `#` any of a tag's.
pub(crate) fn ingredient(manifest: &Manifest, name: &str) -> Result<String, String> {
    match name.strip_prefix('#') {
        Some(tag) if tag.contains(':') => Ok(format!("#{}", whole_name(tag)?)),
        Some(tag) => Err(format!("the game's tags are called \"#minecraft:{tag}\"")),
        None => manifest.full_name(name),
    }
}

/// All the files, by their paths.
pub(crate) fn files(manifest: &Manifest) -> BTreeMap<String, Json> {
    let id = &manifest.id;
    let mut files = BTreeMap::new();
    let mut made: BTreeMap<&str, u32> = BTreeMap::new();
    for recipe in &manifest.recipes {
        let name = recipe.makes.rsplit([':', '/']).next().unwrap_or_default();
        let number = made.entry(name).or_default();
        *number += 1;
        let path = format!("data/{id}/recipe/{name}_{number}.json");
        files.insert(path, recipe.json(manifest));
    }

    let mut tags: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (block, about) in &manifest.blocks {
        let path = format!("data/{id}/loot_table/blocks/{block}.json");
        files.insert(path, loot(manifest, block, about));
        for (of, tag) in tags_of(about) {
            let path = format!("data/{of}/tags/block/{tag}.json");
            tags.entry(path).or_default().push(format!("{id}:{block}"));
        }
    }
    for (path, blocks) in tags {
        files.insert(path, json!({"values": blocks}));
    }
    files
}

fn with_silk_touch() -> Json {
    json!({
        "condition": "minecraft:match_tool",
        "predicate": {"predicates": {"minecraft:enchantments": [
            {"enchantments": "minecraft:silk_touch", "levels": {"min": 1}},
        ]}},
    })
}

/// What a creature of others is to leave.
pub(crate) fn loot_of_mob(manifest: &Manifest, drops: &[Drop]) -> Json {
    let pools: Vec<_> = drops
        .iter()
        .map(|drop| drop.pool_of_mob(manifest))
        .collect();
    json!({"type": "minecraft:entity", "pools": pools})
}

/// What a block leaves. Of an ore there is more with the right enchantment.
pub(crate) fn loot_of_block(manifest: &Manifest, drops: &[Drop], is_ore: bool) -> Json {
    let pools: Vec<_> = drops
        .iter()
        .map(|drop| drop.pool(manifest, is_ore))
        .collect();
    json!({"type": "minecraft:block", "pools": pools})
}

fn loot(manifest: &Manifest, block: &str, about: &Block) -> Json {
    let itself = [Drop {
        item: block.to_owned(),
        count: Count::default(),
        chance: always(),
    }];
    let drops = about.drops.as_deref().unwrap_or(&itself);
    // What lies in the ground and leaves something else is an ore.
    let is_ore = about.found.is_some() && about.drops.is_some();
    let mut loot = loot_of_block(manifest, drops, is_ore);
    if let (true, Some(pools)) = (is_ore, loot["pools"].as_array_mut()) {
        let mut whole = itself[0].pool(manifest, false);
        whole["conditions"] = json!([with_silk_touch()]);
        pools.push(whole);
    }
    loot
}

/// Where the game looks for which tool a block takes.
fn tags_of(block: &Block) -> impl Iterator<Item = (&'static str, String)> {
    let tool = block.tool.map(|tool| {
        let tool = match tool {
            Tool::Axe => "axe",
            Tool::Hoe => "hoe",
            Tool::Pickaxe => "pickaxe",
            Tool::Shovel => "shovel",
        };
        ("minecraft", format!("mineable/{tool}"))
    });
    let tier = block.tier.and_then(|tier| match tier {
        // Any will do.
        Tier::Wood => None,
        Tier::Stone => Some(("minecraft", "needs_stone_tool".to_owned())),
        Tier::Iron => Some(("minecraft", "needs_iron_tool".to_owned())),
        Tier::Diamond => Some(("minecraft", "needs_diamond_tool".to_owned())),
        // Nothing of the game's own needs that.
        Tier::Netherite => Some(("neoforge", "needs_netherite_tool".to_owned())),
    });
    tool.into_iter().chain(tier)
}
