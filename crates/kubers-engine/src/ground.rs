//! Items that lie around: thrown away, left by blocks, and taken up again.
//!
//! They move in one place, once a tick, and only where somebody is.

use std::collections::HashMap;
use std::io;
use std::sync::Arc;

use crate::blast::Hit;
use crate::bytes::Place;
use crate::catalog::Catalog;
use crate::chance::Chance;
use crate::fall::{Fall, ROOM, SIZE};
use crate::kept::{Kept, sort};
use crate::litter::Left;
use crate::lying::{Look, Lying, gather};
use crate::moment::Seen;
use crate::nbt::Compound;
use crate::players::Spot;
use crate::solid::Room;
use crate::stack::Stack;
use crate::world::{ColumnAt, World};

/// The ticks before items can be taken up, and before those that somebody threw
/// can be.
const FRESH: i32 = 10;
const THROWN: i32 = 40;

/// All that lies around.
#[derive(Debug)]
pub(crate) struct Ground {
    kept: Kept<Lying>,
    /// The number of items among creatures and things.
    kind: i32,
}

impl Ground {
    pub(crate) fn new(kept: Kept<Lying>, kind: i32) -> Self {
        Self { kept, kind }
    }

    fn put(&self, stack: Stack, [at, motion]: [[f64; 3]; 2], delay: i32, by: Option<u128>) {
        let left = Left {
            uuid: Chance::new().uuid(),
            stack,
            fall: Fall {
                at,
                motion,
                is_on_ground: false,
            },
            age: 0,
            delay,
            by,
            written: Compound::default(),
        };
        self.kept.put(Lying::new(left, self.kept.ids.next()));
    }

    /// Throws items the way that a player looks.
    pub(crate) fn throw(&self, stack: Stack, from: &Spot, by: u128) {
        /// Where the hands are.
        const HANDS: f64 = 1.62 - 0.3;
        const FAR: f64 = 0.3;
        let mut chance = Chance::new();
        let (yaw, pitch) = (
            f64::from(from.yaw).to_radians(),
            f64::from(from.pitch).to_radians(),
        );
        let turn = chance.between(0.0, std::f64::consts::TAU);
        let aside = chance.between(0.0, 0.02);
        let motion = [
            -yaw.sin() * pitch.cos() * FAR + turn.cos() * aside,
            -pitch.sin() * FAR + 0.1 + chance.between(-0.1, 0.1),
            yaw.cos() * pitch.cos() * FAR + turn.sin() * aside,
        ];
        let at = [from.x, from.y + HANDS, from.z];
        self.put(stack, [at, motion], THROWN, Some(by));
    }

    /// Leaves items where a block was that they come from.
    pub(crate) fn pop(&self, stack: Stack, place: Place) {
        let mut chance = Chance::new();
        let mut near = |middle: f64| middle + chance.between(-0.25, 0.25);
        let Place { x, y, z } = place;
        let at = [
            near(f64::from(x) + 0.5),
            near(f64::from(y) + 0.5 - SIZE / 2.0),
            near(f64::from(z) + 0.5),
        ];
        let motion = [chance.between(-0.1, 0.1), 0.2, chance.between(-0.1, 0.1)];
        self.put(stack, [at, motion], FRESH, None);
    }

    /// Spills items all over a place, in several parts. `by` is whose they were.
    pub(crate) fn spill(&self, stack: &Stack, place: Place, by: Option<u128>) {
        let mut chance = Chance::new();
        let half = SIZE / 2.0;
        let mut within = |corner: i32| f64::from(corner) + chance.between(half, 1.0 - half);
        let at = [within(place.x), within(place.y) - half, within(place.z)];
        let mut left = stack.count;
        while left > 0 {
            let part = i32::try_from(chance.number() % 21).unwrap_or_default() + 10;
            let part = part.min(left);
            left -= part;
            let mut about = |middle: f64| middle + 0.115 * (chance.part() - chance.part());
            let motion = [about(0.0), about(0.2), about(0.0)];
            self.put(stack.of(part), [at, motion], FRESH, by);
        }
    }

    /// All that lies around, by the numbers that games know, and where that is.
    pub(crate) fn all(&self) -> Vec<(i32, [f64; 3])> {
        let piles = self.kept.piles();
        let all = piles.values().flat_map(|pile| &pile.things);
        all.map(|it| (it.id, it.left.fall.at)).collect()
    }

    /// Takes away those of these numbers.
    pub(crate) fn remove(&self, ids: &[i32]) {
        for pile in self.kept.piles().values_mut() {
            let before = pile.things.len();
            pile.things.retain(|it| !ids.contains(&it.id));
            if pile.things.len() < before {
                pile.changes += 1;
            }
        }
    }

    /// Has an explosion get to all that lies around. `hit` tells what it does to
    /// something that takes up a room and has its eyes somewhere.
    pub(crate) fn hit(&self, catalog: &Catalog, hit: impl Fn(&Room, [f64; 3]) -> Option<Hit>) {
        /// What items stand in half hearts, and where the game has their eyes.
        const STANDS: f32 = 4.0;
        const EYES: f64 = SIZE * 0.85;
        for pile in self.kept.piles().values_mut() {
            let before = pile.things.len();
            pile.things.retain_mut(|it| {
                let [x, y, z] = it.left.fall.at;
                let Some(hit) = hit(&Room::of([x, y, z], ROOM), [x, y + EYES, z]) else {
                    return true;
                };
                for (motion, push) in it.left.fall.motion.iter_mut().zip(hit.push) {
                    *motion += push;
                }
                // What withers leave is made for that.
                hit.harm <= STANDS
                    || catalog.item(it.left.stack.item) == Some("minecraft:nether_star")
            });
            if pile.things.len() < before {
                pile.changes += 1;
            }
        }
    }

    /// Gets from the disk what lies in a column that somebody sees now.
    pub(crate) fn open(&self, at: ColumnAt, catalog: &Catalog) {
        self.kept.open(at, catalog);
    }

    /// Goes on by a tick, and gives all items that somebody may see.
    pub(crate) fn tick(
        &self,
        world: &World,
        players: &[Look],
        catalog: &Catalog,
    ) -> Vec<Arc<Seen>> {
        let mut piles = self.kept.piles();
        let mut near: HashMap<ColumnAt, Vec<&Look>> = HashMap::new();
        for player in players {
            // As far as they reach for items.
            let at = |x: f64, z: f64| {
                let spot = player.1.spot;
                let spot = Spot {
                    x: spot.x + x,
                    z: spot.z + z,
                    ..spot
                };
                spot.column()
            };
            let mut columns = [at(-2.0, -2.0), at(-2.0, 2.0), at(2.0, -2.0), at(2.0, 2.0)];
            columns.sort_unstable();
            for (number, column) in columns.iter().enumerate() {
                if !columns[..number].contains(column) {
                    near.entry(*column).or_default().push(player);
                }
            }
        }
        let mut seen = Vec::new();
        for (at, pile) in piles.iter_mut() {
            if pile.things.is_empty() || !world.is_seen(*at) {
                continue;
            }
            let near = near.get(at).map_or_default(Vec::as_slice);
            let mut kept = Vec::with_capacity(pile.things.len());
            for mut it in std::mem::take(&mut pile.things) {
                let is_there = it.live(world, catalog) && !it.is_taken(near, catalog);
                if it.taken.is_some() || !is_there {
                    pile.changes += 1;
                }
                if is_there {
                    kept.push(it);
                } else if it.taken.is_some() {
                    // Seen once more, on its way to who took it.
                    seen.push(it.look(self.kind, catalog));
                }
            }
            gather(&mut kept, catalog);
            seen.extend(kept.iter_mut().map(|it| it.look(self.kind, catalog)));
            pile.things = kept;
        }
        sort(&mut piles);
        seen
    }

    /// Writes all that lies around to the disk.
    pub(crate) fn save(&self, world: &World, catalog: &Catalog) -> io::Result<()> {
        self.kept.save(world, catalog)
    }
}
