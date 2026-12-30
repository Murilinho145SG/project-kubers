//! What blocks hold, for programs. They do as they like with those of their own
//! mod, and with others what pipes can.

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

use kubers_core::{KrsScreen, KrsUse};

use super::reach::{DONE, NO_ROOM, NOT_ENOUGH, NOT_YOURS, OUT_OF_REACH, Reach, UNKNOWN_NAME};
use super::wire::Writer;
use crate::bytes::Place;
use crate::holder::{Chest, with_slots};
use crate::machine::{Machine, Works};
use crate::menu::{fill, take};
use crate::screens::Wanted;
use crate::stack::Stack;

/// Something that is moved in or out, and how much.
#[derive(Debug, Clone, Copy)]
pub(super) struct Moved<'a> {
    pub(super) name: &'a str,
    pub(super) count: i32,
    pub(super) is_put_in: bool,
}

/// What is in some slots of a block, while nobody else changes it.
struct Slots<'a> {
    all: &'a mut [Option<Stack>],
    range: Range<usize>,
}

impl Slots<'_> {
    /// Puts in all of them or none. As many as `most` fit in one slot.
    fn insert(self, item: i32, count: i32, most: i32) -> i32 {
        let new = Stack::plain(item, 1);
        let room = self.all[self.range.clone()].iter().map(|slot| match slot {
            None => most,
            Some(there) if there.is_like(&new) => most - there.count,
            Some(_) => 0,
        });
        if room.fold(0, i32::saturating_add) < count {
            return NO_ROOM;
        }
        let mut left = (count > 0).then(|| new.of(count));
        fill(self.all, &self.range, &mut left, most);
        DONE
    }

    /// Takes out all of them or none, whatever is special about them.
    fn extract(self, item: i32, count: i32) -> i32 {
        let slots = &mut self.all[self.range];
        let is_it = |slot: &Option<Stack>| slot.as_ref().is_some_and(|it| it.item == item);
        let there = slots.iter().filter(|slot| is_it(slot)).flatten();
        if there.map(|it| it.count).fold(0, i32::saturating_add) < count {
            return NOT_ENOUGH;
        }
        let mut left = count;
        for slot in slots.iter_mut().filter(|slot| is_it(slot)) {
            left -= take(slot, left).map_or(0, |taken| taken.count);
        }
        DONE
    }
}

impl Reach {
    /// What a block of the mod holds.
    fn own(&self, place: Place) -> Result<Arc<Chest>, i32> {
        let state = self.state(place).ok_or(OUT_OF_REACH)?;
        let chest = self.is_mine(state).then(|| self.shared.world.chest(place));
        let chest = chest.flatten().ok_or(NOT_YOURS)?;
        chest.holder.as_machine().ok_or(NOT_YOURS)?;
        Ok(chest)
    }

    /// Does something with what a block of the mod holds besides items. An error
    /// changes nothing.
    fn with<T>(
        &self,
        place: Place,
        does: impl FnOnce(&Machine, &mut Works) -> Result<T, i32>,
    ) -> Result<T, i32> {
        let chest = self.own(place)?;
        let machine = chest.holder.as_machine().ok_or(NOT_YOURS)?;
        let done = chest.with_works(|works| does(machine, works));
        // Gone since it was looked for.
        let done = done.unwrap_or(Err(NOT_YOURS))?;
        self.shared.world.note_change(place);
        Ok(done)
    }

    /// What is in the slots of a name, each with its item and how many of it.
    pub(super) fn contents(&self, place: Place, slots: &str) -> Option<Vec<u8>> {
        let catalog = &self.shared.catalog;
        let chest = self.own(place).ok()?;
        let range = chest.holder.as_machine()?.slots(slots)?;
        let (all, _) = with_slots(&[chest], None, catalog, |slots| {
            slots[range]
                .iter()
                .fold(Writer::default(), |all, slot| match slot {
                    Some(stack) => all
                        .text(catalog.item(stack.item).unwrap_or_default())
                        .number(stack.count),
                    None => all.text("").number(0),
                })
        })?;
        Some(all.0)
    }

    /// Puts items into slots of the mod, or takes them out: all or none.
    pub(super) fn change_slots(&self, place: Place, slots: &str, moved: Moved<'_>) -> i32 {
        let catalog = &self.shared.catalog;
        let Some(item) = catalog.known("item", moved.name) else {
            return UNKNOWN_NAME;
        };
        let chest = match self.own(place) {
            Ok(chest) => chest,
            Err(why) => return why,
        };
        let machine = chest.holder.as_machine();
        let Some(range) = machine.and_then(|machine| machine.slots(slots)) else {
            return NOT_YOURS;
        };
        let done = with_slots(&[chest], None, catalog, |all| {
            let slots = Slots { all, range };
            if moved.is_put_in {
                slots.insert(item, moved.count, catalog.stack(item))
            } else {
                slots.extract(item, moved.count)
            }
        });
        let Some((done, has_changed)) = done else {
            return NOT_YOURS;
        };
        if has_changed {
            self.shared.world.note_change(place);
        }
        done
    }

    /// Moves items like a pipe: as many as go, into any block that holds some or
    /// out of it. Gives how many it was, or below zero what is wrong.
    pub(super) fn move_items(&self, place: Place, moved: Moved<'_>) -> i32 {
        let catalog = &self.shared.catalog;
        let Some(item) = catalog.known("item", moved.name) else {
            return -UNKNOWN_NAME;
        };
        if self.state(place).is_none() {
            return -OUT_OF_REACH;
        }
        let chests = self.shared.chests_at(place);
        if chests.is_empty() || chests.iter().any(|chest| chest.is_sealed()) {
            return 0;
        }
        let machine = chests[0].holder.as_machine();
        let count = moved.count.max(0);
        let plain = Stack::plain(item, count);
        let is_open = |slot: &usize| {
            machine.is_none_or(|machine| {
                let usage = machine.slot(*slot).map(|slots| slots.usage);
                if moved.is_put_in {
                    usage.is_some_and(KrsUse::lets_pipes_in)
                        && machine.may_place(*slot, &plain, catalog)
                } else {
                    usage.is_some_and(KrsUse::lets_pipes_out)
                }
            })
        };
        let done = with_slots(&chests, None, catalog, |slots| {
            let open: Vec<_> = (0..slots.len()).filter(is_open).collect();
            if moved.is_put_in {
                let mut left = (count > 0).then(|| plain.clone());
                fill(slots, &open.iter().copied(), &mut left, catalog.stack(item));
                return count - left.map_or(0, |stack| stack.count);
            }
            let mut left = count;
            for slot in open {
                let slot = &mut slots[slot];
                if slot.as_ref().is_some_and(|it| it.is_like(&plain)) {
                    left -= take(slot, left).map_or(0, |stack| stack.count);
                }
            }
            count - left
        });
        let Some((done, true)) = done else {
            return 0;
        };
        for chest in &chests {
            self.shared.note_filled(chest);
        }
        done
    }

    /// How much energy is there, if the block has any.
    pub(super) fn energy(&self, place: Place) -> Option<i32> {
        let chest = self.own(place).ok()?;
        chest.holder.as_machine()?.about.energy?;
        chest.with_works(|works| works.energy)
    }

    pub(super) fn add_energy(&self, place: Place, amount: i32) -> i32 {
        let done = self.with(place, |machine, works| {
            machine.about.energy.ok_or(NOT_YOURS)?;
            Ok(works.charge(machine, amount))
        });
        done.unwrap_or_else(|why| -why)
    }

    pub(super) fn use_energy(&self, place: Place, amount: i32) -> i32 {
        code(self.with(place, |machine, works| {
            machine.about.energy.ok_or(NOT_YOURS)?;
            let left = works.energy.checked_sub(amount.max(0));
            works.energy = left.filter(|left| *left >= 0).ok_or(NOT_ENOUGH)?;
            Ok(())
        }))
    }

    /// Does something with what any machine holds, like a pipe or a cable. Gives
    /// how much was moved.
    fn pass(&self, place: Place, does: impl FnOnce(&Machine, &mut Works) -> i32) -> (i32, bool) {
        if self.state(place).is_none() {
            return (-OUT_OF_REACH, false);
        }
        let chest = self.shared.world.chest(place);
        let moved = chest.and_then(|chest| {
            let machine = chest.holder.as_machine()?;
            chest.with_works(|works| does(machine, works))
        });
        let moved = moved.unwrap_or(0);
        if moved > 0 {
            self.shared.world.note_change(place);
        }
        (moved, moved > 0)
    }

    pub(super) fn offer_energy(&self, place: Place, amount: i32) -> i32 {
        let (moved, _) = self.pass(place, |machine, works| works.receive(machine, amount));
        moved
    }

    /// What is in a tank of the mod, and how much.
    pub(super) fn in_tank(&self, place: Place, tank: &str) -> Option<Vec<u8>> {
        let catalog = &self.shared.catalog;
        let chest = self.own(place).ok()?;
        let tank = chest.holder.as_machine()?.tank(tank)?;
        let there = chest.with_works(|works| works.tanks.get(tank).cloned())??;
        let fluid = catalog.name("fluid", there.fluid);
        let fluid = fluid.filter(|_| there.amount > 0).unwrap_or_default();
        Some(Writer::default().text(fluid).number(there.amount).0)
    }

    /// Fills or drains a tank of the mod: all of it or nothing.
    pub(super) fn change_tank(&self, place: Place, tank: &str, moved: Moved<'_>) -> i32 {
        let Some(fluid) = self.shared.catalog.known("fluid", moved.name) else {
            return UNKNOWN_NAME;
        };
        let amount = moved.count.max(0);
        code(self.with(place, |machine, works| {
            let at = machine.tank(tank).ok_or(NOT_YOURS)?;
            let (about, tank) = (&machine.about.tanks[at], &mut works.tanks[at]);
            if moved.is_put_in {
                if tank.room(fluid, about.holds) < amount {
                    return Err(NO_ROOM);
                }
                if amount > 0 {
                    tank.fill(fluid, amount);
                }
            } else {
                let there = if tank.fluid == fluid { tank.amount } else { 0 };
                if there < amount {
                    return Err(NOT_ENOUGH);
                }
                if amount > 0 {
                    tank.drain(amount);
                }
            }
            Ok(())
        }))
    }

    /// Moves a fluid like a pipe: as much as goes, into any machine or out of it.
    pub(super) fn move_fluid(&self, place: Place, moved: Moved<'_>) -> i32 {
        let catalog = &self.shared.catalog;
        let Some(fluid) = catalog.known("fluid", moved.name) else {
            return -UNKNOWN_NAME;
        };
        let (done, is_other) = self.pass(place, |machine, works| {
            let what = (fluid, moved.count);
            if moved.is_put_in {
                let is_open = |usage: KrsUse| usage.lets_pipes_in();
                return works.pour_in(machine, what, catalog, is_open);
            }
            let mut left = moved.count.max(0);
            for (tank, about) in works.tanks.iter_mut().zip(&machine.about.tanks) {
                let taken = left.min(tank.amount);
                if taken > 0 && tank.fluid == fluid && about.usage.lets_pipes_out() {
                    tank.drain(taken);
                    left -= taken;
                }
            }
            moved.count.max(0) - left
        });
        if is_other {
            self.shared.mods.filled(place);
        }
        done
    }

    /// Sets how full a bar is, in thousandths.
    pub(super) fn set_bar(&self, place: Place, bar: &str, thousandths: i32) -> i32 {
        self.write(
            place,
            bar,
            thousandths,
            |works| &mut works.bars,
            |screen| &screen.bars,
        )
    }

    pub(super) fn set_text(&self, place: Place, text: &str, content: &str) -> i32 {
        let content = content.to_owned();
        self.write(
            place,
            text,
            content,
            |works| &mut works.texts,
            |screen| &screen.texts,
        )
    }

    /// Writes something on the screen of a block, if it has a place for that.
    fn write<T: PartialEq>(
        &self,
        place: Place,
        id: &str,
        new: T,
        part: impl FnOnce(&mut Works) -> &mut BTreeMap<String, T>,
        places: impl FnOnce(&KrsScreen) -> &Vec<String>,
    ) -> i32 {
        let chest = match self.own(place) {
            Ok(chest) => chest,
            Err(why) => return why,
        };
        let machine = chest.holder.as_machine();
        let screen = machine.and_then(|machine| machine.about.screen.as_ref());
        if !screen.is_some_and(|screen| places(screen).iter().any(|it| it == id)) {
            return NOT_YOURS;
        }
        let has_changed = chest.with_works(|works| {
            let part = part(works);
            let has_changed = part.get(id) != Some(&new);
            part.insert(id.to_owned(), new);
            has_changed
        });
        if has_changed == Some(true) {
            self.shared.world.note_change(place);
        }
        DONE
    }

    /// Shows a player the screen of a block.
    pub(super) fn open_block(&self, player: u128, place: Place) -> i32 {
        let Some(player) = self.player(player) else {
            return OUT_OF_REACH;
        };
        let chest = match self.own(place) {
            Ok(chest) => chest,
            Err(why) => return why,
        };
        let machine = chest.holder.as_machine();
        if machine.is_none_or(|machine| machine.about.screen.is_none()) {
            return NOT_YOURS;
        }
        player.want(Wanted::Block(place));
        DONE
    }

    /// Shows a player one that belongs to no block.
    pub(super) fn open_screen(
        &self,
        player: u128,
        screen: &str,
        texts: BTreeMap<String, String>,
    ) -> i32 {
        let Some(player) = self.player(player) else {
            return OUT_OF_REACH;
        };
        let mods = &self.shared.mods;
        let by = mods.id(self.me);
        let Some(screen) = mods.screen(&format!("{by}:{screen}")) else {
            return NOT_YOURS;
        };
        player.want(Wanted::Own {
            by: by.to_owned(),
            screen: screen.clone(),
            texts,
        });
        DONE
    }
}

fn code(done: Result<(), i32>) -> i32 {
    done.err().unwrap_or(DONE)
}
