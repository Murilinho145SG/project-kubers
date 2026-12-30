//! What a creature wants. As in the game, the first of these that there is a
//! reason for: to flee, to fight, to have young, to beg for food, to stay with a
//! parent, and to walk about.

use std::collections::VecDeque;

use super::creature::{Creature, Deed};
use super::herd::{Around, Other, Watcher, far, look};
use super::path::find;
use super::step::Walk;
use crate::bytes::Place;
use crate::chance::Chance;
use crate::frame::add;
use crate::kept::Thing;
use crate::moment::swings;
use crate::players::whole;
use crate::sight::angles;
use crate::solid::Solids;

/// How many ticks go by until it looks for a way again.
const PAUSE: u32 = 10;
/// How long it does not get any further until it gives up.
const STUCK: u32 = 60;

/// A way that it is on.
#[derive(Debug, Default)]
struct Way {
    places: VecDeque<Place>,
    /// Beside how fast it always is.
    speed: f64,
    /// The ticks since it got to the last place.
    stuck: u32,
}

/// Where it looks, and for how many ticks more.
#[derive(Debug, Clone, Copy)]
enum Gaze {
    Player(i32, u32),
    Aside(f32, u32),
}

#[derive(Debug, Default)]
pub(super) struct Mind {
    way: Option<Way>,
    /// Whom it goes for.
    pub(super) target: Option<u128>,
    /// The ticks that it goes on being afraid.
    pub(super) afraid: u32,
    /// Until it can hit again.
    rests: u32,
    /// Until it may look for a way again.
    waits: u32,
    /// How long it has been with the one it loves.
    pairing: u32,
    gaze: Option<Gaze>,
}

/// What keeps it from walking about.
enum Busy {
    Fleeing,
    /// Somebody who is there, whom it looks at.
    With([f64; 3]),
}

/// An angle that is so much closer to another one.
fn turned(from: f32, to: f32, most: f32) -> f32 {
    let by = (to - from + 180.0).rem_euclid(360.0) - 180.0;
    (from + by.clamp(-most, most) + 180.0).rem_euclid(360.0) - 180.0
}

fn feet([x, y, z]: [f64; 3]) -> Place {
    let [x, y, z] = [x, y, z].map(whole);
    Place { x, y, z }
}

impl Mind {
    /// Stays where it is.
    pub(super) fn halt(&mut self) {
        self.way = None;
    }

    /// Leaves everybody alone.
    pub(super) fn calm(&mut self) {
        self.target = None;
        self.halt();
    }
}

impl Creature {
    pub(super) fn decide(
        &mut self,
        around: &Around<'_>,
        chance: &mut Chance,
        deeds: &mut Vec<Deed>,
    ) -> Option<Walk> {
        let mind = &mut self.mind;
        mind.waits = mind.waits.saturating_sub(1);
        mind.rests = mind.rests.saturating_sub(1);
        mind.afraid = mind.afraid.saturating_sub(1);
        let busy = self
            .flee(around, chance)
            .or_else(|| self.fight(around, deeds))
            .or_else(|| self.love(around, deeds))
            .or_else(|| self.beg(around));
        if busy.is_none() {
            self.keep_up(around);
            self.stroll(around, chance);
        }
        let walk = self.walk();
        let looks_at = match busy {
            Some(Busy::With(at)) => Some(at),
            Some(Busy::Fleeing) | None => None,
        };
        self.turn(looks_at, walk.as_ref(), around, chance);
        walk
    }

    /// Looks for a way, and gives whether there is any.
    pub(super) fn go_to(&mut self, to: Place, speed: f64, solids: Solids<'_>) -> bool {
        self.mind.waits = PAUSE;
        let places = find(self.place(), to, self.size(), solids);
        self.mind.way = places.map(|places| Way {
            places: places.into(),
            speed,
            stuck: 0,
        });
        self.mind.way.is_some()
    }

    /// The same for something that moves, so not too often.
    fn follow(&mut self, to: Place, speed: f64, around: &Around<'_>) {
        if self.mind.waits == 0 {
            self.go_to(to, speed, around.solids);
        }
    }

    fn go_anywhere(&mut self, most: f64, speed: f64, around: &Around<'_>, chance: &mut Chance) {
        let mut near = |at: f64, most: f64| at + chance.between(-most, most);
        let [x, y, z] = self.step.at;
        let to = feet([near(x, most), near(y, 2.0), near(z, most)]);
        self.go_to(to, speed, around.solids);
    }

    /// Runs from what hurt it.
    fn flee(&mut self, around: &Around<'_>, chance: &mut Chance) -> Option<Busy> {
        if self.mind.afraid == 0 || self.kind.fights() || !self.kind.is_animal() {
            return None;
        }
        if self.mind.way.as_ref().is_none_or(|way| way.speed < 1.5) {
            self.go_anywhere(5.0, 1.5, around, chance);
        }
        Some(Busy::Fleeing)
    }

    fn fight(&mut self, around: &Around<'_>, deeds: &mut Vec<Deed>) -> Option<Busy> {
        /// How far it reaches to all sides.
        const REACH: f64 = 0.828;
        const REST: u32 = 20;
        const HAND: u8 = 0;
        let whom = self.mind.target?;
        let Some(other) = around.herd.find(whom).filter(|_| self.kind.fights()) else {
            self.mind.calm();
            return None;
        };
        let mut reach = self.room();
        for axis in [0, 2] {
            reach.least[axis] -= REACH;
            reach.most[axis] += REACH;
        }
        if !reach.overlaps(&other.room) {
            self.follow(feet(other.at), 1.2, around);
        } else if self.mind.rests == 0 {
            self.mind.rests = REST;
            let numbers = &around.catalog.numbers;
            let swing = swings(self.id(), HAND, numbers);
            add(&mut self.news, &swing);
            self.play("attack", numbers);
            #[expect(clippy::cast_possible_truncation, reason = "it is the size of a blow")]
            let more = self.effects.damage() as f32;
            deeds.push(Deed::Hits {
                whom,
                by: self.uuid,
                amount: self.kind.about.damage + more,
            });
        }
        Some(Busy::With(other.at))
    }

    fn love(&mut self, around: &Around<'_>, deeds: &mut Vec<Deed>) -> Option<Busy> {
        const SEES: f64 = 8.0;
        const NEAR: f64 = 3.0;
        const TAKES: u32 = 60;
        if self.love == 0 {
            self.mind.pairing = 0;
            return None;
        }
        let is_right = |it: &Other| {
            it.is_in_love && it.uuid != self.uuid && it.kind.number == self.kind.number
        };
        let other = around.herd.nearest(self.step.at, SEES, is_right)?;
        self.follow(feet(other.at), 1.0, around);
        self.mind.pairing += 1;
        // Only one of the two, or there would be twins.
        if self.mind.pairing >= TAKES
            && far(self.step.at, other.at) < NEAR
            && self.uuid < other.uuid
        {
            deeds.push(Deed::Pairs([self.uuid, other.uuid]));
        }
        Some(Busy::With(other.at))
    }

    /// Goes after somebody who has its food in their hands.
    fn beg(&mut self, around: &Around<'_>) -> Option<Busy> {
        const SEES: f64 = 10.0;
        const NEAR: f64 = 2.5;
        let food = self.kind.about.food.as_ref()?;
        let is_food = |item: &Option<i32>| {
            item.is_some_and(|item| around.catalog.is_called("item", item, food))
        };
        let mut near = around
            .players
            .iter()
            .filter(|it| far(self.step.at, it.eyes) <= SEES && it.holds.iter().any(is_food));
        let player = near.next()?;
        if far(self.step.at, player.eyes) <= NEAR {
            self.mind.way = None;
        } else {
            self.follow(player.feet, 1.1, around);
        }
        Some(Busy::With(player.eyes))
    }

    /// Stays with one that is grown up.
    fn keep_up(&mut self, around: &Around<'_>) {
        const SEES: f64 = 16.0;
        const NEAR: f64 = 3.0;
        if !self.is_child() || self.mind.waits > 0 {
            return;
        }
        let is_right = |it: &Other| !it.is_child && it.kind.number == self.kind.number;
        let parent = around.herd.nearest(self.step.at, SEES, is_right);
        if let Some(parent) = parent.filter(|it| far(self.step.at, it.at) > NEAR) {
            self.go_to(feet(parent.at), 1.1, around.solids);
        }
        self.mind.waits = self.mind.waits.max(PAUSE);
    }

    fn stroll(&mut self, around: &Around<'_>, chance: &mut Chance) {
        const OFTEN: f64 = 1.0 / 120.0;
        if self.mind.way.is_none() && chance.part() < OFTEN {
            self.go_anywhere(10.0, 1.0, around, chance);
        }
    }

    /// Goes on along its way.
    fn walk(&mut self) -> Option<Walk> {
        let speed = f64::from(self.kind.about.speed) * self.effects.speed();
        let wide = self.size().wide;
        let way = self.mind.way.as_mut()?;
        way.stuck += 1;
        let [x, y, z] = self.step.at;
        while let Some(next) = way.places.front() {
            let (x, z) = (f64::from(next.x) + 0.5 - x, f64::from(next.z) + 0.5 - z);
            let up = f64::from(next.y) - y;
            let is_there = x.hypot(z) < (wide / 2.0).clamp(0.2, 0.5) && up.abs() < 1.0;
            if !is_there {
                if way.stuck > STUCK {
                    break;
                }
                let [yaw, _] = angles([x, 0.0, z]);
                return Some(Walk {
                    yaw,
                    speed: speed * way.speed,
                    jumps: up > 0.6 && x.hypot(z) < wide.max(1.0) + 0.2,
                });
            }
            way.places.pop_front();
            way.stuck = 0;
        }
        self.mind.way = None;
        None
    }

    /// Turns its head to what it looks at, and its body to where it goes.
    fn turn(
        &mut self,
        looks_at: Option<[f64; 3]>,
        walk: Option<&Walk>,
        around: &Around<'_>,
        chance: &mut Chance,
    ) {
        /// In degrees, in one tick, and how far the head goes without the body.
        const HEAD: f32 = 15.0;
        const BODY: f32 = 10.0;
        const NECK: f32 = 75.0;
        let mut eyes = self.step.at;
        eyes[1] += self.size().high * 0.85;
        let gaze = looks_at.or_else(|| self.gaze(eyes, around, chance));
        let [yaw, pitch] = match (gaze, self.mind.gaze) {
            (Some(at), _) => look(eyes, at),
            (None, Some(Gaze::Aside(yaw, _))) => [yaw, 0.0],
            (None, _) => [self.yaw, 0.0],
        };
        if let Some(walk) = walk {
            self.yaw = turned(self.yaw, walk.yaw, 90.0);
        } else {
            self.yaw = turned(self.yaw, self.head, BODY);
        }
        let neck = turned(self.yaw, yaw, NECK);
        self.head = turned(self.head, neck, HEAD);
        self.pitch = turned(self.pitch, pitch, HEAD);
    }

    /// Where a player is that it looks at for no reason.
    fn gaze(
        &mut self,
        eyes: [f64; 3],
        around: &Around<'_>,
        chance: &mut Chance,
    ) -> Option<[f64; 3]> {
        const OFTEN: f64 = 0.02;
        const SEES: f64 = 8.0;
        self.mind.gaze = match self.mind.gaze {
            Some(Gaze::Player(id, ticks)) if ticks > 0 => Some(Gaze::Player(id, ticks - 1)),
            Some(Gaze::Aside(yaw, ticks)) if ticks > 0 => Some(Gaze::Aside(yaw, ticks - 1)),
            _ if chance.part() < OFTEN => {
                let player = Watcher::nearest(around.players, eyes, SEES);
                player.map(|player| Gaze::Player(player.id, 60))
            }
            _ if chance.part() < OFTEN => {
                #[expect(clippy::cast_possible_truncation, reason = "it is an angle")]
                let yaw = chance.between(-180.0, 180.0) as f32;
                Some(Gaze::Aside(yaw, 30))
            }
            _ => None,
        };
        let Some(Gaze::Player(id, _)) = self.mind.gaze else {
            return None;
        };
        let player = around.players.iter().find(|it| it.id == id)?;
        (far(eyes, player.eyes) <= SEES).then_some(player.eyes)
    }
}
