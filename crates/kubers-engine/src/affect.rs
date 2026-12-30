//! What mods and commands do to players and creatures alike.

use crate::bytes::Place;
use crate::catalog::with_origin;
use crate::mobs::{Blow, By, Cause};
use crate::players::{Player, Spot, whole};
use crate::server::Shared;
use crate::show;

/// How far from its middle the world goes.
const EDGE: f64 = 30_000_000.0;

/// Whether that is in the world.
fn is_inside([x, y, z]: [f64; 3]) -> bool {
    let is_inside = |at: f64| (-EDGE..EDGE).contains(&at);
    let [feet_x, feet_y, feet_z] = [x, y, z].map(whole);
    let feet = Place {
        x: feet_x,
        y: feet_y,
        z: feet_z,
    };
    is_inside(x) && is_inside(z) && feet.is_in_height()
}

impl Shared {
    /// Whether somebody sees that spot.
    pub(crate) fn is_reached(&self, at: [f64; 3]) -> bool {
        let [x, y, z] = at.map(whole);
        is_inside(at) && self.world.get_seen(Place { x, y, z }).is_some()
    }

    /// Gives whether that is in the world.
    pub(crate) fn put_player(&self, player: &Player, at: [f64; 3], [yaw, pitch]: [f32; 2]) -> bool {
        let is_inside = is_inside(at);
        if is_inside {
            let [x, y, z] = at;
            let spot = Spot {
                x,
                y,
                z,
                yaw,
                pitch,
                ..player.spot()
            };
            player.put(spot, &self.catalog.numbers);
        }
        is_inside
    }

    /// Gives whether it is there, and somebody sees where it goes.
    pub(crate) fn put_mob(&self, mob: u128, to: [f64; 3]) -> bool {
        self.is_reached(to) && self.mobs.put(mob, to)
    }

    /// Gives whether there is such an effect.
    pub(crate) fn affect_player(
        &self,
        player: &Player,
        name: &str,
        level: i32,
        ticks: i32,
    ) -> bool {
        let effect = self.catalog.known("mob_effect", name);
        if let Some(effect) = effect {
            let given = show::effect(effect, level, ticks, &self.catalog.numbers);
            player.outbox.send(given);
        }
        effect.is_some()
    }

    /// The same for a creature, with an effect that there is. Gives whether it is
    /// there.
    pub(crate) fn affect_mob(
        &self,
        mob: u128,
        name: &str,
        [level, ticks]: [i32; 2],
        chain: u32,
    ) -> bool {
        let effect = with_origin(name);
        let twice_each = || 2.0_f32.powi(level.min(30));
        match effect.as_str() {
            // These are over at once.
            "minecraft:instant_health" => self.mobs.heal(mob, 4.0 * twice_each()),
            "minecraft:instant_damage" => {
                self.hurt_mob(mob, 6.0 * twice_each(), Cause::Magic, chain)
            }
            _ => self.mobs.affect(mob, effect, level, ticks),
        }
    }

    /// Hurts one on nobody's behalf, and gives whether it is there.
    pub(crate) fn hurt_mob(&self, mob: u128, amount: f32, cause: Cause, chain: u32) -> bool {
        self.hurt(&Blow {
            whom: mob,
            by: By::Nobody,
            cause,
            amount,
            chain,
        })
    }
}
