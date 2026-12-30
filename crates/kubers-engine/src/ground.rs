//! Items that lie around: thrown away, left by blocks, and taken up again.
//!
//! They move in one place, once a tick, and only where somebody is. Whoever
//! leaves one just puts it down for the next tick, and so never waits.

use std::collections::{BTreeMap, HashMap};
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::bytes::Place;
use crate::catalog::Catalog;
use crate::chance::Chance;
use crate::fall::{Fall, SIZE};
use crate::litter::{Left, Litter, Page};
use crate::lying::{Look, Lying, gather};
use crate::moment::{Ids, Seen};
use crate::nbt::Compound;
use crate::players::Spot;
use crate::region::RegionAt;
use crate::stack::Stack;
use crate::world::{ColumnAt, World};

/// The ticks before items can be taken up, and before those that somebody threw
/// can be.
const FRESH: i32 = 10;
const THROWN: i32 = 40;
/// What lies in one column.
#[derive(Debug, Default)]
struct Pile {
    items: Vec<Lying>,
    /// Whether what the disk has of it is here.
    is_read: bool,
    /// Whether that made no sense. It must not be written over.
    is_sealed: bool,
    changes: u64,
    saved: u64,
}

impl Pile {
    fn is_unsaved(&self) -> bool {
        !self.is_sealed && (self.changes != self.saved || !self.is_read && !self.items.is_empty())
    }
}

/// All that lies around.
#[derive(Debug)]
pub(crate) struct Ground {
    /// What came down since the last tick.
    fresh: Mutex<Vec<Left>>,
    piles: Mutex<HashMap<ColumnAt, Pile>>,
    /// Held while a column comes from the disk or goes there. Taken before
    /// `piles`.
    files: Mutex<Litter>,
    /// The number of items among creatures and things.
    kind: i32,
    note: fn(&str),
    has_noted: AtomicBool,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Ground {
    pub(crate) fn new(files: Litter, kind: i32, note: fn(&str)) -> Self {
        Self {
            fresh: Mutex::default(),
            piles: Mutex::default(),
            files: Mutex::new(files),
            kind,
            note,
            has_noted: AtomicBool::new(false),
        }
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
        lock(&self.fresh).push(left);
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

    /// Gets from the disk what lies in a column that somebody sees now.
    pub(crate) fn open(&self, at: ColumnAt, catalog: &Catalog, ids: &Ids) {
        let is_read = || lock(&self.piles).get(&at).is_some_and(|pile| pile.is_read);
        if is_read() {
            return;
        }
        tokio::task::block_in_place(|| {
            let files = lock(&self.files);
            // Somebody else may have come first.
            if is_read() {
                return;
            }
            let read = files.read(at, catalog);
            let mut piles = lock(&self.piles);
            let pile = piles.entry(at).or_default();
            pile.is_read = true;
            match read {
                Ok(items) => {
                    let items = items.into_iter().map(|left| Lying::new(left, ids.next()));
                    pile.items.extend(items);
                }
                Err(error) => {
                    pile.is_sealed = true;
                    if !self.has_noted.swap(true, Ordering::Relaxed) {
                        (self.note)(&format!(
                            "what lies around x {} and z {} cannot be read, and there may be \
                             more: {error}. It is kept as it is, and what comes to lie there is \
                             not kept",
                            at.x * 16 + 8,
                            at.z * 16 + 8,
                        ));
                    }
                }
            }
        });
    }

    /// Puts what came down since the last tick where it belongs.
    fn settle(&self, piles: &mut HashMap<ColumnAt, Pile>, ids: &Ids) {
        for left in std::mem::take(&mut *lock(&self.fresh)) {
            let pile = piles.entry(ColumnAt::of(left.fall.place())).or_default();
            pile.items.push(Lying::new(left, ids.next()));
            pile.changes += 1;
        }
    }

    /// Goes on by a tick, and gives all items that somebody may see.
    pub(crate) fn tick(
        &self,
        world: &World,
        players: &[Look],
        catalog: &Catalog,
        ids: &Ids,
    ) -> Vec<Arc<Seen>> {
        let mut piles = lock(&self.piles);
        self.settle(&mut piles, ids);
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
        let mut elsewhere = Vec::new();
        for (at, pile) in piles.iter_mut() {
            if pile.items.is_empty() || !world.is_seen(*at) {
                continue;
            }
            let near = near.get(at).map_or_default(Vec::as_slice);
            let mut kept = Vec::with_capacity(pile.items.len());
            for mut it in std::mem::take(&mut pile.items) {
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
            for mut it in kept {
                seen.push(it.look(self.kind, catalog));
                let now = ColumnAt::of(it.left.fall.place());
                if now == *at {
                    pile.items.push(it);
                } else {
                    pile.changes += 1;
                    elsewhere.push((now, it));
                }
            }
        }
        for (at, it) in elsewhere {
            let pile = piles.entry(at).or_default();
            pile.items.push(it);
            pile.changes += 1;
        }
        seen
    }

    /// Writes all that lies around to the disk, and lets go of what nobody sees.
    /// What cannot be written stays, to be tried again.
    pub(crate) fn save(&self, world: &World, catalog: &Catalog, ids: &Ids) -> io::Result<()> {
        let files = lock(&self.files);
        let mut unsaved: BTreeMap<RegionAt, (Vec<Page>, Vec<_>)> = BTreeMap::new();
        {
            let mut piles = lock(&self.piles);
            self.settle(&mut piles, ids);
            for (at, pile) in piles.iter() {
                // They are older each time, even if nothing else happens.
                if pile.is_sealed || !pile.is_unsaved() && pile.items.is_empty() {
                    continue;
                }
                let page = Page {
                    at: *at,
                    items: pile.items.iter().map(|it| it.left.clone()).collect(),
                    is_all: pile.is_read,
                };
                let ids: Vec<_> = pile.items.iter().map(|it| it.id).collect();
                let (pages, written) = unsaved.entry(RegionAt::of(*at)).or_default();
                pages.push(page);
                written.push((pile.changes, ids));
            }
        }
        let mut failed = None;
        for (region, (pages, written)) in unsaved {
            if let Err(error) = files.write(region, &pages, catalog) {
                failed = Some(error);
                continue;
            }
            let mut piles = lock(&self.piles);
            for (page, (changes, ids)) in pages.iter().zip(written) {
                let Some(pile) = piles.get_mut(&page.at) else {
                    continue;
                };
                pile.saved = changes;
                if !page.is_all {
                    // They come back with the others of the column.
                    pile.items.retain(|it| !ids.contains(&it.id));
                }
            }
        }
        lock(&self.piles).retain(|at, pile| pile.is_unsaved() || world.is_seen(*at));
        failed.map_or(Ok(()), Err)
    }
}
