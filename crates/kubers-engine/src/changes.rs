//! Blocks that become others, and what comes of that.

use crate::bytes::Place;
use crate::chunk::State;
use crate::holder::Chest;
use crate::placing::{mended, other_half};
use crate::server::Shared;
use crate::world::ColumnAt;

impl Shared {
    /// Changes a block if `change` gives another for the one that is there, and
    /// tells the mods that have to do with it. `chain` is how many doings of mods
    /// led to it, which is none when a player does it.
    pub(crate) fn change(
        &self,
        place: Place,
        chain: u32,
        change: impl FnOnce(State) -> Option<State>,
    ) -> bool {
        let mut changed = None;
        let is_done = self.change_alone(place, chain, |state| {
            let new = change(state)?;
            changed = Some([state, new]);
            Some(new)
        });
        if let Some(changed) = changed.filter(|_| is_done) {
            self.mend(place, changed, chain);
        }
        is_done
    }

    /// The same for many blocks of one column, of which players are told at once.
    /// Gives which ones have changed, and what they were.
    pub(crate) fn change_many(
        &self,
        at: ColumnAt,
        places: impl Iterator<Item = Place>,
        chain: u32,
        change: impl Fn(Place, State) -> Option<State>,
    ) -> Vec<(Place, State)> {
        let mut changed = Vec::new();
        self.world
            .change(at, places, change, |place, states, chest| {
                self.note(place, states, chest.as_deref(), chain);
                changed.push((place, states));
            });
        for (place, states) in &changed {
            self.mend(*place, *states, chain);
        }
        let changed = changed.into_iter();
        changed.map(|(place, [old, _])| (place, old)).collect()
    }

    /// Has the other half of a large chest go along.
    fn mend(&self, place: Place, [old, new]: [State; 2], chain: u32) {
        let states = &self.catalog.states;
        for (state, is_there) in [(old, false), (new, true)] {
            if let Some((other, half)) = other_half(place, state, states) {
                self.change_alone(other, chain, |there| {
                    mended(there, state, half, is_there, states)
                });
            }
        }
    }

    fn change_alone(
        &self,
        place: Place,
        chain: u32,
        change: impl FnOnce(State) -> Option<State>,
    ) -> bool {
        let mut change = Some(change);
        self.world.change(
            ColumnAt::of(place),
            std::iter::once(place),
            |_, there| change.take()?(there),
            |place, states, chest| self.note(place, states, chest.as_deref(), chain),
        )
    }

    /// Spills what was in a block that is another now, and has the mods know.
    fn note(&self, place: Place, states: [State; 2], chest: Option<&Chest>, chain: u32) {
        for (stack, by) in chest.into_iter().flat_map(Chest::end) {
            self.ground.spill(&stack, place, by);
        }
        let names = states.map(|state| self.catalog.states.block(state));
        self.mods.changed(place, names, chain, self.settings.note);
    }
}
