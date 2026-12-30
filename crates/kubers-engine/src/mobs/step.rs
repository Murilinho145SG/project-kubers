//! How creatures walk, jump, swim and fall, by the game's own numbers
//! (`LivingEntity.travel`).

use crate::bytes::Place;
use crate::fluids::LAVA;
use crate::players::whole;
use crate::solid::{Room, Size, Solids, TOUCH};

/// What takes a creature down in a tick, and what is left of that then.
const GRAVITY: f64 = 0.08;
const AIR: f64 = 0.98;
/// What is left of how fast it goes to the sides, in the air and on most blocks.
const GLIDES: f64 = 0.91;
const SLIDES: f64 = 0.6;
const JUMP: f64 = 0.42;
/// How high it gets without a jump.
const RISE: f64 = 0.6;
/// How far it pushes itself in a tick where it has no ground.
const PADDLE: f64 = 0.02;
const WET: f64 = 0.8;
const FASTEST: f64 = 3.92;

/// What it swims in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Bath {
    Water,
    Lava,
}

/// Where a creature wants to go in a tick.
#[derive(Debug, Clone, Copy)]
pub(super) struct Walk {
    pub(super) yaw: f32,
    pub(super) speed: f64,
    pub(super) jumps: bool,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Step {
    /// The middle of its feet.
    pub(super) at: [f64; 3],
    pub(super) motion: [f64; 3],
    pub(super) is_on_ground: bool,
    /// How far it has fallen by now.
    pub(super) fallen: f64,
}

impl Step {
    pub(super) fn place(&self) -> Place {
        let [x, y, z] = self.at.map(whole);
        Place { x, y, z }
    }

    pub(super) fn bath(&self, solids: &Solids<'_>) -> Option<Bath> {
        let liquid = solids.states.liquid((solids.look)(self.place())?)?;
        Some(if liquid.fluid == LAVA {
            Bath::Lava
        } else {
            Bath::Water
        })
    }

    /// Pushes it away from a place, as a blow does.
    pub(super) fn push(&mut self, from: [f64; 2]) {
        const STRONG: f64 = 0.4;
        let (x, z) = (self.at[0] - from[0], self.at[2] - from[1]);
        let far = x.hypot(z);
        if far < TOUCH {
            return;
        }
        self.motion[0] = self.motion[0] / 2.0 + x / far * STRONG;
        self.motion[2] = self.motion[2] / 2.0 + z / far * STRONG;
        if self.is_on_ground {
            self.motion[1] = (self.motion[1] / 2.0 + STRONG).min(STRONG);
        }
    }

    /// Goes on by a tick. When it lands, that gives how far it fell.
    pub(super) fn go(
        &mut self,
        walk: Option<Walk>,
        size: Size,
        solids: &Solids<'_>,
    ) -> Option<f64> {
        let bath = self.bath(solids);
        let is_on_ground = self.is_on_ground;
        if let Some(Walk { yaw, speed, jumps }) = walk {
            let push = match bath {
                Some(_) => PADDLE,
                // On other ground than most the game would have it otherwise.
                None if is_on_ground => speed * speed * AIR,
                None => PADDLE * speed,
            };
            let yaw = f64::from(yaw).to_radians();
            self.motion[0] -= yaw.sin() * push;
            self.motion[2] += yaw.cos() * push;
            if jumps && is_on_ground && bath.is_none() {
                self.motion[1] = JUMP;
            }
        }
        if bath.is_some() {
            // It keeps its head out.
            self.motion[1] += 0.04;
        }
        self.motion = self.motion.map(|part| part.clamp(-FASTEST, FASTEST));
        let before = self.at[1];
        self.advance(size, solids);
        let landed = self.fall_by(before - self.at[1], bath);
        let (sideways, down) = if bath.is_some() {
            self.motion[1] -= GRAVITY / 4.0;
            (WET, WET)
        } else {
            self.motion[1] -= GRAVITY;
            let slides = if is_on_ground {
                SLIDES * GLIDES
            } else {
                GLIDES
            };
            (slides, AIR)
        };
        self.motion[0] *= sideways;
        self.motion[1] *= down;
        self.motion[2] *= sideways;
        landed
    }

    fn fall_by(&mut self, down: f64, bath: Option<Bath>) -> Option<f64> {
        if bath.is_some() {
            self.fallen = 0.0;
        } else if down > 0.0 {
            self.fallen += down;
        }
        let is_landing = self.is_on_ground && self.fallen > 0.0;
        is_landing.then(|| std::mem::take(&mut self.fallen))
    }

    /// Goes as far as blocks let it, and up what is no higher than a step.
    fn advance(&mut self, size: Size, solids: &Solids<'_>) {
        let wanted = self.motion;
        let slide = |from: [f64; 3], axes: &[usize]| {
            axes.iter().fold(from, |mut at, &axis| {
                at[axis] += solids.clip(&Room::of(at, size), axis, wanted[axis]);
                at
            })
        };
        let start = self.at;
        let mut end = slide(start, &[1, 0, 2]);
        let is_stopped =
            |end: [f64; 3], axis: usize| (end[axis] - start[axis] - wanted[axis]).abs() > TOUCH;
        self.is_on_ground = wanted[1] < 0.0 && is_stopped(end, 1);
        let gained = |end: [f64; 3]| (end[0] - start[0]).hypot(end[2] - start[2]);
        if self.is_on_ground && (is_stopped(end, 0) || is_stopped(end, 2)) {
            let mut over = [start[0], end[1], start[2]];
            let up = solids.clip(&Room::of(over, size), 1, RISE);
            over[1] += up;
            over = slide(over, &[0, 2]);
            over[1] += solids.clip(&Room::of(over, size), 1, -up);
            if gained(over) > gained(end) + TOUCH {
                end = over;
            }
        }
        for axis in [0, 2] {
            if is_stopped(end, axis) {
                self.motion[axis] = 0.0;
            }
        }
        if is_stopped(end, 1) {
            self.motion[1] = 0.0;
        }
        self.at = end;
    }
}
