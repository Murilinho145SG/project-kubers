//! What waits for something, in the file of its column: blocks of mods, and
//! fluids that are about to flow. Blocks of the game's own are left as they are.

use crate::bytes::Place;
use crate::nbt::{Compound, Tag};
use crate::states::States;

pub(crate) const WAITS: &str = "block_ticks";
const FLOWS: &str = "fluid_ticks";

/// Something that waits, by its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Waiter {
    Block(String),
    Fluid(String),
}

/// What is to happen in a place when some time has passed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Wait {
    pub(crate) place: Place,
    pub(crate) what: Waiter,
    /// The ticks until then.
    pub(crate) ticks: i32,
}

impl Waiter {
    /// What waits in one of the two lists, if it is for the engine to know.
    fn of(list: &str, name: &str, states: &States) -> Option<Self> {
        let name = name.to_owned();
        if list == FLOWS {
            let mut fluids = states.fluids().iter();
            let is_known = fluids.any(|it| it.name == name || it.flowing == name);
            return is_known.then_some(Self::Fluid(name));
        }
        let is_of_a_mod = states.is_of_a_mod(states.usual(&name)?);
        is_of_a_mod.then_some(Self::Block(name))
    }

    fn list_and_name(&self) -> (&'static str, &str) {
        match self {
            Self::Block(name) => (WAITS, name),
            Self::Fluid(name) => (FLOWS, name),
        }
    }
}

fn wait(list: &str, wait: &Tag, states: &States) -> Option<Wait> {
    let wait = wait.as_compound()?;
    let number = |name| wait.get(name)?.as_int();
    Some(Wait {
        what: Waiter::of(list, wait.get("i")?.as_text()?, states)?,
        place: Place {
            x: number("x")?,
            y: number("y")?,
            z: number("z")?,
        },
        ticks: number("t")?,
    })
}

fn all<'a>(column: &'a Compound, list: &str) -> &'a [Tag] {
    let all = column.get(list).and_then(Tag::as_list);
    all.unwrap_or_default()
}

pub(crate) fn read(column: &Compound, states: &States) -> Vec<Wait> {
    let waits = [WAITS, FLOWS].into_iter().flat_map(|list| {
        let waits = all(column, list).iter();
        waits.filter_map(move |it| wait(list, it, states))
    });
    waits.collect()
}

/// Puts down what waits, among what is only for the game to know.
pub(crate) fn write(column: &mut Compound, waits: &[Wait], states: &States) {
    for list in [WAITS, FLOWS] {
        let others = all(column, list).iter();
        let others = others.filter(|it| wait(list, it, states).is_none());
        let mut all: Vec<_> = others.filter_map(Tag::as_compound).cloned().collect();
        all.extend(waits.iter().filter_map(|wait| {
            let (its_list, name) = wait.what.list_and_name();
            if its_list != list {
                return None;
            }
            let mut tag = Compound::default();
            tag.set("i", Tag::name(name));
            let Place { x, y, z } = wait.place;
            // None of them comes before others.
            for (name, value) in [("x", x), ("y", y), ("z", z), ("t", wait.ticks), ("p", 0)] {
                tag.set(name, Tag::int(value));
            }
            Some(tag)
        }));
        if all.is_empty() {
            column.remove(list);
        } else {
            column.set(list, Tag::compounds(all));
        }
    }
}
