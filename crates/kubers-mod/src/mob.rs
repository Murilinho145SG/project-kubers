//! Creatures, and what a mod can do with them.

use std::cmp::Ordering;
use std::hash::{Hash, Hasher};

use crate::player::EntityId;
use crate::{Effect, MobKind, Place, Player, Result, host};

/// A creature. May be kept for later, when it might have died. All that is done
/// with it needs it to be alive, in the world where what the mod is dealing with
/// happened, and in a part that is loaded.
#[derive(Debug, Clone)]
pub struct Mob {
    pub(crate) id: EntityId,
    kind: MobKind,
}

impl PartialEq for Mob {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Mob {}

impl PartialOrd for Mob {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Mob {
    fn cmp(&self, other: &Self) -> Ordering {
        self.id.cmp(&other.id)
    }
}

impl Hash for Mob {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl Place {
    /// The creatures that are so many blocks around here, up to 128: of one
    /// kind, or with `None` of all. Players are not among them.
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "so are names everywhere else"
    )]
    pub fn mobs(self, distance: f32, kind: Option<MobKind>) -> Vec<Mob> {
        host::mobs_near(self, distance.max(0.0), kind.as_ref())
    }

    /// Brings a creature here, which then stays until it dies.
    ///
    /// # Errors
    ///
    /// Fails when there is no such creature, the place is out of reach, or the
    /// world is too peaceful for it.
    #[expect(clippy::needless_pass_by_value, reason = "as with all other names")]
    pub fn summon(self, kind: MobKind) -> Result<Mob> {
        host::summon(self, &kind)
    }
}

impl Mob {
    pub(crate) fn new(id: EntityId, kind: MobKind) -> Self {
        Self { id, kind }
    }

    /// Which kind it is.
    #[must_use]
    pub fn kind(&self) -> &MobKind {
        &self.kind
    }

    /// Where it is, or `None` when it is not there any more.
    #[must_use]
    pub fn place(&self) -> Option<Place> {
        host::mob_place(self.id)
    }

    /// How healthy it is, in half hearts. 0 when it is not there any more.
    #[must_use]
    pub fn health(&self) -> f32 {
        host::mob_health(self.id)
    }

    /// Heals it by so many half hearts.
    ///
    /// # Errors
    ///
    /// Fails when it is not there any more.
    pub fn heal(&self, half_hearts: f32) -> Result {
        host::heal_mob(self.id, half_hearts.max(0.0))
    }

    /// Hurts it by so many half hearts, less what protects it from magic. For
    /// half a second after it was hurt, the game lets it be.
    ///
    /// # Errors
    ///
    /// Fails when it is not there any more.
    pub fn hurt(&self, half_hearts: f32) -> Result {
        host::hurt_mob(self.id, half_hearts.max(0.0))
    }

    /// Gives it an effect, such as
    /// [`effects::SLOWNESS`](crate::effects::SLOWNESS), from level 1 on.
    ///
    /// # Errors
    ///
    /// Fails when there is no such effect, or it is not there any more.
    pub fn effect(&self, effect: impl Into<Effect>, seconds: u32, level: u8) -> Result {
        host::mob_effect(self.id, effect.into().id(), seconds, level)
    }

    /// Has it walk somewhere, at 1 as fast as it always does. It may still find
    /// something better to do on the way.
    ///
    /// # Errors
    ///
    /// Fails when it finds no way, or is not there any more.
    pub fn walk_to(&self, place: Place, speed: f32) -> Result {
        host::walk_mob(self.id, place, speed)
    }

    /// Puts it somewhere else at once.
    ///
    /// # Errors
    ///
    /// Fails when the place is out of reach, or it is not there any more.
    pub fn teleport(&self, place: Place) -> Result {
        host::move_mob(self.id, place)
    }

    /// Has it go for a player, if it is one that fights.
    ///
    /// # Errors
    ///
    /// Fails when one of them is not there any more.
    pub fn attack(&self, player: &Player) -> Result {
        host::mob_attack(self.id, player.id)
    }

    /// Has it go for another creature, if it is one that fights.
    ///
    /// # Errors
    ///
    /// Fails when one of them is not there any more.
    pub fn attack_mob(&self, other: &Self) -> Result {
        host::mob_attack(self.id, other.id)
    }

    /// Has it stand still and leave whom it goes for alone.
    ///
    /// # Errors
    ///
    /// Fails when it is not there any more.
    pub fn calm(&self) -> Result {
        host::calm_mob(self.id)
    }

    /// Gives it a name for players to see, which an empty one takes away.
    ///
    /// # Errors
    ///
    /// Fails when it is not there any more.
    pub fn set_name(&self, name: &str) -> Result {
        host::name_mob(self.id, name)
    }

    /// Has it show one of the animations of its body, once unless it loops. Only
    /// creatures of the mod with a body of their own have some. It walks and
    /// stands by `walk` and `idle` without being told, and `attack` comes with
    /// every blow.
    ///
    /// # Errors
    ///
    /// Fails when its body has no such animation, it is another mod's, or not
    /// there any more.
    pub fn play(&self, animation: &str) -> Result {
        host::play_mob(self.id, animation)
    }

    /// Has it be gone, without dying.
    ///
    /// # Errors
    ///
    /// Fails when it is not there any more.
    pub fn remove(&self) -> Result {
        host::remove_mob(self.id)
    }
}
