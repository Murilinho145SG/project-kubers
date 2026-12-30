//! How things fall, slide and come to rest, as the game has it.

use crate::bytes::Place;
use crate::players::whole;
use crate::solid::{Room, Size, Solids, TOUCH};

/// How wide and how high an item is.
pub(crate) const SIZE: f64 = 0.25;
const GRAVITY: f64 = 0.04;
/// How much of its motion is left after a tick in the air.
const AIR: f64 = 0.98;
/// How much of that most blocks leave to what slides on them.
const SLIDES: f64 = 0.6;
/// The most that anything goes in a tick.
const FASTEST: f64 = 3.0;
pub(crate) const ROOM: Size = Size {
    wide: SIZE,
    high: SIZE,
};

/// Where something is and goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Fall {
    /// The middle of its bottom.
    pub(crate) at: [f64; 3],
    pub(crate) motion: [f64; 3],
    pub(crate) is_on_ground: bool,
}

impl Fall {
    pub(crate) fn place(&self) -> Place {
        let [x, y, z] = self.at.map(whole);
        Place { x, y, z }
    }

    pub(crate) fn is_at_rest(&self) -> bool {
        let [x, _, z] = self.motion;
        self.is_on_ground && x * x + z * z < 1e-5
    }

    /// Goes on by a tick.
    pub(crate) fn go(&mut self, solids: &Solids<'_>) {
        let place = self.place();
        let is_in_fluid =
            (solids.look)(place).is_some_and(|state| solids.states.liquid(state).is_some());
        if is_in_fluid {
            // It floats up slowly.
            self.motion = self.motion.map(|part| part * 0.99);
            if self.motion[1] < 0.06 {
                self.motion[1] += 5e-4;
            }
        } else {
            self.motion[1] -= GRAVITY;
        }
        self.motion = self.motion.map(|part| part.clamp(-FASTEST, FASTEST));
        self.leave_block(solids);
        let wanted = self.motion;
        for axis in [1, 0, 2] {
            let step = solids.clip(&Room::of(self.at, ROOM), axis, wanted[axis]);
            self.at[axis] += step;
            if (step - wanted[axis]).abs() > TOUCH {
                self.motion[axis] = 0.0;
            }
        }
        // All that stops it from below is ground.
        self.is_on_ground = wanted[1] < 0.0 && self.motion[1] == 0.0;
        let slides = if self.is_on_ground { SLIDES * AIR } else { AIR };
        self.motion[0] *= slides;
        self.motion[1] *= AIR;
        self.motion[2] *= slides;
    }

    /// Gets on top of a block that was put where it is.
    fn leave_block(&mut self, solids: &Solids<'_>) {
        let place = self.place();
        let Some(block) = solids.filled(place) else {
            return;
        };
        let room = Room::of(self.at, ROOM);
        let above = Place {
            y: place.y + 1,
            ..place
        };
        let is_free = solids.filled(above).is_none();
        if room.overlaps(&block) && is_free {
            self.at[1] = block.most[1];
            self.motion = [0.0; 3];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Fall;
    use crate::bytes::Place;
    use crate::solid::Solids;
    use crate::states::States;

    /// Three kinds of blocks: air, stone and the lower half of a slab.
    fn states() -> States {
        let block = |id: u16, kind: &str| {
            serde_json::json!({
                "definition": {"type": kind},
                "states": [{"id": id, "default": true, "properties": {"type": "bottom"}}],
            })
        };
        let report = serde_json::json!({
            "minecraft:air": block(0, "minecraft:air"),
            "minecraft:stone": block(1, "minecraft:block"),
            "minecraft:oak_slab": block(2, "minecraft:slab"),
        });
        States::new(serde_json::from_value(report).unwrap())
    }

    fn lands(from: [f64; 3], motion: [f64; 3], look: impl Fn(Place) -> u16) -> [f64; 3] {
        let states = states();
        let mut fall = Fall {
            at: from,
            motion,
            is_on_ground: false,
        };
        for _ in 0..200 {
            fall.go(&Solids {
                look: &|place| Some(look(place)),
                states: &states,
            });
        }
        assert!(fall.is_at_rest(), "{fall:?}");
        fall.at
    }

    #[test]
    fn things_land_on_what_is_below() {
        let floor = |place: Place| u16::from(place.y < 0);
        let [x, y, _] = lands([0.5, 5.0, 0.5], [0.2, 0.2, 0.0], floor);
        assert!(y.abs() < 1e-6, "{y}");
        assert!((2.0..6.0).contains(&x), "{x}");
        let slab = |place: Place| if place.y < 0 { 2 } else { 0 };
        let [_, y, _] = lands([0.5, 5.0, 0.5], [0.0; 3], slab);
        assert!((y + 0.5).abs() < 1e-6, "{y}");
    }

    #[test]
    fn walls_stop_them() {
        let room = |place: Place| u16::from(place.y < 0 || place.x == 2);
        let [x, ..] = lands([0.5, 1.0, 0.5], [1.0, 0.0, 0.0], room);
        assert!((x - 1.875).abs() < 1e-6, "{x}");
    }

    #[test]
    fn a_block_put_on_them_lifts_them() {
        let one = |place: Place| u16::from(place.y <= 0);
        let [_, y, _] = lands([0.5, 0.0, 0.5], [0.0; 3], one);
        assert!((y - 1.0).abs() < 1e-6, "{y}");
    }
}
