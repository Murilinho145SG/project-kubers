//! The creatures of mods. As with items that lie around, all of them are looked
//! after in one place, once a tick, and only where somebody is.

mod creature;
mod effects;
mod herd;
mod hurt;
mod kind;
mod looks;
mod mind;
mod path;
mod step;

use std::io;
use std::sync::Arc;

use creature::{Creature, Deed};
pub(crate) use herd::far;
use herd::{Around, Herd, Watcher};
pub(crate) use hurt::{Blow, By, Cause};
pub(crate) use kind::Kind;
pub(crate) use looks::Traits;

use crate::bytes::Place;
use crate::catalog::Catalog;
use crate::chance::Chance;
use crate::kept::{Kept, Thing, sort};
use crate::lying::Look;
use crate::mods::{Being, Event};
use crate::moment::Seen;
use crate::nbt::Tag;
use crate::server::Shared;
use crate::solid::{Room, Solids};
use crate::world::{ColumnAt, World};

/// All creatures.
#[derive(Debug)]
pub(crate) struct Mobs(Kept<Creature>);

/// The middle of the bottom of a place.
/// A creature, for those who look for one.
#[derive(Debug, Clone)]
pub(crate) struct Marked {
    pub(crate) uuid: u128,
    pub(crate) kind: Arc<Kind>,
    pub(crate) at: [f64; 3],
    /// What somebody called it.
    pub(crate) name: Option<String>,
}

/// Where the feet are of who stands in the middle of a block.
pub(crate) fn middle(place: Place) -> [f64; 3] {
    let [x, y, z] = [place.x, place.y, place.z].map(f64::from);
    [x + 0.5, y, z + 0.5]
}

impl Mobs {
    pub(crate) fn new(kept: Kept<Creature>) -> Self {
        Self(kept)
    }

    /// Gets from the disk what is in a column that somebody sees now.
    pub(crate) fn open(&self, at: ColumnAt, catalog: &Catalog) {
        self.0.open(at, catalog);
    }

    pub(crate) fn save(&self, world: &World, catalog: &Catalog) -> io::Result<()> {
        self.0.save(world, catalog)
    }

    /// Has one be there from the next tick on, and gives who it is.
    pub(crate) fn add(&self, kind: &Arc<Kind>, place: Place, is_child: bool) -> Being {
        self.bring(kind, middle(place), is_child)
    }

    /// The same, at any spot.
    pub(crate) fn bring(&self, kind: &Arc<Kind>, at: [f64; 3], is_child: bool) -> Being {
        let mut chance = Chance::new();
        let mut it = Creature::new(kind, chance.uuid(), at, self.0.ids.next());
        #[expect(clippy::cast_possible_truncation, reason = "it is an angle")]
        let yaw = chance.between(-180.0, 180.0) as f32;
        (it.yaw, it.head) = (yaw, yaw);
        // Somebody wants it there.
        it.stay();
        if is_child {
            it.be_child();
        }
        let being = it.being();
        self.0.put(it);
        being
    }

    /// Does something with a creature that lives.
    fn with<T>(&self, whom: u128, does: impl FnOnce(&mut Creature) -> T) -> Option<T> {
        let mut piles = self.0.piles();
        let mut all = piles.values_mut().flat_map(|pile| &mut pile.things);
        all.find(|it| it.uuid == whom && it.is_alive()).map(does)
    }

    /// Who has a number that games know, with the kind and the place.
    pub(crate) fn find(&self, id: i32) -> Option<(u128, Arc<Kind>, [f64; 3])> {
        let piles = self.0.piles();
        let mut all = piles.values().flat_map(|pile| &pile.things);
        let it = all.find(|it| it.id() == id && it.is_alive())?;
        Some((it.uuid, Arc::clone(&it.kind), it.step.at))
    }

    /// Those that are no further away than that from the middle of a block.
    pub(crate) fn near(&self, place: Place, most: f64) -> Vec<Being> {
        /// As many as a mod is told of at once.
        const MOST: usize = 128;
        let mut middle = middle(place);
        middle[1] += 0.5;
        let piles = self.0.piles();
        let all = piles.values().flat_map(|pile| &pile.things);
        let near = all.filter(|it| it.is_alive() && far(it.step.at, middle) <= most);
        near.take(MOST).map(Creature::being).collect()
    }

    /// All within that distance of a spot, with the room that each takes up and
    /// where its eyes are.
    pub(crate) fn within(&self, spot: [f64; 3], most: f64) -> Vec<(u128, Room, [f64; 3])> {
        /// How high eyes are, as a part of all of it.
        const EYES: f64 = 0.85;
        let piles = self.0.piles();
        let all = piles.values().flat_map(|pile| &pile.things);
        let near = all.filter(|it| it.is_alive() && far(it.step.at, spot) <= most);
        near.map(|it| {
            let [x, y, z] = it.step.at;
            (it.uuid, it.room(), [x, y + it.size().high * EYES, z])
        })
        .collect()
    }

    /// Adds to where it is going.
    pub(crate) fn shove(&self, whom: u128, by: [f64; 3]) {
        self.with(whom, |it| {
            for (motion, by) in it.step.motion.iter_mut().zip(by) {
                *motion += by;
            }
        });
    }

    pub(crate) fn place(&self, whom: u128) -> Option<Place> {
        self.with(whom, |it| it.place())
    }

    pub(crate) fn health(&self, whom: u128) -> Option<f32> {
        self.with(whom, |it| it.health)
    }

    /// These give whether the creature is there.
    pub(crate) fn heal(&self, whom: u128, by: f32) -> bool {
        let heal = |it: &mut Creature| {
            it.health = (it.health + by.max(0.0)).min(it.kind.about.health);
        };
        self.with(whom, heal).is_some()
    }

    pub(crate) fn put(&self, whom: u128, at: [f64; 3]) -> bool {
        let put = |it: &mut Creature| {
            it.mind.halt();
            it.step.at = at;
            it.step.motion = [0.0; 3];
            it.step.fallen = 0.0;
        };
        self.with(whom, put).is_some()
    }

    pub(crate) fn attack(&self, whom: u128, target: u128) -> bool {
        self.with(whom, |it| it.mind.target = Some(target))
            .is_some()
    }

    pub(crate) fn calm(&self, whom: u128) -> bool {
        self.with(whom, |it| it.mind.calm()).is_some()
    }

    pub(crate) fn call(&self, whom: u128, name: &str) -> bool {
        let name = (!name.is_empty()).then(|| Tag::name(name));
        self.with(whom, |it| it.name = name).is_some()
    }

    /// Gives it an effect for a while. `level` begins at zero.
    pub(crate) fn affect(&self, whom: u128, effect: String, level: i32, ticks: i32) -> bool {
        self.with(whom, |it| it.effects.add(effect, level, ticks))
            .is_some()
    }

    /// Ends one of its effects, or all, and gives whether it had any of these.
    pub(crate) fn end_effects(&self, whom: u128, name: Option<&str>) -> bool {
        self.with(whom, |it| it.effects.end(name)) == Some(true)
    }

    /// All that live.
    pub(crate) fn all(&self) -> Vec<Marked> {
        let piles = self.0.piles();
        let all = piles.values().flat_map(|pile| &pile.things);
        let marked = |it: &Creature| Marked {
            uuid: it.uuid,
            kind: Arc::clone(&it.kind),
            at: it.step.at,
            name: it.name.as_ref().and_then(Tag::as_text).map(str::to_owned),
        };
        all.filter(|it| it.is_alive()).map(marked).collect()
    }

    /// Whether its body has that animation, if it is there.
    pub(crate) fn play(&self, whom: u128, animation: &str, catalog: &Catalog) -> Option<bool> {
        self.with(whom, |it| it.play(animation, &catalog.numbers))
    }

    /// Offers it food, and gives whether it took that.
    pub(crate) fn feed(&self, whom: u128, catalog: &Catalog) -> bool {
        self.with(whom, |it| it.eat(&catalog.numbers)) == Some(true)
    }

    /// Takes it away without a trace.
    pub(crate) fn remove(&self, whom: u128) -> Option<Being> {
        for pile in self.0.piles().values_mut() {
            let mut all = pile.things.iter();
            if let Some(place) = all.position(|it| it.uuid == whom && it.is_alive()) {
                pile.changes += 1;
                return Some(pile.things.swap_remove(place).being());
            }
        }
        None
    }

    fn tick(
        &self,
        world: &World,
        players: &[Look],
        catalog: &Catalog,
    ) -> (Vec<Arc<Seen>>, Vec<Deed>) {
        let mut piles = self.0.piles();
        let mut herd = Herd::default();
        for (at, pile) in &mut *piles {
            let count = pile.things.len();
            pile.things.retain(|it| !it.is_gone());
            if pile.things.len() < count {
                pile.changes += 1;
            }
            if world.is_seen(*at) {
                let living = pile.things.iter().filter(|it| it.is_alive());
                living.for_each(|it| herd.add(*at, it));
            }
        }
        let watchers: Vec<_> = players.iter().map(Watcher::of).collect();
        let look = |place| world.get_seen(place);
        let around = Around {
            solids: Solids {
                look: &look,
                states: &catalog.states,
            },
            catalog,
            herd: &herd,
            players: &watchers,
        };
        let (mut seen, mut deeds) = (Vec::new(), Vec::new());
        let mut chance = Chance::new();
        for (_, pile) in piles.iter_mut().filter(|(at, _)| world.is_seen(**at)) {
            for it in &mut pile.things {
                it.live(&around, &mut chance, &mut deeds);
                seen.push(it.look(&catalog.numbers));
            }
        }
        sort(&mut piles);
        (seen, deeds)
    }

    /// Gives two of them a child, if both still want one.
    fn pair(&self, [one, other]: [u128; 2]) {
        let is_ready = |whom| self.with(whom, |it| it.love > 0) == Some(true);
        if !is_ready(one) || !is_ready(other) {
            return;
        }
        self.with(other, Creature::has_child);
        let parent = self.with(one, |it| {
            it.has_child();
            (Arc::clone(&it.kind), it.step.at)
        });
        if let Some((kind, at)) = parent {
            self.bring(&kind, at, true);
        }
    }

    /// Has it look for a way, and gives whether there is one, unless it is not
    /// there.
    fn send(&self, whom: u128, to: Place, speed: f64, solids: Solids<'_>) -> Option<bool> {
        self.with(whom, |it| it.go_to(to, speed, solids))
    }
}

impl Shared {
    /// Has all creatures go on by a tick, and gives those that somebody may see.
    pub(crate) fn tick_mobs(self: &Arc<Self>, players: &[Look]) -> Vec<Arc<Seen>> {
        let (seen, deeds) = self.mobs.tick(&self.world, players, &self.catalog);
        for deed in deeds {
            match deed {
                Deed::Thinks { uuid, kind, place } => {
                    if let Some(owner) = self.mods.owner(&kind.name) {
                        let being = Being::Mob(uuid, kind.name.clone());
                        let event = Event::mob_thinks(&being, place);
                        self.mods.wake(owner, event, 0, self.settings.note);
                    }
                }
                Deed::Pairs(both) => self.mobs.pair(both),
                Deed::Hits { whom, by, amount } => self.strike_soon(Blow {
                    whom,
                    by: By::Creature(by),
                    cause: Cause::MobAttack,
                    amount,
                    chain: 0,
                }),
                Deed::Suffers {
                    uuid,
                    cause,
                    amount,
                } => self.strike_soon(Blow {
                    whom: uuid,
                    by: By::Nobody,
                    cause,
                    amount,
                    chain: 0,
                }),
            }
        }
        seen
    }

    /// The same as [`Shared::strike`], without waiting for what mods say.
    fn strike_soon(self: &Arc<Self>, blow: Blow) {
        if self.mods.are_asked(kubers_core::KrsQuestion::Hurt) {
            let shared = Arc::clone(self);
            tokio::spawn(async move { shared.strike(blow).await });
        } else {
            self.hurt(&blow);
        }
    }

    /// Has a creature walk somewhere, and gives whether there is a way.
    pub(crate) fn send_mob(&self, whom: u128, to: Place, speed: f64) -> bool {
        let look = |place| self.world.get_seen(place);
        let solids = Solids {
            look: &look,
            states: &self.catalog.states,
        };
        self.mobs.send(whom, to, speed, solids) == Some(true)
    }
}
