//! `mod.json`, which says what a mod is and what it adds. The mod's own program
//! writes it when it is built: the other half is `registry.rs` in `kubers-mod`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

use crate::changes::{self, Changes, Question};
use crate::data::{Drop, Recipe};
use crate::fluids::{self, Fluid, Tank};
use crate::gear::{self, Material, Piece, ToolKind};
use crate::ground::Found;
use crate::hooks::{self, Hook};
use crate::mobs::{self, Mob};
use crate::screen::{self, Energy, Screen, Slots};

pub(crate) const PATH: &str = "mod.json";

/// Names in the game's own files, or in kubers' part of it.
const TAKEN: [&str; 4] = ["minecraft", "neoforge", "kubers_krs", "kubers_bridge"];

/// What a mod says of itself.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Manifest {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) version: String,
    #[serde(default)]
    pub(crate) description: String,
    #[serde(default)]
    pub(crate) blocks: BTreeMap<String, Block>,
    #[serde(default)]
    pub(crate) items: BTreeMap<String, Item>,
    #[serde(default)]
    pub(crate) materials: BTreeMap<String, Material>,
    #[serde(default)]
    pub(crate) mobs: BTreeMap<String, Mob>,
    #[serde(default)]
    pub(crate) fluids: BTreeMap<String, Fluid>,
    #[serde(default)]
    pub(crate) recipes: Vec<Recipe>,
    #[serde(default)]
    pub(crate) changes: Changes,
    /// What it wants to be asked before it happens.
    #[serde(default)]
    pub(crate) asks: Vec<Question>,
    #[serde(default)]
    pub(crate) hooks: BTreeMap<String, Hook>,
    #[serde(default)]
    pub(crate) commands: BTreeMap<String, Command>,
    /// Those that belong to no block.
    #[serde(default)]
    pub(crate) screens: BTreeMap<String, Screen>,
}

/// Something that players can write after a slash.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Command {
    /// Whether only operators may use it.
    #[serde(default)]
    pub(crate) op: bool,
}

/// An item that a mod adds, besides those of its blocks.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Item {
    pub(crate) name: Name,
    /// How many fit in one slot, from 1 to 99.
    #[serde(default = "full_stack")]
    pub(crate) stack: u8,
    /// Whether the mod does something when a player uses it.
    #[serde(default)]
    pub(crate) usable: bool,
    pub(crate) food: Option<Food>,
    /// Whether it glints like something enchanted.
    #[serde(default)]
    pub(crate) glint: bool,
    /// What is written below its name.
    pub(crate) tooltip: Option<Name>,
    /// How often it can be used up a little before it breaks.
    pub(crate) durability: Option<u16>,
    pub(crate) tool: Option<ToolKind>,
    pub(crate) armor: Option<Piece>,
    /// What a tool or armor is made of.
    pub(crate) material: Option<String>,
    /// How much a tool hurts, if not as much as others of its kind, in half
    /// hearts.
    pub(crate) damage: Option<f32>,
    /// How often in a second it does so with all its might.
    pub(crate) attacks: Option<f32>,
}

/// What comes of eating an item.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Food {
    /// In half drumsticks: bread has 5.
    pub(crate) hunger: u8,
    /// How long that lasts, in the same measure: bread has 6.
    #[serde(default)]
    pub(crate) saturation: f32,
    /// Whether it can be eaten without being hungry.
    #[serde(default)]
    pub(crate) always: bool,
}

fn full_stack() -> u8 {
    64
}

/// A block that a mod adds.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Block {
    pub(crate) name: Name,
    /// How long it takes to break, in the game's measure: stone has 1.5.
    #[serde(default = "stone_hardness")]
    pub(crate) hardness: f32,
    /// The light it gives, from 0 to 15.
    #[serde(default)]
    pub(crate) light: u8,
    #[serde(default)]
    pub(crate) sound: Sound,
    /// Whether it has a front, which turns to who places it.
    #[serde(default)]
    pub(crate) front: bool,
    /// How else it can look, besides `plain`.
    #[serde(default)]
    pub(crate) looks: BTreeMap<String, BlockLook>,
    /// What breaks it faster.
    pub(crate) tool: Option<Tool>,
    /// The least that the tool has to be made of for the block to drop anything.
    pub(crate) tier: Option<Tier>,
    /// What it leaves when it is broken, if not itself.
    pub(crate) drops: Option<Vec<Drop>>,
    /// Where items go in it.
    #[serde(default)]
    pub(crate) slots: BTreeMap<String, Slots>,
    /// Where fluids go in it.
    #[serde(default)]
    pub(crate) tanks: BTreeMap<String, Tank>,
    pub(crate) energy: Option<Energy>,
    /// What players see when they use it. One with slots always has one.
    pub(crate) screen: Option<Screen>,
    /// Where it lies in the ground of new parts of the world.
    pub(crate) found: Option<Found>,
    /// What it is made up of when it is no whole cube: each from one corner to
    /// the other, in sixteenths.
    pub(crate) boxes: Option<Vec<[f32; 6]>>,
    /// Whether players and all else bump into it.
    #[serde(default = "yes")]
    pub(crate) solid: bool,
    /// Whether what is behind it shows through its picture, as with glass.
    #[serde(default)]
    pub(crate) clear: bool,
}

fn yes() -> bool {
    true
}

/// One of the looks of a block.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BlockLook {
    /// The light it gives then, if another.
    pub(crate) light: Option<u8>,
}

/// The game's kinds of tools.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Tool {
    Axe,
    Hoe,
    Pickaxe,
    Shovel,
}

/// What tools are made of, by what they can break.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Tier {
    Wood,
    Stone,
    Iron,
    Diamond,
    Netherite,
}

fn stone_hardness() -> f32 {
    1.5
}

/// What players call something: the same everywhere, or by the game's
/// language, such as `en_us`.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub(crate) enum Name {
    Everywhere(String),
    ByLanguage(BTreeMap<String, String>),
}

impl Name {
    /// The name in each language. The game goes to English for the others.
    pub(crate) fn by_language(&self) -> Vec<(&str, &str)> {
        match self {
            Self::Everywhere(name) => vec![("en_us", name)],
            Self::ByLanguage(names) => names
                .iter()
                .map(|(language, name)| (language.as_str(), name.as_str()))
                .collect(),
        }
    }
}

/// What a block sounds like.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Sound {
    Glass,
    Grass,
    Gravel,
    Metal,
    Sand,
    #[default]
    Stone,
    Wood,
    Wool,
}

/// Reads a manifest, or says what is wrong with it.
pub(crate) fn parse(text: &str) -> Result<Manifest, String> {
    let json: Json = serde_json::from_str(text).map_err(|error| error.to_string())?;
    // With where it is, such as blocks.press.tanks.juice.
    check(serde_path_to_error::deserialize(json).map_err(|error| error.to_string())?)
}

/// The same for one that is written in TOML, which takes fewer brackets.
#[cfg(test)]
pub(crate) fn parse_toml(text: &str) -> Result<Manifest, String> {
    check(toml::from_str(text).map_err(|error| error.to_string())?)
}

fn check(manifest: Manifest) -> Result<Manifest, String> {
    if !is_mod_id(&manifest.id) {
        return Err(format!(
            "\"{}\" cannot be a mod's id: it takes small letters, digits and _, \
             starting with a letter, and must not be the game's own",
            manifest.id
        ));
    }
    for (id, block) in &manifest.blocks {
        check_names("a block's", id, &block.name)?;
        if block.light > 15 {
            return Err(format!("the light of \"{id}\" is over 15"));
        }
        check_looks(id, block)?;
        if block.tier.is_some() && block.tool.is_none() {
            return Err(format!("\"{id}\" has a tier, but no tool"));
        }
        for drop in block.drops.iter().flatten() {
            drop.check(&manifest)
                .map_err(|error| format!("the drops of \"{id}\": {error}"))?;
        }
        if let Some(found) = &block.found {
            found
                .check()
                .map_err(|error| format!("where \"{id}\" is found: {error}"))?;
        }
        let is_box = |[x, y, z, right, top, back]: &[f32; 6]| {
            [(x, right), (y, top), (z, back)]
                .iter()
                .all(|(from, to)| from < to && **from >= 0.0 && **to <= 16.0)
        };
        if block
            .boxes
            .as_ref()
            .is_some_and(|boxes| boxes.is_empty() || !boxes.iter().all(is_box))
        {
            return Err(format!(
                "the boxes of \"{id}\" go from a lower to a higher corner, each from 0 to 16"
            ));
        }
        if !block.hardness.is_finite() || block.hardness < 0.0 {
            return Err(format!("the hardness of \"{id}\" makes no sense"));
        }
    }
    for (id, item) in &manifest.items {
        check_names("an item's", id, &item.name)?;
        if !(1..=99).contains(&item.stack) {
            return Err(format!("the stack of \"{id}\" is not from 1 to 99"));
        }
        check_languages(item.tooltip.as_ref())?;
        if item.usable && item.food.is_some() {
            return Err(format!(
                "\"{id}\" is food, which players use by eating it: it cannot be usable too"
            ));
        }
        if let Some(food) = &item.food
            && !(0.0..=100.0).contains(&food.saturation)
        {
            return Err(format!("the saturation of \"{id}\" makes no sense"));
        }
        if manifest.blocks.contains_key(id) {
            return Err(format!(
                "\"{id}\" is a block already, which has an item of the same id"
            ));
        }
    }
    for (id, mob) in &manifest.mobs {
        check_names("a creature's", id, &mob.name)?;
        mob.check(&manifest)
            .map_err(|error| format!("the creature \"{id}\": {error}"))?;
        let egg = mobs::egg(id);
        if manifest.items.contains_key(&egg) || manifest.blocks.contains_key(&egg) {
            return Err(format!("\"{egg}\" comes with \"{id}\" already"));
        }
    }
    for recipe in &manifest.recipes {
        recipe
            .check(&manifest)
            .map_err(|error| format!("the recipe for \"{}\": {error}", recipe.makes))?;
    }
    gear::check(&manifest)?;
    fluids::check(&manifest)?;
    changes::check(&manifest)?;
    hooks::check(&manifest)?;
    screen::check(&manifest)?;
    if let Some(command) = manifest.commands.keys().find(|command| !is_id(command)) {
        return Err(format!(
            "\"{command}\" cannot be a command: it takes small letters, digits and _, \
             starting with a letter"
        ));
    }
    Ok(manifest)
}

fn check_looks(id: &str, block: &Block) -> Result<(), String> {
    /// The end of a picture's name for one side of the block.
    const SIDES: [&str; 5] = ["front", "side", "top", "bottom", "plain"];
    for (look, about) in &block.looks {
        if !is_id(look) || SIDES.contains(&look.as_str()) {
            return Err(format!("a look of \"{id}\" cannot be called \"{look}\""));
        }
        if about.light.is_some_and(|light| light > 15) {
            return Err(format!("the light of \"{id}\" is over 15 when {look}"));
        }
    }
    Ok(())
}

impl Manifest {
    /// The whole name of an item or a block. One of the mod's own, which it is
    /// without a `:` too, has to be there.
    pub(crate) fn full_name(&self, name: &str) -> Result<String, String> {
        let is_there = |name: &str| {
            self.blocks.contains_key(name)
                || self.items.contains_key(name)
                || self.mobs.keys().any(|mob| mobs::egg(mob) == name)
                || self.fluids.keys().any(|each| fluids::bucket(each) == name)
        };
        self.found(name, is_there)
    }

    /// The whole name of something, of which there have to be the mod's own ones.
    pub(crate) fn found(
        &self,
        name: &str,
        is_there: impl Fn(&str) -> bool,
    ) -> Result<String, String> {
        let own = match name.split_once(':') {
            Some((of, _)) if of != self.id => return whole_name(name),
            Some((_, own)) => own,
            None => name,
        };
        if is_there(own) {
            Ok(format!("{}:{own}", self.id))
        } else {
            Err(format!(
                "it names \"{own}\", which the start function does not add to the game"
            ))
        }
    }
}

/// Checks the name of something that only the game knows whether it is there.
pub(crate) fn whole_name(name: &str) -> Result<String, String> {
    let is_known = |part: &str| {
        !part.is_empty()
            && part.chars().all(|each| {
                each.is_ascii_lowercase() || each.is_ascii_digit() || "_-./".contains(each)
            })
    };
    match name.split_once(':') {
        Some((of, name)) if is_known(of) && is_known(name) => Ok(format!("{of}:{name}")),
        _ => Err(format!("nothing in the game can be called \"{name}\"")),
    }
}

/// Checks what something is called by the game, and by players.
fn check_names(whose: &str, id: &str, name: &Name) -> Result<(), String> {
    if !is_id(id) {
        return Err(format!(
            "\"{id}\" cannot be {whose} id: it takes small letters, digits and _, \
             starting with a letter"
        ));
    }
    check_languages(Some(name))
}

pub(crate) fn check_languages(name: Option<&Name>) -> Result<(), String> {
    let is_language = |language: &str| {
        !language.is_empty()
            && language
                .chars()
                .all(|each| each.is_ascii_lowercase() || each == '_')
    };
    let languages = name.map_or_default(Name::by_language);
    match languages
        .into_iter()
        .find(|(language, _)| !is_language(language))
    {
        Some((language, _)) => Err(format!("\"{language}\" is no language of the game")),
        None => Ok(()),
    }
}

/// Whether a mod can have this id.
pub(crate) fn is_mod_id(text: &str) -> bool {
    is_id(text) && text.len() >= 2 && !TAKEN.contains(&text)
}

pub(crate) fn is_id(text: &str) -> bool {
    text.len() <= 64
        && text.starts_with(|first: char| first.is_ascii_lowercase())
        && text
            .chars()
            .all(|each| each.is_ascii_lowercase() || each.is_ascii_digit() || each == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_id(id: &str) -> Result<Manifest, String> {
        parse_toml(&format!("id = \"{id}\"\nname = \"A\"\nversion = \"1\""))
    }

    #[test]
    fn ids_that_the_game_would_refuse_are_named() {
        assert!(with_id("big_lamps2").is_ok());
        for id in ["", "a", "Lamps", "2lamps", "big-lamps", "../x", "minecraft"] {
            let error = with_id(id).unwrap_err();
            assert!(error.contains(&format!("\"{id}\"")), "{error}");
        }
    }

    #[test]
    fn what_is_misspelled_is_not_passed_over() {
        let error = parse_toml(
            "id = \"lamps\"\nname = \"Lamps\"\nversion = \"1\"\n\
             [blocks.lamp]\nname = \"Lamp\"\nlihgt = 3",
        )
        .unwrap_err();
        assert!(error.contains("lihgt"), "{error}");
    }

    #[test]
    fn what_makes_no_sense_is_said() {
        const START: &str = "id = \"lamps\"\nname = \"Lamps\"\nversion = \"1\"\n\
             [blocks.lamp]\nname = \"Lamp\"\n";
        for (text, said) in [
            ("looks.front = {}", "\"front\""),
            ("tier = \"iron\"", "no tool"),
            ("drops = [{ item = \"coal\" }]", "\"coal\""),
            ("[[recipes]]\nmakes = \"lamp\"", "shape"),
            (
                "[[recipes]]\nmakes = \"lamp\"\nshape = [\"A\"]\nwhere = { B = \"minecraft:coal\" }",
                "\"A\"",
            ),
            (
                "[items.a]\nname = \"A\"\nusable = true\nfood.hunger = 1",
                "eating",
            ),
            (
                "[items.lamp]\nname = \"Lamp\"",
                "\"lamp\" is a block already",
            ),
            ("[commands.Home]", "\"Home\""),
        ] {
            let error = parse_toml(&format!("{START}{text}")).unwrap_err();
            assert!(error.contains(said), "{error}");
        }
    }
}
