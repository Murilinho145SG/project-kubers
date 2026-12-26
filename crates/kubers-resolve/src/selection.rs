//! Which mods load: one per identifier, the newest, whether it is a jar of
//! its own or bundled inside another.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};

use kubers_core::{Environment, Mod, ModId, ModRef, Warning};
use kubers_version::Scheme;

/// The mods that load, findable by every identifier they answer to.
#[derive(Debug)]
pub(crate) struct Selection {
    mods: Vec<Mod>,
    by_id: HashMap<ModId, usize>,
}

impl Selection {
    /// Picks the mods that load, and tells of the copies players left behind.
    pub(crate) fn new(mods: Vec<Mod>, environment: &Environment) -> (Self, Vec<Warning>) {
        let mut copies: BTreeMap<ModId, Vec<Mod>> = BTreeMap::new();
        for each in mods {
            if each.side.is_none_or(|side| side == environment.side) {
                copies.entry(each.id.clone()).or_default().push(each);
            }
        }

        let mut warnings = Vec::new();
        let scheme = environment.loader.scheme();
        let mods: Vec<_> = copies
            .into_values()
            .filter_map(|copies| {
                let (used, others) = take_newest(copies, scheme)?;
                // Mods bundling the same library is how things should be;
                // only copies the player put there are worth a word.
                let ignored: Vec<_> = others
                    .into_iter()
                    .filter(|other| !other.source.bundled && other.source.file != used.source.file)
                    .map(|other| other.source.file)
                    .collect();
                if !used.source.bundled && !ignored.is_empty() {
                    warnings.push(Warning::Duplicate {
                        used: reference(&used),
                        ignored,
                    });
                }
                Some(used)
            })
            .collect();

        let mut by_id: HashMap<_, _> = mods
            .iter()
            .enumerate()
            .map(|(index, each)| (each.id.clone(), index))
            .collect();
        for (index, each) in mods.iter().enumerate() {
            for id in &each.provides {
                by_id.entry(id.clone()).or_insert(index);
            }
        }
        (Self { mods, by_id }, warnings)
    }

    pub(crate) fn mods(&self) -> &[Mod] {
        &self.mods
    }

    pub(crate) fn find(&self, id: &ModId) -> Option<usize> {
        self.by_id.get(id).copied()
    }

    pub(crate) fn reference(&self, index: usize) -> ModRef {
        reference(&self.mods[index])
    }
}

fn take_newest(mut copies: Vec<Mod>, scheme: Scheme) -> Option<(Mod, Vec<Mod>)> {
    let mut newest = 0;
    for index in 1..copies.len() {
        let order = scheme.compare(&copies[index].version, &copies[newest].version);
        if order == Some(Ordering::Greater) {
            newest = index;
        }
    }
    (!copies.is_empty()).then(|| (copies.remove(newest), copies))
}

fn reference(each: &Mod) -> ModRef {
    ModRef {
        id: each.id.clone(),
        name: each.name.clone(),
        version: each.version.clone(),
        source: each.source.clone(),
    }
}
