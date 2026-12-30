//! The world: its columns, and who sees each of them.
//!
//! Every column has a lock of its own, so that players in different places
//! never wait for each other.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::bytes::{Place, Put};
use crate::catalog::Catalog;
use crate::chunk::{Chunk, Facts, State};
use crate::flow::Flows;
use crate::frame::{Frames, frame, packet};
use crate::holder::Chest;
use crate::nbt::Compound;
use crate::outbox::Outbox;
use crate::power::Givers;
use crate::region::RegionAt;
use crate::store::{Kept, Store, StoreError};
use crate::waits::{Wait, Waiter};

/// How many parts the list of columns is in. Only those who look for a column
/// in the same one at the very same time wait.
const SHARDS: usize = 64;

/// Which column, in steps of 16 blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct ColumnAt {
    pub(crate) x: i32,
    pub(crate) z: i32,
}

impl ColumnAt {
    pub(crate) fn of(place: Place) -> Self {
        Self {
            x: place.x >> 4,
            z: place.z >> 4,
        }
    }
}

#[derive(Debug)]
struct Column {
    /// Nothing until somebody needs it.
    chunk: Option<Chunk>,
    /// Whether what is on disk could not be read. It must not be written over.
    is_sealed: bool,
    /// What waits, each with the tick that it waits for.
    waits: Vec<(Place, Waiter, u64)>,
    /// The blocks that hold items, as far as they have ever been opened.
    chests: BTreeMap<Place, Arc<Chest>>,
    /// How often it was changed, and how often it had been when it was saved.
    changes: u64,
    saved: u64,
    /// The packet about it, until something changes.
    told: Option<Frames>,
    /// Those whose games have it, by the number of the player.
    viewers: Vec<(i32, Outbox)>,
}

impl Column {
    fn is_needed(&self) -> bool {
        // What somebody has open must not be read anew by the next one.
        let is_open = |chest: &Arc<Chest>| Arc::strong_count(chest) > 1;
        !self.viewers.is_empty() || self.changes != self.saved || self.chests.values().any(is_open)
    }

    /// Whether what is on disk is not what is here. The time that is left for
    /// what waits is always another.
    fn is_unsaved(&self) -> bool {
        self.changes != self.saved || !self.waits.is_empty()
    }
}

type Shard = Mutex<HashMap<ColumnAt, Arc<Mutex<Column>>>>;

/// All columns that somebody sees or has changed.
#[derive(Debug)]
pub(crate) struct World {
    shards: Vec<Shard>,
    /// What a column is like that nobody has changed.
    untouched: Chunk,
    store: Store,
    catalog: Arc<Catalog>,
    /// By which number the game draws each form of a block, if not like most.
    drawn: Vec<Option<i32>>,
    note: fn(&str),
    /// Whether the owner was told of a column that cannot be read.
    has_noted: AtomicBool,
    /// The columns in which something waits.
    waiting: Mutex<BTreeSet<ColumnAt>>,
    /// Where blocks are that give energy to others.
    pub(crate) givers: Givers,
    /// Where fluids may have to flow.
    pub(crate) flows: Flows,
    /// The ticks that the world has gone through.
    now: AtomicU64,
    /// Held while saving, for an older state must not come after a newer one.
    saving: Mutex<()>,
    biome: i32,
    chunk_packet: i32,
    block_packet: i32,
}

/// A panic in one player's task must not take the world from the others.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl World {
    pub(crate) fn new(
        untouched: Chunk,
        store: Store,
        biome: i32,
        catalog: &Arc<Catalog>,
        note: fn(&str),
    ) -> Result<Self, StoreError> {
        let numbers = &catalog.numbers;
        let number_of = |name: &Option<_>| catalog.known("block_entity_type", (*name)?);
        Ok(Self {
            now: AtomicU64::new(store.level.time()?),
            waiting: Mutex::default(),
            givers: Givers::default(),
            flows: Flows::default(),
            shards: (0..SHARDS).map(|_| Shard::default()).collect(),
            untouched,
            store,
            drawn: catalog.states.drawn().iter().map(number_of).collect(),
            catalog: Arc::clone(catalog),
            note,
            has_noted: AtomicBool::new(false),
            saving: Mutex::new(()),
            biome,
            chunk_packet: numbers.play_to.level_chunk_with_light,
            block_packet: numbers.play_to.block_update,
        })
    }

    fn shard(&self, at: ColumnAt) -> &Shard {
        // Neighbours end up in different ones.
        let number = (at.x & 7) << 3 | at.z & 7;
        &self.shards[usize::try_from(number).unwrap_or_default()]
    }

    fn column(&self, at: ColumnAt) -> Arc<Mutex<Column>> {
        let mut shard = lock(self.shard(at));
        let column = shard.entry(at).or_insert_with(|| {
            Arc::new(Mutex::new(Column {
                chunk: None,
                is_sealed: false,
                waits: Vec::new(),
                chests: BTreeMap::new(),
                changes: 0,
                saved: 0,
                told: None,
                viewers: Vec::new(),
            }))
        });
        Arc::clone(column)
    }

    /// The blocks of a column, which are read from the disk the first time.
    /// Only those who need this very column wait for that.
    fn chunk<'a>(&self, at: ColumnAt, column: &'a mut Column) -> &'a mut Chunk {
        let (is_sealed, waits) = (&mut column.is_sealed, &mut column.waits);
        let chests = &mut column.chests;
        column.chunk.get_or_insert_with(|| {
            // The other players of this thread go on in another one.
            match tokio::task::block_in_place(|| self.store.read(at)) {
                Ok(None) => self.untouched.clone(),
                Ok(Some(kept)) => {
                    if !kept.waits.is_empty() {
                        lock(&self.waiting).insert(at);
                    }
                    waits.extend(kept.waits.into_iter().map(|wait| {
                        let ticks = u64::try_from(wait.ticks).unwrap_or_default();
                        (wait.place, wait.what, self.now() + ticks)
                    }));
                    for (place, held) in kept.held {
                        let state = kept.chunk.get(place.x, place.y, place.z);
                        let holder = state.and_then(|state| self.catalog.states.holder(state));
                        if let Some(holder) = holder {
                            self.givers.note(place, holder);
                            let holder = Arc::clone(holder);
                            let chest = Chest::from_file(place, holder, held, &self.catalog);
                            chests.insert(place, Arc::new(chest));
                        }
                    }
                    kept.chunk
                }
                Err(error) => {
                    *is_sealed = true;
                    if !self.has_noted.swap(true, Ordering::Relaxed) {
                        (self.note)(&format!(
                            "part of the world cannot be read, and there may be more: {error}. It \
                             is shown empty, is kept as it is, and nobody can build in it. It is \
                             around x {} and z {}",
                            at.x * 16 + 8,
                            at.z * 16 + 8,
                        ));
                    }
                    self.untouched.clone()
                }
            }
        })
    }

    /// Tells a player of a column, and from then on of what changes in it.
    pub(crate) fn show(&self, at: ColumnAt, player: i32, outbox: &Outbox) {
        let column = self.column(at);
        let mut column = lock(&column);
        let told = if let Some(told) = &column.told {
            Arc::clone(told)
        } else {
            let mut packet = packet(self.chunk_packet);
            packet.int(at.x);
            packet.int(at.z);
            let facts = Facts {
                liquids: self.catalog.states.liquids(),
                lights: self.catalog.states.lights(),
                drawn: &self.drawn,
                biome: self.biome,
            };
            self.chunk(at, &mut column).write(&mut packet, facts);
            let told = frame(&packet);
            column.told = Some(Arc::clone(&told));
            told
        };
        // Sent before the lock is let go, so that no change overtakes it.
        outbox.send(told);
        column.viewers.push((player, outbox.clone()));
    }

    /// Stops telling a player of a column.
    pub(crate) fn hide(&self, at: ColumnAt, player: i32) {
        let mut shard = lock(self.shard(at));
        let Some(column) = shard.get(&at) else {
            return;
        };
        let mut locked = lock(column);
        locked.viewers.retain(|(viewer, _)| *viewer != player);
        // With what waits, it goes with the next saving.
        let is_needed = locked.is_needed() || locked.is_unsaved();
        drop(locked);
        // One that somebody is just getting hold of is in their hands too.
        if !is_needed && Arc::strong_count(column) == 1 {
            shard.remove(&at);
        }
    }

    /// The block at a place, or nothing above and below the world.
    pub(crate) fn get(&self, place: Place) -> Option<State> {
        let at = ColumnAt::of(place);
        let column = self.column(at);
        let mut column = lock(&column);
        self.chunk(at, &mut column).get(place.x, place.y, place.z)
    }

    /// The block at a place that somebody sees. All else stands still, and is out
    /// of reach for mods.
    pub(crate) fn get_seen(&self, place: Place) -> Option<State> {
        let at = ColumnAt::of(place);
        let column = Arc::clone(lock(self.shard(at)).get(&at)?);
        let mut column = lock(&column);
        if column.viewers.is_empty() {
            return None;
        }
        self.chunk(at, &mut column).get(place.x, place.y, place.z)
    }

    pub(crate) fn is_seen(&self, at: ColumnAt) -> bool {
        let column = lock(self.shard(at)).get(&at).map(Arc::clone);
        column.is_some_and(|column| !lock(&column).viewers.is_empty())
    }

    /// The lowest free place above all blocks, where `place` is.
    pub(crate) fn top(&self, place: Place) -> i32 {
        let at = ColumnAt::of(place);
        let column = self.column(at);
        self.chunk(at, &mut lock(&column)).top(place.x, place.z)
    }

    /// How many ticks the world has gone through.
    pub(crate) fn now(&self) -> u64 {
        self.now.load(Ordering::Relaxed)
    }

    /// Goes on by a tick.
    pub(crate) fn tick(&self) -> u64 {
        self.now.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// Where the sun and the moon are, in ticks of a day and by its moon. A new
    /// world begins at noon.
    pub(crate) fn time_of_day(&self) -> i32 {
        /// After so many days the moon is the same.
        const MOONS: u64 = 24_000 * 8;
        const NOON: u64 = 6000;
        i32::try_from((self.now() + NOON) % MOONS).unwrap_or_default()
    }

    /// Has a block or a fluid wait. One that waits already goes on doing so, as in
    /// the game.
    pub(crate) fn wait(&self, place: Place, what: Waiter, ticks: u64) {
        let at = ColumnAt::of(place);
        let column = self.column(at);
        let mut column = lock(&column);
        self.chunk(at, &mut column);
        let mut waits = column.waits.iter();
        let is_waiting = waits.any(|(there, waiting, _)| *there == place && *waiting == what);
        if !is_waiting && !column.is_sealed {
            let until = self.now() + ticks;
            column.waits.push((place, what, until));
            column.changes += 1;
            lock(&self.waiting).insert(at);
        }
    }

    /// What has waited long enough. Where nobody is, time stands still.
    pub(crate) fn due(&self) -> Vec<(Place, Waiter)> {
        let mut due = Vec::new();
        let waiting = lock(&self.waiting).clone();
        for at in waiting {
            let column = lock(self.shard(at)).get(&at).map(Arc::clone);
            let mut column = column.as_ref().map(|column| lock(column));
            if let Some(column) = &mut column {
                if column.viewers.is_empty() {
                    continue;
                }
                let now = self.now();
                let done = column.waits.extract_if(.., |(.., until)| *until <= now);
                let before = due.len();
                due.extend(done.map(|(place, what, _)| (place, what)));
                if due.len() > before {
                    column.changes += 1;
                }
            }
            // While the column is held, so that nothing is put in meanwhile.
            if column.is_none_or(|column| column.waits.is_empty()) {
                lock(&self.waiting).remove(&at);
            }
        }
        due
    }

    /// Changes a block if `change` gives another for the one that is there, and
    /// tells all who see it. Nobody else gets in between, and neither while `then`
    /// gets the old one and the new one, and what the old one held if it is gone.
    pub(crate) fn change(
        &self,
        place: Place,
        change: impl FnOnce(State) -> Option<State>,
        then: impl FnOnce(State, State, Option<Arc<Chest>>),
    ) -> bool {
        let at = ColumnAt::of(place);
        let column = self.column(at);
        let mut column = lock(&column);
        let column = &mut *column;
        let old = self.chunk(at, column).get(place.x, place.y, place.z);
        if column.is_sealed {
            return false;
        }
        let new = old.and_then(|old| Some((old, change(old)?)));
        let Some((old, new)) = new.filter(|(old, new)| old != new) else {
            return false;
        };
        let chunk = self.chunk(at, column);
        chunk.set(place.x, place.y, place.z, new);
        column.changes += 1;
        column.told = None;
        let told = self.tell_block(place, new);
        for (_, viewer) in &column.viewers {
            viewer.send(Arc::clone(&told));
        }
        let states = &self.catalog.states;
        let is_other = states.block(old) != states.block(new);
        let chest = is_other.then(|| column.chests.remove(&place)).flatten();
        if let Some(holder) = states.holder(new) {
            self.givers.note(place, holder);
        }
        self.flows.note(place);
        then(old, new, chest);
        true
    }

    /// What the block at a place holds, if it is there to hold items.
    pub(crate) fn chest(&self, place: Place) -> Option<Arc<Chest>> {
        let at = ColumnAt::of(place);
        let column = self.column(at);
        let mut column = lock(&column);
        let state = self.chunk(at, &mut column).get(place.x, place.y, place.z)?;
        let holder = self.catalog.states.holder(state)?;
        let new = || {
            let nothing = Compound::default();
            let holder = Arc::clone(holder);
            Arc::new(Chest::from_file(place, holder, nothing, &self.catalog))
        };
        Some(Arc::clone(column.chests.entry(place).or_insert_with(new)))
    }

    /// Whether a column has been read, and is still kept.
    pub(crate) fn is_loaded(&self, at: ColumnAt) -> bool {
        lock(self.shard(at)).contains_key(&at)
    }

    /// Takes in that what a block holds is another now.
    pub(crate) fn note_change(&self, place: Place) {
        lock(&self.column(ColumnAt::of(place))).changes += 1;
    }

    /// The packet that says which block is somewhere.
    pub(crate) fn tell_block(&self, place: Place, state: State) -> Frames {
        let mut packet = packet(self.block_packet);
        packet.place(place);
        packet.var(state.into());
        frame(&packet)
    }

    /// Where somebody stands who appears in the world.
    pub(crate) fn spawn(&self) -> Place {
        let (x, z) = self.store.spawn;
        let at = ColumnAt::of(Place { x, y: 0, z });
        let column = self.column(at);
        let y = self.chunk(at, &mut lock(&column)).top(x, z);
        Place { x, y, z }
    }

    /// Writes all that changed to the disk, and lets go of what nobody sees.
    /// What cannot be written stays, to be tried again.
    pub(crate) fn save(&self) -> Result<(), StoreError> {
        let _guard = lock(&self.saving);
        let mut unsaved: BTreeMap<RegionAt, Vec<_>> = BTreeMap::new();
        for shard in &self.shards {
            let columns: Vec<_> = lock(shard)
                .iter()
                .map(|(at, column)| (*at, Arc::clone(column)))
                .collect();
            for (at, column) in columns {
                let locked = lock(&column);
                if let Some(chunk) = &locked.chunk
                    && locked.is_unsaved()
                {
                    let region = unsaved.entry(RegionAt::of(at)).or_default();
                    let waits = locked.waits.iter().map(|(place, what, until)| Wait {
                        place: *place,
                        what: what.clone(),
                        ticks: i32::try_from(until.saturating_sub(self.now())).unwrap_or(i32::MAX),
                    });
                    let held = locked.chests.iter();
                    let held = held.map(|(place, it)| (*place, it.to_file(&self.catalog)));
                    let kept = Kept {
                        chunk: chunk.clone(),
                        waits: waits.collect(),
                        held: held.collect(),
                    };
                    region.push(((at, kept), locked.changes));
                }
            }
        }
        let mut failed = None;
        for (region, columns) in unsaved {
            let (chunks, changes): (Vec<_>, Vec<_>) = columns.into_iter().unzip();
            match self.store.write(region, &chunks) {
                Ok(()) => {
                    for ((at, _), changes) in chunks.into_iter().zip(changes) {
                        lock(&self.column(at)).saved = changes;
                    }
                }
                Err(error) => failed = Some(StoreError::Save(error)),
            }
        }
        if let Err(error) = self.store.level.write_time(self.now()) {
            failed = Some(StoreError::Save(error));
        }
        for shard in &self.shards {
            lock(shard)
                .retain(|_, column| Arc::strong_count(column) > 1 || lock(column).is_needed());
        }
        failed.map_or(Ok(()), Err)
    }

    /// How many columns are being kept.
    pub(crate) fn count(&self) -> usize {
        self.shards.iter().map(|shard| lock(shard).len()).sum()
    }
}
