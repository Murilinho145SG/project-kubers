//! The forms that blocks come in. The game numbers them anew in each version,
//! so files have their names.

use std::collections::{BTreeMap, HashMap};

use serde::Deserialize;

use crate::chunk::State;

/// What the game's report says of a block.
#[derive(Debug, Deserialize)]
pub(crate) struct Block {
    states: Vec<BlockState>,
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
    /// For each form, whether it is water or lava, or has it in it.
    fluids: Vec<bool>,
}

impl States {
    pub(crate) fn new(report: HashMap<String, Block>) -> Self {
        let mut all = Self::default();
        for (
            block,
            BlockState {
                id,
                default,
                properties,
            },
        ) in report
            .into_iter()
            .flat_map(|(name, block)| block.states.into_iter().map(move |it| (name.clone(), it)))
        {
            let at = usize::from(id);
            if all.names.len() <= at {
                all.names.resize(at + 1, Named::default());
                all.fluids.resize(at + 1, false);
            }
            let is_wet = properties.get("waterlogged").is_some_and(|is| is == "true");
            all.fluids[at] = is_wet
                || matches!(
                    block.as_str(),
                    "minecraft:water" | "minecraft:lava" | "minecraft:bubble_column"
                );
            if default {
                all.usual.insert(block.clone(), id);
            }
            let named = Named { block, properties };
            all.names[at] = named.clone();
            all.numbers.insert(named, id);
        }
        all
    }

    pub(crate) fn usual(&self, block: &str) -> Option<State> {
        self.usual.get(block).copied()
    }

    pub(crate) fn fluids(&self) -> &[bool] {
        &self.fluids
    }

    pub(crate) fn is_fluid(&self, state: State) -> bool {
        self.fluids.get(usize::from(state)) == Some(&true)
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
