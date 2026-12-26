//! Which mods load: one per identifier, the newest, whether it is a jar of
//! its own or bundled inside another.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};

use kubers_core::{Environment, Loader, Mod, ModId, ModRef, Source, Warning};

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
        for copies in copies.values_mut() {
            // The installed loader's own copy of a mod needs no adapting.
            if copies.iter().any(|each| each.loader == environment.loader) {
                copies.retain(|each| each.loader == environment.loader);
            }
        }
        drop_strays(&mut copies);
        let mods: Vec<_> = copies
            .into_values()
            .filter_map(|copies| {
                let (used, others) = take_newest(copies)?;
                // Mods bundling the same library is how things should be;
                // only copies the player put there are worth a word.
                let ignored: Vec<_> = others
                    .into_iter()
                    .filter(|other| {
                        !other.source.is_bundled() && other.source.file != used.source.file
                    })
                    .map(|other| other.source.file)
                    .collect();
                if !used.source.is_bundled() && !ignored.is_empty() {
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

    pub(crate) fn into_mods(self) -> Vec<Mod> {
        self.mods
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

/// Drops the Fabric mods whose jar came inside one that does not load, as
/// Fabric does. Dropping one may let an older copy load, and so on.
fn drop_strays(copies: &mut BTreeMap<ModId, Vec<Mod>>) {
    loop {
        let loaded: HashSet<_> = copies
            .values()
            .filter_map(|copies| newest(copies).map(|index| copies[index].source.clone()))
            .collect();
        let is_stray = |each: &Mod| {
            each.loader == Loader::Fabric
                && around(&each.source).is_some_and(|it| !loaded.contains(&it))
        };
        // Those closest to the folder come first, for they settle the rest.
        let Some(depth) = copies
            .values()
            .flatten()
            .filter(|each| is_stray(each))
            .map(|each| each.source.inside.len())
            .min()
        else {
            return;
        };
        for copies in copies.values_mut() {
            copies.retain(|each| each.source.inside.len() != depth || !is_stray(each));
        }
    }
}

/// The jar that a bundled one came in.
fn around(source: &Source) -> Option<Source> {
    let (_, inside) = source.inside.split_last()?;
    Some(Source {
        file: source.file.clone(),
        inside: inside.to_vec(),
    })
}

fn newest(copies: &[Mod]) -> Option<usize> {
    let scheme = copies.first()?.loader.scheme();
    (0..copies.len()).reduce(|newest, index| {
        let order = scheme.compare(&copies[index].version, &copies[newest].version);
        if order == Some(Ordering::Greater) {
            index
        } else {
            newest
        }
    })
}

fn take_newest(mut copies: Vec<Mod>) -> Option<(Mod, Vec<Mod>)> {
    let newest = newest(&copies)?;
    Some((copies.remove(newest), copies))
}

fn reference(each: &Mod) -> ModRef {
    ModRef {
        id: each.id.clone(),
        name: each.name.clone(),
        version: each.version.clone(),
        source: each.source.clone(),
    }
}
