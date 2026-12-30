//! Lets players in and keeps the time.

use std::io;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use tokio::net::{TcpListener, TcpStream};
use tokio::runtime::Runtime;
use tokio::sync::{Semaphore, watch};
use tokio::time::{MissedTickBehavior, interval, sleep, timeout};

use crate::bytes::{Place, Put};
use crate::catalog::Catalog;
use crate::chunk::{Chunk, State};
use crate::entities::Entities;
use crate::frame::{Frames, Incoming, frame, packet};
use crate::ground::Ground;
use crate::items::Items;
use crate::kept::Kept;
use crate::machine::unknown_groups;
use crate::mobs::Mobs;
use crate::mods::{Mods, Waiting};
use crate::moment::{Ids, Moment};
use crate::outbox::{Outbox, deliver};
use crate::people::{Known, People};
use crate::placing::{mended, other_half};
use crate::players::{Player, Players, Spot};
use crate::store::{Store, StoreError};
use crate::waits::Waiter;
use crate::world::World;
use crate::{EngineError, Load, Settings, entry, session};

/// The time from one tick to the next.
pub(crate) const TICK: Duration = Duration::from_millis(50);
/// How long a game may take from its first word to the world.
const ENTRY: Duration = Duration::from_secs(30);
/// How many may be on their way in who do not play yet.
const WAITING: usize = 256;
/// How much of what players build a crash can cost.
const SAVE: Duration = Duration::from_secs(30);
/// Layers of the world, from the bottom up.
const LAYERS: [&str; 4] = ["bedrock", "dirt", "dirt", "grass_block"];

/// What all tasks have in common.
#[derive(Debug)]
pub(crate) struct Shared {
    pub(crate) catalog: Arc<Catalog>,
    pub(crate) settings: Settings,
    pub(crate) world: World,
    pub(crate) players: Players,
    people: People,
    /// The items that lie around.
    pub(crate) ground: Ground,
    pub(crate) mobs: Mobs,
    pub(crate) ids: Arc<Ids>,
    pub(crate) mods: Mods,
    pub(crate) spawn: Spot,
    /// The number of the kind of world that this is.
    pub(crate) dimension_type: i32,
    pub(crate) clock: i32,
    /// What all games are told before they come in, ready to be sent.
    pub(crate) greeting: Vec<u8>,
    pub(crate) configuration: Vec<u8>,
    moments: watch::Sender<Arc<Moment>>,
    /// The longest that a tick took since somebody asked, in microseconds.
    slowest: AtomicU64,
}

impl Shared {
    /// Gives the mods too, which have yet to be started.
    fn new(catalog: Catalog, mut settings: Settings) -> Result<(Self, Vec<Waiting>), EngineError> {
        let catalog = Arc::new(catalog);
        let mut layers = Vec::new();
        for name in LAYERS {
            layers.push(catalog.block(name)?);
        }
        let biome = catalog.number("worldgen/biome", "plains")?;
        let version = catalog.version.files;
        let store = Store::open(&settings.world, Arc::clone(&catalog.states), version)?;
        let world = World::new(Chunk::flat(&layers), store, biome, &catalog, settings.note)?;
        for (by, group) in unknown_groups(&settings.mods, &catalog) {
            (settings.note)(&format!(
                "{by} takes {group} in its blocks, which only NeoForge knows, so what is in that group does not go in"
            ));
        }
        let (mods, waiting) = Mods::new(std::mem::take(&mut settings.mods));
        let spawn = world.spawn();
        let ids = Arc::<Ids>::default();
        let files = Arc::new(Mutex::new(Entities::new(&settings.world, version)));
        let note = settings.note;
        let shared = Self {
            world,
            players: Players::default(),
            people: People::new(&settings.world, version),
            ground: Ground::new(
                Kept::new("what lies", Arc::clone(&files), Arc::clone(&ids), note),
                catalog.item_type,
            ),
            mobs: Mobs::new(Kept::new("the creatures", files, Arc::clone(&ids), note)),
            ids,
            spawn: Spot {
                x: f64::from(spawn.x) + 0.5,
                y: spawn.y.into(),
                z: f64::from(spawn.z) + 0.5,
                yaw: 0.0,
                pitch: 0.0,
                is_on_ground: true,
            },
            dimension_type: catalog.number("dimension_type", "overworld")?,
            clock: catalog.number("world_clock", "overworld")?,
            greeting: entry::greeting(&catalog, !mods.is_empty()),
            configuration: entry::configuration(&catalog),
            moments: watch::Sender::default(),
            slowest: AtomicU64::new(0),
            mods,
            catalog,
            settings,
        };
        Ok((shared, waiting))
    }

    /// What there is to know of someone who comes in, or nothing if that cannot be
    /// read. Whoever plays already under that name hands it over.
    pub(crate) fn know(&self, uuid: u128, name: &str) -> Option<Known> {
        if let Some(there) = self.players.find(uuid) {
            return there.is_kept.then(|| Known {
                spot: Some(there.spot()),
                items: self.items_of(&there),
            });
        }
        let known = tokio::task::block_in_place(|| self.people.read(uuid, &self.catalog));
        known
            .inspect_err(|error| {
                (self.settings.note)(&format!(
                    "what {name} had cannot be read: {error}. It is kept as it is, and what \
                     {name} does now is not remembered"
                ));
            })
            .ok()
    }

    /// All that a player has, as if they had closed what is open.
    fn items_of(&self, player: &Player) -> Items {
        let mut items = player.items().clone();
        // Without room for it, it is thrown away when they do.
        drop(items.put_away(|item| self.catalog.stack(item)));
        items
    }

    /// Writes down where a player is and what they have.
    pub(crate) fn keep(&self, player: &Player) {
        let is_in = self.players.find(player.uuid);
        // Not over what somebody who came in under the same name has by now.
        if !player.is_kept || is_in.is_none_or(|other| other.id != player.id) {
            return;
        }
        let items = self.items_of(player);
        let kept = self
            .people
            .write(player.uuid, &player.spot(), &items, &self.catalog);
        if let Err(error) = kept {
            let name = &player.name;
            (self.settings.note)(&format!("what {name} has cannot be written: {error}"));
        }
    }

    /// Writes down all that is to outlive the server.
    fn save(&self) -> Result<(), StoreError> {
        self.mods.save();
        for player in self.players.all() {
            self.keep(&player);
        }
        self.save_world()
    }

    fn save_world(&self) -> Result<(), StoreError> {
        let world = self.world.save();
        let ground = self.ground.save(&self.world, &self.catalog);
        let mobs = self.mobs.save(&self.world, &self.catalog);
        world.and(ground.and(mobs).map_err(StoreError::Save))
    }

    pub(crate) fn moments(&self) -> watch::Receiver<Arc<Moment>> {
        self.moments.subscribe()
    }

    /// Changes a block if `change` gives another for the one that is there, and
    /// tells the mods that have to do with it. `chain` is how many doings of mods
    /// led to it, which is none when a player does it.
    pub(crate) fn change(
        &self,
        place: Place,
        chain: u32,
        change: impl FnOnce(State) -> Option<State>,
    ) -> bool {
        let mut changed = None;
        let is_done = self.change_alone(place, chain, |state| {
            let new = change(state)?;
            changed = Some((state, new));
            Some(new)
        });
        // The other half of a large chest goes along.
        if let Some((old, new)) = changed.filter(|_| is_done) {
            let states = &self.catalog.states;
            for (state, is_there) in [(old, false), (new, true)] {
                if let Some((other, half)) = other_half(place, state, states) {
                    self.change_alone(other, chain, |there| {
                        mended(there, state, half, is_there, states)
                    });
                }
            }
        }
        is_done
    }

    fn change_alone(
        &self,
        place: Place,
        chain: u32,
        change: impl FnOnce(State) -> Option<State>,
    ) -> bool {
        let states = &self.catalog.states;
        self.world.change(place, change, |old, new, chest| {
            for (stack, by) in chest.iter().flat_map(|chest| chest.end()) {
                self.ground.spill(&stack, place, by);
            }
            let names = [old, new].map(|state| states.block(state));
            self.mods.changed(place, names, chain, self.settings.note);
        })
    }

    /// Words that appear in the chat.
    pub(crate) fn say(&self, text: &str) -> Frames {
        let mut packet = packet(self.catalog.numbers.play_to.system_chat);
        packet.words(text);
        // In the chat, not above the hand.
        packet.flag(false);
        frame(&packet)
    }

    /// The packet after which a game shows why it is out.
    pub(crate) fn goodbye(&self, reason: &str) -> Frames {
        let mut packet = packet(self.catalog.numbers.play_to.disconnect);
        packet.words(reason);
        frame(&packet)
    }
}

/// A server that runs.
#[derive(Debug)]
pub struct Engine {
    shared: Arc<Shared>,
    address: SocketAddr,
    runtime: Runtime,
    /// Where the mods run.
    mods: Vec<thread::JoinHandle<()>>,
}

impl Engine {
    /// Opens a server. It runs until it is closed.
    ///
    /// # Errors
    ///
    /// Fails when the game's data lacks something, or something else has the
    /// address.
    pub fn open(catalog: Catalog, settings: Settings) -> Result<Self, EngineError> {
        let address = settings.address;
        let (shared, waiting) = Shared::new(catalog, settings)?;
        let shared = Arc::new(shared);
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("kubers-engine")
            .build()
            .map_err(EngineError::Threads)?;
        let failed = |source| EngineError::Listen { address, source };
        let listener = runtime
            .block_on(TcpListener::bind(address))
            .map_err(failed)?;
        let address = listener.local_addr().map_err(failed)?;
        let mods = waiting.into_iter().map(|it| it.start(Arc::clone(&shared)));
        let mods = mods
            .collect::<Result<_, _>>()
            .map_err(EngineError::Threads)?;
        runtime.spawn(let_in(listener, Arc::clone(&shared)));
        runtime.spawn(keep_time(Arc::clone(&shared)));
        runtime.spawn(keep_saving(Arc::clone(&shared)));
        Ok(Self {
            shared,
            address,
            runtime,
            mods,
        })
    }

    /// Where players come in.
    #[must_use]
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// Who plays right now.
    #[must_use]
    pub fn players(&self) -> Vec<String> {
        self.shared.players.names()
    }

    /// How much there is to do, since this was last asked.
    #[must_use]
    pub fn load(&self) -> Load {
        Load {
            players: self.shared.players.count(),
            columns: self.shared.world.count(),
            slowest_tick: Duration::from_micros(self.shared.slowest.swap(0, Ordering::Relaxed)),
        }
    }

    /// Writes what players built to the disk. That happens by itself too, every
    /// half a minute and at the end.
    ///
    /// # Errors
    ///
    /// Fails when the disk does not take it. It is kept, to be tried again.
    pub fn save(&self) -> Result<(), StoreError> {
        self.shared.save()
    }

    /// Calls something once the system asks the program to end, as by Ctrl-C.
    ///
    /// # Errors
    ///
    /// Fails when the system does not tell.
    pub fn when_asked_to_end(&self, then: impl FnOnce() + Send + 'static) -> io::Result<()> {
        let _guard = self.runtime.enter();
        let asked = asked_to_end()?;
        self.runtime.spawn(async move {
            asked.await;
            then();
        });
        Ok(())
    }

    /// Sends everyone home, saves the world and stops.
    ///
    /// # Errors
    ///
    /// Fails like [`Engine::save`], and then what was not saved is lost.
    pub fn close(self) -> Result<(), StoreError> {
        let goodbye = self.shared.goodbye("The server is closing");
        self.shared.players.tell_all(&goodbye);
        // Long enough for that to arrive.
        self.runtime
            .block_on(async { sleep(Duration::from_millis(200)).await });
        // Nobody builds any more once this is over.
        self.runtime.shutdown_timeout(Duration::from_secs(1));
        let saved = self.shared.save();
        self.shared.mods.close();
        for it in self.mods {
            // One that panicked has said so.
            drop(it.join());
        }
        // What mods still did after they were asked what to keep.
        let last = self.shared.save_world();
        saved.and(last)
    }
}

/// Puts together each moment, at an even pace.
async fn keep_time(shared: Arc<Shared>) {
    let mut ticks = interval(TICK);
    // After a hiccup the world goes on, and does not hurry to catch up.
    ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut due = Instant::now() + TICK;
    loop {
        ticks.tick().await;
        let last = Arc::clone(&shared.moments.borrow());
        let (catalog, players) = (&shared.catalog, shared.players.look());
        let mut things = shared.ground.tick(&shared.world, &players, catalog);
        things.extend(shared.tick_mobs(&players));
        let player_type = catalog.player_type;
        let moment = Moment::after(&last, players, player_type, things, &catalog.numbers);
        shared.moments.send_replace(Arc::new(moment));
        shared.give_energy();
        let now = shared.world.tick();
        let (mut blocks, mut fluids) = (Vec::new(), Vec::new());
        for (place, what) in shared.world.due() {
            match what {
                Waiter::Block(name) => blocks.push((place, name)),
                Waiter::Fluid(_) => fluids.push(place),
            }
        }
        shared.flow(fluids);
        shared.mods.tick(now, blocks, &shared);
        // Starting late counts too: then the computer has too much to do.
        let took = Instant::now().saturating_duration_since(due);
        due = Instant::now() + TICK;
        let took = u64::try_from(took.as_micros()).unwrap_or(u64::MAX);
        shared.slowest.fetch_max(took, Ordering::Relaxed);
    }
}

async fn keep_saving(shared: Arc<Shared>) {
    loop {
        sleep(SAVE).await;
        let saving = Arc::clone(&shared);
        let saved = tokio::task::spawn_blocking(move || saving.save()).await;
        if let Ok(Err(error)) = saved {
            (shared.settings.note)(&format!("{error}. It is tried again soon"));
        }
    }
}

/// Waits for the system to ask the program to end.
#[cfg(unix)]
fn asked_to_end() -> io::Result<impl Future<Output = ()>> {
    use tokio::signal::unix::{SignalKind, signal};
    let mut by_keys = signal(SignalKind::interrupt())?;
    let mut by_others = signal(SignalKind::terminate())?;
    let mut by_terminal = signal(SignalKind::hangup())?;
    Ok(async move {
        tokio::select! {
            _ = by_keys.recv() => {}
            _ = by_others.recv() => {}
            _ = by_terminal.recv() => {}
        }
    })
}

/// Waits for the system to ask the program to end.
#[cfg(windows)]
fn asked_to_end() -> io::Result<impl Future<Output = ()>> {
    use tokio::signal::windows::{ctrl_c, ctrl_close};
    let mut by_keys = ctrl_c()?;
    let mut by_window = ctrl_close()?;
    Ok(async move {
        tokio::select! {
            _ = by_keys.recv() => {}
            _ = by_window.recv() => {}
        }
    })
}

async fn let_in(listener: TcpListener, shared: Arc<Shared>) {
    let waiting = Arc::new(Semaphore::new(WAITING));
    loop {
        let Ok((stream, _)) = listener.accept().await else {
            // Such as when too many files are open.
            sleep(Duration::from_millis(100)).await;
            continue;
        };
        // Beyond that, new ones are hung up on.
        if let Ok(place) = Arc::clone(&waiting).try_acquire_owned() {
            let shared = Arc::clone(&shared);
            tokio::spawn(async move {
                // What goes wrong with one is of no concern to others, and
                // anyone can make it go wrong.
                drop(serve(stream, &shared, place).await);
            });
        }
    }
}

async fn serve(
    stream: TcpStream,
    shared: &Shared,
    place: tokio::sync::OwnedSemaphorePermit,
) -> io::Result<()> {
    // Many small packets, none of which may wait for the next.
    stream.set_nodelay(true)?;
    let (from, mut to) = stream.into_split();
    let mut from = Incoming::new(from);
    let guest = timeout(ENTRY, entry::receive(&mut from, &mut to, shared)).await??;
    drop(place);
    let Some(guest) = guest else {
        return Ok(());
    };
    let (outbox, waiting) = Outbox::new();
    let delivery = tokio::spawn(deliver(waiting, to));
    let gone = session::play(guest, &mut from, outbox, shared).await;
    // What was still to be said, if the game listens.
    if timeout(Duration::from_secs(5), delivery).await.is_err() {
        return Err(io::ErrorKind::TimedOut.into());
    }
    gone
}
