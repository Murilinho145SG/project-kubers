//! Which form a block is placed in: where its front is, and whether it becomes
//! one with the chest beside it.

use crate::bytes::Place;
use crate::chunk::State;
use crate::players::Spot;
use crate::states::{FACING, States};

/// Tells which half of a large chest a block is, or that it is a small one.
const TYPE: &str = "type";
const SINGLE: &str = "single";
/// The sides of a block, by the numbers that the game gives them.
const SIDES: [&str; 6] = ["down", "up", "north", "south", "west", "east"];
/// The sides to the right of each other.
const AROUND: [&str; 4] = ["north", "east", "south", "west"];

/// How somebody places a block.
pub(crate) struct Placing {
    pub(crate) place: Place,
    /// The side of the block that they place it on.
    pub(crate) side: usize,
    pub(crate) spot: Spot,
    pub(crate) is_sneaking: bool,
}

/// The side so many quarters of a turn to the right.
fn turned(side: &str, quarters: usize) -> &'static str {
    let at = AROUND.iter().position(|it| *it == side).unwrap_or(0);
    AROUND[(at + quarters) % 4]
}

fn beside(place: Place, side: &str) -> Place {
    let at = SIDES.iter().position(|it| *it == side).unwrap_or(0);
    place.beside()[at]
}

impl Placing {
    /// The side that looks at who places it.
    fn front(&self) -> &'static str {
        // From the south on, over the west.
        match self.spot.yaw.rem_euclid(360.0) {
            45.0..135.0 => "east",
            135.0..225.0 => "south",
            225.0..315.0 => "west",
            _ => "north",
        }
    }

    /// The same, but it may be the top or the bottom too.
    fn front_of_all(&self) -> &'static str {
        let (yaw, pitch) = (self.spot.yaw.to_radians(), self.spot.pitch.to_radians());
        let flat = pitch.cos() * yaw.sin().abs().max(yaw.cos().abs());
        if pitch.sin().abs() <= flat {
            self.front()
        } else if pitch > 0.0 {
            "up"
        } else {
            "down"
        }
    }

    /// The form that a block is placed in. Those that are not known here stay as
    /// they usually are.
    pub(crate) fn form(
        &self,
        usual: State,
        states: &States,
        look: impl Fn(Place) -> Option<State>,
    ) -> State {
        let kind = states.holder(usual).map(|holder| holder.name);
        let front = match kind {
            Some("chest" | "trapped_chest") => return self.chest(usual, states, look),
            Some("hopper") => match SIDES.get(self.side) {
                Some(side @ (&"north" | &"south" | &"west" | &"east")) => turned(side, 2),
                _ => "down",
            },
            Some(_) => self.front_of_all(),
            None if states.is_of_a_mod(usual) => self.front(),
            None => return usual,
        };
        states.with(usual, FACING, front).unwrap_or(usual)
    }

    fn chest(&self, usual: State, states: &States, look: impl Fn(Place) -> Option<State>) -> State {
        // The front of a small chest of the same kind there.
        let front_at = |side: &str| {
            let there = look(beside(self.place, side))?;
            let is_small = states.block(there) == states.block(usual)
                && states.property(there, TYPE) == Some(SINGLE);
            is_small.then(|| states.property(there, FACING))?
        };
        let mut front = self.front();
        let mut half = SINGLE;
        let side = SIDES[self.side.min(5)];
        if self.is_sneaking {
            // Only with the very chest that it is placed on.
            let on = turned(side, 2);
            if self.side >= 2
                && let Some(its) = front_at(on)
                && its != side
                && its != on
            {
                front = turned(its, 0);
                half = if turned(front, 3) == on {
                    "right"
                } else {
                    "left"
                };
            }
        } else if front_at(turned(front, 1)) == Some(front) {
            half = "left";
        } else if front_at(turned(front, 3)) == Some(front) {
            half = "right";
        }
        let form = states.with(usual, FACING, front);
        let form = form.and_then(|form| states.with(form, TYPE, half));
        form.unwrap_or(usual)
    }
}

/// Where the other half of a large chest is, and which half that is.
pub(crate) fn other_half(
    place: Place,
    state: State,
    states: &States,
) -> Option<(Place, &'static str)> {
    states.holder(state)?;
    let front = states.property(state, FACING)?;
    match states.property(state, TYPE)? {
        "left" => Some((beside(place, turned(front, 1)), "right")),
        "right" => Some((beside(place, turned(front, 3)), "left")),
        _ => None,
    }
}

/// The form that a chest takes when the block beside it, where its other half is
/// or would be, has become one with it or is gone. `other` is that block.
pub(crate) fn mended(
    chest: State,
    other: State,
    half: &str,
    is_there: bool,
    states: &States,
) -> Option<State> {
    let is_like = states.block(chest) == states.block(other)
        && states.property(chest, FACING) == states.property(other, FACING);
    let (from, to) = if is_there {
        (SINGLE, half)
    } else {
        (half, SINGLE)
    };
    let is_so = is_like && states.property(chest, TYPE) == Some(from);
    is_so.then(|| states.with(chest, TYPE, to))?
}
