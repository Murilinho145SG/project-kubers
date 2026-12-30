//! What blocks hold, among all else that a column's file has of its blocks.

use std::collections::HashSet;

use crate::bytes::Place;
use crate::catalog::with_origin;
use crate::chunk::Chunk;
use crate::nbt::{Compound, Tag};
use crate::states::States;
use crate::world::ColumnAt;

const LIST: &str = "block_entities";

fn listed(column: &Compound) -> impl Iterator<Item = &Compound> {
    let list = column.get(LIST).and_then(Tag::as_list);
    list.unwrap_or_default().iter().filter_map(Tag::as_compound)
}

fn place(held: &Compound) -> Option<Place> {
    let at = |name| held.get(name).and_then(Tag::as_int);
    Some(Place {
        x: at("x")?,
        y: at("y")?,
        z: at("z")?,
    })
}

fn holds_items(place: Place, chunk: &Chunk, states: &States) -> bool {
    let state = chunk.get(place.x, place.y, place.z);
    state.is_some_and(|state| states.holder(state).is_some())
}

/// What the file has of blocks that hold items.
pub(crate) fn read(
    column: &Compound,
    at: ColumnAt,
    chunk: &Chunk,
    states: &States,
) -> Vec<(Place, Compound)> {
    listed(column)
        .filter_map(|held| Some((place(held)?, held)))
        .filter(|(place, _)| ColumnAt::of(*place) == at && holds_items(*place, chunk, states))
        .map(|(place, held)| (place, held.clone()))
        .collect()
}

/// Puts down what blocks hold now. Of all else, that stays whose block is still
/// there.
pub(crate) fn write(
    column: &mut Compound,
    at: ColumnAt,
    [before, now]: [&Chunk; 2],
    items: &[(Place, Compound)],
    states: &States,
) {
    let stays = |held: &&Compound| {
        let Some(place) = place(held) else {
            return true;
        };
        let block = |chunk: &Chunk| Some(states.block(chunk.get(place.x, place.y, place.z)?));
        block(before) == block(now) && !holds_items(place, now, states)
    };
    let mut all: Vec<_> = listed(column).filter(stays).cloned().collect();
    all.extend(items.iter().map(|(_, held)| held.clone()));
    // The game's own server shows those only that have something there.
    let known: HashSet<_> = all.iter().filter_map(place).collect();
    let drawn = states.drawn();
    for ([x, z], y, name) in now.find(|state| *drawn.get(usize::from(state))?) {
        let place = Place {
            x: at.x << 4 | i32::from(x),
            y: y.into(),
            z: at.z << 4 | i32::from(z),
        };
        if !known.contains(&place) {
            let mut held = Compound::default();
            held.set("id", Tag::name(&with_origin(name)));
            for (name, value) in [("x", place.x), ("y", place.y), ("z", place.z)] {
                held.set(name, Tag::int(value));
            }
            all.push(held);
        }
    }
    if all.is_empty() {
        column.remove(LIST);
    } else {
        column.set(LIST, Tag::compounds(all));
    }
}
