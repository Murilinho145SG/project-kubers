//! What players do to creatures: hit them, feed them and use them, and bring them
//! with their eggs.

use std::sync::Arc;

use crate::bytes::{Malformed, Place, Take};
use crate::hands::REACH;
use crate::mobs::{Blow, By, Cause, Kind};
use crate::mods::{Being, Event};
use crate::session::Session;

/// How strong a blow is that comes so many ticks after the last one, from a fifth
/// up to all of it.
#[expect(
    clippy::cast_precision_loss,
    reason = "after a few ticks it is at its strongest"
)]
fn strength(ticks: u64, pace: f32) -> f32 {
    let part = ((ticks.min(1000) as f32 + 0.5) * pace / 20.0).clamp(0.0, 1.0);
    0.2 + part * part * 0.8
}

impl Session<'_> {
    /// A creature that is near enough, by the number that games know.
    fn touched(&self, id: i32) -> Option<(u128, Arc<Kind>, Place)> {
        let (uuid, kind, at) = self.shared.mobs.find(id)?;
        let spot = self.player.spot();
        let far = (spot.x - at[0]).hypot(spot.z - at[2]);
        let up = (spot.y - at[1]).abs();
        let place = self.shared.mobs.place(uuid)?;
        let is_near = far <= REACH + kind.size.wide / 2.0 && up <= REACH + kind.size.high;
        is_near.then_some((uuid, kind, place))
    }

    pub(crate) async fn attack(&mut self, packet: &mut Take<'_>) -> Result<(), Malformed> {
        let id = packet.var()?;
        let Some((whom, ..)) = self.touched(id) else {
            return Ok(());
        };
        let blow = self.shared.catalog.blow(self.held_number(false));
        let ticks = self.tick - self.struck;
        self.struck = self.tick;
        self.shared
            .strike(Blow {
                whom,
                by: By::Player(Arc::clone(&self.player)),
                cause: Cause::PlayerAttack,
                amount: blow.damage * strength(ticks, blow.pace),
                chain: 0,
            })
            .await;
        Ok(())
    }

    /// Uses a creature: first as its mod has it, then with food, then with an egg.
    pub(crate) async fn interact(&mut self, packet: &mut Take<'_>) -> Result<(), Malformed> {
        // Where on its body does not matter.
        let id = packet.var()?;
        let is_other_hand = packet.var()? != 0;
        let Some((whom, kind, place)) = self.touched(id) else {
            return Ok(());
        };
        let (shared, player) = (self.shared, &self.player);
        if !is_other_hand && let Some(owner) = shared.mods.owner(&kind.name) {
            let being = Being::Mob(whom, kind.name.clone());
            let event = Event::mob_used(&being, place, player);
            if shared.mods.tell(owner, event, player).await {
                return Ok(());
            }
        }
        let Some(item) = self.held_number(is_other_hand).filter(|_| kind.is_animal()) else {
            return Ok(());
        };
        let catalog = &shared.catalog;
        let food = kind.about.food.as_ref();
        if food.is_some_and(|food| catalog.is_called("item", item, food)) {
            shared.mobs.feed(whom, catalog);
        } else if kind.egg == Some(item) {
            shared.mobs.add(&kind, place, true);
        }
        Ok(())
    }

    /// Brings a creature with its egg, in the first of two places that has room for
    /// it.
    pub(crate) fn hatch(&self, [against, beside]: [Place; 2], is_other_hand: bool) -> bool {
        let shared = self.shared;
        let item = self.held_number(is_other_hand);
        let Some(kind) = item.and_then(|item| shared.catalog.hatches(item)) else {
            return false;
        };
        let there = shared.world.get(against).unwrap_or_default();
        let place = if shared.catalog.states.shape(there).is_none() {
            against
        } else {
            beside
        };
        if place.is_in_height() {
            shared.mobs.add(kind, place, false);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::strength;

    #[test]
    fn blows_are_weak_right_after_each_other() {
        assert!(strength(0, 1.6) < 0.21);
        assert!((strength(13, 1.6) - 1.0).abs() < 1e-6);
        assert!((strength(u64::MAX, 4.0) - 1.0).abs() < 1e-6);
    }
}
