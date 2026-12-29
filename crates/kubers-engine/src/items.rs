//! What a player carries. Everyone builds freely, so what a game says of that is
//! true, and mods add to it and take from it.

use std::collections::BTreeSet;

use crate::bytes::{Malformed, Put, Take};

/// All slots, by the numbers that a game gives them.
const SLOTS: usize = 46;
const WORN: std::ops::Range<usize> = 5..9;
/// Those in the bag, and those that the hand can take.
const BAG: std::ops::Range<usize> = 9..36;
const HANDS: std::ops::Range<usize> = 36..45;
const OTHER_HAND: usize = 45;

/// So many of an item in one slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Stack {
    pub(crate) item: i32,
    pub(crate) count: i32,
    /// What is special about it, such as another name, as games are told it.
    special: Vec<u8>,
}

/// Nothing special.
const PLAIN: [u8; 2] = [0, 0];

impl Stack {
    /// Reads what a game says that is in a slot.
    fn read(packet: &mut Take<'_>) -> Result<Option<Self>, Malformed> {
        let count = packet.var()?;
        if count <= 0 {
            return Ok(None);
        }
        let item = packet.var()?;
        let (new, gone) = (packet.var()?, packet.var()?);
        let mut special = Vec::new();
        special.var(new);
        special.var(gone);
        for _ in 0..new {
            special.var(packet.var()?);
            // A game says how long each is, and is not told so itself.
            let length = usize::try_from(packet.var()?).map_err(|_| Malformed)?;
            special.raw(packet.raw(length)?);
        }
        for _ in 0..gone {
            special.var(packet.var()?);
        }
        Ok(Some(Self {
            item,
            count,
            special,
        }))
    }
}

#[derive(Debug)]
pub(crate) struct Items {
    slots: [Option<Stack>; SLOTS],
    /// Which of the nine is in the hand.
    held: usize,
    /// The slots that the game has not been told of.
    changed: BTreeSet<usize>,
}

impl Default for Items {
    fn default() -> Self {
        Self {
            slots: [const { None }; SLOTS],
            held: 0,
            changed: BTreeSet::new(),
        }
    }
}

impl Items {
    /// Takes in what a game says of a slot.
    pub(crate) fn hear(&mut self, packet: &mut Take<'_>) -> Result<(), Malformed> {
        let slot = usize::try_from(packet.short()?);
        let stack = Stack::read(packet)?;
        // Whatever is thrown away has a slot below zero.
        if let Some(kept) = slot.ok().and_then(|slot| self.slots.get_mut(slot)) {
            *kept = stack;
        }
        Ok(())
    }

    pub(crate) fn hold(&mut self, slot: i16) -> Result<(), Malformed> {
        let slot = usize::try_from(slot).map_err(|_| Malformed)?;
        self.held = Some(slot)
            .filter(|slot| *slot < HANDS.len())
            .ok_or(Malformed)?;
        Ok(())
    }

    fn hand(&self) -> usize {
        HANDS.start + self.held
    }

    pub(crate) fn held(&self) -> Option<&Stack> {
        self.slots[self.hand()].as_ref()
    }

    pub(crate) fn in_other_hand(&self) -> Option<&Stack> {
        self.slots[OTHER_HAND].as_ref()
    }

    /// The items that they have on.
    pub(crate) fn worn(&self) -> impl Iterator<Item = i32> {
        self.slots[WORN].iter().flatten().map(|stack| stack.item)
    }

    pub(crate) fn swap_hands(&mut self) {
        let hand = self.hand();
        self.slots.swap(hand, OTHER_HAND);
        self.changed.extend([hand, OTHER_HAND]);
    }

    /// Lets go of what is in the hand, or of one of them. The game has done so
    /// already.
    pub(crate) fn drop_held(&mut self, all: bool) {
        let slot = &mut self.slots[HANDS.start + self.held];
        match slot {
            Some(stack) if !all && stack.count > 1 => stack.count -= 1,
            _ => *slot = None,
        }
    }

    pub(crate) fn count(&self, item: i32) -> i32 {
        let stacks = self.slots.iter().flatten();
        let counts = stacks.filter(|it| it.item == item).map(|it| it.count);
        counts.fold(0, i32::saturating_add)
    }

    /// Adds all of them, or none when there is no room for all. `most` fit in one
    /// slot.
    pub(crate) fn give(&mut self, item: i32, count: i32, most: i32) -> bool {
        let is_same = |stack: &Stack| stack.item == item && stack.special == PLAIN;
        let mut slots: Vec<usize> = HANDS.chain(BAG).collect();
        // First where there are some already.
        slots.sort_by_key(|&slot| self.slots[slot].is_none());
        let mut left = count;
        let mut new = Vec::new();
        for slot in slots {
            let there = match &self.slots[slot] {
                Some(stack) if is_same(stack) => stack.count,
                None => 0,
                Some(_) => continue,
            };
            let more = left.min(most - there);
            if more > 0 {
                new.push((slot, there + more));
                left -= more;
            }
        }
        if left > 0 {
            return false;
        }
        for (slot, count) in new {
            self.slots[slot] = Some(Stack {
                item,
                count,
                special: PLAIN.to_vec(),
            });
            self.changed.insert(slot);
        }
        true
    }

    /// Takes all of them, or none when there are not that many.
    pub(crate) fn take(&mut self, item: i32, count: i32) -> bool {
        if self.count(item) < count {
            return false;
        }
        let mut left = count.max(0);
        for (number, slot) in self.slots.iter_mut().enumerate() {
            let Some(stack) = slot.as_mut().filter(|it| it.item == item) else {
                continue;
            };
            let taken = left.min(stack.count);
            if taken > 0 {
                stack.count -= taken;
                left -= taken;
                if stack.count == 0 {
                    *slot = None;
                }
                self.changed.insert(number);
            }
        }
        true
    }

    /// The slots that the game has yet to be told of, each with what to tell of
    /// what is in it.
    pub(crate) fn news(&mut self) -> Vec<(i16, Vec<u8>)> {
        let changed = std::mem::take(&mut self.changed);
        let told = changed.into_iter().filter_map(|slot| {
            let mut told = Vec::new();
            match &self.slots[slot] {
                None => told.var(0),
                Some(stack) => {
                    told.var(stack.count);
                    told.var(stack.item);
                    told.raw(&stack.special);
                }
            }
            Some((i16::try_from(slot).ok()?, told))
        });
        told.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_are_given_and_taken_whole_or_not_at_all() {
        let mut items = Items::default();
        assert!(items.give(7, 100, 64));
        assert_eq!(items.held().map(|stack| stack.count), Some(64));
        assert!(items.give(7, 10, 64));
        let news = items.news();
        assert_eq!(news, [(36, vec![64, 7, 0, 0]), (37, vec![46, 7, 0, 0])]);
        assert!(!items.take(7, 111));
        assert!(items.take(7, 100));
        assert_eq!(items.count(7), 10);
        assert_eq!(items.news(), [(36, vec![0]), (37, vec![10, 7, 0, 0])]);
        assert!(!items.give(8, 36 * 64, 64));
        assert_eq!(items.count(8), 0);
        assert!(items.give(8, 35 * 64, 64));
    }

    #[test]
    fn what_is_special_about_an_item_stays() {
        let mut items = Items::default();
        // Three of 9, with 5 being two bytes, and without 6.
        let said = [0, 36, 3, 9, 1, 1, 5, 2, 0xaa, 0xbb, 6];
        items.hear(&mut Take(&said)).unwrap();
        assert!(items.take(9, 1));
        let told = vec![2, 9, 1, 1, 5, 0xaa, 0xbb, 6];
        assert_eq!(items.news(), [(36, told)]);
        // None are put to them.
        assert!(items.give(9, 1, 64));
        assert_eq!(items.held().map(|stack| stack.count), Some(2));
    }

    #[test]
    fn lies_are_refused() {
        let mut items = Items::default();
        let said = [0, 36, 3, 9, 0xff, 0xff, 0xff, 0xff, 7, 0];
        assert_eq!(items.hear(&mut Take(&said)), Err(Malformed));
        assert_eq!(items.hold(9), Err(Malformed));
        assert_eq!(items.hold(-1), Err(Malformed));
    }
}
