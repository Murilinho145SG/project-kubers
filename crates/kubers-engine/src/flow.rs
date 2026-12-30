//! How fluids flow, by the game's own rules (`FlowingFluid`). A fluid moves only
//! when something beside it has changed, and only where somebody is.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, PoisonError};

use crate::bytes::Place;
use crate::chunk::{BOTTOM, HEIGHT, State};
use crate::fluids::{FULL, LAVA, Liquid, WATER};
use crate::server::Shared;
use crate::show;
use crate::states::States;
use crate::waits::Waiter;

/// How many fluids move in one tick. The others do in the next.
const MOST: usize = 1000;
/// Ticks until a fluid tries again that comes to where nobody is.
const LATER: u64 = 20;
/// Further away than any way down.
const FAR: u8 = u8::MAX;
/// From how far away people hear lava go out.
const HEARD: f64 = 16.0;

/// Where blocks have changed in this tick.
#[derive(Debug, Default)]
pub(crate) struct Flows(Mutex<HashSet<Place>>);

impl Flows {
    pub(crate) fn note(&self, place: Place) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(place);
    }

    fn take(&self) -> HashSet<Place> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

/// Part of what has to be known is where nobody is.
#[derive(Debug, PartialEq, Eq)]
struct Unseen;

/// A block that a fluid puts in the place of another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Change {
    place: Place,
    old: State,
    new: State,
}

/// A fluid that is about to move.
struct Flow<'a, L> {
    states: &'a States,
    /// Gives nothing where nobody is.
    look: L,
    /// What was there when it was looked at, or is there since.
    known: HashMap<Place, State>,
    changes: Vec<Change>,
    /// What turns to stone when lava falls on it.
    stone: Option<State>,
}

/// The four around it, which are behind the lower and the upper one.
fn around(place: Place) -> impl Iterator<Item = Place> {
    place.beside().into_iter().skip(2)
}

fn below(place: Place) -> Place {
    place.beside()[0]
}

fn above(place: Place) -> Place {
    place.beside()[1]
}

fn is_in_world(place: Place) -> bool {
    usize::try_from(place.y - BOTTOM).is_ok_and(|above| above < HEIGHT)
}

impl<L: Fn(Place) -> Option<State>> Flow<'_, L> {
    fn state(&mut self, place: Place) -> Result<State, Unseen> {
        // There is only air above and below the world.
        if !is_in_world(place) {
            return Ok(0);
        }
        if let Some(state) = self.known.get(&place) {
            return Ok(*state);
        }
        let state = (self.look)(place).ok_or(Unseen)?;
        self.known.insert(place, state);
        Ok(state)
    }

    fn liquid(&mut self, place: Place) -> Result<Option<Liquid>, Unseen> {
        Ok(self.states.liquid(self.state(place)?))
    }

    fn put(&mut self, place: Place, new: State) -> Result<(), Unseen> {
        let old = self.state(place)?;
        if old != new && is_in_world(place) {
            self.known.insert(place, new);
            self.changes.push(Change { place, old, new });
        }
        Ok(())
    }

    fn is_same(&mut self, place: Place, fluid: usize) -> Result<bool, Unseen> {
        let there = self.liquid(place)?;
        Ok(there.is_some_and(|it| it.fluid == fluid))
    }

    fn is_source(&mut self, place: Place, fluid: usize) -> Result<bool, Unseen> {
        let there = self.liquid(place)?;
        Ok(there.is_some_and(|it| it.fluid == fluid && it.is_source))
    }

    /// Whether a fluid gets in there.
    fn is_open(&mut self, place: Place) -> Result<bool, Unseen> {
        let state = self.state(place)?;
        Ok(self.states.is_washed(state))
    }

    /// Whether it may go on there. Where it comes from it does not go back to.
    fn may_enter(&mut self, place: Place, fluid: usize) -> Result<bool, Unseen> {
        Ok(self.is_open(place)? && !self.is_source(place, fluid)?)
    }

    /// Whether it falls down there.
    fn is_hole(&mut self, place: Place, fluid: usize) -> Result<bool, Unseen> {
        let below = below(place);
        Ok(self.is_same(below, fluid)? || self.is_open(below)?)
    }

    fn sources_around(&mut self, place: Place, fluid: usize) -> Result<u8, Unseen> {
        let mut sources = 0;
        for beside in around(place) {
            sources += u8::from(self.is_source(beside, fluid)?);
        }
        Ok(sources)
    }

    /// What would be in a place by what is around it.
    fn becomes(&mut self, place: Place, fluid: usize) -> Result<Option<Liquid>, Unseen> {
        let mut most = 0;
        for beside in around(place) {
            let there = self.liquid(beside)?.filter(|it| it.fluid == fluid);
            most = most.max(there.map_or(0, |it| it.amount));
        }
        // Only water comes from between two that it comes from.
        if fluid == WATER && self.sources_around(place, fluid)? >= 2 {
            let below = below(place);
            if !self.is_open(below)? || self.is_source(below, fluid)? {
                return Ok(Some(Liquid::source(fluid)));
            }
        }
        if self.is_same(above(place), fluid)? {
            return Ok(Some(Liquid::flowing(fluid, FULL, true)));
        }
        let left = most.saturating_sub(self.states.fluids()[fluid].loss());
        Ok((left > 0).then(|| Liquid::flowing(fluid, left, false)))
    }

    fn enter(&mut self, place: Place, new: Liquid, is_down: bool) -> Result<(), Unseen> {
        let is_on_water = is_down && new.fluid == LAVA && self.is_same(place, WATER)?;
        let form = match self.stone {
            Some(stone) if is_on_water => stone,
            _ => self.states.form_of(Some(new)),
        };
        self.put(place, form)
    }

    fn go_on(&mut self, place: Place, from: Liquid) -> Result<(), Unseen> {
        let (below, fluid) = (below(place), from.fluid);
        if self.may_enter(below, fluid)?
            && let Some(new) = self.becomes(below, fluid)?
            && let there = self.liquid(below)?
            && gives_way(there, fluid, true)
        {
            self.enter(below, new, true)?;
            if self.sources_around(place, fluid)? >= 3 {
                self.spread(place, from)?;
            }
        } else if from.is_source || !self.is_hole(place, fluid)? {
            self.spread(place, from)?;
        }
        Ok(())
    }

    /// Flows to the sides from which it is not far to a way down, or to all.
    fn spread(&mut self, place: Place, from: Liquid) -> Result<(), Unseen> {
        let fluid = from.fluid;
        let left = if from.falls {
            FULL - 1
        } else {
            from.amount
                .saturating_sub(self.states.fluids()[fluid].loss())
        };
        if left == 0 {
            return Ok(());
        }
        let (mut nearest, mut to) = (FAR, Vec::new());
        for beside in around(place) {
            if !self.may_enter(beside, fluid)? {
                continue;
            }
            let Some(new) = self.becomes(beside, fluid)? else {
                continue;
            };
            let far = if self.is_hole(beside, fluid)? {
                0
            } else {
                self.way_down(beside, place, 1, fluid)?
            };
            if far < nearest {
                to.clear();
            }
            if far <= nearest {
                let there = self.liquid(beside)?;
                if gives_way(there, fluid, false) {
                    to.push((beside, new));
                }
                nearest = far;
            }
        }
        for (beside, new) in to {
            self.enter(beside, new, false)?;
        }
        Ok(())
    }

    /// How many blocks it is to a way down.
    fn way_down(&mut self, at: Place, from: Place, far: u8, fluid: usize) -> Result<u8, Unseen> {
        let mut nearest = FAR;
        for beside in around(at).filter(|it| *it != from) {
            if !self.may_enter(beside, fluid)? {
                continue;
            }
            if self.is_hole(beside, fluid)? {
                return Ok(far);
            }
            if far < self.states.fluids()[fluid].sight() {
                nearest = nearest.min(self.way_down(beside, at, far + 1, fluid)?);
            }
        }
        Ok(nearest)
    }

    /// Has the fluid at a place move once.
    fn go(&mut self, place: Place) -> Result<(), Unseen> {
        // What is in other blocks, such as fences, stays there.
        let Some(mut now) = self.liquid(place)?.filter(|it| it.is_alone) else {
            return Ok(());
        };
        if !now.is_source {
            let new = self.becomes(place, now.fluid)?;
            if new != Some(now) {
                self.put(place, self.states.form_of(new))?;
            }
            match new {
                Some(new) => now = new,
                None => return Ok(()),
            }
        }
        self.go_on(place, now)
    }
}

/// Whether what flows takes the place of the fluid that is there already.
fn gives_way(there: Option<Liquid>, new: usize, is_down: bool) -> bool {
    /// How much of lava has to be there for water to get in.
    const HIGH: u8 = 4;
    match there {
        None => true,
        Some(there) if there.fluid == LAVA => new == WATER && there.amount >= HIGH,
        Some(there) => is_down && there.fluid != new,
    }
}

/// What lava becomes with water beside or above it.
fn hardened(
    lava: Liquid,
    place: Place,
    states: &States,
    look: impl Fn(Place) -> Option<State>,
) -> Option<State> {
    let is_water = |place| {
        let there = look(place).and_then(|state| states.liquid(state));
        there.is_some_and(|it| it.fluid == WATER)
    };
    let is_wet = around(place).chain([above(place)]).any(is_water);
    let name = if lava.is_source {
        "minecraft:obsidian"
    } else {
        "minecraft:cobblestone"
    };
    (lava.fluid == LAVA && is_wet).then(|| states.usual(name))?
}

impl Shared {
    /// Has the fluid at a place move when it is time for it to.
    fn let_flow(&self, place: Place, liquid: Liquid, ticks: Option<u64>) {
        let fluid = &self.catalog.states.fluids()[liquid.fluid];
        let name = if liquid.is_source {
            &fluid.name
        } else {
            &fluid.flowing
        };
        let ticks = ticks.unwrap_or_else(|| fluid.delay());
        self.world.wait(place, Waiter::Fluid(name.clone()), ticks);
    }

    /// Has the fluids move whose time has come, and wakes those beside which
    /// something has changed.
    pub(crate) fn flow(&self, due: impl IntoIterator<Item = Place>) {
        for (number, place) in due.into_iter().enumerate() {
            let ticks = if number >= MOST {
                1
            } else if self.flow_at(place).is_err() {
                LATER
            } else {
                continue;
            };
            let there = self.world.get_seen(place);
            if let Some(liquid) = there.and_then(|it| self.catalog.states.liquid(it)) {
                self.let_flow(place, liquid, Some(ticks));
            }
        }
        let changed = self.world.flows.take();
        let near = changed.iter().flat_map(|place| place.beside());
        let near: HashSet<_> = near.chain(changed.iter().copied()).collect();
        for place in near {
            self.wake_fluid(place);
        }
    }

    fn flow_at(&self, place: Place) -> Result<(), Unseen> {
        let states = &self.catalog.states;
        let mut flow = Flow {
            states,
            look: |place| self.world.get_seen(place),
            known: HashMap::new(),
            changes: Vec::new(),
            stone: states.usual("minecraft:stone"),
        };
        let done = flow.go(place);
        for Change { place, old, new } in flow.changes {
            if !self.change(place, 0, |there| (there == old).then_some(new)) {
                continue;
            }
            let is_lava = |state| states.liquid(state).is_some_and(|it| it.fluid == LAVA);
            if Some(new) == flow.stone {
                self.tell_fizz(place);
            } else if states.liquid(old).is_none() && !is_lava(new) {
                self.leave(place, old);
            }
        }
        done
    }

    fn wake_fluid(&self, place: Place) {
        let (states, world) = (&self.catalog.states, &self.world);
        let Some(there) = world.get_seen(place) else {
            return;
        };
        let Some(liquid) = states.liquid(there).filter(|it| it.is_alone) else {
            return;
        };
        match hardened(liquid, place, states, |place| world.get_seen(place)) {
            Some(new) => {
                if self.change(place, 0, |now| (now == there).then_some(new)) {
                    self.tell_fizz(place);
                }
            }
            None => self.let_flow(place, liquid, None),
        }
    }

    fn tell_fizz(&self, place: Place) {
        let fizz = show::fizz(place, &self.catalog.numbers);
        self.players.tell_near(place, HEARD, &fizz);
    }
}

#[cfg(test)]
mod tests;
