//! The thread that a mod's program runs in. It does one thing after another, so
//! a program is never called while it runs. Mods do not wait for each other, and
//! of the players only those who are waiting for this very mod.

use std::collections::VecDeque;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::SyncSender;
use std::thread;
use std::time::{Duration, Instant};

use tokio::sync::{mpsc, oneshot};

use super::event::Event;
use super::program::{Failure, Kind, Program};
use super::reach::Reach;
use crate::frame::Frames;
use crate::phrase::Phrase;
use crate::players::Player;
use crate::server::{Shared, TICK};
use crate::show;
use crate::whole::write_whole;

/// How many doings of mods may lead to each other without a pause.
const CHAIN: u32 = 16;
/// Until all players are told of an error again, and of the same one.
const SILENCE: Duration = Duration::from_secs(5);
const LONG_SILENCE: Duration = Duration::from_secs(60);

/// What a mod has to do.
#[derive(Debug)]
pub(super) enum Task {
    /// Something that a player did, who waits to see whether that did anything.
    Tell(Event, Arc<Player>, oneshot::Sender<bool>),
    /// Something that came about without a player asking for it, by so many
    /// doings of mods that led to each other.
    Wake(Event, u32),
    /// Something that is about to happen. Whoever asks gets what the mod has to
    /// say, or nothing when it is to go on.
    Ask(Event, oneshot::Sender<Option<Vec<u8>>>),
    /// Keep what it remembers with the world.
    Save(SyncSender<()>),
    Close,
}

/// A mod that has yet to be started.
#[derive(Debug)]
pub(crate) struct Waiting {
    pub(super) me: usize,
    pub(super) id: String,
    pub(super) name: String,
    pub(super) program: Vec<u8>,
    pub(super) tasks: mpsc::Receiver<Task>,
}

struct Worker {
    shared: Arc<Shared>,
    me: usize,
    id: String,
    name: String,
    program: Program,
    /// Where the world keeps what the mod remembers, unless that cannot be read
    /// and so must not be written over.
    file: Option<PathBuf>,
    /// What is in there.
    saved: Vec<u8>,
    /// Whether what it does by itself is of no use, and would only be so again.
    is_stuck: bool,
    /// The errors that all players were told of lately.
    told: VecDeque<(String, Instant)>,
}

impl Waiting {
    /// Starts it in a thread of its own.
    pub(crate) fn start(self, shared: Arc<Shared>) -> io::Result<thread::JoinHandle<()>> {
        let thread = thread::Builder::new().name(format!("kubers/{}", self.id));
        thread.spawn(move || {
            let file = shared.settings.world.join("kubers");
            let file = file.join(&self.id).with_extension("dat");
            let (saved, file) = match fs::read(&file) {
                Ok(saved) => (saved, Some(file)),
                Err(error) if error.kind() == io::ErrorKind::NotFound => (Vec::new(), Some(file)),
                Err(error) => {
                    (shared.settings.note)(&format!(
                        "cannot read {}, so {} remembers nothing of this world: {error}",
                        file.display(),
                        self.name
                    ));
                    (Vec::new(), None)
                }
            };
            let mut worker = Worker {
                shared,
                me: self.me,
                id: self.id,
                name: self.name,
                program: Program::new(self.program, saved.clone()),
                file,
                saved,
                is_stuck: false,
                told: VecDeque::new(),
            };
            worker.start();
            let mut tasks = self.tasks;
            while let Some(task) = tasks.blocking_recv() {
                match task {
                    Task::Close => break,
                    task => worker.does(task),
                }
            }
        })
    }
}

impl Worker {
    fn note(&self, text: &str) {
        (self.shared.settings.note)(&format!("{}: {text}", self.id));
    }

    /// One that cannot start keeps its blocks. Whoever uses them gets to know.
    fn start(&mut self) {
        let mut log = Vec::new();
        let started = self.program.start(&mut log);
        self.write_down(&log);
        if let Err(failure) = started {
            self.note(&format!("it cannot start: {}", failure.why));
        }
    }

    fn write_down(&self, log: &[String]) {
        for line in log {
            self.note(line);
        }
    }

    fn does(&mut self, task: Task) {
        // Whoever asked may have stopped waiting, which is fine.
        match task {
            Task::Tell(event, player, done) => {
                let did = match self.run(&event, 0) {
                    Ok(said) => said.is_some(),
                    Err(failure) => {
                        player.outbox.send(self.explain(&failure));
                        true
                    }
                };
                let _ = done.send(did);
            }
            Task::Wake(event, chain) => {
                if chain > CHAIN {
                    // Two that set each other off again and again go on, but
                    // leave the computer to others.
                    thread::sleep(TICK);
                }
                drop(self.run_for_all(&event, chain));
            }
            Task::Ask(event, answer) => {
                let _ = answer.send(self.run_for_all(&event, 0));
            }
            Task::Save(done) => {
                self.save();
                let _ = done.send(());
            }
            Task::Close => {}
        }
    }

    fn run(&mut self, event: &Event, chain: u32) -> Result<Option<Vec<u8>>, Failure> {
        let reach = Reach {
            shared: Arc::clone(&self.shared),
            me: self.me,
            chain,
        };
        let mut log = Vec::new();
        let said = self.program.tell(reach, event, &mut log);
        self.write_down(&log);
        if let Err(failure) = &said {
            self.note(&format!("it had an error: {}", failure.why));
        }
        said
    }

    /// Runs the program for no player in particular. Of an error all are told,
    /// but not again and again.
    fn run_for_all(&mut self, event: &Event, chain: u32) -> Option<Vec<u8>> {
        if self.is_stuck {
            return None;
        }
        let failure = match self.run(event, chain) {
            Ok(said) => return said,
            Err(failure) => failure,
        };
        self.is_stuck = failure.kind != Kind::Error;
        let now = Instant::now();
        self.told
            .retain(|(_, told)| now.duration_since(*told) < LONG_SILENCE);
        let is_known = self.told.iter().any(|(why, _)| *why == failure.why);
        let last = self.told.back();
        let is_soon = last.is_some_and(|(_, told)| now.duration_since(*told) < SILENCE);
        if !is_known && !is_soon {
            self.shared.players.tell_all(&self.explain(&failure));
            self.told.push_back((failure.why, now));
        }
        None
    }

    /// In the language of whoever reads it: their game has these words.
    fn explain(&self, failure: &Failure) -> Frames {
        let name = match failure.kind {
            Kind::CannotStart => "kubers_krs.cannot_start",
            Kind::Error => "kubers_krs.error",
            Kind::TooSlow => "kubers_krs.too_slow",
        };
        let with = [&self.name, &failure.why].map(Phrase::plain);
        let numbers = &self.shared.catalog.numbers;
        show::phrase(&Phrase::own(name, with), Some(show::WRONG), numbers)
    }

    fn save(&mut self) {
        let Some(file) = &self.file else {
            return;
        };
        let written = match self.program.save() {
            Ok(Some(bytes)) if bytes != self.saved => {
                let folder = file.parent().map_or(Ok(()), fs::create_dir_all);
                let written = folder.and_then(|()| write_whole(file, bytes));
                if written.is_ok() {
                    bytes.clone_into(&mut self.saved);
                }
                written
            }
            Ok(_) => return,
            Err(failure) => {
                self.note(&format!("it had an error while saving: {}", failure.why));
                return;
            }
        };
        if let Err(error) = written {
            self.note(&format!("what it remembers cannot be written: {error}"));
        }
    }
}
