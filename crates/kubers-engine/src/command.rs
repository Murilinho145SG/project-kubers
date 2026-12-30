//! The game's own commands, for mods, for operators and for whoever types at the
//! server. Each is read as a whole before anything is done, as in the game. What goes
//! wrong is said in the game's words, and what the engine does not have in its own.

mod beings;
mod blocks;
mod people;
mod read;
mod shown;
mod text;
pub(crate) mod tree;
mod whom;
mod words;

use std::sync::Arc;

use beings::{Target, ToBeing};
use blocks::{Block, Fill, SetBlock};
use people::Rule;
use shown::{Particles, Sound, Title};
use whom::{One, Whom};
use words::{Position, Words};

use crate::clock::DAY;
use crate::operators::{BUILDER, OWNER};
use crate::phrase::Phrase;
use crate::players::Player;
use crate::server::Shared;
use crate::show;

/// Why a command did not do what it says.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Fault {
    says: String,
    /// Whether that is for something that the engine does not have.
    is_missing: bool,
}

impl Fault {
    fn new(says: impl Into<String>) -> Self {
        Self {
            says: says.into(),
            is_missing: false,
        }
    }

    fn missing(what: &str) -> Self {
        Self {
            says: format!("This server does not have {what} yet"),
            is_missing: true,
        }
    }
}

/// On whose behalf a command is run, and where.
#[derive(Debug, Clone)]
struct Source {
    who: Option<One>,
    at: [f64; 3],
}

/// What to do before the command behind `run` is, once for each that comes of it.
#[derive(Debug, Clone, PartialEq)]
enum Step {
    As(Whom),
    /// Where they are.
    At(Whom),
    There(Position),
    /// Goes on only if that is so, or only if it is not.
    If(bool, Test),
}

#[derive(Debug, Clone, PartialEq)]
enum Test {
    Block(Position, Block),
    Anyone(Whom),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Time {
    Set(u64),
    /// The next time that it is this late, which the game has that name for.
    Until(u64, &'static str),
    Add(i32),
    Ask(Asked),
}

/// Which time is asked for.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Asked {
    /// That of the sky.
    Sky,
    /// How late it is in the day.
    Day,
    /// For how long the world has gone on.
    World,
}

/// A command that has been read.
#[derive(Debug, Clone, PartialEq)]
enum Command {
    /// Only what stands before it counts.
    Nothing,
    ToBeing(Target, ToBeing),
    SetBlock(SetBlock),
    Fill(Fill),
    Summon(String, Position),
    Say(String),
    Whisper(Whom, String),
    Tell(Whom, String),
    Title(Whom, Title),
    Sound(Sound),
    Particles(Particles),
    Time(Time),
    /// The weather is always like that.
    ClearWeather,
    Rule(Rule),
}

/// What a command says once it is done.
#[derive(Debug, Clone, PartialEq)]
enum Done {
    /// All operators get to know it.
    News(Phrase),
    /// Only for whoever ran it.
    Answer(Phrase),
    /// The same, for something that was only for a few.
    Whisper(Phrase),
}

/// Who runs commands.
#[derive(Debug, Clone, Copy)]
enum By<'a> {
    /// A mod, which may do everything, as in the game's own server.
    Mod,
    Player(&'a Arc<Player>),
    /// Whoever types where the server runs.
    Owner,
}

/// Runs commands for someone.
#[derive(Debug, Clone, Copy)]
struct Runner<'a> {
    shared: &'a Shared,
    by: By<'a>,
    /// How many doings of mods led to this, and this one.
    chain: u32,
}

/// What came of a command.
#[derive(Debug, Default)]
struct Outcome {
    done: Vec<Done>,
    faults: Vec<Fault>,
}

impl Shared {
    /// Runs a command for a mod. Gives what went wrong, if anything did, and
    /// whether that is because the engine lacks something.
    pub(crate) fn command_of_mod(&self, line: &str, chain: u32) -> (Option<String>, bool) {
        let runner = Runner {
            shared: self,
            by: By::Mod,
            chain,
        };
        let faults = runner.run(line).faults;
        let is_missing = faults.iter().any(|fault| fault.is_missing);
        let says: Vec<_> = faults.into_iter().map(|fault| fault.says).collect();
        ((!says.is_empty()).then(|| says.join("\n")), is_missing)
    }

    /// Runs a command for a player, as far as they may, and tells them and all
    /// operators what came of it.
    pub(crate) fn command_of_player(&self, line: &str, player: &Arc<Player>) {
        self.run_and_tell(line, By::Player(player));
    }

    /// The same for the owner of the server.
    pub(crate) fn command_of_owner(&self, line: &str) {
        self.run_and_tell(line, By::Owner);
    }

    fn run_and_tell(&self, line: &str, by: By<'_>) {
        let (numbers, english) = (&self.catalog.numbers, &self.catalog.english);
        let (note, is_owner) = (self.settings.note, matches!(by, By::Owner));
        let runner = Runner {
            shared: self,
            by,
            chain: 1,
        };
        let outcome = runner.run(line);
        // All in one go, for there may be more than can wait to be sent.
        let (mut answer, mut news) = (Vec::new(), Vec::new());
        for done in &outcome.done {
            let (Done::News(says) | Done::Answer(says) | Done::Whisper(says)) = done;
            if is_owner {
                note(&english.say(says));
            }
            let style = matches!(done, Done::Whisper(_)).then_some(show::ASIDE);
            answer.extend_from_slice(&show::phrase(says, style, numbers));
            if matches!(done, Done::News(_)) {
                let with = [Phrase::plain(runner.name()), says.clone()];
                let says = Phrase::own("chat.type.admin", with);
                if !is_owner {
                    note(&english.say(&says));
                }
                news.extend_from_slice(&show::phrase(&says, Some(show::ASIDE), numbers));
            }
        }
        for fault in &outcome.faults {
            if is_owner {
                note(&fault.says);
            }
            let says = Phrase::plain(&fault.says);
            answer.extend_from_slice(&show::phrase(&says, Some(show::WRONG), numbers));
        }
        let me = match by {
            By::Player(player) => {
                player.outbox.send(answer.into());
                Some(player.id)
            }
            By::Mod | By::Owner => None,
        };
        if !news.is_empty() {
            let news: crate::frame::Frames = news.into();
            for other in self.players.all() {
                if Some(other.id) != me && self.operators.level(other.uuid) > 0 {
                    other.outbox.send(Arc::clone(&news));
                }
            }
        }
    }
}

impl Runner<'_> {
    fn level(&self) -> u8 {
        match self.by {
            By::Mod | By::Owner => OWNER,
            By::Player(player) => self.shared.operators.level(player.uuid),
        }
    }

    /// Who runs it, by the name that others are told.
    fn name(&self) -> &str {
        match self.by {
            By::Player(player) => &player.name,
            By::Mod | By::Owner => "Server",
        }
    }

    fn run(&self, line: &str) -> Outcome {
        let line = line.strip_prefix('/').unwrap_or(line);
        let level = self.level();
        let mut words = Words::new(line, level >= BUILDER);
        let read = read::read(&mut words, level, &self.shared.catalog);
        match read.and_then(|read| words.end().map(|()| read)) {
            Ok((steps, command)) => self.run_command(&steps, &command),
            Err(fault) => Outcome {
                faults: vec![fault],
                ..Outcome::default()
            },
        }
    }

    fn run_command(&self, steps: &[Step], command: &Command) -> Outcome {
        let spawn = self.shared.spawn;
        let (who, spot) = match self.by {
            By::Player(player) => (Some(One::Player(Arc::clone(player))), player.spot()),
            By::Mod | By::Owner => (None, spawn),
        };
        let at = [spot.x, spot.y, spot.z];
        let mut sources = vec![Source { who, at }];
        let mut outcome = Outcome::default();
        // Once there may be several, the game no longer says what went wrong.
        let mut is_quiet = false;
        for (number, step) in steps.iter().enumerate() {
            let is_last = number + 1 == steps.len() && *command == Command::Nothing;
            let is_test = is_last && matches!(step, Step::If(..));
            match self.run_step(step, sources) {
                Ok(found) => sources = found,
                Err(fault) => {
                    if !is_quiet || fault.is_missing {
                        outcome.faults.push(fault);
                    }
                    return outcome;
                }
            }
            if is_test && sources.is_empty() && !is_quiet {
                outcome.faults.push(Fault::new("Test failed"));
            } else if is_test && !sources.is_empty() {
                let said = "commands.execute.conditional.pass";
                let says = match step {
                    Step::If(true, Test::Anyone(whom)) => {
                        let found = sources.iter().map(|it| whom.find(self, it).len());
                        let count = Phrase::number(found.sum::<usize>());
                        Phrase::own(format!("{said}_count"), [count])
                    }
                    _ => Phrase::own(said, []),
                };
                outcome.done.push(Done::Answer(says));
            }
            is_quiet |= matches!(step, Step::As(_) | Step::At(_));
        }
        for source in &sources {
            match self.run_one(command, source) {
                Ok(done) => outcome.done.extend(done),
                Err(fault) if is_quiet && !fault.is_missing => {}
                Err(fault) => outcome.faults.push(fault),
            }
        }
        outcome.faults.dedup();
        outcome
    }

    fn run_step(&self, step: &Step, sources: Vec<Source>) -> Result<Vec<Source>, Fault> {
        /// As many as in the game.
        const MOST: usize = 65_536;
        let mut all = Vec::new();
        for source in sources {
            match step {
                Step::As(whom) => {
                    let who = whom.find(self, &source).into_iter();
                    all.extend(who.map(|who| Source {
                        who: Some(who),
                        at: source.at,
                    }));
                }
                Step::At(whom) => {
                    let whom = whom.find(self, &source).into_iter();
                    all.extend(whom.map(|it| Source {
                        who: source.who.clone(),
                        at: it.at(),
                    }));
                }
                Step::There(position) => all.push(Source {
                    at: position.from(source.at),
                    who: source.who,
                }),
                Step::If(is_so, test) => {
                    let is_met = match test {
                        Test::Anyone(whom) => !whom.find(self, &source).is_empty(),
                        Test::Block(at, block) => {
                            let (_, state) = self.seen(*at, &source)?;
                            block.is(state, &self.shared.catalog)
                        }
                    };
                    if is_met == *is_so {
                        all.push(source);
                    }
                }
            }
            if all.len() > MOST {
                let says = format!("Maximum number of contexts ({MOST}) reached");
                return Err(Fault::new(says));
            }
        }
        Ok(all)
    }

    fn run_one(&self, command: &Command, source: &Source) -> Result<Vec<Done>, Fault> {
        let shared = self.shared;
        let name = || source.who.as_ref().and_then(One::name).unwrap_or("Server");
        let news = |says: Phrase| vec![Done::News(says)];
        Ok(match command {
            Command::Nothing => Vec::new(),
            Command::ToBeing(whom, does) => news(self.run_to_being(whom, does, source)?),
            Command::SetBlock(it) => news(self.run_set_block(it, source)?),
            Command::Fill(it) => news(self.run_fill(it, source)?),
            Command::Summon(kind, at) => news(self.run_summon(kind, *at, source)?),
            Command::Title(whom, title) => news(self.run_title(whom, title, source)?),
            Command::Sound(it) => news(self.run_sound(it, source)?),
            Command::Particles(it) => news(self.run_particles(it, source)?),
            Command::Rule(rule) => self.run_rule(rule, source)?,
            Command::ClearWeather => news(Phrase::own("commands.weather.set.clear", [])),
            Command::Say(text) => {
                let says = shared.say(&format!("[{}] {text}", name()));
                shared.players.tell_all(&says);
                Vec::new()
            }
            Command::Whisper(whom, text) => {
                let numbers = &shared.catalog.numbers;
                let says = |way: &str, name: &str| {
                    let with = [Phrase::plain(name), Phrase::plain(text)];
                    Phrase::own(format!("commands.message.display.{way}"), with)
                };
                let heard = show::phrase(&says("incoming", name()), Some(show::ASIDE), numbers);
                let mut done = Vec::new();
                for player in whom.players(self, source)? {
                    player.outbox.send(heard.clone());
                    done.push(Done::Whisper(says("outgoing", &player.name)));
                }
                done
            }
            Command::Tell(whom, text) => {
                let words = shared.say(text);
                for player in whom.players(self, source)? {
                    player.outbox.send(words.clone());
                }
                Vec::new()
            }
            Command::Time(time) => vec![self.run_time(*time)],
        })
    }

    fn run_time(&self, time: Time) -> Done {
        let shared = self.shared;
        let clock = &shared.world.clock;
        let ticks = |name: &str, whose: &str, ticks: u64| {
            let whose = (!whose.is_empty()).then(|| Phrase::plain(whose));
            let with: Vec<_> = whose.into_iter().chain([Phrase::number(ticks)]).collect();
            Phrase::own(format!("commands.time.{name}"), with)
        };
        if let Time::Ask(asked) = time {
            let sky = clock.sky();
            return Done::Answer(match asked {
                Asked::Sky => ticks("query.absolute", "minecraft:overworld", sky),
                Asked::Day => ticks("query.timeline", "minecraft:day", sky % DAY),
                Asked::World => ticks("query.gametime", "", shared.world.now()),
            });
        }
        clock.turn(|sky| match time {
            Time::Set(time) => time,
            Time::Until(time, _) => {
                let today = sky % DAY;
                let days = u64::from(time <= today);
                sky - today + days * DAY + time
            }
            Time::Add(ticks) => sky.saturating_add_signed(ticks.into()),
            Time::Ask(_) => sky,
        });
        shared.players.tell_all(&shared.time());
        if let Time::Until(_, name) = time {
            let with = ["minecraft:overworld", name].map(Phrase::plain);
            return Done::News(Phrase::own("commands.time.set.time_marker", with));
        }
        Done::News(ticks("set.absolute", "minecraft:overworld", clock.sky()))
    }
}
