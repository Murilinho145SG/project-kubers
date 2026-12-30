//! What programs reach of creatures. Those of the game itself are not there, so
//! that only creatures of mods are ever found.

use super::reach::{DONE, OUT_OF_REACH, Reach, UNKNOWN_NAME};
use super::wire::Writer;
use crate::bytes::Place;
use crate::catalog::with_origin;
use crate::mobs::{Blow, By, Cause, middle};
use crate::mods::Event;

/// What a program gets for whether the creature is there.
fn told(is_there: bool) -> i32 {
    if is_there { DONE } else { OUT_OF_REACH }
}

impl Reach {
    /// `kind` is empty for all of them.
    pub(super) fn mobs_near(&self, place: Place, within: f32, kind: &str) -> Vec<u8> {
        let near = self.shared.mobs.near(place, within.into());
        let near = near
            .iter()
            .filter(|it| kind.is_empty() || it.name() == kind);
        near.fold(Writer::default(), Writer::mob).0
    }

    pub(super) fn summon(&self, place: Place, name: &str) -> Result<Vec<u8>, i32> {
        let (shared, name) = (&self.shared, with_origin(name));
        let Some(kind) = shared.catalog.kind(&name) else {
            if shared.catalog.known("entity_type", &name).is_none() {
                return Err(UNKNOWN_NAME);
            }
            self.lacks("the game's own creatures");
            return Err(OUT_OF_REACH);
        };
        if self.state(place).is_none() {
            return Err(OUT_OF_REACH);
        }
        let being = shared.mobs.add(kind, place, false);
        Ok(Writer::default().mob(&being).0)
    }

    pub(super) fn mob_place(&self, mob: u128) -> Option<Vec<u8>> {
        let place = self.shared.mobs.place(mob)?;
        Some(Writer::default().place(place).0)
    }

    pub(super) fn mob_health(&self, mob: u128) -> f32 {
        self.shared.mobs.health(mob).unwrap_or_default()
    }

    pub(super) fn heal_mob(&self, mob: u128, by: f32) -> i32 {
        told(self.shared.mobs.heal(mob, by))
    }

    pub(super) fn hurt_mob(&self, mob: u128, amount: f32) -> i32 {
        self.hurt_mob_by(mob, amount, Cause::Magic)
    }

    pub(super) fn hurt_mob_by(&self, mob: u128, amount: f32, cause: Cause) -> i32 {
        told(self.shared.hurt(&Blow {
            whom: mob,
            by: By::Nobody,
            cause,
            amount,
            chain: self.chain + 1,
        }))
    }

    pub(super) fn affect_mob(&self, mob: u128, name: &str, seconds: i32, strength: i32) -> i32 {
        // The game counts from 0 on.
        let level = (strength - 1).max(0);
        let ticks = seconds.saturating_mul(20).max(1);
        self.affect_mob_for(mob, name, level, ticks)
    }

    pub(super) fn affect_mob_for(&self, mob: u128, name: &str, level: i32, ticks: i32) -> i32 {
        let shared = &self.shared;
        if shared.mobs.place(mob).is_none() {
            return OUT_OF_REACH;
        }
        if shared.catalog.known("mob_effect", name).is_none() {
            return UNKNOWN_NAME;
        }
        let effect = with_origin(name);
        match effect.as_str() {
            // These are over at once.
            "minecraft:instant_health" => self.heal_mob(mob, 4.0 * 2.0_f32.powi(level.min(30))),
            "minecraft:instant_damage" => self.hurt_mob(mob, 6.0 * 2.0_f32.powi(level.min(30))),
            _ => told(shared.mobs.affect(mob, effect, level, ticks)),
        }
    }

    pub(super) fn walk_mob(&self, mob: u128, to: Place, speed: f32) -> i32 {
        told(self.shared.send_mob(mob, to, speed.into()))
    }

    pub(super) fn move_mob(&self, mob: u128, to: Place) -> i32 {
        told(self.put_mob(mob, middle(to)))
    }

    /// Gives whether it is there, and somebody sees where it goes.
    pub(super) fn put_mob(&self, mob: u128, to: [f64; 3]) -> bool {
        self.is_reached(to) && self.shared.mobs.put(mob, to)
    }

    pub(super) fn attack_with_mob(&self, mob: u128, whom: u128) -> i32 {
        let mobs = &self.shared.mobs;
        if self.player(whom).is_some() {
            // Everybody builds freely, and creatures leave those alone.
            return told(mobs.place(mob).is_some());
        }
        told(mobs.place(whom).is_some() && mobs.attack(mob, whom))
    }

    pub(super) fn calm_mob(&self, mob: u128) -> i32 {
        told(self.shared.mobs.calm(mob))
    }

    pub(super) fn name_mob(&self, mob: u128, name: &str) -> i32 {
        told(self.shared.mobs.call(mob, name))
    }

    pub(super) fn play_mob(&self, mob: u128, animation: &str) -> i32 {
        let shared = &self.shared;
        match shared.mobs.play(mob, animation, &shared.catalog) {
            None => OUT_OF_REACH,
            Some(false) => UNKNOWN_NAME,
            Some(true) => DONE,
        }
    }

    pub(super) fn remove_mob(&self, mob: u128) -> i32 {
        let shared = &self.shared;
        let Some(gone) = shared.mobs.remove(mob) else {
            return OUT_OF_REACH;
        };
        if let Some(owner) = shared.mods.owner(gone.name()) {
            let event = Event::mob_gone(&gone);
            let note = shared.settings.note;
            shared.mods.wake(owner, event, self.chain + 1, note);
        }
        DONE
    }
}
