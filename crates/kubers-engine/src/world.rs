//! The world: its columns, and who sees each of them.
//!
//! Every column has a lock of its own, so that players in different places
//! never wait for each other.

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::bytes::{Place, Put};
use crate::catalog::Catalog;
use crate::chunk::{Chunk, Facts, State};
use crate::frame::{Frames, frame, packet};
use crate::outbox::Outbox;
use crate::region::RegionAt;
use crate::states::States;
use crate::store::{Store, StoreError};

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
        !self.viewers.is_empty() || self.changes != self.saved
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
    states: Arc<States>,
    note: fn(&str),
    /// Whether the owner was told of a column that cannot be read.
    has_noted: AtomicBool,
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
        catalog: &Catalog,
        note: fn(&str),
    ) -> Self {
        let numbers = &catalog.numbers;
        Self {
            shards: (0..SHARDS).map(|_| Shard::default()).collect(),
            untouched,
            store,
            states: Arc::clone(&catalog.states),
            note,
            has_noted: AtomicBool::new(false),
            saving: Mutex::new(()),
            biome,
            chunk_packet: numbers.play_to.level_chunk_with_light,
            block_packet: numbers.play_to.block_update,
        }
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
        let is_sealed = &mut column.is_sealed;
        column.chunk.get_or_insert_with(|| {
            // The other players of this thread go on in another one.
            match tokio::task::block_in_place(|| self.store.read(at)) {
                Ok(chunk) => chunk.unwrap_or_else(|| self.untouched.clone()),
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
                fluids: self.states.fluids(),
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
        let is_needed = locked.is_needed();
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

    /// Changes a block if `change` gives another for the one that is there, and
    /// tells all who see it. Nobody else gets in between.
    pub(crate) fn change(&self, place: Place, change: impl FnOnce(State) -> Option<State>) -> bool {
        let at = ColumnAt::of(place);
        let column = self.column(at);
        let mut column = lock(&column);
        let column = &mut *column;
        let old = self.chunk(at, column).get(place.x, place.y, place.z);
        if column.is_sealed {
            return false;
        }
        let Some(new) = old.and_then(change).filter(|new| Some(*new) != old) else {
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
        true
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
                    && locked.changes != locked.saved
                {
                    let region = unsaved.entry(RegionAt::of(at)).or_default();
                    region.push(((at, chunk.clone()), locked.changes));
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
