//! What moves and falls bumps into, and how far it gets until then.

use crate::bytes::Place;
use crate::chunk::State;
use crate::players::whole;
use crate::states::States;

/// So near counts as touching.
pub(crate) const TOUCH: f64 = 1e-7;

/// How much room something takes up. It stands in the middle of the bottom.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Size {
    pub(crate) wide: f64,
    pub(crate) high: f64,
}

/// A part of the world, from its lowest to its highest corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Room {
    pub(crate) least: [f64; 3],
    pub(crate) most: [f64; 3],
}

impl Room {
    pub(crate) fn of(at: [f64; 3], size: Size) -> Self {
        let half = size.wide / 2.0;
        Self {
            least: [at[0] - half, at[1], at[2] - half],
            most: [at[0] + half, at[1] + size.high, at[2] + half],
        }
    }

    /// Whether the two are in the same place on one axis.
    fn is_beside(&self, other: &Self, axis: usize) -> bool {
        self.least[axis] < other.most[axis] - TOUCH && self.most[axis] > other.least[axis] + TOUCH
    }

    pub(crate) fn overlaps(&self, other: &Self) -> bool {
        (0..3).all(|axis| self.is_beside(other, axis))
    }
}

/// The blocks around, as things bump into them.
#[derive(Clone, Copy)]
pub(crate) struct Solids<'a> {
    /// What is in a place, or nothing when nobody sees it.
    pub(crate) look: &'a dyn Fn(Place) -> Option<State>,
    pub(crate) states: &'a States,
}

impl Solids<'_> {
    /// What a block fills of the world. What nobody sees is a wall.
    pub(crate) fn filled(&self, place: Place) -> Option<Room> {
        let (bottom, top) = match (self.look)(place) {
            Some(state) => {
                let shape = self.states.shape(state)?;
                (shape.bottom, shape.top)
            }
            None if place.is_in_height() => (0, 16),
            None => return None,
        };
        let [x, y, z] = [place.x, place.y, place.z].map(f64::from);
        Some(Room {
            least: [x, y + f64::from(bottom) / 16.0, z],
            most: [x + 1.0, y + f64::from(top) / 16.0, z + 1.0],
        })
    }

    /// How far something gets on one axis until a block stops it.
    pub(crate) fn clip(&self, room: &Room, axis: usize, wanted: f64) -> f64 {
        let mut swept = *room;
        swept.least[axis] += wanted.min(0.0);
        swept.most[axis] += wanted.max(0.0);
        let [from, to] = [swept.least, swept.most].map(|corner| corner.map(whole));
        let mut step = wanted;
        // Fences reach into the place above them.
        for y in from[1] - 1..=to[1] {
            for x in from[0]..=to[0] {
                for z in from[2]..=to[2] {
                    let Some(block) = self.filled(Place { x, y, z }) else {
                        continue;
                    };
                    let mut others = (0..3).filter(|other| *other != axis);
                    if !others.all(|other| room.is_beside(&block, other)) {
                        continue;
                    }
                    if wanted > 0.0 && room.most[axis] <= block.least[axis] + TOUCH {
                        step = step.min((block.least[axis] - room.most[axis]).max(0.0));
                    } else if wanted < 0.0 && room.least[axis] >= block.most[axis] - TOUCH {
                        step = step.max((block.most[axis] - room.least[axis]).min(0.0));
                    }
                }
            }
        }
        step
    }
}
