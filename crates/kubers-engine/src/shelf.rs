//! Lists of items in the game's files, each with the number of its slot. What
//! nobody knows, as when a mod is gone, stays there and comes back with the mod.

use crate::catalog::Catalog;
use crate::nbt::{Compound, Tag};
use crate::stack::Stack;

/// Unknown items whose place was taken.
const ASIDE: &str = "kubers:aside";

/// Something in a list.
struct Listed<'a> {
    /// Its slot, unless that is taken.
    slot: Option<u8>,
    /// Nothing for what is not known.
    stack: Option<Stack>,
    written: &'a Compound,
}

fn listed<'a>(
    file: &'a Compound,
    list: &str,
    has: impl Fn(u8) -> bool,
    catalog: &Catalog,
) -> Vec<Listed<'a>> {
    let mut taken = Vec::new();
    let mut all = Vec::new();
    for list in [list, ASIDE] {
        let list = file.get(list).and_then(Tag::as_list).unwrap_or_default();
        for written in list.iter().filter_map(Tag::as_compound) {
            let slot = written.get("Slot").and_then(Tag::as_int);
            let slot = slot.and_then(|slot| u8::try_from(slot).ok());
            let slot = slot.filter(|slot| has(*slot) && !taken.contains(slot));
            taken.extend(slot);
            all.push(Listed {
                slot,
                stack: Stack::from_file(written, catalog),
                written,
            });
        }
    }
    all
}

/// The items in a list, by their slots, each with all that is written of it.
/// `has` tells which slots there are.
pub(crate) fn read<'a>(
    file: &'a Compound,
    list: &str,
    has: impl Fn(u8) -> bool,
    catalog: &Catalog,
) -> Vec<(u8, Stack, &'a Compound)> {
    let listed = listed(file, list, has, catalog).into_iter();
    listed
        .filter_map(|it| Some((it.slot?, it.stack?, it.written)))
        .collect()
}

/// Puts items in a list, in the place of those that [`read`] gave.
pub(crate) fn write(
    file: &mut Compound,
    list: &str,
    has: impl Fn(u8) -> bool,
    items: Vec<(u8, Compound)>,
    catalog: &Catalog,
) {
    let taken: Vec<_> = items.iter().map(|(slot, _)| *slot).collect();
    let mut all: Vec<_> = items
        .into_iter()
        .map(|(slot, mut item)| {
            item.set("Slot", Tag::byte(slot));
            item
        })
        .collect();
    let mut aside = Vec::new();
    for it in listed(file, list, has, catalog) {
        match it.slot {
            // It was given out, and is where it was put since.
            Some(_) if it.stack.is_some() => {}
            Some(slot) if !taken.contains(&slot) => {
                all.push(it.written.clone());
            }
            _ => aside.push(it.written.clone()),
        }
    }
    file.set(list, Tag::compounds(all));
    if aside.is_empty() {
        file.remove(ASIDE);
    } else {
        file.set(ASIDE, Tag::compounds(aside));
    }
}
