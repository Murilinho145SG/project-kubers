//! The game's own commands, as far as mods can use them. Each is read as a whole
//! before anything is done, as in the game. What goes wrong is said in the game's
//! words, and what the engine does not have in its own.

mod beings;
mod blocks;
mod shown;
mod text;
mod whom;
mod words;

use beings::{Target, ToBeing};
use blocks::{Block, Fill, SetBlock};
use shown::{Particles, Sound, Title};
use whom::{One, Takes, Whom};
use words::{Position, Words};

use super::reach::Reach;
use crate::catalog::Catalog;
use crate::clock::DAY;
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
    /// The next time that it is this late.
    Until(u64),
    Add(i32),
}

/// A command that has been read.
#[derive(Debug, Clone, PartialEq)]
enum Command {
    /// There is nothing to do, or nothing that a mod would get to know.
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
}

impl Reach {
    /// Runs one, and gives what went wrong, if anything did.
    pub(super) fn command(&self, line: &str) -> Option<String> {
        let line = line.strip_prefix('/').unwrap_or(line);
        let mut words = Words::new(line);
        let read = self.read_command(&mut words);
        let faults = match read.and_then(|read| words.end().map(|()| read)) {
            Ok((steps, command)) => self.run_command(&steps, &command),
            Err(fault) => vec![fault],
        };
        if faults.iter().any(|fault| fault.is_missing) {
            self.lacks("more of the game's commands");
        }
        let says: Vec<_> = faults.into_iter().map(|fault| fault.says).collect();
        (!says.is_empty()).then(|| says.join("\n"))
    }

    fn read_command(&self, words: &mut Words<'_>) -> Result<(Vec<Step>, Command), Fault> {
        let catalog = &*self.shared.catalog;
        let mut steps = Vec::new();
        let mut name = words.all_while(|letter| letter != ' ');
        while name == "execute" {
            if !read_steps(words, &mut steps, catalog)? {
                return Ok((steps, Command::Nothing));
            }
            name = words.word()?;
        }
        let to_being = |(whom, does)| Command::ToBeing(whom, does);
        let command = match name.strip_prefix("minecraft:").unwrap_or(name) {
            "give" => to_being(beings::give(words, catalog)?),
            "clear" => to_being(beings::clear(words, catalog)?),
            "tp" | "teleport" => to_being(beings::teleport(words, catalog)?),
            "effect" => to_being(beings::effect(words, catalog)?),
            "damage" => to_being(beings::damage(words, catalog)?),
            "kill" => to_being(beings::kill(words, catalog)?),
            "setblock" => Command::SetBlock(blocks::set_block(words, catalog)?),
            "fill" => Command::Fill(blocks::fill(words, catalog)?),
            "summon" => {
                words.next()?;
                let kind = words.name()?;
                if !catalog.has_entity(&kind) {
                    let of = "of type 'minecraft:entity_type'";
                    return Err(words.fault(format!("Can't find element '{kind}' {of}")));
                }
                let mut at = Position::HERE;
                if words.has_more() {
                    at = words.position()?;
                }
                if words.has_more() {
                    return Err(Fault::missing("summon with more about the creature"));
                }
                Command::Summon(kind, at)
            }
            "say" => Command::Say(words.message()?.to_owned()),
            "msg" | "tell" | "w" => {
                let whom = Whom::read(words, Takes::Players, catalog)?;
                Command::Whisper(whom, words.message()?.to_owned())
            }
            "tellraw" => {
                let whom = Whom::read(words, Takes::Players, catalog)?;
                Command::Tell(whom, text::text(words)?)
            }
            "title" => {
                let (whom, title) = shown::title(words, catalog)?;
                Command::Title(whom, title)
            }
            "playsound" => Command::Sound(shown::sound(words, catalog)?),
            "particle" => Command::Particles(shown::particles(words, self, catalog)?),
            "time" => read_time(words)?,
            "weather" => {
                let is_clear = [("clear", true), ("rain", false), ("thunder", false)];
                if !words.one_of(&is_clear)? {
                    return Err(Fault::missing("weather other than clear"));
                }
                if words.has_more() {
                    words.ticks(1)?;
                }
                Command::Nothing
            }
            "gamemode" => {
                let modes = [
                    ("creative", true),
                    ("survival", false),
                    ("adventure", false),
                    ("spectator", false),
                ];
                if !words.one_of(&modes)? {
                    return Err(Fault::missing("game modes other than creative"));
                }
                if words.has_more() {
                    Whom::read(words, Takes::Players, catalog)?;
                }
                Command::Nothing
            }
            "list" => {
                if words.has_more() {
                    words.one_of(&[("uuids", ())])?;
                }
                Command::Nothing
            }
            "" => return Err(words.fault("Unknown or incomplete command. See below for error")),
            _ => return Err(Fault::missing(&format!("the command {name}"))),
        };
        Ok((steps, command))
    }

    fn run_command(&self, steps: &[Step], command: &Command) -> Vec<Fault> {
        let spawn = self.shared.spawn;
        let mut sources = vec![Source {
            who: None,
            at: [spawn.x, spawn.y, spawn.z],
        }];
        // Once there may be several, the game no longer says what went wrong.
        let mut is_quiet = false;
        for (number, step) in steps.iter().enumerate() {
            let is_last = number + 1 == steps.len() && *command == Command::Nothing;
            sources = match self.run_step(step, sources) {
                Ok(sources) if sources.is_empty() && is_last && matches!(step, Step::If(..)) => {
                    let fault = Fault::new("Test failed");
                    return if is_quiet { Vec::new() } else { vec![fault] };
                }
                Ok(sources) => sources,
                Err(fault) if is_quiet && !fault.is_missing => return Vec::new(),
                Err(fault) => return vec![fault],
            };
            is_quiet |= matches!(step, Step::As(_) | Step::At(_));
        }
        let faults = sources
            .iter()
            .filter_map(|source| self.run_one(command, source).err());
        let mut faults: Vec<_> = faults
            .filter(|fault| !is_quiet || fault.is_missing)
            .collect();
        faults.dedup();
        faults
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

    fn run_one(&self, command: &Command, source: &Source) -> Result<(), Fault> {
        let shared = &self.shared;
        let name = || source.who.as_ref().and_then(One::name).unwrap_or("Server");
        match command {
            Command::Nothing => {}
            Command::ToBeing(whom, does) => return self.run_to_being(whom, does, source),
            Command::SetBlock(it) => return self.run_set_block(it, source),
            Command::Fill(it) => return self.run_fill(it, source),
            Command::Summon(kind, at) => return self.run_summon(kind, *at, source),
            Command::Title(whom, title) => return self.run_title(whom, title, source),
            Command::Sound(it) => return self.run_sound(it, source),
            Command::Particles(it) => return self.run_particles(it, source),
            Command::Say(text) => self.announce(&format!("[{}] {text}", name())),
            Command::Whisper(whom, text) => {
                let numbers = &shared.catalog.numbers;
                let with = [name(), text];
                let heard = "commands.message.display.incoming";
                let words = show::in_own_words(heard, &with, "gray", numbers);
                for player in whom.players(self, source)? {
                    player.outbox.send(words.clone());
                }
            }
            Command::Tell(whom, text) => {
                let words = shared.say(text);
                for player in whom.players(self, source)? {
                    player.outbox.send(words.clone());
                }
            }
            Command::Time(time) => {
                shared.world.clock.turn(|sky| match time {
                    Time::Set(time) => *time,
                    Time::Until(time) => {
                        let today = sky % DAY;
                        let days = u64::from(*time <= today);
                        sky - today + days * DAY + time
                    }
                    Time::Add(ticks) => sky.saturating_add_signed((*ticks).into()),
                });
                shared.players.tell_all(&shared.time());
            }
        }
        Ok(())
    }
}

/// Reads what stands between `execute` and `run`, and gives whether anything is
/// to be run.
fn read_steps(
    words: &mut Words<'_>,
    steps: &mut Vec<Step>,
    catalog: &Catalog,
) -> Result<bool, Fault> {
    loop {
        let mut ahead = words.clone();
        let name = ahead.word()?;
        let is_so = name == "if";
        match name {
            "run" | "as" | "at" | "in" | "positioned" | "if" | "unless" => *words = ahead,
            "align" | "anchored" | "facing" | "on" | "rotated" | "store" | "summon" => {
                return Err(Fault::missing(&format!("execute with {name}")));
            }
            // Says that it is wrong.
            _ => words.one_of::<()>(&[])?,
        }
        steps.push(match name {
            "run" => return Ok(true),
            "as" => Step::As(Whom::read(words, Takes::All, catalog)?),
            "at" => Step::At(Whom::read(words, Takes::All, catalog)?),
            "in" => {
                words.next()?;
                if words.name()? != "minecraft:overworld" {
                    return Err(Fault::missing("other dimensions"));
                }
                continue;
            }
            "positioned" if words.skip_word("as") => {
                Step::At(Whom::read(words, Takes::All, catalog)?)
            }
            "positioned" if words.skip_word("over") => {
                return Err(Fault::missing("execute with positioned over"));
            }
            "positioned" => Step::There(words.position()?),
            _ => {
                let test = if words.skip_word("entity") {
                    Test::Anyone(Whom::read(words, Takes::All, catalog)?)
                } else if words.skip_word("block") {
                    let at = words.block_position()?;
                    Test::Block(at, Block::read(words, true, catalog)?)
                } else {
                    // Without a word that is wrong, and with one it may be right.
                    let what = words.word()?;
                    return Err(Fault::missing(&format!("execute with {name} {what}")));
                };
                Step::If(is_so, test)
            }
        });
        // A test can stand at the end, where only its answer matters.
        if !words.has_more() && matches!(steps.last(), Some(Step::If(..))) {
            return Ok(false);
        }
    }
}

fn read_time(words: &mut Words<'_>) -> Result<Command, Fault> {
    #[derive(Clone, Copy)]
    enum Does {
        Set,
        Add,
        Query,
    }
    const NAMED: [(&str, u64); 4] = [
        ("minecraft:day", 1000),
        ("minecraft:noon", 6000),
        ("minecraft:night", 13_000),
        ("minecraft:midnight", 18_000),
    ];
    let does = [
        ("set", Does::Set),
        ("add", Does::Add),
        ("query", Does::Query),
    ];
    if ["of", "pause", "rate", "resume"]
        .iter()
        .any(|word| words.clone().skip_word(word))
    {
        return Err(Fault::missing("clocks that go another way"));
    }
    Ok(Command::Time(match words.one_of(&does)? {
        Does::Add => Time::Add(words.ticks(i32::MIN)?),
        Does::Query => {
            // Whatever the answer is, mods do not get to know it.
            words.word()?;
            return Ok(Command::Nothing);
        }
        Does::Set if words.is_position() => {
            Time::Set(u64::try_from(words.ticks(0)?).unwrap_or_default())
        }
        Does::Set => {
            words.next()?;
            let name = words.name()?;
            let time = NAMED.iter().find(|(named, _)| *named == name);
            let says = || {
                let clock = "for clock minecraft:overworld";
                format!("Time marker {name} does not exist {clock}")
            };
            Time::Until(time.ok_or_else(|| Fault::new(says()))?.1)
        }
    }))
}
