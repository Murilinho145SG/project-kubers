//! Tools, weapons and armor, and what they are made of. The game has a kind of
//! its own for each, whose numbers are worked out here.

use std::collections::BTreeMap;

use kubers_core::KrsBlow;
use serde::Deserialize;
use serde_json::{Value as Json, json};

use crate::data::ingredient;
use crate::manifest::{Item, Manifest, Tier, is_id};

/// What tools and armor can be made of.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Material {
    /// How often a tool can be used.
    durability: u16,
    /// What it can break: the same as tools of that.
    #[serde(default = "iron")]
    level: Tier,
    /// How fast it breaks what it is for: iron has 6.
    #[serde(default = "iron_speed")]
    speed: f32,
    /// What it adds to the damage of all its tools, in half hearts: iron has 2.
    #[serde(default = "iron_damage")]
    damage: f32,
    /// How good the enchantments are that it gets: iron has 14.
    #[serde(default = "iron_enchanting")]
    enchanting: u8,
    /// The item that mends it on an anvil.
    repair: Option<String>,
    armor: Option<Armor>,
}

fn iron() -> Tier {
    Tier::Iron
}

fn iron_speed() -> f32 {
    6.0
}

fn iron_damage() -> f32 {
    2.0
}

fn iron_enchanting() -> u8 {
    14
}

/// How well each piece protects, in half shields.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Armor {
    #[serde(default)]
    helmet: u8,
    #[serde(default)]
    chestplate: u8,
    #[serde(default)]
    leggings: u8,
    #[serde(default)]
    boots: u8,
    /// How long it lasts: iron has 15, diamond 33.
    #[serde(default = "iron_armor")]
    lasts: u8,
    /// Against heavy blows: diamond has 2.
    #[serde(default)]
    toughness: f32,
    /// How much of a push it takes away, up to 1: netherite has 0.1.
    #[serde(default)]
    steadiness: f32,
}

fn iron_armor() -> u8 {
    15
}

/// What a tool is for.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ToolKind {
    Axe,
    Hoe,
    Pickaxe,
    Shovel,
    Sword,
}

/// Where armor is worn.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Piece {
    Helmet,
    Chestplate,
    Leggings,
    Boots,
}

/// What players do without a tool: how much a blow hurts, and how many there are
/// in a second.
const OWN: f32 = 1.0;
const OWN_PACE: f32 = 4.0;

/// The numbers of a material, wherever they are from.
struct Numbers {
    durability: u16,
    level: &'static str,
    speed: f32,
    damage: f32,
    enchanting: u8,
    /// The tag of what mends it.
    repair: String,
}

/// The game's own: how long it lasts, how fast it is, what it adds to the damage,
/// and how well it can be enchanted.
const OF_THE_GAME: [(&str, u16, f32, f32, u8); 7] = [
    ("wooden", 59, 2.0, 0.0, 15),
    ("stone", 131, 4.0, 1.0, 5),
    ("copper", 190, 5.0, 1.0, 13),
    ("iron", 250, 6.0, 2.0, 14),
    ("diamond", 1561, 8.0, 3.0, 10),
    ("gold", 32, 12.0, 0.0, 22),
    ("netherite", 2031, 9.0, 4.0, 15),
];

fn numbers(manifest: &Manifest, name: &str) -> Option<Numbers> {
    if let Some(own) = manifest.materials.get(name) {
        return Some(Numbers {
            durability: own.durability,
            level: match own.level {
                Tier::Wood => "wooden",
                Tier::Stone => "stone",
                Tier::Iron => "iron",
                Tier::Diamond => "diamond",
                Tier::Netherite => "netherite",
            },
            speed: own.speed,
            damage: own.damage,
            enchanting: own.enchanting,
            repair: format!("{}:repairs_{name}", manifest.id),
        });
    }
    let name = if name == "wood" { "wooden" } else { name };
    let (level, durability, speed, damage, enchanting) =
        *OF_THE_GAME.iter().find(|(id, ..)| *id == name)?;
    Some(Numbers {
        durability,
        level,
        speed,
        damage,
        enchanting,
        repair: format!("minecraft:{level}_tool_materials"),
    })
}

/// Finds what is wrong with materials and what is made of them.
pub(crate) fn check(manifest: &Manifest) -> Result<(), String> {
    for (id, material) in &manifest.materials {
        if !is_id(id) || material.durability == 0 {
            return Err(format!("the material \"{id}\" makes no sense"));
        }
        if let Some(repair) = &material.repair {
            ingredient(manifest, repair)
                .map_err(|error| format!("the material \"{id}\": {error}"))?;
        }
    }
    manifest.items.iter().try_for_each(|(id, item)| {
        check_item(manifest, item).map_err(|error| format!("\"{id}\" {error}"))
    })
}

fn check_item(manifest: &Manifest, item: &Item) -> Result<(), String> {
    if item.tool.is_none() && item.armor.is_none() {
        return match (&item.material, item.damage, item.attacks) {
            (None, None, None) => Ok(()),
            _ => Err("is no tool and no armor, so nothing comes of its material".to_owned()),
        };
    }
    if item.tool.is_some() && item.armor.is_some() || item.food.is_some() {
        return Err("cannot be several things at once".to_owned());
    }
    if item.durability.is_some() {
        return Err("lasts as long as its material does".to_owned());
    }
    let Some(material) = &item.material else {
        return Err("does not say its material".to_owned());
    };
    if numbers(manifest, material).is_none() {
        return Err(format!("is made of \"{material}\", which there is not"));
    }
    let own = manifest.materials.get(material);
    if item.armor.is_some() && own.is_none_or(|own| own.armor.is_none()) {
        return Err(format!(
            "is armor, but its material \"{material}\" has no armor(helmet = 2, ...)"
        ));
    }
    Ok(())
}

impl Item {
    /// The game holds these like a stick, not flat on the hand.
    pub(crate) fn is_tool(&self) -> bool {
        self.tool.is_some()
    }

    /// How many fit in one slot.
    pub(crate) fn stacks_to(&self) -> u8 {
        if self.tool.is_some() || self.armor.is_some() || self.durability.is_some() {
            1
        } else {
            self.stack
        }
    }

    /// For kubers' part in the game, which makes a tool of it.
    pub(crate) fn tool_json(&self, manifest: &Manifest) -> Json {
        let material = self.material.as_ref();
        let (Some(kind), Some(of)) = (self.tool, material.and_then(|id| numbers(manifest, id)))
        else {
            return Json::Null;
        };
        let [base, slower] = self.base(kind, &of);
        json!({
            "kind": match kind {
                ToolKind::Sword => "sword",
                ToolKind::Axe => "axe",
                ToolKind::Pickaxe => "pickaxe",
                ToolKind::Shovel => "shovel",
                ToolKind::Hoe => "hoe",
            },
            "wrong": format!("minecraft:incorrect_for_{}_tool", of.level),
            "durability": of.durability,
            "speed": of.speed,
            "bonus": of.damage,
            "enchanting": of.enchanting,
            "repair": of.repair,
            "damage": base,
            "attacks": slower,
        })
    }

    /// What it adds to a player's own damage and pace, before the material.
    fn base(&self, kind: ToolKind, of: &Numbers) -> [f32; 2] {
        // What the game gives its own of iron or alike.
        let (base, slower) = match kind {
            ToolKind::Sword => (3.0, -2.4),
            ToolKind::Axe => (6.0, -3.1),
            ToolKind::Pickaxe => (1.0, -2.8),
            ToolKind::Shovel => (1.5, -3.0),
            // Hoes are no weapons, whatever they are made of.
            ToolKind::Hoe => (-of.damage, -1.0),
        };
        let base = self.damage.map_or(base, |damage| damage - OWN - of.damage);
        let slower = self.attacks.map_or(slower, |attacks| attacks - OWN_PACE);
        [base, slower]
    }

    /// For kubers' own engine, which only wants to know what comes of a blow.
    pub(crate) fn blow(&self, manifest: &Manifest) -> Option<KrsBlow> {
        let of = numbers(manifest, self.material.as_ref()?)?;
        let [base, slower] = self.base(self.tool?, &of);
        Some(KrsBlow {
            damage: OWN + base + of.damage,
            pace: OWN_PACE + slower,
        })
    }

    /// The same for armor.
    pub(crate) fn armor_json(&self, manifest: &Manifest) -> Json {
        let name = self.material.as_deref().unwrap_or_default();
        let material = manifest.materials.get(name);
        let (Some(piece), Some(material)) = (self.armor, material) else {
            return Json::Null;
        };
        let Some(armor) = &material.armor else {
            return Json::Null;
        };
        let (piece, protects) = match piece {
            Piece::Helmet => ("helmet", armor.helmet),
            Piece::Chestplate => ("chestplate", armor.chestplate),
            Piece::Leggings => ("leggings", armor.leggings),
            Piece::Boots => ("boots", armor.boots),
        };
        json!({
            "piece": piece,
            "protects": protects,
            "lasts": armor.lasts,
            "enchanting": material.enchanting,
            "toughness": armor.toughness,
            "steadiness": armor.steadiness,
            "repair": format!("{}:repairs_{name}", manifest.id),
            "looks": name,
        })
    }
}

/// Which pictures of worn armor a mod needs, by their paths.
pub(crate) fn pictures(manifest: &Manifest) -> impl Iterator<Item = String> {
    let id = &manifest.id;
    manifest.items.values().filter_map(move |item| {
        let layer = match item.armor? {
            Piece::Leggings => "humanoid_leggings",
            _ => "humanoid",
        };
        let material = item.material.as_ref()?;
        Some(format!(
            "assets/{id}/textures/entity/equipment/{layer}/{material}.png"
        ))
    })
}

/// The files that the game wants: how worn armor looks, and which items are what.
/// `has` tells whether the mod brings a file.
pub(crate) fn files(manifest: &Manifest, has: impl Fn(&str) -> bool) -> BTreeMap<String, Json> {
    let id = &manifest.id;
    let mut files = BTreeMap::new();
    for (name, material) in &manifest.materials {
        let repair = material.repair.as_ref();
        let mends: Vec<_> = repair
            .and_then(|repair| ingredient(manifest, repair).ok())
            .into_iter()
            .collect();
        files.insert(
            format!("data/{id}/tags/item/repairs_{name}.json"),
            json!({"values": mends}),
        );
        if material.armor.is_some() {
            let layers = ["humanoid", "humanoid_baby", "humanoid_leggings"];
            let layers: BTreeMap<_, _> = layers
                .into_iter()
                .filter(|layer| {
                    has(&format!(
                        "assets/{id}/textures/entity/equipment/{layer}/{name}.png"
                    ))
                })
                .map(|layer| (layer, json!([{"texture": format!("{id}:{name}")}])))
                .collect();
            files.insert(
                format!("assets/{id}/equipment/{name}.json"),
                json!({"layers": layers}),
            );
        }
    }
    let mut tags: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (name, item) in &manifest.items {
        let tool = item.tool.map(|tool| match tool {
            ToolKind::Axe => "axes",
            ToolKind::Hoe => "hoes",
            ToolKind::Pickaxe => "pickaxes",
            ToolKind::Shovel => "shovels",
            ToolKind::Sword => "swords",
        });
        let armor = item.armor.map(|piece| match piece {
            Piece::Helmet => "head_armor",
            Piece::Chestplate => "chest_armor",
            Piece::Leggings => "leg_armor",
            Piece::Boots => "foot_armor",
        });
        for tag in tool.into_iter().chain(armor) {
            tags.entry(tag).or_default().push(format!("{id}:{name}"));
        }
    }
    for (tag, items) in tags {
        let path = format!("data/minecraft/tags/item/{tag}.json");
        files.insert(path, json!({"values": items}));
    }
    files
}

#[cfg(test)]
mod tests {
    use super::files;
    use crate::manifest;

    const RUBIES: &str = r#"
        id = "rubies"
        name = "Rubies"
        version = "1"
        [materials.ruby]
        durability = 900
        level = "diamond"
        damage = 3
        repair = "ruby"
        armor = { helmet = 3, chestplate = 7, leggings = 6, boots = 3 }
        [items.ruby]
        name = "Ruby"
        [items.sword]
        name = "Sword"
        tool = "sword"
        material = "ruby"
        [items.dagger]
        name = "Dagger"
        tool = "sword"
        material = "iron"
        damage = 4
        attacks = 2.5
        [items.boots]
        name = "Boots"
        armor = "boots"
        material = "ruby"
    "#;

    #[test]
    fn tools_have_the_numbers_of_their_material() {
        let manifest = manifest::parse_toml(RUBIES).expect("it is right");
        let sword = manifest.items["sword"].tool_json(&manifest);
        assert_eq!(sword["durability"], 900);
        assert_eq!(sword["wrong"], "minecraft:incorrect_for_diamond_tool");
        // With the hand's own 1 and the material's 3, it is 7 like the game's of
        // diamond.
        assert_eq!(sword["damage"], 3.0);
        assert_eq!(manifest.items["sword"].stacks_to(), 1);

        let dagger = manifest.items["dagger"].tool_json(&manifest);
        assert_eq!(
            (&dagger["damage"], &dagger["attacks"]),
            (&1.0.into(), &(-1.5).into())
        );

        let files = files(&manifest, |file| !file.contains("baby"));
        assert_eq!(
            files["data/rubies/tags/item/repairs_ruby.json"]["values"][0],
            "rubies:ruby"
        );
        let layers = &files["assets/rubies/equipment/ruby.json"]["layers"];
        assert_eq!(layers.as_object().map(serde_json::Map::len), Some(2));
        let swords = &files["data/minecraft/tags/item/swords.json"]["values"];
        assert_eq!(swords.as_array().map(Vec::len), Some(2));
    }

    #[test]
    fn gear_of_nothing_is_named() {
        for (wrong, by, what) in [
            ("material = \"iron\"", "material = \"cheese\"", "cheese"),
            ("material = \"iron\"", "", "material"),
            ("armor = { h", "#", "material \"ruby\""),
        ] {
            let error = manifest::parse_toml(&RUBIES.replacen(wrong, by, 1)).expect_err(what);
            assert!(error.contains(what), "{error}");
        }
    }
}
