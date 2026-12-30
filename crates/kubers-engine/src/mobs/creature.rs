//! One creature: what it is like, and what a tick does to it.

use std::sync::Arc;

use super::effects::{Does, Effects};
use super::herd::{Around, Other};
use super::hurt::{Cause, Safe};
use super::kind::Kind;
use super::looks::{Sign, Traits, event};
use super::mind::Mind;
use super::step::{Bath, Step};
use crate::bytes::Place;
use crate::catalog::Catalog;
use crate::chance::Chance;
use crate::frame::add;
use crate::kept::Thing;
use crate::moment::{About, Body, Seen};
use crate::nbt::{Compound, Tag};
use crate::numbers::Numbers;
use crate::players::Spot;
use crate::show::{self, Of};
use crate::solid::{Room, Size};
use crate::world::ColumnAt;

/// How many ticks a child is one, how long it takes until the next, and how long
/// one is in love.
const CHILDHOOD: i32 = 24_000;
const REST: i32 = 6000;
const LOVE: i32 = 600;
/// How many ticks a dead one lies there.
const LIES: u32 = 20;
/// How often games are told where it is. In between they work it out.
const TOLD: u32 = 3;
/// How often it may have something to do for its mod.
const SECOND: u32 = 20;
/// So far below the world nothing lives.
const ABYSS: f64 = -128.0;

/// Something that comes of a creature's tick for others than itself.
#[derive(Debug)]
pub(crate) enum Deed {
    /// Its mod may do something with it.
    Thinks {
        uuid: u128,
        kind: Arc<Kind>,
        place: Place,
    },
    /// It hits another one.
    Hits { whom: u128, by: u128, amount: f32 },
    /// Something else than a creature or a player hurts it.
    Suffers {
        uuid: u128,
        cause: Cause,
        amount: f32,
    },
    /// It has a child with another one.
    Pairs([u128; 2]),
}

#[derive(Debug)]
pub(crate) struct Creature {
    id: i32,
    pub(super) uuid: u128,
    pub(super) kind: Arc<Kind>,
    pub(super) step: Step,
    /// Where its body and its head look, and how far down.
    pub(super) yaw: f32,
    pub(super) head: f32,
    pub(super) pitch: f32,
    pub(super) health: f32,
    pub(super) safe: Safe,
    /// The ticks since it died.
    pub(super) dead: Option<u32>,
    /// Below zero it is a child, and above it wants none.
    pub(super) age: i32,
    pub(super) love: i32,
    pub(super) name: Option<Tag>,
    pub(super) effects: Effects,
    pub(super) mind: Mind,
    /// The ticks since it was here first.
    pub(super) turns: u32,
    /// The ticks since it was last heard.
    silent: i32,
    /// All that the file says of it.
    written: Compound,
    /// What games are to be told with the next tick.
    pub(super) news: Vec<u8>,
    /// How others saw it last.
    seen: Option<Arc<Seen>>,
}

impl Thing for Creature {
    fn from_file(file: &Compound, catalog: &Catalog, id: i32) -> Option<Self> {
        let kind = catalog.kind(file.get("id")?.as_text()?)?;
        let number = |name| file.get(name).and_then(Tag::as_int);
        let at = file.get("Pos")?.as_doubles()?;
        let mut it = Self::new(kind, file.get("UUID")?.as_uuid()?, at, id);
        if let Some([yaw, pitch]) = file.get("Rotation").and_then(Tag::as_doubles) {
            #[expect(clippy::cast_possible_truncation, reason = "they are written as short")]
            let angles = [yaw, pitch].map(|angle| angle as f32);
            [it.yaw, it.pitch] = angles;
            it.head = it.yaw;
        }
        it.step.motion = file
            .get("Motion")
            .and_then(Tag::as_doubles)
            .unwrap_or_default();
        if let Some(health) = file.get("Health").and_then(Tag::as_float) {
            it.health = health.min(kind.about.health);
        }
        if it.health.is_nan() || it.health <= 0.0 {
            // It was about to be gone, which the game sees to.
            return None;
        }
        if kind.is_animal() {
            it.age = number("Age").unwrap_or_default();
            it.love = number("InLove").unwrap_or_default();
        }
        it.name = file.get("CustomName").cloned();
        it.effects = Effects::read(file);
        it.written = file.clone();
        Some(it)
    }

    fn to_file(&self, _: &Catalog) -> Compound {
        let mut file = self.written.clone();
        file.set("id", Tag::name(&self.kind.name));
        file.set("UUID", Tag::uuid(self.uuid));
        file.set("Pos", Tag::doubles(&self.step.at));
        file.set("Motion", Tag::doubles(&self.step.motion));
        file.set("Rotation", Tag::floats(&[self.yaw, self.pitch]));
        file.set("OnGround", Tag::byte(self.step.is_on_ground.into()));
        file.set("Health", Tag::float(self.health));
        if self.kind.is_animal() {
            file.set("Age", Tag::int(self.age));
            file.set("InLove", Tag::int(self.love));
        }
        match &self.name {
            Some(name) => file.set("CustomName", name.clone()),
            None => file.remove("CustomName"),
        }
        self.effects.write(&mut file);
        file
    }

    fn id(&self) -> i32 {
        self.id
    }

    fn column(&self) -> ColumnAt {
        ColumnAt::of(self.place())
    }

    fn lasts(&self) -> bool {
        self.dead.is_none()
    }
}

impl Creature {
    /// One that is well, and grown up.
    pub(super) fn new(kind: &Arc<Kind>, uuid: u128, at: [f64; 3], id: i32) -> Self {
        Self {
            id,
            uuid,
            kind: Arc::clone(kind),
            step: Step {
                at,
                ..Step::default()
            },
            yaw: 0.0,
            head: 0.0,
            pitch: 0.0,
            health: kind.about.health,
            safe: Safe::default(),
            dead: None,
            age: 0,
            love: 0,
            name: None,
            effects: Effects::default(),
            mind: Mind::default(),
            // Not all of them do the same in the same tick.
            turns: id.unsigned_abs(),
            silent: 0,
            written: Compound::default(),
            news: Vec::new(),
            seen: None,
        }
    }

    pub(super) fn be_child(&mut self) {
        self.age = -CHILDHOOD;
    }

    /// Has it be there however far away players are, with the game's own server
    /// too.
    pub(super) fn stay(&mut self) {
        self.written.set("PersistenceRequired", Tag::byte(1));
    }

    pub(super) fn place(&self) -> Place {
        self.step.place()
    }

    pub(super) fn is_child(&self) -> bool {
        self.age < 0
    }

    pub(super) fn is_alive(&self) -> bool {
        self.dead.is_none()
    }

    pub(super) fn is_gone(&self) -> bool {
        self.dead.is_some_and(|ticks| ticks >= LIES)
    }

    pub(super) fn size(&self) -> Size {
        let Size { wide, high } = self.kind.size;
        let part = if self.is_child() { 0.5 } else { 1.0 };
        Size {
            wide: wide * part,
            high: high * part,
        }
    }

    pub(super) fn room(&self) -> Room {
        Room::of(self.step.at, self.size())
    }

    pub(super) fn as_other(&self) -> Other {
        Other {
            uuid: self.uuid,
            kind: Arc::clone(&self.kind),
            at: self.step.at,
            room: self.room(),
            is_child: self.is_child(),
            is_in_love: self.love > 0,
        }
    }

    /// Takes food, and gives whether it was hungry.
    pub(super) fn eat(&mut self, numbers: &Numbers) -> bool {
        if self.is_child() {
            // A tenth of what is left of its childhood, in whole seconds.
            self.age += -self.age / 200 * 20;
        } else if self.age == 0 && self.love == 0 {
            self.love = LOVE;
            self.show(Sign::Hearts, numbers);
        } else {
            return false;
        }
        true
    }

    /// Has it be done with love for now.
    pub(super) fn has_child(&mut self) {
        self.love = 0;
        self.age = REST;
    }

    pub(super) fn show(&mut self, sign: Sign, numbers: &Numbers) {
        add(&mut self.news, &event(self.id, sign as u8, numbers));
    }

    /// Has it show one of the animations of its body, and gives whether there is
    /// one of that name.
    pub(super) fn play(&mut self, animation: &str, numbers: &Numbers) -> bool {
        let mut animations = self.kind.about.animations.iter();
        let place = animations.position(|it| it == animation);
        let Some(number) = place.and_then(|place| u8::try_from(place).ok()) else {
            return false;
        };
        // From the largest number downwards, for the game's own go upwards.
        add(&mut self.news, &event(self.id, u8::MAX - number, numbers));
        true
    }

    /// Goes on by a tick.
    pub(super) fn live(&mut self, around: &Around<'_>, chance: &mut Chance, deeds: &mut Vec<Deed>) {
        self.turns = self.turns.wrapping_add(1);
        if let Some(ticks) = &mut self.dead {
            *ticks += 1;
            if *ticks == LIES {
                self.show(Sign::Vanishes, &around.catalog.numbers);
            }
            return;
        }
        self.safe.tick();
        self.love = (self.love - 1).max(0);
        self.age -= self.age.signum();
        let walk = self.decide(around, chance, deeds);
        for other in around.herd.crowd(self.column(), self.uuid, &self.room()) {
            self.make_room(other);
        }
        let landed = self.step.go(walk, self.size(), &around.solids);
        self.endure(landed, around, deeds);
        self.speak(around.catalog, chance);
        if self.kind.about.thinks && self.turns.is_multiple_of(SECOND) {
            deeds.push(Deed::Thinks {
                uuid: self.uuid,
                kind: Arc::clone(&self.kind),
                place: self.place(),
            });
        }
    }

    /// Goes a little away from one that is in its way.
    fn make_room(&mut self, other: [f64; 3]) {
        const LEAST: f64 = 0.01;
        const FORCE: f64 = 0.05;
        let (x, z) = (self.step.at[0] - other[0], self.step.at[2] - other[2]);
        let far = x.abs().max(z.abs());
        if far >= LEAST {
            let force = FORCE / far.sqrt() * (1.0 / far.sqrt()).min(1.0);
            self.step.motion[0] += x * force;
            self.step.motion[2] += z * force;
        }
    }

    /// Takes in what the world and effects do to it.
    fn endure(&mut self, landed: Option<f64>, around: &Around<'_>, deeds: &mut Vec<Deed>) {
        const UNHURT: f64 = 3.0;
        let mut suffer = |cause, amount| {
            deeds.push(Deed::Suffers {
                uuid: self.uuid,
                cause,
                amount,
            });
        };
        #[expect(clippy::cast_possible_truncation, reason = "no world is that high")]
        let hurts = landed.map_or(0.0, |far| (far - UNHURT).ceil() as f32);
        if hurts > 0.0 {
            suffer(Cause::Fall, hurts);
        }
        if self.step.bath(&around.solids) == Some(Bath::Lava) {
            suffer(Cause::Lava, 4.0);
        }
        if self.step.at[1] < ABYSS {
            suffer(Cause::OutOfWorld, 4.0);
        }
        for does in self.effects.tick() {
            match does {
                Does::Heals(by) => self.health = (self.health + by).min(self.kind.about.health),
                Does::Poisons if self.health > 1.0 => suffer(Cause::Magic, 1.0),
                Does::Poisons => {}
                Does::Withers => suffer(Cause::Wither, 1.0),
            }
        }
    }

    /// Lets itself be heard now and then.
    fn speak(&mut self, catalog: &Catalog, chance: &mut Chance) {
        /// How long it keeps still at least, in ticks.
        const STILL: i32 = 100;
        self.silent += 1;
        let Some(voice) = self.kind.voice else {
            return;
        };
        if chance.part() * 1000.0 < f64::from(self.silent - STILL) {
            self.silent = 0;
            let of = if self.kind.is_animal() {
                Of::Animals
            } else {
                Of::Monsters
            };
            let sound = show::sound(self.place(), voice, of, &catalog.numbers);
            self.news.extend_from_slice(&sound);
        }
    }

    /// How others see it now.
    pub(super) fn look(&mut self, numbers: &Numbers) -> Arc<Seen> {
        let traits = Traits {
            health: self.health,
            is_child: self.kind.is_animal().then(|| self.is_child()),
            name: self.name.clone(),
            flags: self.effects.flags(),
        };
        let [x, y, z] = self.step.at;
        let mut body = Body {
            id: self.id,
            uuid: self.uuid,
            kind: self.kind.number,
            spot: Spot {
                x,
                y,
                z,
                yaw: self.yaw,
                pitch: self.pitch,
                is_on_ground: self.step.is_on_ground,
            },
            head: self.head,
            motion: [0.0; 3],
            about: About::Creature(traits),
        };
        let mut news = std::mem::take(&mut self.news);
        if let Some(seen) = &self.seen {
            let old = &seen.body;
            if self.turns.is_multiple_of(TOLD) {
                old.goes_to(&body.spot, body.head, numbers, &mut news);
            } else {
                // Steps are counted from where games were told that it is.
                (body.spot, body.head) = (old.spot, old.head);
            }
            if let (About::Creature(old), About::Creature(new)) = (&old.about, &body.about)
                && old != new
            {
                add(&mut news, &new.packet(self.id, numbers));
            }
            if news.is_empty() && seen.moved.is_none() {
                return Arc::clone(seen);
            }
        }
        let news = (!news.is_empty()).then(|| news.into());
        let seen = Arc::new(Seen::new(body, news, None));
        self.seen = Some(Arc::clone(&seen));
        seen
    }
}
