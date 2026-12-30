//! How things fall, slide and come to rest, as the game has it.

use crate::bytes::Place;
use crate::chunk::State;
use crate::players::whole;
use crate::states::States;

/// How wide and how high an item is.
pub(crate) const SIZE: f64 = 0.25;
const GRAVITY: f64 = 0.04;
/// How much of its motion is left after a tick in the air.
const AIR: f64 = 0.98;
/// How much of that most blocks leave to what slides on them.
const SLIDES: f64 = 0.6;
/// The most that anything goes in a tick.
const FASTEST: f64 = 3.0;
/// Two things that touch are not in each other.
const TOUCH: f64 = 1e-7;

/// Where something is and goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Fall {
    /// The middle of its bottom.
    pub(crate) at: [f64; 3],
    pub(crate) motion: [f64; 3],
    pub(crate) is_on_ground: bool,
}

/// A box, by its corner with the least of all and that with the most.
#[derive(Clone, Copy)]
struct Room {
    least: [f64; 3],
    most: [f64; 3],
}

impl Room {
    fn of(at: [f64; 3]) -> Self {
        let half = SIZE / 2.0;
        Self {
            least: [at[0] - half, at[1], at[2] - half],
            most: [at[0] + half, at[1] + SIZE, at[2] + half],
        }
    }

    fn overlaps(&self, other: &Self, axis: usize) -> bool {
        self.least[axis] < other.most[axis] - TOUCH && self.most[axis] > other.least[axis] + TOUCH
    }
}

/// What a block takes up. What nobody sees is as solid as stone.
fn filled(place: Place, state: Option<State>, states: &States) -> Option<Room> {
    let (bottom, top) = match state {
        Some(state) => {
            let shape = states.shape(state)?;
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
    pub(crate) fn go(&mut self, look: impl Fn(Place) -> Option<State>, states: &States) {
        let place = self.place();
        let is_in_fluid = look(place).is_some_and(|state| states.liquid(state).is_some());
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
        self.leave_block(&look, states);
        let wanted = self.motion;
        for axis in [1, 0, 2] {
            let step = self.clip(axis, wanted[axis], &look, states);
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
    fn leave_block(&mut self, look: &impl Fn(Place) -> Option<State>, states: &States) {
        let place = self.place();
        let Some(block) = filled(place, look(place), states) else {
            return;
        };
        let room = Room::of(self.at);
        let above = Place {
            y: place.y + 1,
            ..place
        };
        let is_free = filled(above, look(above), states).is_none();
        if (0..3).all(|axis| room.overlaps(&block, axis)) && is_free {
            self.at[1] = block.most[1];
            self.motion = [0.0; 3];
        }
    }

    /// How far it gets that way before something is in its way.
    fn clip(
        &self,
        axis: usize,
        wanted: f64,
        look: &impl Fn(Place) -> Option<State>,
        states: &States,
    ) -> f64 {
        let room = Room::of(self.at);
        let mut swept = room;
        swept.least[axis] += wanted.min(0.0);
        swept.most[axis] += wanted.max(0.0);
        let [from, to] = [swept.least, swept.most].map(|corner| corner.map(whole));
        let mut step = wanted;
        // Fences reach into the place above them.
        for y in from[1] - 1..=to[1] {
            for x in from[0]..=to[0] {
                for z in from[2]..=to[2] {
                    let place = Place { x, y, z };
                    let Some(block) = filled(place, look(place), states) else {
                        continue;
                    };
                    let mut others = (0..3).filter(|other| *other != axis);
                    if !others.all(|other| room.overlaps(&block, other)) {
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

#[cfg(test)]
mod tests {
    use super::Fall;
    use crate::bytes::Place;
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
            fall.go(|place| Some(look(place)), &states);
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
