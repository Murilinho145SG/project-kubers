//! Items that lie somewhere: how they fall, are taken up and become one.

use std::sync::Arc;

use crate::catalog::Catalog;
use crate::fall::{Fall, SIZE};
use crate::frame::{Frames, add};
use crate::kept::Thing;
use crate::litter::{Left, left};
use crate::moment::{About, Body, Seen, Taken, is_of};
use crate::nbt::Compound;
use crate::numbers::Numbers;
use crate::players::{Now, Player, Spot};
use crate::solid::Solids;
use crate::world::{ColumnAt, World};

/// The ticks after which the game takes items away, which is five minutes.
const LASTS: i32 = 6000;
/// The age of those that stay for good, and the wait of those that nobody can
/// take up.
const FOR_GOOD: i32 = -32_768;
const NEVER: i32 = 32_767;
/// How often games are told where moving items are. In between they work it out.
const TOLD: i32 = 20;
/// How often items that lie still are looked after.
const STILL: i32 = 4;
/// How often items that lie together become one.
const GATHER: i32 = 40;
/// So far below the world all is gone.
const ABYSS: f64 = -128.0;

/// A player, and what they are doing.
pub(crate) type Look = (Arc<Player>, Now);

/// Items that lie around, or are about to.
#[derive(Debug)]
pub(crate) struct Lying {
    pub(crate) id: i32,
    pub(crate) left: Left,
    /// How others saw them last, until something changes.
    seen: Option<Arc<Seen>>,
    /// What games have to be told of them.
    has_moved: bool,
    has_changed: bool,
    pub(crate) taken: Option<Taken>,
}

/// Makes one of those that are the same and lie together.
pub(crate) fn gather(items: &mut Vec<Lying>, catalog: &Catalog) {
    for one in 0..items.len() {
        if !items[one].is_to_gather() {
            continue;
        }
        for other in 0..items.len() {
            if one != other && items[one].takes_in(&items[other], catalog) {
                let gone = &mut items[other].left;
                let count = std::mem::take(&mut gone.stack.count);
                let (age, delay) = (gone.age, gone.delay);
                let left = &mut items[one].left;
                left.stack.count += count;
                left.age = left.age.min(age);
                left.delay = left.delay.max(delay);
                items[one].has_changed = true;
            }
        }
    }
    items.retain(|it| it.left.stack.count > 0);
}

impl Thing for Lying {
    fn from_file(file: &Compound, catalog: &Catalog, id: i32) -> Option<Self> {
        left(file, catalog).map(|left| Self::new(left, id))
    }

    fn to_file(&self, catalog: &Catalog) -> Compound {
        self.left.to_file(catalog)
    }

    fn id(&self) -> i32 {
        self.id
    }

    fn column(&self) -> ColumnAt {
        ColumnAt::of(self.left.fall.place())
    }

    fn lasts(&self) -> bool {
        true
    }
}

impl Lying {
    pub(crate) fn new(left: Left, id: i32) -> Self {
        Self {
            id,
            left,
            seen: None,
            has_moved: false,
            has_changed: false,
            taken: None,
        }
    }

    /// Goes on by a tick, and gives whether it is still there.
    pub(crate) fn live(&mut self, world: &World, catalog: &Catalog) -> bool {
        let left = &mut self.left;
        if left.age != FOR_GOOD {
            left.age += 1;
        }
        if left.delay != NEVER {
            left.delay = (left.delay - 1).max(0);
        }
        let was_at_rest = left.fall.is_at_rest();
        let turn = left.age.wrapping_add(self.id);
        if !was_at_rest || turn % STILL == 0 {
            left.fall.go(&Solids {
                look: &|place| world.get_seen(place),
                states: &catalog.states,
            });
            let is_at_rest = left.fall.is_at_rest();
            self.has_moved = is_at_rest != was_at_rest || !is_at_rest && turn % TOLD == 0;
        }
        let burns = || {
            let state = world.get_seen(left.fall.place()).unwrap_or_default();
            let item = catalog.item(left.stack.item).unwrap_or_default();
            catalog.states.block(state) == "minecraft:lava"
                // What the game makes of netherite does not mind.
                && !item.contains("netherite")
                && item != "minecraft:ancient_debris"
        };
        left.age < LASTS && left.fall.at[1] > ABYSS && !burns()
    }

    /// Whether someone near took all of them. Whoever has room for some gets
    /// those.
    pub(crate) fn is_taken(&mut self, near: &[&Look], catalog: &Catalog) -> bool {
        let left = &mut self.left;
        if left.delay != 0 {
            return false;
        }
        for (player, now) in near {
            if !reaches(&now.spot, left.fall.at) {
                continue;
            }
            let count = left.stack.count;
            let given = if left.by == Some(player.uuid) {
                left.stack.clone()
            } else {
                left.stack.for_others(catalog)
            };
            let most = catalog.stack(given.item);
            left.stack.count =
                player.with_items(&catalog.numbers, |items| items.give_some(&given, most));
            if left.stack.count < count {
                self.taken = Some(Taken {
                    by: player.id,
                    count: count - left.stack.count,
                });
                self.has_changed = left.stack.count > 0;
                return left.stack.count == 0;
            }
        }
        false
    }

    /// Whether it is time to look for others of its kind.
    fn is_to_gather(&self) -> bool {
        let is_at_rest = self.left.fall.is_at_rest();
        let turn = self.left.age.wrapping_add(self.id);
        self.left.stack.count > 0 && is_at_rest && (self.has_moved || turn % GATHER == 0)
    }

    fn takes_in(&self, other: &Self, catalog: &Catalog) -> bool {
        const APART: f64 = 0.5 + SIZE;
        let (one, other) = (&self.left, &other.left);
        let far = |axis: usize| (one.fall.at[axis] - other.fall.at[axis]).abs();
        let is_loose = |it: &Left| it.delay != NEVER && it.age != FOR_GOOD;
        let count = one.stack.count + other.stack.count;
        other.stack.count > 0
            && far(0) < APART
            && far(1) < SIZE
            && far(2) < APART
            && one.by == other.by
            && one.stack.is_like(&other.stack)
            && count <= catalog.stack(one.stack.item)
            && is_loose(one)
            && is_loose(other)
    }

    /// How others see it now.
    pub(crate) fn look(&mut self, kind: i32, catalog: &Catalog) -> Arc<Seen> {
        let moved = std::mem::take(&mut self.has_moved);
        let changed = std::mem::take(&mut self.has_changed);
        let taken = self.taken.take();
        let is_at_rest = self.left.fall.is_at_rest();
        if let Some(seen) = &self.seen
            && is_at_rest
            && !(moved || changed || taken.is_some())
            && seen.moved.is_none()
            && seen.taken.is_none()
        {
            return Arc::clone(seen);
        }
        let old = self.seen.as_ref().and_then(|seen| match &seen.body.about {
            About::Items(stack) => Some(stack.clone()),
            _ => None,
        });
        let stack = match old {
            Some(old) if !changed => old,
            _ => self.left.stack.for_others(catalog),
        };
        let Fall {
            at: [x, y, z],
            motion,
            is_on_ground,
        } = self.left.fall;
        let body = Body {
            id: self.id,
            uuid: self.left.uuid,
            kind,
            spot: Spot {
                x,
                y,
                z,
                yaw: 0.0,
                pitch: 0.0,
                is_on_ground,
            },
            head: 0.0,
            motion,
            about: About::Items(stack),
        };
        let news = news(&body, moved, changed, &catalog.numbers);
        let seen = Arc::new(Seen::new(body, news, taken));
        self.seen = Some(Arc::clone(&seen));
        seen
    }
}

/// What games are told of items that they know already.
fn news(body: &Body, moved: bool, changed: bool, numbers: &Numbers) -> Option<Frames> {
    let mut frames = Vec::new();
    if moved {
        add(&mut frames, &body.is_at(numbers));
        add(&mut frames, &body.goes(numbers));
    }
    if let About::Items(stack) = &body.about
        && changed
    {
        add(&mut frames, &is_of(body.id, stack, numbers));
    }
    (!frames.is_empty()).then(|| frames.into())
}

/// Whether a player is close enough to take something up.
fn reaches(spot: &Spot, at: [f64; 3]) -> bool {
    /// How far their body goes to each side, and how much further they reach.
    const ASIDE: f64 = 0.3 + 1.0 + SIZE / 2.0;
    const HEIGHT: f64 = 1.8;
    const MORE: f64 = 0.5;
    (spot.x - at[0]).abs() < ASIDE
        && (spot.z - at[2]).abs() < ASIDE
        && at[1] + SIZE > spot.y - MORE
        && at[1] < spot.y + HEIGHT + MORE
}
