//! What blocks hold and their screens show, for kubers' own engine.

use kubers_core::{KrsEnergy, KrsScreen, KrsSlots, KrsStorage, KrsUse};

use super::{Shown, SlotKind, Slots, all};
use crate::data::ingredient;
use crate::manifest::{Block, Manifest};

impl From<SlotKind> for KrsUse {
    fn from(kind: SlotKind) -> Self {
        match kind {
            SlotKind::Storage => Self::Storage,
            SlotKind::Input => Self::Input,
            SlotKind::Output => Self::Output,
            SlotKind::Private => Self::Private,
        }
    }
}

/// As much as the game can count.
pub(crate) fn number(number: u32) -> i32 {
    i32::try_from(number).unwrap_or(i32::MAX)
}

impl Slots {
    fn plain(&self, manifest: &Manifest, id: &str) -> KrsSlots {
        let takes = self.takes.as_ref().map(|takes| {
            let names = takes.iter();
            let names = names.filter_map(|name| ingredient(manifest, name).ok());
            names.collect()
        });
        KrsSlots {
            id: id.to_owned(),
            // No more than 162, which was checked.
            count: u8::try_from(self.count()).unwrap_or(u8::MAX),
            usage: self.kind.into(),
            takes,
        }
    }
}

impl Shown<'_> {
    fn plain(self) -> KrsScreen {
        let screen = self.screen;
        KrsScreen {
            id: self.id.to_owned(),
            shows_inventory: self.has_inventory(),
            bars: screen.bars.keys().cloned().collect(),
            buttons: screen.buttons.keys().cloned().collect(),
            texts: screen.texts.keys().cloned().collect(),
        }
    }
}

/// What a block holds and shows, or nothing when it is only a block.
pub(crate) fn storage(manifest: &Manifest, id: &str, block: &Block) -> Option<KrsStorage> {
    let slots = block.slots.iter();
    let tanks = block.tanks.iter();
    let storage = KrsStorage {
        slots: slots.map(|(id, it)| it.plain(manifest, id)).collect(),
        tanks: tanks.map(|(id, it)| it.plain(manifest, id)).collect(),
        energy: block.energy.as_ref().map(|energy| KrsEnergy {
            holds: number(energy.holds),
            takes: number(energy.takes.unwrap_or(energy.holds)),
            gives: number(energy.gives),
        }),
        screen: all(manifest).find(|shown| shown.id == id).map(Shown::plain),
    };
    (storage != KrsStorage::default()).then_some(storage)
}

/// The screens that belong to no block.
pub(crate) fn screens(manifest: &Manifest) -> Vec<KrsScreen> {
    let own = all(manifest).filter(|shown| manifest.screens.contains_key(shown.id));
    own.map(Shown::plain).collect()
}
