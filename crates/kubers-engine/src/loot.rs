//! What blocks leave behind when they break, by the game's own tables and those
//! of mods.
//!
//! No tool is ever used for it here, so all that asks for one is not met.

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufReader, Read};

use kubers_core::KrsMod;
use serde_json::Value;
use zip::ZipArchive;

use crate::bytes::Place;
use crate::chance::Chance;
use crate::chunk::State;
use crate::server::Shared;
use crate::states::Named;

const FOLDER: &str = "data/minecraft/loot_table/blocks/";

/// The tables of all blocks by their names, as they are written.
#[derive(Debug, Default)]
pub(crate) struct Loot(HashMap<String, Box<str>>);

impl Shared {
    /// Leaves around a place what a block does when it breaks.
    pub(crate) fn leave(&self, place: Place, block: State) {
        let catalog = &self.catalog;
        let Some(block) = catalog.states.name(block) else {
            return;
        };
        let left = catalog.loot.of(block, &mut Chance::new());
        self.pop_all(place, left);
    }

    /// Leaves what a table says that has nothing to do with a block.
    pub(crate) fn leave_all(&self, place: Place, table: &str, chance: &mut Chance) {
        self.pop_all(place, roll(table, None, chance));
    }

    fn pop_all(&self, place: Place, items: Vec<(String, i32)>) {
        let catalog = &self.catalog;
        for (item, count) in items {
            if let Some(item) = catalog.known("item", &item) {
                for stack in catalog.in_stacks(item, count) {
                    self.ground.pop(stack, place);
                }
            }
        }
    }
}

impl Loot {
    /// `files` is what the jar holds.
    pub(crate) fn read(
        jar: &mut ZipArchive<BufReader<File>>,
        files: &[String],
        mods: &[KrsMod],
    ) -> io::Result<Self> {
        let mut tables = HashMap::new();
        for path in files {
            let name = path.strip_prefix(FOLDER);
            let Some(name) = name.and_then(|name| name.strip_suffix(".json")) else {
                continue;
            };
            let mut text = String::new();
            jar.by_name(path)?.read_to_string(&mut text)?;
            tables.insert(format!("minecraft:{name}"), text.into());
        }
        // Mods change those of the game too.
        for (name, table) in mods.iter().flat_map(|it| &it.loot) {
            tables.insert(name.clone(), table.as_str().into());
        }
        Ok(Self(tables))
    }

    /// The items that a block leaves, by their names. One time they are others
    /// than the next.
    pub(crate) fn of(&self, block: &Named, chance: &mut Chance) -> Vec<(String, i32)> {
        let table = self.0.get(&block.block);
        table.map_or_else(Vec::new, |table| roll(table, Some(block), chance))
    }
}

/// The items that a table comes to this time.
fn roll(table: &str, block: Option<&Named>, chance: &mut Chance) -> Vec<(String, i32)> {
    let Ok(table) = serde_json::from_str::<Value>(table) else {
        return Vec::new();
    };
    let mut roll = Roll { block, chance };
    let mut items = Vec::new();
    for pool in list(&table, "pools") {
        if !roll.are_met(pool) {
            continue;
        }
        for _ in 0..roll.number(&pool["rolls"]) {
            let Some(entry) = roll.pick(pool) else {
                continue;
            };
            let Some(name) = entry["name"].as_str() else {
                continue;
            };
            let mut count = 1;
            for of in [entry, pool, &table] {
                for function in list(of, "functions") {
                    count = roll.count_after(function, count);
                }
            }
            if count > 0 {
                items.push((name.to_owned(), count));
            }
        }
    }
    items
}

/// Without `minecraft:`.
fn name<'a>(of: &'a Value, key: &str) -> &'a str {
    let name = of[key].as_str().unwrap_or_default();
    name.strip_prefix("minecraft:").unwrap_or(name)
}

fn list<'a>(of: &'a Value, key: &str) -> &'a [Value] {
    of[key].as_array().map_or_default(Vec::as_slice)
}

struct Roll<'a> {
    /// What breaks, if it is a block.
    block: Option<&'a Named>,
    chance: &'a mut Chance,
}

impl Roll<'_> {
    fn are_met(&mut self, of: &Value) -> bool {
        let mut conditions = list(of, "conditions").iter();
        conditions.all(|condition| self.is_met(condition))
    }

    fn is_met(&mut self, condition: &Value) -> bool {
        let mut terms = list(condition, "terms").iter();
        match name(condition, "condition") {
            // Nothing explodes, and the other half of a plant is there.
            "survives_explosion" | "location_check" => true,
            "any_of" => terms.any(|term| self.is_met(term)),
            "all_of" => terms.all(|term| self.is_met(term)),
            "inverted" => !self.is_met(&condition["term"]),
            "random_chance" => self.chance.part() < condition["chance"].as_f64().unwrap_or(0.0),
            // The first one is without any enchantment.
            "table_bonus" => self.chance.part() < condition["chances"][0].as_f64().unwrap_or(0.0),
            "block_state_property" => self.is_in_form(&condition["properties"]),
            // A tool, somebody who breaks it, or something new. Rather nothing
            // than too much.
            _ => false,
        }
    }

    fn is_in_form(&self, properties: &Value) -> bool {
        let mut properties = properties.as_object().into_iter().flatten();
        properties.all(|(property, wanted)| {
            let is = self.block.and_then(|block| block.properties.get(property));
            let Some(is) = is else {
                return false;
            };
            if let Some(wanted) = wanted.as_str() {
                return is == wanted;
            }
            let end = |name: &str| wanted[name].as_str().and_then(|it| it.parse::<i32>().ok());
            let is = is.parse::<i32>().ok();
            is.is_some_and(|is| {
                end("min").is_none_or(|least| is >= least)
                    && end("max").is_none_or(|most| is <= most)
            })
        })
    }

    /// One of the entries of a pool, some of which come more often than others.
    fn pick<'a>(&mut self, pool: &'a Value) -> Option<&'a Value> {
        let mut open = Vec::new();
        for entry in list(pool, "entries") {
            self.open(entry, &mut open);
        }
        let weight = |entry: &Value| entry["weight"].as_u64().unwrap_or(1);
        let all: u64 = open.iter().copied().map(weight).sum();
        let mut left = self.chance.number() % all.max(1);
        open.into_iter().find(|entry| {
            let weight = weight(entry);
            let is_it = left < weight;
            left = left.saturating_sub(weight);
            is_it
        })
    }

    /// Adds what an entry comes down to, and gives whether that was anything.
    fn open<'a>(&mut self, entry: &'a Value, open: &mut Vec<&'a Value>) -> bool {
        if !self.are_met(entry) {
            return false;
        }
        match name(entry, "type") {
            "item" => {
                open.push(entry);
                true
            }
            "alternatives" => {
                let mut children = list(entry, "children").iter();
                children.any(|child| self.open(child, open))
            }
            _ => false,
        }
    }

    fn count_after(&mut self, function: &Value, count: i32) -> i32 {
        if !self.are_met(function) {
            return count;
        }
        match name(function, "function") {
            "set_count" => {
                let new = self.number(&function["count"]);
                let is_more = function["add"].as_bool().unwrap_or(false);
                if is_more { count + new } else { new }
            }
            "limit_count" => {
                let limit = &function["limit"];
                let mut end = |name: &str, usual| match &limit[name] {
                    Value::Null => usual,
                    end => self.number(end),
                };
                let (least, most) = (end("min", i32::MIN), end("max", i32::MAX));
                count.min(most).max(least)
            }
            // The others add nothing without an enchantment.
            "apply_bonus" if name(function, "formula") == "binomial_with_bonus_count" => {
                let about = &function["parameters"];
                let extra = self.number(&about["extra"]);
                count + self.lucky(extra, about["probability"].as_f64())
            }
            _ => count,
        }
    }

    /// How often something works out in so many tries.
    fn lucky(&mut self, tries: i32, chance: Option<f64>) -> i32 {
        let chance = chance.unwrap_or(0.0);
        (0..tries)
            .map(|_| i32::from(self.chance.part() < chance))
            .sum()
    }

    /// A number that a table gives, which may be another each time.
    fn number(&mut self, of: &Value) -> i32 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "tables have small numbers, and too large ones become the largest"
        )]
        let whole = |number: f64| number.round() as i32;
        if let Some(number) = of.as_f64() {
            return whole(number);
        }
        match name(of, "type") {
            "constant" => self.number(&of["value"]),
            "binomial" => {
                let tries = self.number(&of["n"]);
                self.lucky(tries, of["p"].as_f64())
            }
            _ => {
                let (least, most) = (
                    self.number_or_none(&of["min"]),
                    self.number_or_none(&of["max"]),
                );
                let many = u64::try_from(most - least + 1).unwrap_or(1);
                least + i32::try_from(self.chance.number() % many).unwrap_or_default()
            }
        }
    }

    fn number_or_none(&mut self, of: &Value) -> i32 {
        if of.is_null() { 0 } else { self.number(of) }
    }
}

#[cfg(test)]
mod tests {
    use super::Loot;
    use crate::chance::Chance;
    use crate::states::Named;

    fn leaves(table: &str, form: &[(&str, &str)]) -> Vec<(String, i32)> {
        let loot = Loot([("a:b".to_owned(), table.into())].into());
        let properties = form.iter();
        let block = Named {
            block: "a:b".to_owned(),
            properties: properties
                .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
                .collect(),
        };
        loot.of(&block, &mut Chance::new())
    }

    #[test]
    fn a_double_slab_leaves_two() {
        let table = r#"{"pools": [{"rolls": 1.0, "entries": [{
            "type": "minecraft:item", "name": "a:slab", "functions": [
                {"function": "minecraft:set_count", "count": 2.0, "add": false, "conditions": [{
                    "condition": "minecraft:block_state_property", "block": "a:b",
                    "properties": {"type": "double"}}]},
                {"function": "minecraft:explosion_decay"}]}]}]}"#;
        assert_eq!(
            leaves(table, &[("type", "double")]),
            [("a:slab".to_owned(), 2)]
        );
        assert_eq!(
            leaves(table, &[("type", "top")]),
            [("a:slab".to_owned(), 1)]
        );
    }

    #[test]
    fn an_ore_leaves_what_is_in_it_without_the_right_tool() {
        let table = r#"{"pools": [{"rolls": 1, "entries": [{
            "type": "minecraft:alternatives", "children": [
                {"type": "minecraft:item", "name": "a:ore", "conditions": [
                    {"condition": "minecraft:match_tool"}]},
                {"type": "minecraft:item", "name": "a:dust", "functions": [
                    {"function": "minecraft:set_count",
                     "count": {"type": "minecraft:uniform", "min": 4, "max": 5}}]}]}]}]}"#;
        for _ in 0..50 {
            let left = leaves(table, &[]);
            assert!(
                matches!(&left[..], [(name, 4 | 5)] if name == "a:dust"),
                "{left:?}"
            );
        }
    }

    #[test]
    fn what_is_not_understood_leaves_nothing() {
        let table = r#"{"pools": [{"rolls": 1, "entries": [{
            "type": "minecraft:item", "name": "a:b", "conditions": [{"condition": "new:thing"}]}]}]}"#;
        assert_eq!(leaves(table, &[]), []);
        assert_eq!(leaves("{", &[]), []);
    }
}
