//! What a creature knows of the world around it while it makes up its mind.

use std::collections::HashMap;
use std::sync::Arc;

use super::creature::Creature;
use super::kind::Kind;
use crate::bytes::Place;
use crate::catalog::Catalog;
use crate::lying::Look;
use crate::sight::angles;
use crate::solid::{Room, Solids};
use crate::stack::Stack;
use crate::world::ColumnAt;

/// Another creature, as it was at the end of the last tick.
#[derive(Debug, Clone)]
pub(super) struct Other {
    pub(super) uuid: u128,
    pub(super) kind: Arc<Kind>,
    pub(super) at: [f64; 3],
    pub(super) room: Room,
    pub(super) is_child: bool,
    pub(super) is_in_love: bool,
}

/// A player, and what they have in their hands.
#[derive(Debug)]
pub(super) struct Watcher {
    pub(super) id: i32,
    /// Where their eyes are.
    pub(super) eyes: [f64; 3],
    pub(super) feet: Place,
    pub(super) holds: [Option<i32>; 2],
}

/// All that there is to know.
pub(super) struct Around<'a> {
    pub(super) solids: Solids<'a>,
    pub(super) catalog: &'a Catalog,
    pub(super) herd: &'a Herd,
    pub(super) players: &'a [Watcher],
}

/// All creatures that somebody sees.
#[derive(Debug, Default)]
pub(super) struct Herd {
    all: HashMap<u128, Other>,
    columns: HashMap<ColumnAt, Vec<u128>>,
}

pub(super) fn far(one: [f64; 3], other: [f64; 3]) -> f64 {
    let [x, y, z] = [0, 1, 2].map(|axis| one[axis] - other[axis]);
    (x * x + y * y + z * z).sqrt()
}

impl Herd {
    pub(super) fn add(&mut self, at: ColumnAt, creature: &Creature) {
        let other = creature.as_other();
        self.columns.entry(at).or_default().push(other.uuid);
        self.all.insert(other.uuid, other);
    }

    pub(super) fn find(&self, uuid: u128) -> Option<&Other> {
        self.all.get(&uuid)
    }

    /// The nearest one that is right, up to so many blocks away.
    pub(super) fn nearest(
        &self,
        at: [f64; 3],
        most: f64,
        is_right: impl Fn(&Other) -> bool,
    ) -> Option<&Other> {
        let right = self.all.values().filter(|it| is_right(it));
        let right = right.map(|it| (far(at, it.at), it));
        let near = right.filter(|(far, _)| *far <= most);
        near.min_by(|(one, _), (other, _)| one.total_cmp(other))
            .map(|(_, it)| it)
    }

    /// Those that stand in each other's way with one. As with the game's own, only
    /// so many of them count.
    pub(super) fn crowd(&self, at: ColumnAt, uuid: u128, room: &Room) -> Vec<[f64; 3]> {
        const MOST: usize = 24;
        let beside = self.columns.get(&at).into_iter().flatten();
        let beside = beside.filter(|it| **it != uuid);
        let beside = beside.filter_map(|it| self.all.get(it));
        let beside = beside.filter(|it| it.room.overlaps(room));
        beside.take(MOST).map(|it| it.at).collect()
    }
}

impl Watcher {
    pub(super) fn of((player, now): &Look) -> Self {
        const EYES: f64 = 1.62;
        let items = player.items();
        let item = |stack: Option<&Stack>| stack.map(|stack| stack.item);
        Self {
            id: player.id,
            eyes: [now.spot.x, now.spot.y + EYES, now.spot.z],
            feet: now.spot.place(),
            holds: [item(items.held()), item(items.in_other_hand())],
        }
    }

    pub(super) fn nearest(all: &[Self], at: [f64; 3], most: f64) -> Option<&Self> {
        let near = all.iter().map(|it| (far(at, it.eyes), it));
        let near = near.filter(|(far, _)| *far <= most);
        near.min_by(|(one, _), (other, _)| one.total_cmp(other))
            .map(|(_, it)| it)
    }
}

/// Which way one has to look to see something.
pub(super) fn look(from: [f64; 3], to: [f64; 3]) -> [f32; 2] {
    angles([0, 1, 2].map(|axis| to[axis] - from[axis]))
}
