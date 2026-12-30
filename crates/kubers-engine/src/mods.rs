//! The mods made for kubers. Each program runs in a thread of its own, and this
//! is where the rest of the engine tells them what happens.

mod calls;
mod command;
mod event;
mod mobs;
mod program;
mod reach;
mod stores;
mod wire;
mod worker;

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc::sync_channel};
use std::time::Duration;

use kubers_core::{KrsMod, KrsQuestion, KrsScreen};
use tokio::sync::{mpsc, oneshot};
use tokio::time::timeout;

pub(crate) use event::{Being, ByItself, ByPlayer, Event};
pub(crate) use worker::Waiting;

use crate::bytes::Place;
use crate::players::Player;
use crate::server::Shared;
use wire::Reader;
use worker::Task;

/// How much may wait for one mod.
const MOST: usize = 8192;
/// How long a player waits for a mod. That is longer than a program may take.
const PATIENCE: Duration = Duration::from_secs(7);
/// Ticks in a second.
const SECOND: u64 = 20;

/// All mods of a server.
#[derive(Debug, Default)]
pub(crate) struct Mods {
    all: Vec<Mod>,
    /// Which one has the things whose names begin with that.
    by_id: HashMap<String, usize>,
    /// The items that do something, by their full names.
    items: HashMap<String, Use>,
    pub(crate) commands: Vec<Command>,
    /// Where something changed in this tick.
    changed: Mutex<HashSet<Place>>,
    /// Which blocks of mods had something put in or taken out in this tick.
    filled: Mutex<HashSet<Place>>,
    /// The screens that belong to no block, by their full names.
    screens: HashMap<String, KrsScreen>,
}

#[derive(Debug)]
struct Mod {
    id: String,
    name: String,
    asks: Vec<KrsQuestion>,
    tasks: mpsc::Sender<Task>,
    /// What it wanted that is missing, which the owner was told of.
    lacked: Mutex<HashSet<&'static str>>,
    has_too_much: AtomicBool,
}

/// What can be done with an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Use {
    pub(crate) is_usable: bool,
    pub(crate) is_food: bool,
}

/// Something to write after a slash.
#[derive(Debug)]
pub(crate) struct Command {
    /// What players write, which is longer when two mods have the same.
    pub(crate) name: String,
    pub(crate) is_for_operators: bool,
    by: usize,
    id: String,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Mods {
    /// Gives the mods, and what is still to be started of each.
    pub(crate) fn new(mods: Vec<KrsMod>) -> (Self, Vec<Waiting>) {
        let mut all = Self::default();
        let mut waiting = Vec::new();
        for (me, it) in mods.into_iter().enumerate() {
            for item in it.items {
                let does = Use {
                    is_usable: item.is_usable,
                    is_food: item.is_food,
                };
                all.items.insert(format!("{}:{}", it.id, item.id), does);
            }
            for screen in it.screens {
                all.screens
                    .insert(format!("{}:{}", it.id, screen.id), screen);
            }
            for command in it.commands {
                let is_taken = all.commands.iter().any(|other| other.name == command.id);
                all.commands.push(Command {
                    name: if is_taken {
                        format!("{}:{}", it.id, command.id)
                    } else {
                        command.id.clone()
                    },
                    is_for_operators: command.is_for_operators,
                    by: me,
                    id: command.id,
                });
            }
            let (sender, tasks) = mpsc::channel(MOST);
            all.by_id.insert(it.id.clone(), me);
            all.all.push(Mod {
                id: it.id.clone(),
                name: it.name.clone(),
                asks: it.asks,
                tasks: sender,
                lacked: Mutex::default(),
                has_too_much: AtomicBool::new(false),
            });
            waiting.push(Waiting {
                me,
                id: it.id,
                name: it.name,
                program: it.program,
                tasks,
            });
        }
        (all, waiting)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    /// The mod that a block or an item is of, by its full name.
    pub(crate) fn owner(&self, name: &str) -> Option<usize> {
        let (id, _) = name.split_once(':')?;
        self.by_id.get(id).copied()
    }

    pub(crate) fn item(&self, name: &str) -> Option<Use> {
        self.items.get(name).copied()
    }

    fn id(&self, whom: usize) -> &str {
        &self.all[whom].id
    }

    /// One of the screens that belong to no block.
    fn screen(&self, name: &str) -> Option<&KrsScreen> {
        self.screens.get(name)
    }

    /// Tells a mod what a player did, and gives whether that did anything.
    pub(crate) async fn tell(&self, whom: usize, event: Event, player: &Arc<Player>) -> bool {
        let (done, did) = oneshot::channel();
        let task = Task::Tell(event, Arc::clone(player), done);
        let told = async {
            self.all[whom].tasks.send(task).await.ok()?;
            did.await.ok()
        };
        // Until it is known, nothing else is to come of what the player did.
        timeout(PATIENCE, told).await.ok().flatten().unwrap_or(true)
    }

    /// Tells the mod that has a command that a player used it.
    pub(crate) async fn command(&self, command: &Command, words: &str, player: &Arc<Player>) {
        let event = Event::command(&command.id, words, player);
        self.tell(command.by, event, player).await;
    }

    /// Tells a mod what came about by itself, without waiting for it.
    pub(crate) fn wake(&self, whom: usize, event: Event, chain: u32, note: fn(&str)) {
        let it = &self.all[whom];
        if it.tasks.try_send(Task::Wake(event, chain)).is_ok() {
            it.has_too_much.store(false, Ordering::Relaxed);
        } else if !it.has_too_much.swap(true, Ordering::Relaxed) {
            note(&format!(
                "too much happens for {}, so it does not get to know all of it",
                it.name
            ));
        }
    }

    pub(crate) fn wake_all(&self, event: &Event, note: fn(&str)) {
        for whom in 0..self.all.len() {
            self.wake(whom, event.clone(), 0, note);
        }
    }

    pub(crate) fn joined(&self, player: &Player, note: fn(&str)) {
        self.wake_all(&Event::joined(player), note);
    }

    /// Tells the mod whose block a player walks over.
    pub(crate) fn stepped_on(&self, block: &str, place: Place, player: &Player, note: fn(&str)) {
        if let Some(whom) = self.owner(block) {
            let event = Event::by(ByPlayer::SteppedOn, block, place, player);
            self.wake(whom, event, 0, note);
        }
    }

    /// Whether a mod is against something that a player is about to do with a
    /// block.
    pub(crate) async fn are_against(
        &self,
        question: KrsQuestion,
        event: impl FnOnce() -> Event,
    ) -> bool {
        let mut asked = self.asked(question).peekable();
        if asked.peek().is_none() {
            return false;
        }
        let event = event();
        for it in asked {
            if it.ask(event.clone()).await.is_some() {
                return true;
            }
        }
        false
    }

    /// What becomes of what a player says, or nothing when nobody is to hear it.
    pub(crate) async fn hear(&self, text: &str, player: &Player) -> Option<String> {
        let mut text = text.to_owned();
        for it in self.asked(KrsQuestion::Chat) {
            // Each gets to know what the ones before made of it.
            if let Some(answer) = it.ask(Event::chat(&text, player)).await {
                Reader(&answer).text().ok()?.clone_into(&mut text);
            }
        }
        Some(text)
    }

    /// How much something is to hurt once all mods had their say. `event` tells
    /// them how much it would.
    pub(crate) async fn weigh(&self, mut amount: f32, event: impl Fn(f32) -> Event) -> f32 {
        for it in self.asked(KrsQuestion::Hurt) {
            let answer = it.ask(event(amount)).await;
            if let Some(new) = answer.and_then(|answer| Reader(&answer).decimal().ok()) {
                amount = new;
            }
            if amount <= 0.0 {
                break;
            }
        }
        amount
    }

    /// Whether any mod has a say in that.
    pub(crate) fn are_asked(&self, question: KrsQuestion) -> bool {
        self.asked(question).next().is_some()
    }

    fn asked(&self, question: KrsQuestion) -> impl Iterator<Item = &Mod> {
        self.all
            .iter()
            .filter(move |it| it.asks.contains(&question))
    }

    /// Takes in that there is another block in a place. Called while nobody else
    /// can change it, so that mods get to know of it in the right order.
    pub(crate) fn changed(&self, place: Place, [old, new]: [&str; 2], chain: u32, note: fn(&str)) {
        if self.is_empty() {
            return;
        }
        if old != new
            && let Some(whom) = self.owner(old)
        {
            let event = Event::block(ByItself::Gone, old, place);
            self.wake(whom, event, chain, note);
        }
        lock(&self.changed).insert(place);
    }

    /// Takes in that there is something else in a block of a mod.
    pub(crate) fn filled(&self, place: Place) {
        lock(&self.filled).insert(place);
    }

    /// Tells mods of what came about during a tick. `due` are the blocks that have
    /// waited long enough.
    pub(crate) fn tick(&self, now: u64, due: Vec<(Place, String)>, shared: &Shared) {
        if self.is_empty() {
            return;
        }
        let (states, note) = (&shared.catalog.states, shared.settings.note);
        for (place, block) in due {
            let is_there = |state| states.block(state) == block;
            if shared.world.get_seen(place).is_some_and(is_there)
                && let Some(whom) = self.owner(&block)
            {
                let event = Event::block(ByItself::Timer, &block, place);
                self.wake(whom, event, 0, note);
            }
        }
        let changed = std::mem::take(&mut *lock(&self.changed));
        // Each only once, whatever happened around it.
        let beside: HashSet<_> = changed.iter().flat_map(|place| place.beside()).collect();
        let filled = std::mem::take(&mut *lock(&self.filled));
        for (what, places) in [
            (ByItself::Updated, beside),
            (ByItself::ContentsChanged, filled),
        ] {
            for place in places {
                if let Some(state) = shared.world.get_seen(place)
                    && let block = states.block(state)
                    && let Some(whom) = self.owner(block)
                {
                    self.wake(whom, Event::block(what, block, place), 0, note);
                }
            }
        }
        if now.is_multiple_of(SECOND) {
            self.wake_all(&Event::every_second(), note);
        }
    }

    /// Tells the owner once that a mod wants something that is missing.
    fn lacks(&self, whom: usize, what: &'static str, note: fn(&str)) {
        let it = &self.all[whom];
        if lock(&it.lacked).insert(what) {
            note(&format!(
                "{} wants {what}, which the engine in Rust does not have yet",
                it.name
            ));
        }
    }

    /// Has all mods keep what they remember, and waits for that. Not for tasks,
    /// which are not to wait like this.
    pub(crate) fn save(&self) {
        // One place is enough, for each says so only once.
        let (done, saved) = sync_channel(self.all.len());
        for it in &self.all {
            drop(it.tasks.blocking_send(Task::Save(done.clone())));
        }
        drop(done);
        // Ends when all are done, or are gone.
        while saved.recv().is_ok() {}
    }

    /// Ends the programs, after what they still have to do.
    pub(crate) fn close(&self) {
        for it in &self.all {
            drop(it.tasks.blocking_send(Task::Close));
        }
    }
}

impl Mod {
    async fn ask(&self, event: Event) -> Option<Vec<u8>> {
        let (say, said) = oneshot::channel();
        let asked = async {
            self.tasks.send(Task::Ask(event, say)).await.ok()?;
            said.await.ok()?
        };
        // One that does not answer has nothing against it.
        timeout(PATIENCE, asked).await.ok().flatten()
    }
}
