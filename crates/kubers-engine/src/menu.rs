//! What clicks do in the screen of a block that holds items, by the game's own
//! rules. A game does the same by itself at once, and is only told where the two
//! differ.

use std::ops::Range;

use crate::stack::Stack;

/// The slots of the player's bag in a screen, and of the nine for the hand.
const BAG: usize = 27;
const HANDS: usize = 9;
/// All that a player has in a screen.
pub(crate) const CARRIED: usize = BAG + HANDS;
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

/// All slots of a screen.
#[derive(Debug)]
pub(crate) struct Menu {
    /// Those of the block, then the player's bag and what the hand can take.
    pub(crate) slots: Vec<Option<Stack>>,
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
    fn own(&self) -> usize {
        self.slots.len() - CARRIED
    }

    /// Does what a click does, and gives what is thrown away by it. `most` tells
    /// how many of an item fit in one slot.
    pub(crate) fn click(
        &mut self,
        click: Click,
        drag: &mut Drag,
        most: impl Fn(i32) -> i32,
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
            self.drag(slot, button, drag, most);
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
            PICKS => self.pick(slot, is_left, most),
            MOVES => self.hand_over(slot, most),
            SWAPS => self.swap(slot, button),
            CLONES if self.carried.is_none() => {
                let there = self.slots[slot].as_ref();
                self.carried = there.map(|stack| stack.of(most(stack.item)));
            }
            THROWS if self.carried.is_none() => {
                let count = if is_left { 1 } else { i32::MAX };
                return take(&mut self.slots[slot], count);
            }
            GATHERS => self.gather(slot, is_left, most),
            _ => {}
        }
        None
    }

    fn pick(&mut self, slot: usize, is_left: bool, most: impl Fn(i32) -> i32) {
        let (there, carried) = (&mut self.slots[slot], &mut self.carried);
        match (&*there, &*carried) {
            (Some(stack), None) => {
                let half = (stack.count + 1) / 2;
                let count = if is_left { stack.count } else { half };
                *carried = take(there, count);
            }
            (Some(stack), Some(held)) if !stack.is_like(held) => std::mem::swap(there, carried),
            (_, Some(held)) => {
                let most = most(held.item);
                put(carried, there, if is_left { most } else { 1 }, most);
            }
            (None, None) => {}
        }
    }

    /// Moves what is in a slot from the block to the player, or the other way.
    fn hand_over(&mut self, slot: usize, most: impl Fn(i32) -> i32) {
        let own = self.own();
        let mut moved = self.slots[slot].take();
        let most = moved.as_ref().map_or(0, |stack| most(stack.item));
        if slot < own {
            // The hand comes first, from its end.
            let theirs = (own..self.slots.len()).rev();
            fill(&mut self.slots, &theirs, &mut moved, most);
        } else {
            fill(&mut self.slots, &(0..own), &mut moved, most);
        }
        self.slots[slot] = moved;
    }

    /// Changes places with one of the nine, or with the other hand.
    fn swap(&mut self, slot: usize, key: u8) {
        const OTHER_HAND: u8 = 40;
        let key_slot = usize::from(key);
        if key == OTHER_HAND {
            std::mem::swap(&mut self.slots[slot], &mut self.other_hand);
        } else if key_slot < HANDS {
            let hand = self.own() + BAG + key_slot;
            self.slots.swap(slot, hand);
        }
    }

    /// Takes all of what hangs on the mouse to it, as far as it fits.
    fn gather(&mut self, slot: usize, is_left: bool, most: impl Fn(i32) -> i32) {
        let Some(mut held) = self.carried.take() else {
            return;
        };
        if self.slots[slot].is_none() {
            let most = most(held.item);
            let mut order: Vec<_> = (0..self.slots.len()).collect();
            if !is_left {
                order.reverse();
            }
            // Full ones only when there are no others.
            for takes_full in [false, true] {
                for &at in &order {
                    let there = &mut self.slots[at];
                    let is_fine =
                        |stack: &Stack| stack.is_like(&held) && (takes_full || stack.count < most);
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

    fn drag(&mut self, slot: i16, button: u8, drag: &mut Drag, most: impl Fn(i32) -> i32) {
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
                let fits = there.is_none_or(|there| there.is_like(&held));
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
                        self.pick(slot, way == EVENLY, most);
                    }
                    return;
                }
                let most = most(held.item);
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
mod tests {
    use super::*;

    const LEFT: u8 = 0;
    const RIGHT: u8 = 1;

    /// A chest with 27 slots and a player with nothing.
    fn menu(filled: &[(usize, i32, i32)]) -> Menu {
        let mut slots = vec![None; BAG + CARRIED];
        for &(slot, item, count) in filled {
            slots[slot] = Some(Stack::plain(item, count));
        }
        Menu {
            slots,
            carried: None,
            other_hand: None,
        }
    }

    fn click(menu: &mut Menu, slot: i16, button: u8, kind: i32) -> Option<Stack> {
        let click = Click { slot, button, kind };
        menu.click(click, &mut Drag::default(), |_| 64)
    }

    fn there(menu: &Menu) -> Vec<(usize, i32, i32)> {
        let slots = menu.slots.iter().enumerate();
        let there = slots.filter_map(|(at, it)| it.as_ref().map(|it| (at, it.item, it.count)));
        there.collect()
    }

    #[test]
    fn stacks_are_picked_up_and_put_down() {
        let mut menu = menu(&[(0, 7, 9), (1, 8, 1)]);
        click(&mut menu, 0, RIGHT, 0);
        assert_eq!(menu.carried, Some(Stack::plain(7, 5)));
        click(&mut menu, 2, RIGHT, 0);
        click(&mut menu, 0, LEFT, 0);
        assert_eq!(there(&menu), [(0, 7, 8), (1, 8, 1), (2, 7, 1)]);
        assert_eq!(menu.carried, None);
        click(&mut menu, 0, LEFT, 0);
        click(&mut menu, 1, LEFT, 0);
        assert_eq!(there(&menu), [(1, 7, 8), (2, 7, 1)]);
        assert_eq!(click(&mut menu, OUTSIDE, LEFT, 0), Some(Stack::plain(8, 1)));
        assert_eq!(click(&mut menu, 1, LEFT, 4), Some(Stack::plain(7, 1)));
        assert_eq!(menu.carried, None);
    }

    #[test]
    fn stacks_go_over_to_the_other_side() {
        let mut menu = menu(&[(3, 7, 60), (30, 7, 10), (40, 8, 1)]);
        // To those of its kind first, and the rest to the end of the hand.
        click(&mut menu, 3, LEFT, 1);
        assert_eq!(there(&menu), [(30, 7, 64), (40, 8, 1), (62, 7, 6)]);
        click(&mut menu, 30, LEFT, 1);
        click(&mut menu, 62, LEFT, 1);
        assert_eq!(there(&menu), [(0, 7, 64), (1, 7, 6), (40, 8, 1)]);
        // Nowhere to go: it stays.
        for slot in &mut menu.slots[..BAG] {
            *slot = Some(Stack::plain(9, 64));
        }
        click(&mut menu, 40, LEFT, 1);
        assert_eq!(menu.slots[40], Some(Stack::plain(8, 1)));
    }

    #[test]
    fn keys_change_places() {
        let mut menu = menu(&[(3, 7, 60), (54, 8, 1)]);
        click(&mut menu, 3, 0, 2);
        assert_eq!(there(&menu), [(3, 8, 1), (54, 7, 60)]);
        click(&mut menu, 3, 40, 2);
        assert_eq!(menu.other_hand, Some(Stack::plain(8, 1)));
        click(&mut menu, 3, 200, 2);
        assert_eq!(there(&menu), [(54, 7, 60)]);
    }

    #[test]
    fn a_double_click_gathers_them() {
        let mut menu = menu(&[(0, 7, 64), (1, 7, 10), (2, 8, 5), (35, 7, 20)]);
        menu.carried = Some(Stack::plain(7, 1));
        click(&mut menu, 5, LEFT, 6);
        assert_eq!(menu.carried, Some(Stack::plain(7, 64)));
        assert_eq!(there(&menu), [(0, 7, 31), (2, 8, 5)]);
    }

    #[test]
    fn dragging_spreads_them() {
        let mut menu = menu(&[(1, 7, 1), (2, 8, 1)]);
        menu.carried = Some(Stack::plain(7, 11));
        let mut drag = Drag::default();
        let mut go = |slot, button| {
            let kind = 5;
            menu.click(Click { slot, button, kind }, &mut drag, |_| 64);
        };
        go(OUTSIDE, 0);
        for slot in [0, 1, 2, 3, 3, 900] {
            go(slot, 1);
        }
        go(OUTSIDE, 2);
        // Another kind of item is passed over.
        assert_eq!(there(&menu), [(0, 7, 3), (1, 7, 4), (2, 8, 1), (3, 7, 3)]);
        assert_eq!(menu.carried, Some(Stack::plain(7, 2)));
    }

    #[test]
    fn nothing_comes_from_nowhere_whatever_a_game_says() {
        let mut menu = menu(&[(0, 7, 64), (5, 7, 3), (9, 8, 40), (60, 7, 33)]);
        let count = |menu: &Menu| {
            let slots = menu.slots.iter().chain([&menu.carried, &menu.other_hand]);
            slots.flatten().map(|it| it.count).sum::<i32>()
        };
        let mut chance = crate::chance::Chance::new();
        let mut any = |many: u64| i16::try_from(chance.number() % many).unwrap();
        let mut drag = Drag::default();
        let mut wanted = count(&menu);
        for _ in 0..20_000 {
            // Making more is for those who build freely, and left out here.
            let kind = [0, 1, 2, 4, 5, 6, 7][usize::try_from(any(7)).unwrap()];
            let button = u8::try_from(any(if kind == 5 { 8 } else { 42 })).unwrap();
            let slot = if any(9) == 0 { OUTSIDE } else { any(70) - 2 };
            let thrown = menu.click(Click { slot, button, kind }, &mut drag, |_| 64);
            wanted -= thrown.map_or(0, |it| it.count);
            assert_eq!(count(&menu), wanted, "{kind} {button} {slot}");
            assert!(
                menu.slots
                    .iter()
                    .flatten()
                    .all(|it| (1..=64).contains(&it.count))
            );
        }
    }
}
