//! What a player carries. Everyone builds freely, so what a game says of that is
//! true, and mods add to it and take from it.

use std::collections::BTreeSet;

use crate::bytes::{Malformed, Take};
use crate::stack::Stack;

/// All slots, by the numbers that a game gives them.
pub(crate) const SLOTS: usize = 46;
const WORN: std::ops::Range<usize> = 5..9;
/// Those in the bag, and those that the hand can take.
pub(crate) const BAG: std::ops::Range<usize> = 9..36;
pub(crate) const HANDS: std::ops::Range<usize> = 36..45;
pub(crate) const OTHER_HAND: usize = 45;
/// As many stacks as the game gives at once.
pub(crate) const MOST_STACKS: i32 = 100;

#[derive(Debug, Clone)]
pub(crate) struct Items {
    slots: [Option<Stack>; SLOTS],
    /// Which of the nine is in the hand.
    held: usize,
    /// The slots that the game has not been told of.
    changed: BTreeSet<usize>,
    /// What hangs on the mouse while a screen is open.
    pub(crate) carried: Option<Stack>,
}

impl Default for Items {
    fn default() -> Self {
        Self {
            slots: [const { None }; SLOTS],
            held: 0,
            changed: BTreeSet::new(),
            carried: None,
        }
    }
}

impl Items {
    /// Takes in what a game says of a slot, and gives what it throws away. `check`
    /// makes sure that there is such an item.
    pub(crate) fn hear(
        &mut self,
        packet: &mut Take<'_>,
        check: impl FnOnce(Stack) -> Option<Stack>,
    ) -> Result<Option<Stack>, Malformed> {
        let slot = usize::try_from(packet.short()?);
        let stack = Stack::read(packet)?.and_then(check);
        // Whatever is thrown away has a slot below zero.
        let Ok(slot) = slot else {
            return Ok(stack);
        };
        self.note(slot, stack);
        Ok(None)
    }

    pub(crate) fn get(&self, slot: usize) -> Option<&Stack> {
        self.slots.get(slot)?.as_ref()
    }

    /// Takes in that something is in a slot which the game knows of by itself.
    pub(crate) fn note(&mut self, slot: usize, stack: Option<Stack>) {
        if let Some(kept) = self.slots.get_mut(slot) {
            *kept = stack;
        }
    }

    /// Puts what hangs on the mouse to the rest, and gives what there is no room
    /// for. `most` tells how many of an item fit in one slot.
    pub(crate) fn put_away(&mut self, most: impl Fn(i32) -> i32) -> Option<Stack> {
        let stack = self.carried.take()?;
        let left = self.give_some(&stack, most(stack.item));
        (left > 0).then(|| stack.of(left))
    }

    /// Puts something in a slot, whatever was there.
    pub(crate) fn set(&mut self, slot: usize, stack: Option<Stack>) {
        if let Some(kept) = self.slots.get_mut(slot) {
            *kept = stack;
            self.changed.insert(slot);
        }
    }

    /// Which of the nine is in the hand.
    pub(crate) fn holds(&self) -> usize {
        self.held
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
    pub(crate) fn drop_held(&mut self, all: bool) -> Option<Stack> {
        let slot = &mut self.slots[HANDS.start + self.held];
        match slot {
            Some(stack) if !all && stack.count > 1 => {
                stack.count -= 1;
                Some(stack.of(1))
            }
            _ => slot.take(),
        }
    }

    pub(crate) fn count(&self, item: i32) -> i32 {
        self.count_all(|it| it == item)
    }

    /// How many there are of all items that `is_it` is for.
    pub(crate) fn count_all(&self, is_it: impl Fn(i32) -> bool) -> i32 {
        let stacks = self.slots.iter().flatten();
        let counts = stacks.filter(|it| is_it(it.item)).map(|it| it.count);
        counts.fold(0, i32::saturating_add)
    }

    /// Adds all of them, or none when there is no room for all. `most` fit in one
    /// slot.
    pub(crate) fn give(&mut self, stack: &Stack, most: i32) -> bool {
        let (new, left) = self.spread(stack, most);
        if left == 0 {
            self.put(stack, new);
        }
        left == 0
    }

    /// Adds as many as there is room for, and gives how many are left.
    pub(crate) fn give_some(&mut self, stack: &Stack, most: i32) -> i32 {
        let (new, left) = self.spread(stack, most);
        self.put(stack, new);
        left
    }

    /// Which slots would take them, each with how many it has then, and how many
    /// are left.
    fn spread(&self, stack: &Stack, most: i32) -> (Vec<(usize, i32)>, i32) {
        let mut slots: Vec<usize> = HANDS.chain(BAG).collect();
        // First where there are some already.
        slots.sort_by_key(|&slot| self.slots[slot].is_none());
        let mut left = stack.count;
        let mut new = Vec::new();
        for slot in slots {
            let there = match &self.slots[slot] {
                Some(there) if there.is_like(stack) => there.count,
                None => 0,
                Some(_) => continue,
            };
            let more = left.min(most - there);
            if more > 0 {
                new.push((slot, there + more));
                left -= more;
            }
        }
        (new, left)
    }

    fn put(&mut self, stack: &Stack, new: Vec<(usize, i32)>) {
        for (slot, count) in new {
            self.set(slot, Some(stack.of(count)));
        }
    }

    /// Takes all of them, or none when there are not that many.
    pub(crate) fn take(&mut self, item: i32, count: i32) -> bool {
        let is_enough = self.count(item) >= count;
        if is_enough {
            self.take_some(|it| it == item, count);
        }
        is_enough
    }

    /// Takes as many as there are of all items that `is_it` is for, up to `most`,
    /// and gives how many that were.
    pub(crate) fn take_some(&mut self, is_it: impl Fn(i32) -> bool, most: i32) -> i32 {
        let most = most.max(0);
        let mut left = most;
        for (number, slot) in self.slots.iter_mut().enumerate() {
            let Some(stack) = slot.as_mut().filter(|it| is_it(it.item)) else {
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
        most - left
    }

    /// The slots that the game has yet to be told of, each with what is in it.
    pub(crate) fn news(&mut self) -> Vec<(i16, Option<Stack>)> {
        let changed = std::mem::take(&mut self.changed);
        let told = changed
            .into_iter()
            .filter_map(|slot| Some((i16::try_from(slot).ok()?, self.slots[slot].clone())));
        told.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stack::put_stack;

    fn told(items: &mut Items) -> Vec<(i16, i32)> {
        let news = items.news().into_iter();
        let count = |stack: Option<Stack>| stack.map_or(0, |stack| stack.count);
        news.map(|(slot, stack)| (slot, count(stack))).collect()
    }

    #[test]
    fn items_are_given_and_taken_whole_or_not_at_all() {
        let mut items = Items::default();
        assert!(items.give(&Stack::plain(7, 100), 64));
        assert_eq!(items.held().map(|stack| stack.count), Some(64));
        assert!(items.give(&Stack::plain(7, 10), 64));
        assert_eq!(told(&mut items), [(36, 64), (37, 46)]);
        assert!(!items.take(7, 111));
        assert!(items.take(7, 100));
        assert_eq!(items.count(7), 10);
        assert_eq!(told(&mut items), [(36, 0), (37, 10)]);
        assert!(!items.give(&Stack::plain(8, 36 * 64), 64));
        assert_eq!(items.count(8), 0);
        assert!(items.give(&Stack::plain(8, 35 * 64), 64));
    }

    #[test]
    fn what_is_special_about_an_item_stays() {
        let mut items = Items::default();
        // Three of 9, with 5 being two bytes, and without 6.
        let said = [0, 36, 3, 9, 1, 1, 5, 2, 0xaa, 0xbb, 6];
        assert_eq!(items.hear(&mut Take(&said), Some), Ok(None));
        assert!(items.take(9, 1));
        let mut packet = Vec::new();
        put_stack(&mut packet, items.held());
        assert_eq!(packet, [2, 9, 1, 1, 5, 0xaa, 0xbb, 6]);
        // None are put to them.
        assert!(items.give(&Stack::plain(9, 1), 64));
        assert_eq!(items.held().map(|stack| stack.count), Some(2));
    }

    #[test]
    fn what_is_thrown_away_is_given_back() {
        let mut items = Items::default();
        assert!(items.give(&Stack::plain(7, 3), 64));
        assert_eq!(items.drop_held(false), Some(Stack::plain(7, 1)));
        assert_eq!(items.drop_held(true), Some(Stack::plain(7, 2)));
        assert_eq!(items.drop_held(true), None);
        let said = [0xff, 0xff, 5, 7, 0, 0];
        assert_eq!(
            items.hear(&mut Take(&said), Some),
            Ok(Some(Stack::plain(7, 5)))
        );
    }

    #[test]
    fn lies_are_refused() {
        let mut items = Items::default();
        let said = [0, 36, 3, 9, 0xff, 0xff, 0xff, 0xff, 7, 0];
        assert_eq!(items.hear(&mut Take(&said), Some), Err(Malformed));
        assert_eq!(items.hold(9), Err(Malformed));
        assert_eq!(items.hold(-1), Err(Malformed));
    }
}
