//! What the blocks of mods hold besides items: energy, fluids, and what their
//! screens show.

use std::collections::BTreeMap;
use std::ops::Range;

use kubers_core::{KrsMod, KrsSlots, KrsStorage, KrsUse};

use crate::catalog::Catalog;
use crate::nbt::{Compound, Tag};
use crate::stack::Stack;

/// A block of a mod that holds something or has a screen.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Machine {
    /// The id of the mod.
    pub(crate) by: String,
    /// The name of the block, without that of the mod.
    pub(crate) id: String,
    pub(crate) about: KrsStorage,
}

impl Machine {
    /// How many slots there are in all.
    pub(crate) fn size(&self) -> u8 {
        let counts = self.about.slots.iter().map(|slots| slots.count);
        counts.fold(0, u8::saturating_add)
    }

    /// Each group of slots, with where it is among all.
    fn groups(&self) -> impl Iterator<Item = (Range<usize>, &KrsSlots)> {
        let mut end = 0;
        self.about.slots.iter().map(move |slots| {
            let first = end;
            end += usize::from(slots.count);
            (first..end, slots)
        })
    }

    /// Where the slots of a name are.
    pub(crate) fn slots(&self, id: &str) -> Option<Range<usize>> {
        let mut groups = self.groups();
        groups.find(|(_, slots)| slots.id == id).map(|(at, _)| at)
    }

    /// What a slot is for.
    pub(crate) fn slot(&self, slot: usize) -> Option<&KrsSlots> {
        let mut groups = self.groups();
        groups
            .find(|(at, _)| at.contains(&slot))
            .map(|(_, slots)| slots)
    }

    /// Whether a player may put something in a slot.
    pub(crate) fn may_place(&self, slot: usize, stack: &Stack, catalog: &Catalog) -> bool {
        self.slot(slot).is_some_and(|slots| {
            slots.usage.lets_players_in() && fits(slots.takes.as_ref(), "item", stack.item, catalog)
        })
    }

    pub(crate) fn tank(&self, id: &str) -> Option<usize> {
        self.about.tanks.iter().position(|tank| tank.id == id)
    }
}

/// Whether something is among what a mod named, or nothing is excluded.
fn fits(takes: Option<&Vec<String>>, registry: &str, number: i32, catalog: &Catalog) -> bool {
    takes.is_none_or(|names| {
        let mut names = names.iter();
        names.any(|name| catalog.is_called(registry, number, name))
    })
}

/// The groups that slots and tanks ask for and the game does not have, each with
/// the name of its mod. `NeoForge` brings more of them, which are not here.
pub(crate) fn unknown_groups(mods: &[KrsMod], catalog: &Catalog) -> Vec<(String, String)> {
    let mut unknown = Vec::new();
    for it in mods {
        let storages = it.blocks.iter().filter_map(|block| block.storage.as_ref());
        for storage in storages {
            let slots = storage.slots.iter().map(|slots| ("item", &slots.takes));
            let tanks = storage.tanks.iter().map(|tank| ("fluid", &tank.takes));
            for (registry, takes) in slots.chain(tanks) {
                for name in takes.iter().flatten() {
                    let told = (it.name.clone(), name.clone());
                    let is_unknown = name
                        .strip_prefix('#')
                        .is_some_and(|group| !catalog.tags.is_there(registry, group));
                    if is_unknown && !unknown.contains(&told) {
                        unknown.push(told);
                    }
                }
            }
        }
    }
    unknown
}

/// What is in a tank.
#[derive(Debug, Clone, Default)]
pub(crate) struct Filling {
    /// The number of the fluid, which is zero when there is none.
    pub(crate) fluid: i32,
    pub(crate) amount: i32,
    /// All that the file says of it.
    written: Compound,
}

impl Filling {
    pub(crate) fn fill(&mut self, fluid: i32, amount: i32) {
        if self.amount == 0 {
            // Not what was written of a fluid that nobody knows.
            *self = Self::default();
        }
        self.fluid = fluid;
        self.amount += amount;
    }

    pub(crate) fn drain(&mut self, amount: i32) {
        self.amount -= amount;
        if self.amount == 0 {
            *self = Self::default();
        }
    }

    /// How much more of a fluid goes in.
    pub(crate) fn room(&self, fluid: i32, holds: i32) -> i32 {
        if self.amount == 0 || self.fluid == fluid {
            (holds - self.amount).max(0)
        } else {
            0
        }
    }
}

/// What a block of a mod holds right now, besides items.
#[derive(Debug, Default)]
pub(crate) struct Works {
    pub(crate) energy: i32,
    pub(crate) tanks: Vec<Filling>,
    /// How full its bars are, in thousandths.
    pub(crate) bars: BTreeMap<String, i32>,
    pub(crate) texts: BTreeMap<String, String>,
}

const ENERGY: &str = "energy";
const TANKS: &str = "tanks";
/// The list in it, by the name that `NeoForge` has for it.
const STACKS: &str = "stacks";
const BARS: &str = "bars";
const TEXTS: &str = "texts";
const FLUID: &str = "fluid";

impl Works {
    pub(crate) fn from_file(file: &Compound, machine: &Machine, catalog: &Catalog) -> Self {
        let within = |name| file.get(name).and_then(Tag::as_compound);
        let stacks = within(TANKS).and_then(|tanks| tanks.get(STACKS)?.as_list());
        let mut stacks = stacks.unwrap_or_default().iter();
        let tanks = machine.about.tanks.iter().map(|_| {
            let written = stacks.next().and_then(Tag::as_compound);
            filling(written.cloned().unwrap_or_default(), catalog)
        });
        let tanks = tanks.collect();
        let bars = within(BARS).into_iter().flat_map(Compound::iter);
        let texts = within(TEXTS).into_iter().flat_map(Compound::iter);
        let energy = file.get(ENERGY).and_then(Tag::as_int).unwrap_or(0);
        Self {
            energy: energy.clamp(0, machine.about.energy.map_or(0, |energy| energy.holds)),
            tanks,
            bars: bars
                .filter_map(|(id, bar)| Some((id.to_owned(), bar.as_int()?)))
                .collect(),
            texts: texts
                .filter_map(|(id, text)| Some((id.to_owned(), text.as_text()?.to_owned())))
                .collect(),
        }
    }

    pub(crate) fn to_file(&self, file: &mut Compound, machine: &Machine, catalog: &Catalog) {
        if machine.about.energy.is_some() {
            file.set(ENERGY, Tag::int(self.energy));
        }
        if !self.tanks.is_empty() {
            let stacks = self.tanks.iter().map(|tank| {
                let mut written = tank.written.clone();
                if let Some(fluid) = catalog.name(FLUID, tank.fluid).filter(|_| tank.amount > 0) {
                    written.set("id", Tag::name(fluid));
                    written.set("amount", Tag::int(tank.amount));
                }
                written
            });
            let mut tanks = Compound::default();
            tanks.set(STACKS, Tag::compounds(stacks.collect()));
            file.set(TANKS, Tag::Compound(tanks));
        }
        let mut bars = Compound::default();
        for (id, bar) in &self.bars {
            bars.set(id, Tag::int(*bar));
        }
        file.set(BARS, Tag::Compound(bars));
        let mut texts = Compound::default();
        for (id, text) in &self.texts {
            texts.set(id, Tag::name(text));
        }
        file.set(TEXTS, Tag::Compound(texts));
    }

    /// Puts in as much energy as fits, and gives how much that was.
    pub(crate) fn charge(&mut self, machine: &Machine, amount: i32) -> i32 {
        let holds = machine.about.energy.map_or(0, |energy| energy.holds);
        let added = amount.min(holds - self.energy).max(0);
        self.energy += added;
        added
    }

    /// The same for what comes from others, who may not bring as much at once.
    pub(crate) fn receive(&mut self, machine: &Machine, amount: i32) -> i32 {
        let takes = machine.about.energy.map_or(0, |energy| energy.takes);
        self.charge(machine, amount.min(takes))
    }

    /// Puts in as much of a fluid as goes in those tanks that `is_open` is true
    /// for, first where there is some of it. Gives how much that was.
    pub(crate) fn pour_in(
        &mut self,
        machine: &Machine,
        (fluid, amount): (i32, i32),
        catalog: &Catalog,
        is_open: impl Fn(KrsUse) -> bool,
    ) -> i32 {
        let mut left = amount.max(0);
        for is_to_be_empty in [false, true] {
            for (tank, about) in self.tanks.iter_mut().zip(&machine.about.tanks) {
                if (tank.amount == 0) == is_to_be_empty
                    && is_open(about.usage)
                    && fits(about.takes.as_ref(), FLUID, fluid, catalog)
                {
                    let added = left.min(tank.room(fluid, about.holds));
                    if added > 0 {
                        tank.fill(fluid, added);
                        left -= added;
                    }
                }
            }
        }
        amount.max(0) - left
    }
}

/// One of an unknown fluid, as when its mod is gone, counts as empty. What is
/// written of it stays until something else goes in.
fn filling(written: Compound, catalog: &Catalog) -> Filling {
    let fluid = written.get("id").and_then(Tag::as_text);
    let fluid = fluid.and_then(|fluid| catalog.known(FLUID, fluid));
    let amount = written.get("amount").and_then(Tag::as_int);
    let (fluid, amount) = match (fluid, amount) {
        (Some(fluid), Some(amount)) if amount > 0 => (fluid, amount),
        _ => (0, 0),
    };
    Filling {
        fluid,
        amount,
        written,
    }
}
