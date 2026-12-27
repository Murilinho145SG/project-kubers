//! The creatures of the small world. They do nothing by themselves.

use std::collections::BTreeMap;
use std::mem;

use super::host::check;
use super::manifest::MobAbout;
use super::{Game, PLAYER, World, player, world};
use crate::content::{ItemEvent, MobEvent};
use crate::player::EntityId;
use crate::{
    Died, Hit, Killed, Mob, MobHurt, MobKind, MobUsed, Place, Think, WorldError, dispatch, state,
};

/// One that is there.
struct Here {
    mob: Mob,
    place: Place,
    health: f32,
    name: String,
    goes_for: Option<EntityId>,
    /// The animations it was to show.
    played: Vec<String>,
}

/// What came of something, for the mod to be told of.
enum Happened {
    Hurt(MobHurt),
    Died(Died),
}

#[derive(Default)]
pub(super) struct Mobs {
    here: BTreeMap<EntityId, Here>,
    happened: Vec<Happened>,
    /// How many there have been.
    many: u32,
}

impl World {
    fn about(&self, kind: &MobKind) -> MobAbout {
        let about = self.about.mobs.get(kind.id());
        about.copied().unwrap_or(MobAbout::USUAL)
    }

    /// Takes so much of its health, and gives what it lost.
    fn hurt(&mut self, id: EntityId, half_hearts: f32, is_player: bool) -> Option<f32> {
        let here = self.mobs.here.get_mut(&id)?;
        let lost = half_hearts.min(here.health);
        here.health -= lost;
        let (mob, place) = (here.mob.clone(), here.place);
        let is_dead = here.health <= 0.0;
        if is_dead {
            self.mobs.here.remove(&id);
        }
        // Only the mod's own tell it.
        if self.about.mobs.contains_key(mob.kind().id()) {
            self.mobs.happened.push(if is_dead {
                Happened::Died(Died { mob, place })
            } else {
                Happened::Hurt(MobHurt {
                    mob,
                    place,
                    half_hearts: lost,
                    by: is_player.then(player),
                })
            });
        }
        Some(lost)
    }
}

fn with<T>(id: EntityId, does: impl FnOnce(&mut Here) -> T) -> Result<T, WorldError> {
    world(|world| world.mobs.here.get_mut(&id).map(does)).ok_or(WorldError::OutOfReach)
}

pub(crate) fn mobs_near(place: Place, distance: f32, kind: Option<&MobKind>) -> Vec<Mob> {
    world(|world| {
        let here = world.mobs.here.values();
        here.filter(|here| here.place.distance(place) <= f64::from(distance))
            .filter(|here| kind.is_none_or(|kind| here.mob.kind() == kind))
            .map(|here| here.mob.clone())
            .collect()
    })
}

pub(crate) fn summon(place: Place, kind: &MobKind) -> Result<Mob, WorldError> {
    check(place, kind.id())?;
    Ok(world(|world| {
        world.mobs.many += 1;
        let mut id = [0; 16];
        id[..4].copy_from_slice(&world.mobs.many.to_be_bytes());
        let mob = Mob::new(EntityId(id), kind.clone());
        let here = Here {
            mob: mob.clone(),
            place,
            health: world.about(kind).health,
            name: String::new(),
            goes_for: None,
            played: Vec::new(),
        };
        world.mobs.here.insert(mob.id, here);
        mob
    }))
}

pub(crate) fn mob_place(mob: EntityId) -> Option<Place> {
    with(mob, |here| here.place).ok()
}

pub(crate) fn mob_health(mob: EntityId) -> f32 {
    with(mob, |here| here.health).unwrap_or(0.0)
}

pub(crate) fn heal_mob(mob: EntityId, half_hearts: f32) -> Result<(), WorldError> {
    let kind = with(mob, |here| here.mob.kind().clone())?;
    let most = world(|world| world.about(&kind).health);
    with(mob, |here| {
        here.health = (here.health + half_hearts).min(most);
    })
}

pub(crate) fn hurt_mob(mob: EntityId, half_hearts: f32) -> Result<(), WorldError> {
    let lost = world(|world| world.hurt(mob, half_hearts, false));
    lost.map(drop).ok_or(WorldError::OutOfReach)
}

pub(crate) fn mob_effect(mob: EntityId, effect: &str, _: u32, _: u8) -> Result<(), WorldError> {
    with(mob, |_| ())?;
    let is_known = effect.contains(':');
    is_known.then_some(()).ok_or(WorldError::UnknownName)
}

/// They are there at once.
pub(crate) fn walk_mob(mob: EntityId, place: Place, _: f32) -> Result<(), WorldError> {
    move_mob(mob, place)
}

pub(crate) fn move_mob(mob: EntityId, place: Place) -> Result<(), WorldError> {
    check(place, ":")?;
    with(mob, |here| here.place = place)
}

pub(crate) fn mob_attack(mob: EntityId, whom: EntityId) -> Result<(), WorldError> {
    if whom != PLAYER {
        with(whom, |_| ())?;
    }
    with(mob, |here| here.goes_for = Some(whom))
}

pub(crate) fn calm_mob(mob: EntityId) -> Result<(), WorldError> {
    with(mob, |here| here.goes_for = None)
}

pub(crate) fn name_mob(mob: EntityId, name: &str) -> Result<(), WorldError> {
    with(mob, |here| name.clone_into(&mut here.name))
}

/// Which animations there are is not known here.
pub(crate) fn play_mob(mob: EntityId, animation: &str) -> Result<(), WorldError> {
    with(mob, |here| here.played.push(animation.to_owned()))
}

pub(crate) fn remove_mob(mob: EntityId) -> Result<(), WorldError> {
    let gone = world(|world| world.mobs.here.remove(&mob));
    gone.map(drop).ok_or(WorldError::OutOfReach)
}

/// Creatures. [`Place::summon`] brings one. They stay where they are put, and
/// what the mod does to them it gets to know when the next tick has passed.
impl Game {
    /// The player uses a creature. Gives whether the mod did anything.
    pub fn use_mob(&mut self, mob: &Mob) -> bool {
        mob.place().is_some_and(|place| {
            let used = MobUsed {
                mob: mob.clone(),
                place,
                player: player(),
            };
            dispatch::tell_mob(mob, MobEvent::Used(used))
        })
    }

    /// The player hits a creature with what they hold, which takes so many half
    /// hearts from it.
    pub fn hit_mob(&mut self, mob: &Mob, half_hearts: f32) {
        let Some(place) = mob.place() else {
            return;
        };
        let lost = world(|world| world.hurt(mob.id, half_hearts, true));
        let own = player()
            .held()
            .filter(|item| !item.id().starts_with("minecraft:"));
        if let (Some(item), Some(half_hearts)) = (own, lost) {
            let hit = Hit {
                mob: mob.clone(),
                place,
                half_hearts,
                player: player(),
            };
            dispatch::tell_item(item.id(), ItemEvent::Hit(hit));
        }
        if mob.place().is_none() {
            dispatch::handlers().raise(&mut Killed {
                mob: mob.kind().clone(),
                place,
                player: player(),
            });
        }
        tell();
    }

    /// Whether the mod has a creature go for the player.
    #[must_use]
    pub fn is_attacked_by(&self, mob: &Mob) -> bool {
        with(mob.id, |here| here.goes_for == Some(PLAYER)).unwrap_or(false)
    }

    /// The name that the mod gave a creature.
    #[must_use]
    pub fn name_of(&self, mob: &Mob) -> String {
        with(mob.id, |here| here.name.clone()).unwrap_or_default()
    }

    /// The animations that a creature was to show since this was last asked.
    #[must_use]
    pub fn played(&mut self, mob: &Mob) -> Vec<String> {
        with(mob.id, |here| mem::take(&mut here.played)).unwrap_or_default()
    }
}

/// Has all creatures of the mod think that do so.
pub(super) fn think() {
    let thinking: Vec<_> = world(|world| {
        let here = world.mobs.here.values();
        here.filter(|here| world.about(here.mob.kind()).thinks)
            .map(|here| here.mob.clone())
            .collect()
    });
    for mob in thinking {
        // One may have done away with another.
        if let Some(place) = mob.place() {
            dispatch::tell_mob(&mob.clone(), MobEvent::Think(Think { mob, place }));
        }
    }
}

/// Has the mod know what happened to creatures.
pub(super) fn tell() {
    for happened in world(|world| mem::take(&mut world.mobs.happened)) {
        match happened {
            Happened::Hurt(hurt) => {
                dispatch::tell_mob(&hurt.mob.clone(), MobEvent::Hurt(hurt));
            }
            Happened::Died(died) => {
                let mob = died.mob.clone();
                dispatch::tell_mob(&mob, MobEvent::Died(died));
                state::forget_mob(&mob);
            }
        }
    }
}
