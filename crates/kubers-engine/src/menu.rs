//! What clicks do in the screen of a block that holds items, by the game's own
//! rules. A game does the same by itself at once, and is only told where the two
//! differ.

use std::ops::Range;

use crate::stack::Stack;

/// The slots of the player's bag in a screen, and of the nine for the hand.
const BAG: usize = 27;
const HANDS: usize = 9;
/// The number of the place outside of all slots.
const OUTSIDE: i16 = -999;

/// A click, as games tell it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Click {
    pub(crate) slot: i16,
    /// The button of the mouse, or the number of a key.
    pub(crate) button: u8,
    /// Which kind of click it is, by the game's number.
    pub(crate) kind: i32,
}

/// Items that are being spread over slots, with the button held down.
#[derive(Debug, Default)]
pub(crate) struct Drag {
    /// How they are spread, while they are.
    way: Option<u8>,
    slots: Vec<usize>,
}

/// Whether something may be put in a slot of a block.
type MayPlace<'a> = &'a dyn Fn(usize, &Stack) -> bool;

/// What a screen allows.
#[derive(Clone, Copy)]
pub(crate) struct Rules<'a> {
    /// How many of an item fit in one slot.
    pub(crate) most: &'a dyn Fn(i32) -> i32,
    /// Only for the blocks of mods. All others take everything.
    pub(crate) may_place: Option<MayPlace<'a>>,
}

/// All slots of a screen.
#[derive(Debug)]
pub(crate) struct Menu {
    /// Those of the block, then the player's bag and what the hand can take, if
    /// the screen shows them.
    pub(crate) slots: Vec<Option<Stack>>,
    /// How many are the block's.
    pub(crate) own: usize,
    /// What hangs on the mouse.
    pub(crate) carried: Option<Stack>,
    pub(crate) other_hand: Option<Stack>,
}

/// Takes up to so many of what is in a slot.
pub(crate) fn take(slot: &mut Option<Stack>, count: i32) -> Option<Stack> {
    let stack = slot.as_mut()?;
    let count = count.clamp(0, stack.count);
    let taken = stack.of(count);
    stack.count -= count;
    if stack.count == 0 {
        *slot = None;
    }
    (count > 0).then_some(taken)
}

/// Puts up to so many of `from` in a slot, if they go together with what is
/// there. `most` fit in it.
fn put(from: &mut Option<Stack>, to: &mut Option<Stack>, count: i32, most: i32) {
    let Some(stack) = from else {
        return;
    };
    let there = match to {
        Some(there) if there.is_like(stack) => there.count,
        Some(_) => return,
        None => 0,
    };
    if let Some(moved) = take(from, count.min(most - there)) {
        *to = Some(moved.of(there + moved.count));
    }
}

/// Puts items into slots, first where there are some of them.
pub(crate) fn fill(
    slots: &mut [Option<Stack>],
    order: &(impl Iterator<Item = usize> + Clone),
    from: &mut Option<Stack>,
    most: i32,
) {
    for is_to_be_free in [false, true] {
        for slot in order.clone() {
            if slots[slot].is_none() == is_to_be_free {
                put(from, &mut slots[slot], i32::MAX, most);
            }
        }
    }
}

impl Menu {
    fn takes(&self, slot: usize, stack: &Stack, rules: Rules<'_>) -> bool {
        let may_place = rules.may_place.filter(|_| slot < self.own);
        may_place.is_none_or(|may_place| may_place(slot, stack))
    }

    /// Does what a click does, and gives what is thrown away by it.
    pub(crate) fn click(
        &mut self,
        click: Click,
        drag: &mut Drag,
        rules: Rules<'_>,
    ) -> Option<Stack> {
        const PICKS: i32 = 0;
        const MOVES: i32 = 1;
        const SWAPS: i32 = 2;
        const CLONES: i32 = 3;
        const THROWS: i32 = 4;
        const DRAGS: i32 = 5;
        const GATHERS: i32 = 6;
        let Click { slot, button, kind } = click;
        if kind == DRAGS {
            self.drag(slot, button, drag, rules);
            return None;
        }
        if drag.way.is_some() {
            // Whatever comes in between ends it, and does nothing else.
            *drag = Drag::default();
            return None;
        }
        let is_left = button == 0;
        if slot == OUTSIDE {
            let count = if is_left { i32::MAX } else { 1 };
            return (kind == PICKS).then(|| take(&mut self.carried, count))?;
        }
        let slot = usize::try_from(slot).ok();
        let slot = slot.filter(|slot| *slot < self.slots.len())?;
        match kind {
            PICKS => self.pick(slot, is_left, rules),
            MOVES => self.hand_over(slot, rules),
            SWAPS => self.swap(slot, button, rules),
            CLONES if self.carried.is_none() => {
                let there = self.slots[slot].as_ref();
                self.carried = there.map(|stack| stack.of((rules.most)(stack.item)));
            }
            THROWS if self.carried.is_none() => {
                let count = if is_left { 1 } else { i32::MAX };
                return take(&mut self.slots[slot], count);
            }
            GATHERS => self.gather(slot, is_left, rules),
            _ => {}
        }
        None
    }

    fn pick(&mut self, slot: usize, is_left: bool, rules: Rules<'_>) {
        let held = self.carried.as_ref();
        let takes = held.is_none_or(|held| self.takes(slot, held, rules));
        let (there, carried) = (&mut self.slots[slot], &mut self.carried);
        match (&*there, &*carried) {
            (Some(stack), None) => {
                let half = (stack.count + 1) / 2;
                let count = if is_left { stack.count } else { half };
                *carried = take(there, count);
            }
            (Some(stack), Some(held)) if !takes => {
                // Out of such a slot come all of them or none.
                let count = held.count + stack.count;
                if stack.is_like(held) && count <= (rules.most)(held.item) {
                    *carried = Some(held.of(count));
                    *there = None;
                }
            }
            (None, Some(_)) if !takes => {}
            (Some(stack), Some(held)) if !stack.is_like(held) => std::mem::swap(there, carried),
            (_, Some(held)) => {
                let most = (rules.most)(held.item);
                put(carried, there, if is_left { most } else { 1 }, most);
            }
            (None, None) => {}
        }
    }

    /// Moves what is in a slot from the block to the player, or the other way.
    fn hand_over(&mut self, slot: usize, rules: Rules<'_>) {
        let own = self.own;
        let mut moved = self.slots[slot].take();
        let most = moved.as_ref().map_or(0, |stack| (rules.most)(stack.item));
        if slot < own {
            // The hand comes first, from its end.
            let theirs = (own..self.slots.len()).rev();
            fill(&mut self.slots, &theirs, &mut moved, most);
        } else if rules.may_place.is_none() {
            fill(&mut self.slots, &(0..own), &mut moved, most);
        } else {
            // Into the first one that takes them, whatever is in the others.
            for to in 0..own {
                let is_fine = |stack: &Stack| self.takes(to, stack, rules);
                if moved.as_ref().is_some_and(is_fine) {
                    put(&mut moved, &mut self.slots[to], i32::MAX, most);
                }
            }
        }
        self.slots[slot] = moved;
    }

    /// Changes places with one of the nine, or with the other hand.
    fn swap(&mut self, slot: usize, key: u8, rules: Rules<'_>) {
        const OTHER_HAND: u8 = 40;
        let key_slot = usize::from(key);
        let hand = self.own + BAG + key_slot;
        let is_other = key == OTHER_HAND;
        // Without the player's own slots there is nothing to change places with.
        if !is_other && (key_slot >= HANDS || hand >= self.slots.len()) {
            return;
        }
        let held = if is_other {
            self.other_hand.as_ref()
        } else {
            self.slots[hand].as_ref()
        };
        if held.is_some_and(|held| !self.takes(slot, held, rules)) {
            return;
        }
        if is_other {
            std::mem::swap(&mut self.slots[slot], &mut self.other_hand);
        } else {
            self.slots.swap(slot, hand);
        }
    }

    /// Takes all of what hangs on the mouse to it, as far as it fits.
    fn gather(&mut self, slot: usize, is_left: bool, rules: Rules<'_>) {
        let Some(mut held) = self.carried.take() else {
            return;
        };
        if self.slots[slot].is_none() {
            let most = (rules.most)(held.item);
            let mut order: Vec<_> = (0..self.slots.len()).collect();
            if !is_left {
                order.reverse();
            }
            // Full ones only when there are no others.
            for takes_full in [false, true] {
                for &at in &order {
                    let takes = self.takes(at, &held, rules);
                    let there = &mut self.slots[at];
                    let is_fine = |stack: &Stack| {
                        stack.is_like(&held)
                            && (takes_full || stack.count < most)
                            && (takes || stack.count <= most - held.count)
                    };
                    if there.as_ref().is_some_and(is_fine)
                        && let Some(taken) = take(there, most - held.count)
                    {
                        held.count += taken.count;
                    }
                }
            }
        }
        self.carried = Some(held);
    }

    fn drag(&mut self, slot: i16, button: u8, drag: &mut Drag, rules: Rules<'_>) {
        const EVENLY: u8 = 0;
        const FULL: u8 = 2;
        let (step, way) = (button & 3, button >> 2 & 3);
        let Some(held) = self.carried.clone() else {
            *drag = Drag::default();
            return;
        };
        match (step, drag.way) {
            (0, None) if way <= FULL => drag.way = Some(way),
            (1, Some(way)) => {
                let slot = usize::try_from(slot).ok();
                let Some(slot) = slot.filter(|slot| *slot < self.slots.len()) else {
                    return;
                };
                let there = self.slots[slot].as_ref();
                let fits = there.is_none_or(|there| there.is_like(&held))
                    && self.takes(slot, &held, rules);
                let has_enough = way == FULL
                    || usize::try_from(held.count).is_ok_and(|held| held > drag.slots.len());
                if fits && has_enough && !drag.slots.contains(&slot) {
                    drag.slots.push(slot);
                }
            }
            (2, Some(way)) => {
                let slots = std::mem::take(drag).slots;
                if let [slot] = slots[..] {
                    // That was a click after all, with the button of that way.
                    if way <= 1 {
                        self.pick(slot, way == EVENLY, rules);
                    }
                    return;
                }
                let most = (rules.most)(held.item);
                let many = i32::try_from(slots.len()).unwrap_or(i32::MAX);
                let each = match way {
                    EVENLY => held.count / many.max(1),
                    FULL => most,
                    _ => 1,
                };
                if way == FULL {
                    // As many as it takes, for those who build freely.
                    self.carried = Some(held.of(i32::MAX));
                }
                for slot in slots {
                    put(&mut self.carried, &mut self.slots[slot], each, most);
                }
                if way == FULL {
                    self.carried = None;
                }
            }
            _ => *drag = Drag::default(),
        }
    }
}

/// Where the player's own items are in a screen, by their slots in what they
/// carry.
pub(crate) fn carried_slots() -> impl Iterator<Item = usize> {
    let slots: [Range<usize>; 2] = [crate::items::BAG, crate::items::HANDS];
    slots.into_iter().flatten()
}

#[cfg(test)]
mod tests;
