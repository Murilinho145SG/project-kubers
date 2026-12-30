//! What there is to know of each item: how many fit in a slot, and what a blow
//! with it does.

use std::collections::HashMap;
use std::path::Path;

use kubers_core::{KrsBlow, KrsItem, KrsMod};
use serde::Deserialize;

use crate::catalog::{OWN, report};

/// What a blow with an empty hand does.
const BY_HAND: KrsBlow = KrsBlow {
    damage: 1.0,
    pace: 4.0,
};

/// An item, as far as it matters here.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Ware {
    /// How many fit in one slot.
    pub(crate) stack: u8,
    pub(crate) blow: KrsBlow,
}

/// Most items are like this.
pub(crate) const USUAL: Ware = Ware {
    stack: 64,
    blow: BY_HAND,
};

#[derive(Deserialize)]
struct About {
    components: Components,
}

#[derive(Deserialize)]
struct Components {
    #[serde(rename = "minecraft:max_stack_size")]
    stack: Option<u8>,
    #[serde(rename = "minecraft:attribute_modifiers", default)]
    changes: Vec<Change>,
}

/// What an item changes of whoever has it.
#[derive(Deserialize)]
struct Change {
    #[serde(rename = "type")]
    what: String,
    amount: f32,
}

impl Ware {
    /// All items by their numbers. Those that the game says nothing of are like
    /// most.
    pub(crate) fn all(reports: &Path, items: &[String], mods: &[KrsMod]) -> Vec<Self> {
        let of_mods: HashMap<_, _> = mods
            .iter()
            .flat_map(|it| it.items.iter().map(move |item| (it, item)))
            .map(|(it, item)| (format!("{}:{}", it.id, item.id), Self::of_mod(item)))
            .collect();
        let folder = reports.join("minecraft/components/item");
        let of_the_game = |item: &String| {
            let about: About = report(&folder, item.strip_prefix(OWN)?).ok()?;
            Some(Self::of_the_game(&about.components))
        };
        let ware = |item: &String| {
            let known = of_mods.get(item).copied();
            known.or_else(|| of_the_game(item)).unwrap_or(USUAL)
        };
        items.iter().map(ware).collect()
    }

    fn of_mod(item: &KrsItem) -> Self {
        Self {
            stack: item.stack,
            blow: item.blow.unwrap_or(BY_HAND),
        }
    }

    fn of_the_game(about: &Components) -> Self {
        let more = |what: &str| {
            let changes = about.changes.iter();
            let changes = changes.filter(|it| it.what.strip_prefix(OWN) == Some(what));
            changes.map(|it| it.amount).sum::<f32>()
        };
        Self {
            stack: about.stack.unwrap_or(USUAL.stack),
            blow: KrsBlow {
                damage: BY_HAND.damage + more("attack_damage"),
                pace: BY_HAND.pace + more("attack_speed"),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{About, Ware};

    #[test]
    fn a_sword_hits_harder_and_less_often_than_a_hand() {
        let sword = r#"{"components": {"minecraft:max_stack_size": 1,
            "minecraft:attribute_modifiers": [
                {"type": "minecraft:attack_damage", "amount": 5.0, "id": "a", "slot": "mainhand"},
                {"type": "minecraft:attack_speed", "amount": -2.4, "id": "b", "slot": "mainhand"}]}}"#;
        let sword: About = serde_json::from_str(sword).unwrap();
        let sword = Ware::of_the_game(&sword.components);
        assert_eq!(sword.stack, 1);
        assert!((sword.blow.damage - 6.0).abs() < 1e-6);
        assert!((sword.blow.pace - 1.6).abs() < 1e-6);
    }
}
