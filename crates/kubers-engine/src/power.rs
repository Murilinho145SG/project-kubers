//! Blocks of mods that give energy to those around them, tick by tick.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

use crate::bytes::Place;
use crate::holder::{Chest, Holder};
use crate::server::Shared;
use crate::world::{ColumnAt, World};

/// Where blocks are that give energy, in the columns that are kept.
#[derive(Debug, Default)]
pub(crate) struct Givers(Mutex<BTreeSet<Place>>);

impl Givers {
    fn with<T>(&self, does: impl FnOnce(&mut BTreeSet<Place>) -> T) -> T {
        does(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Takes in what stands at a place.
    pub(crate) fn note(&self, place: Place, holder: &Holder) {
        if holder.gives() > 0 {
            self.with(|all| all.insert(place));
        }
    }
}

impl World {
    /// The blocks that somebody sees and that give energy to others.
    fn giving(&self) -> Vec<Arc<Chest>> {
        let mut giving = Vec::new();
        for place in self.givers.with(|all| all.clone()) {
            let at = ColumnAt::of(place);
            if self.get_seen(place).is_some() {
                let chest = self.chest(place);
                match chest.filter(|chest| chest.holder.gives() > 0) {
                    Some(chest) => giving.push(chest),
                    None => {
                        self.givers.with(|all| all.remove(&place));
                    }
                }
            } else if !self.is_loaded(at) {
                self.givers.with(|all| all.remove(&place));
                // It may have been read just now, before that.
                if self.is_loaded(at) {
                    self.givers.with(|all| all.insert(place));
                }
            }
        }
        giving
    }
}

impl Shared {
    /// Has all blocks that somebody sees give what they give in a tick.
    pub(crate) fn give_energy(&self) {
        for from in self.world.giving() {
            let mut left = from.holder.gives();
            for beside in from.place.beside() {
                if left == 0 || from.with_works(|works| works.energy).unwrap_or(0) == 0 {
                    break;
                }
                let is_there = self.world.get_seen(beside).is_some();
                let Some(to) = is_there.then(|| self.world.chest(beside)).flatten() else {
                    continue;
                };
                let Some(taker) = to.holder.as_machine() else {
                    continue;
                };
                let moved = from.with_both(&to, |own, theirs| {
                    let moved = theirs.receive(taker, left.min(own.energy));
                    own.energy -= moved;
                    moved
                });
                let moved = moved.unwrap_or(0);
                if moved > 0 {
                    left -= moved;
                    self.world.note_change(from.place);
                    self.world.note_change(to.place);
                }
            }
        }
    }
}
