//! How well blocks stand explosions. The game writes that down when kubers asks
//! it to (`Facts.java` in `kubers-minecraft`), and mods tell theirs.

use std::collections::HashMap;

use kubers_core::KrsMod;

use crate::chunk::State;
use crate::states::States;

/// What the fluids of the game and those of mods have.
const FLUID: f32 = 100.0;

/// For each form of a block, or nothing where nothing is in the way.
#[derive(Debug)]
pub(crate) struct Toughness(Vec<Option<f32>>);

impl Toughness {
    /// `report` has the blocks of the game by their names.
    pub(crate) fn new(mut report: HashMap<String, f32>, states: &States, mods: &[KrsMod]) -> Self {
        for it in mods {
            let blocks = it.blocks.iter();
            report
                .extend(blocks.map(|block| (format!("{}:{}", it.id, block.id), block.resistance)));
        }
        // Mods change those of each other too.
        for (block, resistance) in mods.iter().flat_map(|it| &it.resistances) {
            report.insert(block.clone(), *resistance);
        }
        let all = (0..=State::MAX).map_while(|state| Some((state, states.name(state)?)));
        let all = all.map(|(state, named)| {
            let block = report.get(&named.block).copied().unwrap_or_default();
            if states.liquid(state).is_some() {
                Some(block.max(FLUID))
            } else {
                (!states.is_air(state)).then_some(block)
            }
        });
        Self(all.collect())
    }

    pub(crate) fn of(&self, state: State) -> Option<f32> {
        *self.0.get(usize::from(state))?
    }
}
