//! What hurts creatures, and what comes of that.

use std::sync::Arc;

use kubers_core::KrsQuestion;

use super::creature::Creature;
use super::looks::{Sign, hurt};
use crate::chance::Chance;
use crate::frame::add;
use crate::kept::Thing;
use crate::mods::{Being, Event};
use crate::players::Player;
use crate::server::Shared;

/// How long a creature is afraid after a blow, in ticks.
const FEAR: u32 = 40;

/// Why something is hurt, as the game and mods know it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cause {
    Explosion,
    Fall,
    Generic,
    Kill,
    Lava,
    Magic,
    MobAttack,
    OutOfWorld,
    PlayerAttack,
    Wither,
}

impl Cause {
    const ALL: [Self; 10] = [
        Self::Explosion,
        Self::Fall,
        Self::Generic,
        Self::Kill,
        Self::Lava,
        Self::Magic,
        Self::MobAttack,
        Self::OutOfWorld,
        Self::PlayerAttack,
        Self::Wither,
    ];

    pub(crate) fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|it| it.name() == name)
    }

    fn name(self) -> &'static str {
        match self {
            Self::Explosion => "minecraft:explosion",
            Self::Fall => "minecraft:fall",
            Self::Generic => "minecraft:generic",
            Self::Kill => "minecraft:generic_kill",
            Self::Lava => "minecraft:lava",
            Self::Magic => "minecraft:magic",
            Self::MobAttack => "minecraft:mob_attack",
            Self::OutOfWorld => "minecraft:out_of_world",
            Self::PlayerAttack => "minecraft:player_attack",
            Self::Wither => "minecraft:wither",
        }
    }
}

/// Who hurts a creature.
#[derive(Debug, Clone)]
pub(crate) enum By {
    Nobody,
    Player(Arc<Player>),
    Creature(u128),
}

/// Something that hurts a creature.
#[derive(Debug, Clone)]
pub(crate) struct Blow {
    pub(crate) whom: u128,
    pub(crate) by: By,
    pub(crate) cause: Cause,
    /// In half hearts.
    pub(crate) amount: f32,
    /// How many doings of mods led to it.
    pub(crate) chain: u32,
}

/// What a creature has just taken. For a while only what is worse than that hurts.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Safe {
    ticks: u32,
    from: f32,
}

impl Safe {
    const LASTS: u32 = 10;

    pub(super) fn tick(&mut self) {
        self.ticks = self.ticks.saturating_sub(1);
    }

    /// What is left of a blow, and whether it is felt as one of its own.
    fn take(&mut self, amount: f32) -> Option<(f32, bool)> {
        if amount.is_nan() || amount <= 0.0 {
            return None;
        }
        if self.ticks == 0 {
            *self = Self {
                ticks: Self::LASTS,
                from: amount,
            };
            return Some((amount, true));
        }
        let more = amount - self.from;
        self.from = self.from.max(amount);
        (more > 0.0).then_some((more, false))
    }

    fn is_in_vain(self, amount: f32) -> bool {
        self.ticks > 0 && amount <= self.from
    }
}

impl Creature {
    /// Takes a blow, and gives how much of its health that cost. `from` is where
    /// whoever hits it stands.
    fn suffer(&mut self, blow: &Blow, from: Option<[f64; 2]>, shared: &Shared) -> Option<f32> {
        if !self.is_alive() {
            return None;
        }
        let (amount, is_fresh) = self.safe.take(blow.amount)?;
        let before = self.health;
        self.health = (self.health - amount).max(0.0);
        let catalog = &shared.catalog;
        if is_fresh {
            // The world always has the game's own causes.
            let cause = catalog.known("damage_type", blow.cause.name());
            let packet = hurt(self.id(), cause.unwrap_or_default(), &catalog.numbers);
            add(&mut self.news, &packet);
            if let Some(from) = from {
                self.step.push(from);
            }
        }
        self.mind.afraid = FEAR;
        if let By::Creature(by) = blow.by
            && self.kind.fights()
        {
            self.mind.target = Some(by);
        }
        if self.health <= 0.0 {
            self.dead = Some(0);
            self.show(Sign::Dies, &catalog.numbers);
        }
        Some(before - self.health)
    }

    pub(super) fn being(&self) -> Being {
        Being::Mob(self.uuid, self.kind.name.clone())
    }
}

impl Shared {
    /// Hurts a creature, unless a mod is against it.
    pub(crate) async fn strike(&self, mut blow: Blow) {
        if self.mods.are_asked(KrsQuestion::Hurt) {
            let known = self.mobs.with(blow.whom, |it| {
                let is_in_vain = it.safe.is_in_vain(blow.amount);
                (!is_in_vain).then(|| (it.being(), it.place()))
            });
            let Some((whom, place)) = known.flatten() else {
                return;
            };
            let by = match &blow.by {
                By::Nobody => None,
                By::Player(player) => Some(Being::Player(player.uuid, player.name.clone())),
                By::Creature(by) => self.mobs.with(*by, |it| it.being()),
            };
            let event =
                |amount| Event::hurting(&whom, place, amount, blow.cause.name(), by.as_ref());
            blow.amount = self.mods.weigh(blow.amount, event).await;
        }
        self.hurt(&blow);
    }

    /// Hurts a creature, whatever mods say, and gives whether it was there.
    pub(crate) fn hurt(&self, blow: &Blow) -> bool {
        let from = match &blow.by {
            By::Nobody => None,
            By::Player(player) => Some(player.spot()).map(|spot| [spot.x, spot.z]),
            By::Creature(by) => self.mobs.with(*by, |it| [it.step.at[0], it.step.at[2]]),
        };
        // Mods get to know of it before anything else can happen to it.
        let is_there = self.mobs.with(blow.whom, |it| {
            if let Some(lost) = it.suffer(blow, from, self) {
                self.tell_of_blow(it, blow, lost);
            }
        });
        is_there.is_some()
    }

    fn tell_of_blow(&self, it: &Creature, blow: &Blow, lost: f32) {
        let (mods, note, chain) = (&self.mods, self.settings.note, blow.chain);
        let (kind, place, being) = (&it.kind.name, it.place(), it.being());
        let player = match &blow.by {
            By::Player(player) => Some(&**player),
            _ => None,
        };
        let owner = mods.owner(kind);
        let tell = |event| {
            if let Some(owner) = owner {
                mods.wake(owner, event, chain, note);
            }
        };
        if it.is_alive() {
            tell(Event::mob_hurt(&being, place, lost, player));
        } else {
            if let Some(player) = player {
                mods.wake_all(&Event::mob_killed(kind, place, player), note);
            }
            tell(Event::mob_died(&being, place));
            tell(Event::mob_gone(&being));
            if !it.is_child() {
                self.leave_all(place, &it.kind.about.loot, &mut Chance::new());
            }
        }
        if let Some(player) = player {
            let held = player.items().held().map(|stack| stack.item);
            let held = held.and_then(|item| self.catalog.item(item));
            if let Some(item) = held
                && let Some(owner) = mods.owner(item)
            {
                let event = Event::item_hit(item, &being, place, lost, player);
                mods.wake(owner, event, chain, note);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Safe;

    #[test]
    fn right_after_a_blow_only_a_worse_one_hurts() {
        let mut safe = Safe::default();
        assert_eq!(safe.take(3.0), Some((3.0, true)));
        assert_eq!(safe.take(2.0), None);
        assert_eq!(safe.take(5.0), Some((2.0, false)));
        for _ in 0..Safe::LASTS {
            safe.tick();
        }
        assert_eq!(safe.take(2.0), Some((2.0, true)));
        assert_eq!(safe.take(f32::NAN), None);
    }
}
