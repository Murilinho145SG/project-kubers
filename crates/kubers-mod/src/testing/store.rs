//! What blocks hold in the small world.

use std::collections::BTreeMap;

use super::manifest::{About, Manifest, ScreenAbout, SlotsAbout};
use super::{Game, World, at, host, player, world};
use crate::player::EntityId;
use crate::{
    Bar, Block, Button, ButtonPress, ContentsChange, Direction, FluidAmount, Item, Mod, Place,
    Screen, Slots, Stack, Text, WorldError,
};

/// Every item has this for the largest stack here.
const STACK: u32 = 64;

/// What one block holds.
#[derive(Default)]
pub(super) struct Held {
    slots: BTreeMap<String, Vec<Option<Stack>>>,
    /// What each tank with something in it has.
    pub(super) tanks: BTreeMap<String, FluidAmount>,
    energy: u32,
    bars: BTreeMap<String, u32>,
    texts: BTreeMap<String, String>,
}

#[derive(Default)]
pub(super) struct Stores {
    held: BTreeMap<Place, Held>,
    opened: Vec<String>,
}

/// Puts in as many as fit, and gives how many are left.
fn fill(slots: &mut [Option<Stack>], item: &Item, count: u32) -> u32 {
    let mut left = count;
    for take_empty in [false, true] {
        for slot in slots.iter_mut() {
            let there = match slot {
                Some(stack) if stack.item == *item => stack.count,
                None if take_empty => 0,
                _ => continue,
            };
            let fits = left.min(STACK - there);
            if fits > 0 {
                *slot = Some(Stack {
                    item: item.clone(),
                    count: there + fits,
                });
                left -= fits;
            }
        }
    }
    left
}

/// Takes out as many as there are, and gives how many are still wanted.
fn drain(slots: &mut [Option<Stack>], item: &Item, count: u32) -> u32 {
    let mut wanted = count;
    for slot in slots {
        if let Some(stack) = slot.as_mut().filter(|stack| stack.item == *item) {
            let taken = wanted.min(stack.count);
            stack.count -= taken;
            wanted -= taken;
            if stack.count == 0 {
                *slot = None;
            }
        }
    }
    wanted
}

impl World {
    /// What the block somewhere is, and what it holds.
    pub(super) fn held(&mut self, place: Place) -> Option<(About, &mut Held)> {
        let block = self.blocks.get(&place)?;
        let about = self.about.blocks.get(block.id())?.clone();
        let held = self.stores.held.entry(place).or_default();
        for (name, slots) in &about.slots {
            held.slots
                .entry(name.clone())
                .or_insert_with(|| vec![None; slots.count]);
        }
        Some((about, held))
    }

    /// The same for the mod's own blocks.
    pub(super) fn own(&mut self, place: Place) -> Result<(About, &mut Held), WorldError> {
        let is_own = |block: &Block| !block.id().starts_with("minecraft:");
        if !self.blocks.get(&place).is_some_and(is_own) {
            return Err(WorldError::NotYours);
        }
        self.held(place).ok_or(WorldError::NotYours)
    }

    /// The block somewhere goes, and leaves what was in it.
    pub(super) fn empty_out(&mut self, place: Place) {
        let held = self.stores.held.remove(&place).unwrap_or_default();
        for stack in held.slots.into_values().flatten().flatten() {
            self.dropped.push((place, stack.item, stack.count));
        }
    }
}

fn known(item: &Item) -> Result<(), WorldError> {
    let is_known = item.id().contains(':');
    is_known.then_some(()).ok_or(WorldError::UnknownName)
}

/// Does something to slots of a block of the mod: for all of `count`, or not at
/// all.
fn all_or_none(
    place: Place,
    slots: &Slots,
    item: &Item,
    count: u32,
    does: fn(&mut [Option<Stack>], &Item, u32) -> u32,
    failure: WorldError,
) -> Result<(), WorldError> {
    known(item)?;
    world(|world| {
        let (_, held) = world.own(place)?;
        let there = held.slots.get_mut(slots.id()).ok_or(WorldError::NotYours)?;
        let mut after = there.clone();
        if does(&mut after, item, count) > 0 {
            return Err(failure);
        }
        *there = after;
        Ok(())
    })
}

pub(crate) fn contents(place: Place, slots: &Slots) -> Option<Vec<Option<Stack>>> {
    world(|world| world.own(place).ok()?.1.slots.get(slots.id()).cloned())
}

pub(crate) fn insert(
    place: Place,
    slots: &Slots,
    item: &Item,
    count: u32,
) -> Result<(), WorldError> {
    all_or_none(place, slots, item, count, fill, WorldError::NoRoom)
}

pub(crate) fn extract(
    place: Place,
    slots: &Slots,
    item: &Item,
    count: u32,
) -> Result<(), WorldError> {
    all_or_none(place, slots, item, count, drain, WorldError::NotEnough)
}

pub(crate) fn energy(place: Place) -> Option<u32> {
    world(|world| {
        let (about, held) = world.own(place).ok()?;
        about.energy.map(|_| held.energy)
    })
}

fn charge(place: Place, amount: u32) -> Result<u32, WorldError> {
    world(|world| {
        let (about, held) = world.held(place).ok_or(WorldError::NotYours)?;
        let most = about.energy.ok_or(WorldError::NotYours)?;
        let added = amount.min(most - held.energy);
        held.energy += added;
        Ok(added)
    })
}

pub(crate) fn add_energy(place: Place, amount: u32) -> Result<u32, WorldError> {
    world(|world| world.own(place).map(drop))?;
    charge(place, amount)
}

pub(crate) fn use_energy(place: Place, amount: u32) -> Result<(), WorldError> {
    world(|world| {
        let (about, held) = world.own(place)?;
        about.energy.ok_or(WorldError::NotYours)?;
        held.energy = held
            .energy
            .checked_sub(amount)
            .ok_or(WorldError::NotEnough)?;
        Ok(())
    })
}

pub(crate) fn offer_item(
    place: Place,
    _: Direction,
    item: &Item,
    count: u32,
) -> Result<u32, WorldError> {
    known(item)?;
    Ok(count
        - through_pipes(place, count, |about, slots, left| {
            if about.rules.lets_pipes_in(item.id()) {
                fill(slots, item, left)
            } else {
                left
            }
        }))
}

pub(crate) fn request_item(
    place: Place,
    _: Direction,
    item: &Item,
    count: u32,
) -> Result<u32, WorldError> {
    known(item)?;
    Ok(count
        - through_pipes(place, count, |about, slots, left| {
            if about.rules.lets_pipes_out() {
                drain(slots, item, left)
            } else {
                left
            }
        }))
}

/// Has all slots of a block do their part, and gives what is left to do.
fn through_pipes(
    place: Place,
    count: u32,
    does: impl Fn(&SlotsAbout, &mut [Option<Stack>], u32) -> u32,
) -> u32 {
    world(|world| {
        let Some((about, held)) = world.held(place) else {
            return count;
        };
        about.slots.iter().fold(count, |left, (name, about)| {
            let slots = held.slots.get_mut(name);
            slots.map_or(left, |slots| does(about, slots, left))
        })
    })
}

pub(crate) fn offer_energy(place: Place, _: Direction, amount: u32) -> Result<u32, WorldError> {
    host::block_at(place).ok_or(WorldError::OutOfReach)?;
    // One that takes none is like one that is full.
    Ok(charge(place, amount).unwrap_or(0))
}

pub(crate) fn set_bar(place: Place, bar: &Bar, thousandths: u32) -> Result<(), WorldError> {
    on_screen(
        place,
        |screen| screen.bars.iter().any(|name| name == bar.id()),
        |held| {
            held.bars.insert(bar.id().to_owned(), thousandths);
        },
    )
}

pub(crate) fn set_text(place: Place, text: &Text, content: &str) -> Result<(), WorldError> {
    on_screen(
        place,
        |screen| screen.texts.iter().any(|name| name == text.id()),
        |held| {
            held.texts.insert(text.id().to_owned(), content.to_owned());
        },
    )
}

fn on_screen(
    place: Place,
    has: impl Fn(&ScreenAbout) -> bool,
    does: impl FnOnce(&mut Held),
) -> Result<(), WorldError> {
    world(|world| {
        let (about, held) = world.own(place)?;
        if !about.screen.as_ref().is_some_and(has) {
            return Err(WorldError::NotYours);
        }
        does(held);
        Ok(())
    })
}

pub(crate) fn open_block(_: EntityId, place: Place) -> Result<(), WorldError> {
    let block = at(place).id().to_owned();
    on_screen(place, |_| true, |_| {})?;
    world(|world| world.stores.opened.push(block));
    Ok(())
}

pub(crate) fn open_screen(
    _: EntityId,
    screen: &Screen,
    texts: &[(&Text, &str)],
) -> Result<(), WorldError> {
    world(|world| {
        if !world.about.screens.contains_key(screen.id()) {
            return Err(WorldError::NotYours);
        }
        world.stores.opened.push(screen.id().to_owned());
        world
            .shown
            .extend(texts.iter().map(|(_, content)| (*content).to_owned()));
        Ok(())
    })
}

/// What blocks hold, and screens.
impl<M: Mod> Game<M> {
    /// The same as [`new`](Self::new), for a mod with this for its `mod.toml`.
    /// The other one reads the file that is there.
    ///
    /// # Panics
    ///
    /// Panics when there is a mistake in it.
    #[must_use]
    pub fn with_manifest(manifest: &str) -> Self {
        Self::open(Manifest::described(manifest))
    }

    /// The player, or a pipe, puts items in slots of one of the mod's blocks, as
    /// many as fit and may go there. Gives how many that were.
    pub fn put_in(&mut self, place: Place, slots: &Slots, item: &Item, count: u32) -> u32 {
        self.by_hand(place, slots, count, |about, slots| {
            if about.rules.is_for(item.id()) {
                fill(slots, item, count)
            } else {
                count
            }
        })
    }

    /// The player, or a pipe, takes items out of slots of one of the mod's
    /// blocks. Gives how many that were.
    pub fn take_out(&mut self, place: Place, slots: &Slots, item: &Item, count: u32) -> u32 {
        self.by_hand(place, slots, count, |_, slots| drain(slots, item, count))
    }

    fn by_hand(
        &mut self,
        place: Place,
        slots: &Slots,
        count: u32,
        does: impl FnOnce(&SlotsAbout, &mut [Option<Stack>]) -> u32,
    ) -> u32 {
        let moved = world(|world| {
            let (about, held) = world.own(place).ok()?;
            let there = held.slots.get_mut(slots.id())?;
            Some(count - does(about.slots.get(slots.id())?, there))
        });
        self.moved(place, moved.unwrap_or(0))
    }

    /// Has the mod know when something was moved, and gives how much that was.
    pub(super) fn moved(&mut self, place: Place, much: u32) -> u32 {
        if much > 0 {
            let block = at(place);
            self.made.contents_changed(ContentsChange { block, place });
        }
        much
    }

    /// Cables bring energy to a block, as much as fits.
    pub fn charge(&mut self, place: Place, amount: u32) {
        let _ = charge(place, amount);
    }

    /// The player presses a button on a screen, of a block or not.
    pub fn press(&mut self, button: &Button, place: Option<Place>) {
        self.made.button_pressed(ButtonPress {
            button: button.clone(),
            place,
            player: player(),
        });
    }

    /// How full a bar is on the screen of a block, in thousandths.
    #[must_use]
    pub fn bar(&self, place: Place, bar: &Bar) -> u32 {
        let shown = world(|world| world.held(place)?.1.bars.get(bar.id()).copied());
        shown.unwrap_or(0)
    }

    /// What the mod wrote on the screen of a block.
    #[must_use]
    pub fn text(&self, place: Place, text: &Text) -> String {
        world(|world| world.held(place)?.1.texts.get(text.id()).cloned()).unwrap_or_default()
    }

    /// What is in any block, a chest or barrel of the game among them.
    #[must_use]
    pub fn inside(&self, place: Place) -> Vec<Stack> {
        world(|world| {
            let slots = world.held(place).map(|(_, held)| held.slots.clone());
            let slots = slots.unwrap_or_default().into_values();
            slots.flatten().flatten().collect()
        })
    }

    /// The screens that the player saw since this was last asked: the names of
    /// the blocks, or those of the screens that belong to none.
    #[must_use]
    pub fn opened(&mut self) -> Vec<String> {
        world(|world| std::mem::take(&mut world.stores.opened))
    }
}
