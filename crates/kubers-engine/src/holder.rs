//! Blocks that hold items, such as chests and the machines of mods, and what is in
//! each of them.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::bytes::Place;
use crate::catalog::{Catalog, with_origin};
use crate::machine::{Machine, Works};
use crate::nbt::{Compound, Tag};
use crate::shelf;
use crate::stack::Stack;

/// A kind of block that holds items, or is a machine of a mod.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Holder {
    /// What the game calls what is in it. Its own names go without `minecraft:`.
    pub(crate) name: &'static str,
    pub(crate) slots: u8,
    pub(crate) kind: Kind,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// One of the game's own.
    Plain {
        /// The screen that shows it.
        screen: &'static str,
        /// What the game calls its title.
        title: &'static str,
        /// The sounds that it makes, if any.
        sounds: Option<[&'static str; 2]>,
    },
    Machine(Machine),
}

/// What the game calls what is in the blocks of mods made for kubers.
pub(crate) const STORAGE: &str = "kubers_krs:storage";

impl Holder {
    /// The block of a mod.
    pub(crate) fn machine(machine: Machine) -> Self {
        Self {
            name: STORAGE,
            slots: machine.size(),
            kind: Kind::Machine(machine),
        }
    }

    pub(crate) fn as_machine(&self) -> Option<&Machine> {
        match &self.kind {
            Kind::Machine(machine) => Some(machine),
            Kind::Plain { .. } => None,
        }
    }

    /// How much energy it gives to all around it in a tick.
    pub(crate) fn gives(&self) -> i32 {
        let energy = self.as_machine().and_then(|machine| machine.about.energy);
        energy.map_or(0, |energy| energy.gives)
    }

    pub(crate) fn sounds(&self) -> Option<[&'static str; 2]> {
        match self.kind {
            Kind::Plain { sounds, .. } => sounds,
            Kind::Machine(_) => None,
        }
    }
}

/// What a kind of block holds, by the name that the game's report has for it.
pub(crate) fn holder_of(kind: &str) -> Option<Holder> {
    const WOODEN: [&str; 2] = ["block.chest.open", "block.chest.close"];
    const COPPER: [&str; 2] = ["block.copper_chest.open", "block.copper_chest.close"];
    const BARREL: [&str; 2] = ["block.barrel.open", "block.barrel.close"];
    let (name, slots, screen, title, sounds) = match kind {
        "chest" => ("chest", 27, "generic_9x3", "container.chest", Some(WOODEN)),
        "trapped_chest" => (
            "trapped_chest",
            27,
            "generic_9x3",
            "container.chest",
            Some(WOODEN),
        ),
        "copper_chest" | "weathering_copper_chest" => {
            ("chest", 27, "generic_9x3", "container.chest", Some(COPPER))
        }
        "barrel" => (
            "barrel",
            27,
            "generic_9x3",
            "container.barrel",
            Some(BARREL),
        ),
        "dispenser" => ("dispenser", 9, "generic_3x3", "container.dispenser", None),
        "dropper" => ("dropper", 9, "generic_3x3", "container.dropper", None),
        "hopper" => ("hopper", 5, "hopper", "container.hopper", None),
        _ => return None,
    };
    let kind = Kind::Plain {
        screen,
        title,
        sounds,
    };
    Some(Holder { name, slots, kind })
}

/// What the game calls that by which it draws a kind of block. Games draw such
/// blocks only if they are told of them apart from the others.
pub(crate) fn drawn_as(kind: &str) -> Option<&'static str> {
    if let Some(holder) = holder_of(kind) {
        return Some(holder.name);
    }
    Some(match kind {
        "banner" | "wall_banner" => "banner",
        "bed" => "bed",
        "bell" => "bell",
        "ceiling_hanging_sign" | "wall_hanging_sign" => "hanging_sign",
        "conduit" => "conduit",
        "copper_golem_statue" | "weathering_copper_golem_statue" => "copper_golem_statue",
        "decorated_pot" => "decorated_pot",
        "enchantment_table" => "enchanting_table",
        "end_gateway" => "end_gateway",
        "end_portal" => "end_portal",
        "ender_chest" => "ender_chest",
        "piglinwallskull" | "player_head" | "player_wall_head" | "skull" | "wall_skull"
        | "wither_skull" | "wither_wall_skull" => "skull",
        "shulker_box" => "shulker_box",
        "standing_sign" | "wall_sign" => "sign",
        _ => return None,
    })
}

/// What lies in one slot.
#[derive(Debug)]
struct Lodged {
    stack: Stack,
    /// Whose game told of it. That one gets it as it is, and all others only what
    /// is checked.
    by: Option<u128>,
    /// It as others get it.
    checked: Stack,
}

impl Lodged {
    fn new(stack: Stack, by: Option<u128>, catalog: &Catalog) -> Self {
        Self {
            checked: stack.for_others(catalog),
            stack,
            by,
        }
    }

    fn seen_by(&self, who: Option<u128>) -> &Stack {
        if self.by.is_some() && self.by == who {
            &self.stack
        } else {
            &self.checked
        }
    }

    /// What is left of it when somebody makes something else of what they see.
    fn turned_to(self, new: Stack, who: Option<u128>, catalog: &Catalog) -> Self {
        if !new.is_like(self.seen_by(who)) {
            return Self::new(new, who, catalog);
        }
        Self {
            stack: self.stack.of(new.count),
            checked: self.checked.of(new.count),
            by: self.by,
        }
    }
}

#[derive(Debug)]
struct Inside {
    slots: Vec<Option<Lodged>>,
    works: Works,
    /// All that the file says of it.
    written: Compound,
    is_gone: bool,
    viewers: u8,
}

/// What is in one block. Whoever has several at once takes them in the order of
/// their places, or two could wait for each other.
#[derive(Debug)]
pub(crate) struct Chest {
    pub(crate) place: Place,
    pub(crate) holder: Arc<Holder>,
    inside: Mutex<Inside>,
}

const ITEMS: &str = "Items";
/// Whose an item was, among what the file says of it.
const BY: &str = "kubers:by";

impl Chest {
    pub(crate) fn from_file(
        place: Place,
        holder: Arc<Holder>,
        written: Compound,
        catalog: &Catalog,
    ) -> Self {
        let mut slots: Vec<_> = (0..holder.slots).map(|_| None).collect();
        let has = |slot| slot < holder.slots;
        for (slot, stack, item) in shelf::read(&written, ITEMS, has, catalog) {
            let by = item.get(BY).and_then(Tag::as_uuid);
            slots[usize::from(slot)] = Some(Lodged::new(stack, by, catalog));
        }
        let machine = holder.as_machine();
        let works = machine.map(|machine| Works::from_file(&written, machine, catalog));
        let works = works.unwrap_or_default();
        Self {
            place,
            holder,
            inside: Mutex::new(Inside {
                slots,
                works,
                written,
                is_gone: false,
                viewers: 0,
            }),
        }
    }

    fn inside(&self) -> MutexGuard<'_, Inside> {
        self.inside.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn to_file(&self, catalog: &Catalog) -> Compound {
        let inside = self.inside();
        let mut file = inside.written.clone();
        file.set("id", Tag::name(&with_origin(self.holder.name)));
        let Place { x, y, z } = self.place;
        for (name, value) in [("x", x), ("y", y), ("z", z)] {
            file.set(name, Tag::int(value));
        }
        let mut items = Vec::new();
        for (slot, lodged) in (0..).zip(&inside.slots) {
            if let Some(Lodged { stack, by, .. }) = lodged {
                let mut item = stack.to_file(catalog);
                if let Some(by) = by {
                    item.set(BY, Tag::uuid(*by));
                }
                items.push((slot, item));
            }
        }
        let has = |slot| slot < self.holder.slots;
        shelf::write(&mut file, ITEMS, has, items, catalog);
        if let Some(machine) = self.holder.as_machine() {
            inside.works.to_file(&mut file, machine, catalog);
        }
        file
    }

    /// Whether the game has yet to work out what is in it, or it has a lock. The
    /// engine knows neither, and leaves it closed.
    pub(crate) fn is_sealed(&self) -> bool {
        let inside = self.inside();
        ["LootTable", "lock"]
            .iter()
            .any(|name| inside.written.get(name).is_some())
    }

    /// What somebody has called it.
    pub(crate) fn name(&self) -> Option<Tag> {
        self.inside().written.get("CustomName").cloned()
    }

    /// The block is gone. Gives all that was in it, each with whose it was.
    pub(crate) fn end(&self) -> Vec<(Stack, Option<u128>)> {
        let mut inside = self.inside();
        inside.is_gone = true;
        let slots = inside.slots.iter_mut().filter_map(Option::take);
        slots.map(|lodged| (lodged.stack, lodged.by)).collect()
    }

    /// Does something with what it holds besides items. Nothing happens to a block
    /// that is gone.
    pub(crate) fn with_works<T>(&self, does: impl FnOnce(&mut Works) -> T) -> Option<T> {
        let mut inside = self.inside();
        (!inside.is_gone).then(|| does(&mut inside.works))
    }

    /// The same with those of two blocks, while nobody else can.
    pub(crate) fn with_both<T>(
        &self,
        other: &Self,
        does: impl FnOnce(&mut Works, &mut Works) -> T,
    ) -> Option<T> {
        let (mut own, mut theirs);
        if self.place < other.place {
            own = self.inside();
            theirs = other.inside();
        } else {
            theirs = other.inside();
            own = self.inside();
        }
        let is_there = !own.is_gone && !theirs.is_gone;
        is_there.then(|| does(&mut own.works, &mut theirs.works))
    }

    /// Somebody opens it or closes it. Gives how many look into it now.
    pub(crate) fn look(&self, opens: bool) -> u8 {
        let mut inside = self.inside();
        inside.viewers = if opens {
            inside.viewers.saturating_add(1)
        } else {
            inside.viewers.saturating_sub(1)
        };
        inside.viewers
    }
}

/// Does something with all slots of one or two blocks, as somebody sees them and
/// while nobody else can. Gives whether anything in them is another now. Nothing
/// happens to blocks that are gone.
pub(crate) fn with_slots<T>(
    chests: &[Arc<Chest>],
    who: Option<u128>,
    catalog: &Catalog,
    does: impl FnOnce(&mut Vec<Option<Stack>>) -> T,
) -> Option<(T, bool)> {
    let mut order: Vec<_> = (0..chests.len()).collect();
    order.sort_unstable_by_key(|&at| chests[at].place);
    let mut locked: Vec<_> = order.iter().map(|&at| (at, chests[at].inside())).collect();
    if locked.iter().any(|(_, inside)| inside.is_gone) {
        return None;
    }
    locked.sort_unstable_by_key(|(at, _)| *at);
    let lodged = locked.iter().flat_map(|(_, inside)| &inside.slots);
    let seen = lodged.map(|it| it.as_ref().map(|it| it.seen_by(who).clone()));
    let before: Vec<_> = seen.collect();
    let mut slots = before.clone();
    let done = does(&mut slots);
    let has_changed = slots != before;
    let lodged = locked.iter_mut().flat_map(|(_, inside)| &mut inside.slots);
    for ((lodged, new), old) in lodged.zip(slots).zip(before) {
        if new != old {
            *lodged = new.map(|new| match lodged.take() {
                Some(there) => there.turned_to(new, who, catalog),
                None => Lodged::new(new, who, catalog),
            });
        }
    }
    Some((done, has_changed))
}
