//! What is in the world and is no block, by the columns that it is in. It comes
//! from the disk when somebody sees its column, and goes there once in a while.
//!
//! It is looked after in one place, once a tick. Whoever adds something just puts
//! it down for the next tick, and so never waits.

use std::collections::{BTreeMap, HashMap};
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::catalog::Catalog;
use crate::entities::{Entities, Page};
use crate::moment::Ids;
use crate::nbt::Compound;
use crate::region::RegionAt;
use crate::world::{ColumnAt, World};

/// Something that is kept in the game's files for creatures and things.
pub(crate) trait Thing: Sized {
    /// Reads one, which games are to know by `id`, or nothing if it is something
    /// else.
    fn from_file(file: &Compound, catalog: &Catalog, id: i32) -> Option<Self>;

    fn to_file(&self, catalog: &Catalog) -> Compound;

    fn id(&self) -> i32;

    fn column(&self) -> ColumnAt;

    /// Whether it is still there the next time.
    fn lasts(&self) -> bool;
}

/// What there is in one column.
#[derive(Debug)]
pub(crate) struct Pile<T> {
    pub(crate) things: Vec<T>,
    pub(crate) changes: u64,
    saved: u64,
    /// Whether what the disk has of it is here.
    is_read: bool,
    /// Whether that made no sense. It must not be written over.
    is_sealed: bool,
}

impl<T> Default for Pile<T> {
    fn default() -> Self {
        Self {
            things: Vec::new(),
            changes: 0,
            saved: 0,
            is_read: false,
            is_sealed: false,
        }
    }
}

impl<T> Pile<T> {
    fn is_unsaved(&self) -> bool {
        !self.is_sealed && (self.changes != self.saved || !self.is_read && !self.things.is_empty())
    }
}

pub(crate) type Piles<T> = HashMap<ColumnAt, Pile<T>>;

/// All things of one kind.
#[derive(Debug)]
pub(crate) struct Kept<T> {
    /// What came since the piles were last looked at.
    fresh: Mutex<Vec<T>>,
    piles: Mutex<Piles<T>>,
    /// Held while a column comes from the disk or goes there. Taken before
    /// `piles`.
    files: Arc<Mutex<Entities>>,
    pub(crate) ids: Arc<Ids>,
    /// What the owner calls them.
    what: &'static str,
    note: fn(&str),
    has_noted: AtomicBool,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl<T: Thing> Kept<T> {
    pub(crate) fn new(
        what: &'static str,
        files: Arc<Mutex<Entities>>,
        ids: Arc<Ids>,
        note: fn(&str),
    ) -> Self {
        Self {
            fresh: Mutex::default(),
            piles: Mutex::default(),
            files,
            ids,
            what,
            note,
            has_noted: AtomicBool::new(false),
        }
    }

    pub(crate) fn put(&self, thing: T) {
        lock(&self.fresh).push(thing);
    }

    /// All that there is, with what came meanwhile.
    pub(crate) fn piles(&self) -> MutexGuard<'_, Piles<T>> {
        let mut piles = lock(&self.piles);
        for thing in std::mem::take(&mut *lock(&self.fresh)) {
            add(&mut piles, thing);
        }
        piles
    }

    /// Gets from the disk what is in a column that somebody sees now.
    pub(crate) fn open(&self, at: ColumnAt, catalog: &Catalog) {
        let is_read = || lock(&self.piles).get(&at).is_some_and(|pile| pile.is_read);
        if is_read() {
            return;
        }
        tokio::task::block_in_place(|| {
            let files = lock(&self.files);
            // Somebody else may have come first.
            if is_read() {
                return;
            }
            let read = files.read(at);
            let mut piles = lock(&self.piles);
            let pile = piles.entry(at).or_default();
            pile.is_read = true;
            match read {
                Ok(things) => {
                    let things = things.iter();
                    let things = things.filter_map(|it| T::from_file(it, catalog, self.ids.next()));
                    pile.things.extend(things);
                }
                Err(error) => {
                    pile.is_sealed = true;
                    if !self.has_noted.swap(true, Ordering::Relaxed) {
                        (self.note)(&format!(
                            "{} around x {} and z {} cannot be read, and there may be more: \
                             {error}. All of it is kept as it is, and what comes there is not \
                             kept",
                            self.what,
                            at.x * 16 + 8,
                            at.z * 16 + 8,
                        ));
                    }
                }
            }
        });
    }

    /// Writes all that there is to the disk, and lets go of what nobody sees.
    /// What cannot be written stays, to be tried again.
    pub(crate) fn save(&self, world: &World, catalog: &Catalog) -> io::Result<()> {
        let files = lock(&self.files);
        let mut unsaved: BTreeMap<RegionAt, (Vec<Page>, Vec<_>)> = BTreeMap::new();
        for (at, pile) in self.piles().iter() {
            // They are older each time, even if nothing else happens.
            if pile.is_sealed || !pile.is_unsaved() && pile.things.is_empty() {
                continue;
            }
            let lasting = pile.things.iter().filter(|it| it.lasts());
            let page = Page {
                at: *at,
                things: lasting.map(|it| it.to_file(catalog)).collect(),
                is_all: pile.is_read,
            };
            let ids: Vec<_> = pile.things.iter().map(Thing::id).collect();
            let (pages, written) = unsaved.entry(RegionAt::of(*at)).or_default();
            pages.push(page);
            written.push((pile.changes, ids));
        }
        let mut failed = None;
        for (region, (pages, written)) in unsaved {
            let is_known = |it: &Compound| T::from_file(it, catalog, 0).is_some();
            if let Err(error) = files.write(region, &pages, is_known) {
                failed = Some(error);
                continue;
            }
            let mut piles = lock(&self.piles);
            for (page, (changes, ids)) in pages.iter().zip(written) {
                let Some(pile) = piles.get_mut(&page.at) else {
                    continue;
                };
                pile.saved = changes;
                if !page.is_all {
                    // They come back with the others of the column.
                    pile.things.retain(|it| !ids.contains(&it.id()));
                }
            }
        }
        lock(&self.piles).retain(|at, pile| pile.is_unsaved() || world.is_seen(*at));
        failed.map_or(Ok(()), Err)
    }
}

fn add<T: Thing>(piles: &mut Piles<T>, thing: T) {
    let pile = piles.entry(thing.column()).or_default();
    pile.things.push(thing);
    pile.changes += 1;
}

/// Brings what went to another column to the others there.
pub(crate) fn sort<T: Thing>(piles: &mut Piles<T>) {
    let mut elsewhere = Vec::new();
    for (at, pile) in &mut *piles {
        let before = elsewhere.len();
        elsewhere.extend(pile.things.extract_if(.., |it| it.column() != *at));
        if elsewhere.len() > before {
            pile.changes += 1;
        }
    }
    for thing in elsewhere {
        add(piles, thing);
    }
}
