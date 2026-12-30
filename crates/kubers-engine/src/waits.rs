//! The blocks of mods that wait for something, in the file of their column.
//! Those of the game's own are left as they are.

use crate::bytes::Place;
use crate::nbt::{Compound, Tag};
use crate::states::States;

pub(crate) const WAITS: &str = "block_ticks";

/// A block that is to be told when some time has passed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Wait {
    pub(crate) place: Place,
    pub(crate) block: String,
    /// The ticks until then.
    pub(crate) ticks: i32,
}

/// One of the blocks that wait, if a mod's.
fn wait(wait: &Tag, states: &States) -> Option<Wait> {
    let wait = wait.as_compound()?;
    let block = wait.get("i")?.as_text()?;
    let is_of_a_mod = states.is_of_a_mod(states.usual(block)?);
    let number = |name| wait.get(name)?.as_int();
    is_of_a_mod.then_some(Wait {
        place: Place {
            x: number("x")?,
            y: number("y")?,
            z: number("z")?,
        },
        block: block.to_owned(),
        ticks: number("t")?,
    })
}

pub(crate) fn read(column: &Compound, states: &States) -> Vec<Wait> {
    let waits = column.get(WAITS).and_then(Tag::as_list);
    let waits = waits.unwrap_or_default().iter();
    waits.filter_map(|it| wait(it, states)).collect()
}

/// Puts down which blocks of mods wait, among those of the game.
pub(crate) fn write(column: &mut Compound, waits: &[Wait], states: &States) {
    let old = column.get(WAITS).and_then(Tag::as_list);
    let others = old.unwrap_or_default().iter();
    let others = others.filter(|it| wait(it, states).is_none());
    let mut all: Vec<_> = others.filter_map(Tag::as_compound).cloned().collect();
    all.extend(waits.iter().map(|wait| {
        let mut tag = Compound::default();
        tag.set("i", Tag::name(&wait.block));
        let Place { x, y, z } = wait.place;
        // None of them comes before others.
        for (name, value) in [("x", x), ("y", y), ("z", z), ("t", wait.ticks), ("p", 0)] {
            tag.set(name, Tag::int(value));
        }
        tag
    }));
    if all.is_empty() {
        column.remove(WAITS);
    } else {
        column.set(WAITS, Tag::compounds(all));
    }
}
