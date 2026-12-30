//! The forms that blocks come in. The game numbers them anew in each version,
//! so files have their names.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use kubers_core::{KrsBlock, KrsFluid};
use serde::Deserialize;

use crate::chunk::State;
use crate::fluids::{Fluid, LEVEL, Liquid, WATER, is_washed, is_wet};
use crate::holder::{Holder, STORAGE, drawn_as, holder_of};
use crate::light::light_of;
use crate::machine::Machine;
use crate::shapes::{Shape, shape_of};

/// Tells where the front of a block is.
pub(crate) const FACING: &str = "facing";
/// Tells which of its looks a block of a mod has, of which one is there always.
pub(crate) const LOOK: &str = "look";
const PLAIN: &str = "plain";
/// The kind of most blocks, and of those of mods.
const PLAIN_KIND: &str = "block";
/// The kind of the blocks that fluids are.
const LIQUID_KIND: &str = "liquid";
/// Tells whether there is water in a block.
const WATERLOGGED: &str = "waterlogged";
/// The ways that the front of a block can face, in the game's order.
const FRONTS: [&str; 4] = ["north", "south", "west", "east"];

/// What the game's report says of a block.
#[derive(Debug, Deserialize)]
pub(crate) struct Block {
    definition: Definition,
    states: Vec<BlockState>,
}

#[derive(Debug, Deserialize)]
struct Definition {
    /// Of which kind it is.
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Debug, Deserialize)]
struct BlockState {
    id: State,
    #[serde(default)]
    default: bool,
    #[serde(default)]
    properties: BTreeMap<String, String>,
}

/// A form of a block by its names.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub(crate) struct Named {
    pub(crate) block: String,
    pub(crate) properties: BTreeMap<String, String>,
}

/// All forms of all blocks.
#[derive(Debug, Default)]
pub(crate) struct States {
    /// By their numbers.
    names: Vec<Named>,
    numbers: HashMap<Named, State>,
    /// The usual form of each block.
    usual: HashMap<String, State>,
    fluids: Vec<Fluid>,
    /// For each form, what fluid is in it.
    liquids: Vec<Option<Liquid>>,
    /// For each form, whether fluids take its place.
    washed: Vec<bool>,
    /// For each form, what of its place it fills.
    shapes: Vec<Option<Shape>>,
    /// For each form, what it holds.
    holders: Vec<Option<Arc<Holder>>>,
    /// For each form, what the game draws it by, if not like most blocks.
    drawn: Vec<Option<&'static str>>,
    /// For each form, what it does to light from above.
    lights: Vec<Option<usize>>,
}

impl States {
    pub(crate) fn new(report: HashMap<String, Block>) -> Self {
        let mut all = Self {
            fluids: Fluid::all_of_the_game(),
            ..Self::default()
        };
        for (name, block) in report {
            let kind = &block.definition.kind;
            let kind = kind.strip_prefix("minecraft:").unwrap_or(kind);
            for state in block.states {
                let named = Named {
                    block: name.clone(),
                    properties: state.properties,
                };
                all.put(state.id, named, state.default, kind);
            }
        }
        all
    }

    /// Adds a block of a mod, whose forms the game numbers after all others.
    /// Gives nothing when there are no numbers left.
    pub(crate) fn add(&mut self, id: &str, block: &KrsBlock) -> Option<()> {
        // The game goes through the properties by their names, the last one
        // changing the fastest.
        let fronts: &[_] = if block.has_front { &FRONTS } else { &[""] };
        let mut looks = Vec::new();
        if !block.looks.is_empty() {
            looks.push(PLAIN);
            looks.extend(block.looks.iter().map(String::as_str));
        }
        let holder = block.storage.as_ref().map(|about| {
            Arc::new(Holder::machine(Machine {
                by: id.to_owned(),
                id: block.id.clone(),
                about: about.clone(),
            }))
        });
        for front in fronts {
            for number in 0..looks.len().max(1) {
                let mut named = Named {
                    block: format!("{id}:{}", block.id),
                    properties: BTreeMap::new(),
                };
                if block.has_front {
                    let facing = (*front).to_owned();
                    named.properties.insert(FACING.to_owned(), facing);
                }
                if let Some(look) = looks.get(number) {
                    named.properties.insert(LOOK.to_owned(), (*look).to_owned());
                }
                // Plain, and with its front in the north.
                let is_usual = number == 0 && *front == fronts[0];
                let state = State::try_from(self.names.len()).ok()?;
                self.put(state, named, is_usual, PLAIN_KIND);
                if let Some(holder) = &holder {
                    let at = usize::from(state);
                    self.holders[at] = Some(Arc::clone(holder));
                    self.drawn[at] = Some(STORAGE);
                }
            }
        }
        Some(())
    }

    /// Adds the block that a fluid of a mod is, like [`States::add`].
    pub(crate) fn add_fluid(&mut self, id: &str, about: &KrsFluid) -> Option<()> {
        let fluid = Fluid::of_a_mod(id, about);
        let block = fluid.name.clone();
        self.fluids.push(fluid);
        // By their numbers here, and not by their names, unlike other properties.
        for level in 0..16 {
            let named = Named {
                block: block.clone(),
                properties: BTreeMap::from([(LEVEL.to_owned(), level.to_string())]),
            };
            let state = State::try_from(self.names.len()).ok()?;
            self.put(state, named, level == 0, LIQUID_KIND);
        }
        Some(())
    }

    fn put(&mut self, id: State, named: Named, is_usual: bool, kind: &str) {
        let at = usize::from(id);
        if self.names.len() <= at {
            self.names.resize(at + 1, Named::default());
            self.liquids.resize(at + 1, None);
            self.washed.resize(at + 1, false);
            self.shapes.resize(at + 1, None);
            self.holders.resize(at + 1, None);
            self.drawn.resize(at + 1, None);
            self.lights.resize(at + 1, None);
        }
        self.shapes[at] = shape_of(kind, &named.properties);
        self.holders[at] = holder_of(kind).map(Arc::new);
        self.drawn[at] = drawn_as(kind);
        self.lights[at] = light_of(kind, &named.properties);
        self.liquids[at] = self.liquid_in(id, &named, kind);
        self.washed[at] = is_washed(kind);
        if is_usual {
            self.usual.insert(named.block.clone(), id);
        }
        self.names[at] = named.clone();
        self.numbers.insert(named, id);
    }

    /// What fluid is in a form that is being put in.
    fn liquid_in(&mut self, id: State, named: &Named, kind: &str) -> Option<Liquid> {
        if kind == LIQUID_KIND {
            let number = self.fluids.iter().position(|it| it.name == named.block)?;
            let level = named.properties.get(LEVEL)?.parse().ok()?;
            *self.fluids[number].forms.get_mut(level)? = id;
            return Some(Liquid::of_level(number, level));
        }
        let is_logged = named.properties.get(WATERLOGGED);
        let has_water = is_wet(kind) || is_logged.is_some_and(|is| is == "true");
        has_water.then_some(Liquid {
            is_alone: false,
            ..Liquid::source(WATER)
        })
    }

    /// What of its place a block fills, or nothing if things fall through it.
    pub(crate) fn shape(&self, state: State) -> Option<Shape> {
        *self.shapes.get(usize::from(state))?
    }

    /// What a block holds, if it holds items or is a machine.
    pub(crate) fn holder(&self, state: State) -> Option<&Arc<Holder>> {
        self.holders.get(usize::from(state))?.as_ref()
    }

    /// For each form, what the game draws it by, if not like most blocks.
    pub(crate) fn drawn(&self) -> &[Option<&'static str>] {
        &self.drawn
    }

    /// For each form, what it does to light from above.
    pub(crate) fn lights(&self) -> &[Option<usize>] {
        &self.lights
    }

    pub(crate) fn property(&self, state: State, name: &str) -> Option<&str> {
        Some(self.name(state)?.properties.get(name)?)
    }

    /// Whether there is nothing at all in a place.
    pub(crate) fn is_air(&self, state: State) -> bool {
        const KINDS: [&str; 3] = ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"];
        KINDS.contains(&self.block(state))
    }

    pub(crate) fn is_of_a_mod(&self, state: State) -> bool {
        !self.block(state).starts_with("minecraft:")
    }

    /// The name of the block that it is a form of.
    pub(crate) fn block(&self, state: State) -> &str {
        self.name(state).map_or("", |named| &named.block)
    }

    /// The form of the same block with a property of another value, if it has
    /// that one.
    pub(crate) fn with(&self, state: State, property: &str, value: &str) -> Option<State> {
        let mut named = self.name(state)?.clone();
        value.clone_into(named.properties.get_mut(property)?);
        self.numbers.get(&named).copied()
    }

    pub(crate) fn usual(&self, block: &str) -> Option<State> {
        self.usual.get(block).copied()
    }

    /// All fluids. Their places are the numbers that [`Liquid`] has.
    pub(crate) fn fluids(&self) -> &[Fluid] {
        &self.fluids
    }

    /// For each form, what fluid is in it.
    pub(crate) fn liquids(&self) -> &[Option<Liquid>] {
        &self.liquids
    }

    /// The fluid that is in a block.
    pub(crate) fn liquid(&self, state: State) -> Option<Liquid> {
        *self.liquids.get(usize::from(state))?
    }

    /// The form that a fluid has in a place of its own, or air for none.
    pub(crate) fn form_of(&self, liquid: Option<Liquid>) -> State {
        let form = |it: Liquid| self.fluids.get(it.fluid)?.forms.get(it.level()).copied();
        liquid.and_then(form).unwrap_or(0)
    }

    /// Whether fluids take the place of a block.
    pub(crate) fn is_washed(&self, state: State) -> bool {
        self.washed.get(usize::from(state)) == Some(&true)
    }

    /// The form of a block with water in it, or without. Nothing if it is so
    /// already, or cannot be.
    pub(crate) fn waterlogged(&self, state: State, is_wet: bool) -> Option<State> {
        let is_whole = self.property(state, "type") == Some("double");
        let is_now = self.property(state, WATERLOGGED)? == "true";
        if is_now == is_wet || is_whole {
            return None;
        }
        let new = self.with(state, WATERLOGGED, if is_wet { "true" } else { "false" })?;
        // Water puts out what burns.
        let is_out = is_wet.then(|| self.with(new, "lit", "false")).flatten();
        Some(is_out.unwrap_or(new))
    }

    pub(crate) fn name(&self, state: State) -> Option<&Named> {
        self.names.get(usize::from(state))
    }

    /// The number of a form. What is not said of it is as usual.
    pub(crate) fn number(&self, named: &Named) -> Option<State> {
        self.numbers.get(named).copied().or_else(|| {
            let mut whole = self.name(self.usual(&named.block)?)?.clone();
            whole.properties.extend(named.properties.clone());
            self.numbers.get(&whole).copied()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_of_mods_are_numbered_as_the_game_does() {
        let report = r#"{ "minecraft:air": { "definition": { "type": "minecraft:block" }, "states": [{ "id": 0, "default": true }] } }"#;
        let mut states = States::new(serde_json::from_str(report).unwrap());
        let block = |id: &str, has_front, looks: &[&str]| KrsBlock {
            id: id.to_owned(),
            has_front,
            looks: looks.iter().map(|&look| look.to_owned()).collect(),
            resistance: 1.5,
            storage: None,
        };
        states.add("a", &block("cube", false, &[])).unwrap();
        states.add("a", &block("oven", true, &["lit"])).unwrap();
        states
            .add("a", &block("lamp", false, &["blue", "red"]))
            .unwrap();
        assert_eq!(states.usual("a:cube"), Some(1));
        assert_eq!(states.usual("a:oven"), Some(2));
        assert_eq!(states.with(2, LOOK, "lit"), Some(3));
        assert_eq!(states.with(3, FACING, "south"), Some(5));
        assert_eq!(states.with(3, FACING, "east"), Some(9));
        assert_eq!(states.with(3, FACING, "up"), None);
        assert_eq!(states.usual("a:lamp"), Some(10));
        assert_eq!(states.with(10, LOOK, "red"), Some(12));
        assert_eq!(states.with(1, LOOK, "red"), None);
    }
}
