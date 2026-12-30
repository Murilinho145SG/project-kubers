//! Creatures. The game's part gives them life; what it needs to know is worked out
//! here, with the files that the game has for them.

use std::collections::BTreeMap;

use kubers_core::{KrsItem, KrsMob};
use serde::Deserialize;
use serde_json::{Value as Json, json};

use crate::data::{Drop, ingredient, loot_of_mob};
use crate::manifest::{Manifest, Name};

/// A kind of creature that a mod adds.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Mob {
    pub(crate) name: Name,
    kind: Kind,
    #[serde(default)]
    body: Body,
    /// In half hearts, as is the damage. A zombie has 20.
    #[serde(default = "zombie_health")]
    health: f32,
    /// What its blows do. Without, it never fights.
    #[serde(default)]
    damage: f32,
    /// How fast it walks: a zombie has 0.23.
    #[serde(default = "zombie_speed")]
    speed: f32,
    /// How wide and high a body of its own is, in blocks.
    #[serde(rename = "box")]
    room: Option<[f32; 2]>,
    /// How large it is, beside those of the game with the same body.
    #[serde(default = "same_size")]
    size: f32,
    /// What players learn from killing it.
    #[serde(default = "zombie_experience")]
    experience: u16,
    /// The item that animals follow, and have young from.
    food: Option<String>,
    #[serde(default)]
    drops: Vec<Drop>,
    /// The creature it sounds like, if not the one with the same body.
    sounds: Option<String>,
    /// Whether the program is told of each one once a second.
    #[serde(default)]
    thinks: bool,
    found: Option<Found>,
}

fn zombie_health() -> f32 {
    20.0
}

fn zombie_speed() -> f32 {
    0.23
}

fn same_size() -> f32 {
    1.0
}

fn zombie_experience() -> u16 {
    5
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    /// Goes for players, and comes when it is dark.
    Monster,
    /// Comes on grass, and stays.
    Animal,
}

/// Those of the game that a creature can be built like.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Body {
    #[default]
    Player,
    Pig,
    Cow,
    Chicken,
    Spider,
    Creeper,
    /// The author's: see [`bodies`](crate::bodies).
    Own,
}

impl Body {
    /// For the game's part.
    fn name(self) -> &'static str {
        match self {
            Self::Player => "zombie",
            Self::Pig => "pig",
            Self::Cow => "cow",
            Self::Chicken => "chicken",
            Self::Spider => "spider",
            Self::Creeper => "creeper",
            Self::Own => "own",
        }
    }

    /// How wide and high it is in the game, before any other size.
    fn room(self) -> [f32; 2] {
        match self {
            Self::Player | Self::Own => [0.6, 1.95],
            Self::Pig => [0.9, 0.9],
            Self::Cow => [0.9, 1.4],
            Self::Chicken => [0.4, 0.7],
            Self::Spider => [1.4, 0.9],
            Self::Creeper => [0.6, 1.7],
        }
    }
}

/// Where the game brings them by itself.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Found {
    /// A biome, or a tag of some.
    #[serde(default = "overworld")]
    biomes: String,
    /// How often, beside the others there: zombies have 95, cows 8.
    often: u16,
    /// How many come together.
    #[serde(default = "alone")]
    group: [u8; 2],
}

fn overworld() -> String {
    "#minecraft:is_overworld".to_owned()
}

fn alone() -> [u8; 2] {
    [1, 1]
}

/// What the item is called that brings one.
pub(crate) fn egg(mob: &str) -> String {
    format!("{mob}_spawn_egg")
}

impl Mob {
    pub(crate) fn has_own_body(&self) -> bool {
        matches!(self.body, Body::Own)
    }

    pub(crate) fn has_box(&self) -> bool {
        self.room.is_some()
    }

    /// The one of the game that sounds and eggs go by.
    fn like(&self) -> &'static str {
        match (self.body, self.kind) {
            (Body::Own, Kind::Monster) => "zombie",
            (Body::Own, Kind::Animal) => "pig",
            (body, _) => body.name(),
        }
    }

    fn room(&self) -> [f32; 2] {
        self.room.unwrap_or_else(|| self.body.room())
    }

    /// The creature that it sounds like.
    fn sounds(&self) -> String {
        let own = || format!("minecraft:{}", self.like());
        self.sounds.clone().unwrap_or_else(own)
    }

    /// For kubers' own engine, with the item that brings one. `animations` are
    /// what those of its body are called.
    pub(crate) fn plain(
        &self,
        manifest: &Manifest,
        id: &str,
        animations: Vec<String>,
    ) -> (KrsMob, KrsItem) {
        let food = self.food.as_ref();
        let mob = KrsMob {
            id: id.to_owned(),
            egg: egg(id),
            is_monster: self.kind == Kind::Monster,
            room: self.room().map(|side| side * self.size),
            health: self.health,
            damage: self.damage,
            speed: self.speed,
            food: food.and_then(|food| ingredient(manifest, food).ok()),
            sounds: self.sounds(),
            animations,
            thinks: self.thinks,
            loot: loot_of_mob(manifest, &self.drops).to_string(),
        };
        let egg = KrsItem {
            id: egg(id),
            stack: 64,
            is_usable: false,
            is_food: false,
            blow: None,
        };
        (mob, egg)
    }

    pub(crate) fn check(&self, manifest: &Manifest) -> Result<(), String> {
        // As far as the game goes.
        if !(1.0..=1024.0).contains(&self.health) {
            return Err("health goes from 1 to 1024".to_owned());
        }
        if !(0.0..=2048.0).contains(&self.damage) || !(0.0..=2.0).contains(&self.speed) {
            return Err("damage goes from 0 to 2048, and speed from 0 to 2".to_owned());
        }
        if !(0.0625..=16.0).contains(&self.size) {
            return Err("size goes from 0.0625 to 16".to_owned());
        }
        if let Some(room) = self.room {
            if !self.has_own_body() {
                return Err("only a body = Own has a room; size makes others larger".to_owned());
            }
            if room.iter().any(|side| !(0.1..=16.0).contains(side)) {
                return Err("the sides of its room go from 0.1 to 16".to_owned());
            }
        }
        if let Some(food) = &self.food {
            ingredient(manifest, food)?;
            if self.kind == Kind::Monster {
                return Err("only animals have a food".to_owned());
            }
        }
        let is_name = |name: &String| {
            name.split_once(':')
                .is_some_and(|(_, name)| !name.is_empty())
        };
        if self.sounds.as_ref().is_some_and(|name| !is_name(name)) {
            return Err("sounds are called like \"minecraft:wolf\"".to_owned());
        }
        if let Some(found) = &self.found {
            if !is_name(&found.biomes) {
                return Err("biomes are called like \"minecraft:desert\"".to_owned());
            }
            let [low, high] = found.group;
            if found.often == 0 || low == 0 || low > high {
                return Err("often and group are at least 1, the smaller number first".to_owned());
            }
        }
        self.drops.iter().try_for_each(|drop| drop.check(manifest))
    }

    /// For kubers' part in the game.
    ///
    /// `animations` are what those of its body are called.
    pub(crate) fn json(&self, manifest: &Manifest, id: &str, animations: &[String]) -> Json {
        let food = self.food.as_ref();
        json!({
            "id": id,
            "kind": match self.kind {
                Kind::Monster => "monster",
                Kind::Animal => "animal",
            },
            "body": self.body.name(),
            "box": self.room(),
            "animations": animations,
            "health": self.health,
            "damage": self.damage,
            "speed": self.speed,
            "size": self.size,
            "experience": self.experience,
            "food": food.and_then(|food| ingredient(manifest, food).ok()),
            "sounds": self.sounds(),
            "thinks": self.thinks,
        })
    }
}

/// Where the picture of a creature is.
pub(crate) fn picture(id: &str, mob: &str) -> String {
    format!("assets/{id}/textures/entity/{mob}.png")
}

/// The files that the game wants, by their paths. `has` tells whether the mod
/// brings a file.
pub(crate) fn files(manifest: &Manifest, has: impl Fn(&str) -> bool) -> BTreeMap<String, Json> {
    let id = &manifest.id;
    let mut files = BTreeMap::new();
    for (mob, about) in &manifest.mobs {
        files.insert(
            format!("data/{id}/loot_table/entities/{mob}.json"),
            loot_of_mob(manifest, &about.drops),
        );
        let egg = egg(mob);
        let model = if has(&format!("assets/{id}/textures/item/{egg}.png")) {
            let model = format!("{id}:item/{egg}");
            files.insert(
                format!("assets/{id}/models/item/{egg}.json"),
                json!({"parent": "minecraft:item/generated", "textures": {"layer0": model}}),
            );
            model
        } else {
            format!("minecraft:item/{}", self::egg(about.like()))
        };
        files.insert(
            format!("assets/{id}/items/{egg}.json"),
            json!({"model": {"type": "minecraft:model", "model": model}}),
        );
        if let Some(found) = &about.found {
            let [low, high] = found.group;
            files.insert(
                format!("data/{id}/neoforge/biome_modifier/{mob}_spawns.json"),
                json!({
                    "type": "neoforge:add_spawns",
                    "biomes": found.biomes,
                    "spawners": {
                        "type": format!("{id}:{mob}"),
                        "weight": found.often,
                        "minCount": low,
                        "maxCount": high,
                    },
                }),
            );
        }
    }
    files
}

#[cfg(test)]
mod tests {
    use super::files;
    use crate::manifest;

    const IMPS: &str = r##"
        id = "imps"
        name = "Imps"
        version = "1"
        [mobs.imp]
        name = "Imp"
        kind = "monster"
        damage = 3
        drops = [{ item = "minecraft:coal", count = [0, 2] }]
        found = { biomes = "#minecraft:is_nether", often = 40, group = [1, 3] }
        [[recipes]]
        makes = "imp_spawn_egg"
        from = ["minecraft:egg", "minecraft:coal"]
    "##;

    #[test]
    fn creatures_have_what_the_game_wants_of_them() {
        let manifest = manifest::parse_toml(IMPS).expect("it is right");
        let files = files(&manifest, |_| false);
        let spawner = &files["data/imps/neoforge/biome_modifier/imp_spawns.json"]["spawners"];
        assert_eq!(
            (&spawner["type"], &spawner["maxCount"]),
            (&"imps:imp".into(), &3.into())
        );
        // Without a picture of its own, the egg looks like that of a zombie.
        let egg = &files["assets/imps/items/imp_spawn_egg.json"]["model"]["model"];
        assert_eq!(egg, "minecraft:item/zombie_spawn_egg");
        let drops = &files["data/imps/loot_table/entities/imp.json"]["pools"][0];
        assert_eq!(drops["entries"][0]["name"], "minecraft:coal");

        let about = manifest.mobs["imp"].json(&manifest, "imp", &[]);
        assert_eq!(about["sounds"], "minecraft:zombie");
    }

    #[test]
    fn what_no_creature_can_be_is_said() {
        for (wrong, by, what) in [
            ("damage = 3", "health = 0", "health"),
            ("damage = 3", "food = \"minecraft:coal\"", "animals"),
            ("[1, 3]", "[3, 1]", "group"),
            ("#minecraft:is_nether", "nether", "minecraft:desert"),
            ("minecraft:coal\", count", "coal\", count", "\"coal\""),
        ] {
            let error = manifest::parse_toml(&IMPS.replacen(wrong, by, 1)).expect_err(what);
            assert!(error.contains(what), "{error}");
        }
    }
}
