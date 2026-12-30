use super::*;

const LEFT: u8 = 0;
const RIGHT: u8 = 1;

/// A chest with 27 slots and a player with nothing.
fn menu(filled: &[(usize, i32, i32)]) -> Menu {
    let mut slots = vec![None; BAG + BAG + HANDS];
    for &(slot, item, count) in filled {
        slots[slot] = Some(Stack::plain(item, count));
    }
    Menu {
        slots,
        own: BAG,
        carried: None,
        other_hand: None,
    }
}

const RULES: Rules<'_> = Rules {
    most: &|_| 64,
    may_place: None,
};

fn click(menu: &mut Menu, slot: i16, button: u8, kind: i32) -> Option<Stack> {
    let click = Click { slot, button, kind };
    menu.click(click, &mut Drag::default(), RULES)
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
        menu.click(Click { slot, button, kind }, &mut drag, RULES);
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
fn slots_of_mods_take_only_what_is_meant_for_them() {
    // The first is only for 7, and the second only gives.
    let rules = Rules {
        may_place: Some(&|slot, stack| slot > 1 || slot == 0 && stack.item == 7),
        ..RULES
    };
    let mut menu = menu(&[(1, 7, 10), (30, 8, 5), (40, 7, 5), (54, 8, 1)]);
    let click = |menu: &mut Menu, slot, button, kind| {
        menu.click(Click { slot, button, kind }, &mut Drag::default(), rules)
    };
    // Handed over: past what does not take it, one slot after another.
    click(&mut menu, 40, LEFT, 1);
    click(&mut menu, 30, LEFT, 1);
    assert_eq!(there(&menu), [(0, 7, 5), (1, 7, 10), (2, 8, 5), (54, 8, 1)]);
    // By its key.
    click(&mut menu, 0, 0, 2);
    click(&mut menu, 1, 0, 2);
    assert_eq!(there(&menu), [(0, 7, 5), (1, 7, 10), (2, 8, 5), (54, 8, 1)]);
    // By hand: what only gives does so all at once.
    menu.carried = Some(Stack::plain(7, 60));
    click(&mut menu, 1, LEFT, 0);
    assert_eq!(menu.carried, Some(Stack::plain(7, 60)));
    menu.carried = Some(Stack::plain(7, 50));
    click(&mut menu, 1, RIGHT, 0);
    assert_eq!(menu.carried, Some(Stack::plain(7, 60)));
    click(&mut menu, 1, LEFT, 0);
    assert_eq!(menu.carried, Some(Stack::plain(7, 60)));
    assert_eq!(there(&menu), [(0, 7, 5), (2, 8, 5), (54, 8, 1)]);
}

#[test]
fn nothing_comes_from_nowhere_whatever_a_game_says() {
    nothing_is_made(RULES);
    let may_place = |slot: usize, stack: &Stack| !slot.is_multiple_of(3) && stack.item == 7;
    nothing_is_made(Rules {
        may_place: Some(&may_place),
        ..RULES
    });
}

fn nothing_is_made(rules: Rules<'_>) {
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
        let thrown = menu.click(Click { slot, button, kind }, &mut drag, rules);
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
