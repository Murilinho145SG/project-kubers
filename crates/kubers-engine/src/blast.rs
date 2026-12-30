//! Explosions, by the game's own rules (`ServerExplosion`): what they break, whom
//! they hurt, and what is left.

use std::collections::HashMap;
use std::sync::Arc;

use crate::bytes::{Place, Put};
use crate::chance::Chance;
use crate::chunk::State;
use crate::frame::{Frames, frame, packet};
use crate::mobs::{Blow, By, Cause};
use crate::players::{Player, whole};
use crate::server::Shared;
use crate::sight::target;
use crate::solid::{Room, Size};
use crate::stack::Stack;

/// How far an explosion looks at a time.
const STEP: f64 = 0.3;
/// How far it is seen and heard.
const SEEN: f64 = 64.0;
/// How many of one item come to lie together at most.
const TOGETHER: i32 = 16;
const PLAYER: Size = Size {
    wide: 0.6,
    high: 1.8,
};

/// An explosion that goes off.
struct Blast<'a> {
    shared: &'a Shared,
    middle: [f64; 3],
    /// How strong it is. TNT has 4.
    power: f32,
}

/// What an explosion does to something near.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Hit {
    /// In half hearts.
    pub(crate) harm: f32,
    /// What it adds to the motion.
    pub(crate) push: [f64; 3],
}

impl Shared {
    /// Has something explode in the middle of a place. `chain` is how many doings
    /// of mods led to it.
    pub(crate) fn explode(&self, place: Place, power: f32, chain: u32) {
        let blast = Blast {
            shared: self,
            middle: [place.x, place.y, place.z].map(|at| f64::from(at) + 0.5),
            power,
        };
        let mut chance = Chance::new();
        let reached = blast.reached(&mut chance);
        // As long as walls still stand, they shield what is behind them.
        blast.hit_mobs(chain);
        self.ground
            .hit(&self.catalog, |room, eyes| blast.hit(room, eyes));
        let told = blast.told(reached.len());
        for (place, item, count) in blast.break_all(&reached, chain, &mut chance) {
            self.ground.pop(Stack::plain(item, count), place);
        }
        for (player, told) in told {
            player.outbox.send(told);
        }
    }
}

/// The directions that an explosion looks in, from its middle to the sides of a
/// cube around it.
fn directions() -> impl Iterator<Item = [f64; 3]> {
    const LAST: u8 = 15;
    let all =
        (0..=LAST).flat_map(|x| (0..=LAST).flat_map(move |y| (0..=LAST).map(move |z| [x, y, z])));
    let outer = all.filter(|at| at.iter().any(|&at| at == 0 || at == LAST));
    outer.map(|at| {
        let at = at.map(|at| f64::from(at) / f64::from(LAST) * 2.0 - 1.0);
        let far = length(at);
        at.map(|part| part / far)
    })
}

fn length([x, y, z]: [f64; 3]) -> f64 {
    (x * x + y * y + z * z).sqrt()
}

fn way(from: [f64; 3], to: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|axis| to[axis] - from[axis])
}

impl Blast<'_> {
    /// All places that it gets to, and what is there.
    fn reached(&self, chance: &mut Chance) -> HashMap<Place, State> {
        let (world, toughness) = (&self.shared.world, &self.shared.catalog.toughness);
        // Many ways lead through the same places.
        let mut known: HashMap<Place, Option<State>> = HashMap::new();
        let mut reached = HashMap::new();
        for direction in directions() {
            let mut left = f64::from(self.power) * chance.between(0.7, 1.3);
            let mut at = self.middle;
            while left > 0.0 {
                let [x, y, z] = at.map(whole);
                let place = Place { x, y, z };
                let there = known.entry(place).or_insert_with(|| world.get_seen(place));
                // Nobody sees what is further away.
                let Some(state) = *there else {
                    break;
                };
                if let Some(toughness) = toughness.of(state) {
                    left -= (f64::from(toughness) + STEP) * STEP;
                }
                if left > 0.0 {
                    reached.insert(place, state);
                }
                at = [0, 1, 2].map(|axis| at[axis] + direction[axis] * STEP);
                left -= STEP * 0.75;
            }
        }
        reached
    }

    /// What it does to something that takes up that room, or nothing when it is
    /// too far away.
    fn hit(&self, room: &Room, eyes: [f64; 3]) -> Option<Hit> {
        let reach = f64::from(self.power) * 2.0;
        let feet = [
            f64::midpoint(room.least[0], room.most[0]),
            room.least[1],
            f64::midpoint(room.least[2], room.most[2]),
        ];
        let far = length(way(self.middle, feet)) / reach;
        if far.is_nan() || far > 1.0 {
            return None;
        }
        let strength = (1.0 - far) * self.exposed(room);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the game has no more of it"
        )]
        let harm = (f64::midpoint(strength * strength, strength) * 7.0 * reach + 1.0) as f32;
        let away = way(self.middle, eyes);
        let far = length(away);
        let push = away.map(|part| {
            if far > 0.0 {
                part / far * strength
            } else {
                0.0
            }
        });
        Some(Hit { harm, push })
    }

    /// How much of a room no block shields from it, as a part of all.
    fn exposed(&self, room: &Room) -> f64 {
        let shape = |place| {
            let state = self.shared.world.get_seen(place)?;
            self.shared.catalog.states.shape(state)
        };
        let spots = [0, 1, 2].map(|axis| spots(room.least[axis], room.most[axis], axis != 1));
        let (mut open, mut all) = (0.0, 0.0);
        for &x in &spots[0] {
            for &y in &spots[1] {
                for &z in &spots[2] {
                    let from = [x, y, z];
                    let is_shielded = target(from, way(from, self.middle), 1.0, shape).is_some();
                    all += 1.0;
                    open += if is_shielded { 0.0 } else { 1.0 };
                }
            }
        }
        open / all
    }

    fn hit_mobs(&self, chain: u32) {
        let mobs = &self.shared.mobs;
        for (whom, room, eyes) in mobs.within(self.middle, f64::from(self.power) * 2.0) {
            let Some(hit) = self.hit(&room, eyes) else {
                continue;
            };
            self.shared.hurt(&Blow {
                whom,
                by: By::Nobody,
                cause: Cause::Explosion,
                amount: hit.harm,
                chain,
            });
            mobs.shove(whom, hit.push);
        }
    }

    /// Breaks all that it gets to, and gives what that leaves, and where.
    fn break_all(
        &self,
        reached: &HashMap<Place, State>,
        chain: u32,
        chance: &mut Chance,
    ) -> Vec<(Place, i32, i32)> {
        let catalog = &self.shared.catalog;
        let mut left: Vec<(Place, i32, i32)> = Vec::new();
        for (&place, &state) in reached {
            let is_air = catalog.states.is_air(state);
            // Whoever changed it meanwhile did so after the explosion.
            let is_it = |there| (there == state).then_some(0);
            if is_air || !self.shared.change(place, chain, is_it) {
                continue;
            }
            // It would go off too, which the engine does not have yet.
            if catalog.states.block(state) == "minecraft:tnt" {
                continue;
            }
            for (item, mut count) in self.shared.left_by(state, Some(self.power), chance) {
                let most = catalog.stack(item).min(TOGETHER);
                for (_, _, there) in left.iter_mut().filter(|(_, other, _)| *other == item) {
                    let more = count.min((most - *there).max(0));
                    *there += more;
                    count -= more;
                }
                let stacks = catalog.in_stacks(item, count);
                left.extend(stacks.map(|stack| (place, item, stack.count)));
            }
        }
        left
    }

    /// What each player who sees it is told. Who does not fly is pushed too.
    fn told(&self, count: usize) -> Vec<(Arc<Player>, Frames)> {
        let all = self.shared.players.all().into_iter();
        let near = all.filter_map(|player| {
            let spot = player.spot();
            let feet = [spot.x, spot.y, spot.z];
            if length(way(self.middle, feet)) >= SEEN {
                return None;
            }
            let is_pushed = !player.is_flying();
            let hit = is_pushed.then(|| self.hit(&Room::of(feet, PLAYER), player.eyes()));
            let push = hit.flatten().map(|hit| hit.push);
            Some((player, self.packet(count, push)))
        });
        near.collect()
    }

    fn packet(&self, count: usize, push: Option<[f64; 3]>) -> Frames {
        const SMALL: f32 = 2.0;
        let catalog = &self.shared.catalog;
        let particle = |name| catalog.known("particle_type", name).unwrap_or_default();
        let sound = catalog.known("sound_event", "entity.generic.explode");
        let mut packet = packet(catalog.numbers.play_to.explode);
        for part in self.middle {
            packet.double(part);
        }
        packet.float(self.power);
        packet.int(i32::try_from(count).unwrap_or(i32::MAX));
        packet.flag(push.is_some());
        for part in push.into_iter().flatten() {
            packet.double(part);
        }
        packet.var(particle(if self.power < SMALL {
            "explosion"
        } else {
            "explosion_emitter"
        }));
        // Zero stands for one that has no number.
        packet.var(sound.unwrap_or_default() + 1);
        // What flies about where blocks were, how large it is and how fast. Each
        // comes as often as the other.
        let pieces = [("poof", 0.5), ("smoke", 1.0)];
        packet.count(pieces.len());
        for (name, size) in pieces {
            packet.var(particle(name));
            packet.float(size);
            packet.float(1.0);
            packet.var(1);
        }
        frame(&packet)
    }
}

/// Spots all over one side of a room, evenly apart. The game has them in the
/// middle only sideways.
fn spots(least: f64, most: f64, is_sideways: bool) -> Vec<f64> {
    let step = 1.0 / ((most - least) * 2.0 + 1.0);
    let aside = if is_sideways {
        (1.0 - (1.0 / step).floor() * step) / 2.0
    } else {
        0.0
    };
    let parts = std::iter::successors(Some(0.0), |part| Some(part + step));
    let parts = parts.take_while(|part| *part <= 1.0);
    parts
        .map(|part| least + part * (most - least) + aside)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{directions, spots};

    #[test]
    fn an_explosion_looks_to_all_sides_alike() {
        let all: Vec<_> = directions().collect();
        assert_eq!(all.len(), 16 * 16 * 16 - 14 * 14 * 14);
        for axis in 0..3 {
            let sum: f64 = all.iter().map(|direction| direction[axis]).sum();
            assert!(sum.abs() < 1e-9);
        }
    }

    #[test]
    fn a_room_is_looked_at_all_over() {
        assert_eq!(spots(0.0, 1.8, false).len(), 5);
        let sideways = spots(0.0, 0.6, true);
        assert_eq!(sideways.len(), 3);
        assert!(sideways.iter().all(|at| (0.0..=0.6).contains(at)));
    }
}
