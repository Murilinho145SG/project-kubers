//! `mod.toml`, where a mod says what it is and which blocks it adds.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub(crate) const PATH: &str = "mod.toml";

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
    let manifest: Manifest =
        toml::from_str(text).map_err(|error| error.to_string().trim_end().to_owned())?;
    if !is_id(&manifest.id) || manifest.id.len() < 2 || TAKEN.contains(&manifest.id.as_str()) {
        return Err(format!(
            "\"{}\" cannot be a mod's id: it takes small letters, digits and _, \
             starting with a letter, and must not be the game's own",
            manifest.id
        ));
    }
    for (id, block) in &manifest.blocks {
        if !is_id(id) {
            return Err(format!(
                "\"{id}\" cannot be a block's id: it takes small letters, digits and _, \
                 starting with a letter"
            ));
        }
        if block.light > 15 {
            return Err(format!("the light of \"{id}\" is over 15"));
        }
        if !block.hardness.is_finite() || block.hardness < 0.0 {
            return Err(format!("the hardness of \"{id}\" makes no sense"));
        }
        let is_language = |language: &str| {
            !language.is_empty()
                && language
                    .chars()
                    .all(|each| each.is_ascii_lowercase() || each == '_')
        };
        if let Some((language, _)) = block
            .name
            .by_language()
            .into_iter()
            .find(|(language, _)| !is_language(language))
        {
            return Err(format!("\"{language}\" is no language of the game"));
        }
    }
    Ok(manifest)
}

fn is_id(text: &str) -> bool {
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
        parse(&format!("id = \"{id}\"\nname = \"A\"\nversion = \"1\""))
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
        let error = parse(
            "id = \"lamps\"\nname = \"Lamps\"\nversion = \"1\"\n\
             [blocks.lamp]\nname = \"Lamp\"\nlihgt = 3",
        )
        .unwrap_err();
        assert!(error.contains("lihgt"), "{error}");
    }
}
