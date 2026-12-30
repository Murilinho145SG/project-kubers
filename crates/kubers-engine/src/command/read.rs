//! Reads commands, by a list of those that there are.

use super::blocks::Block;
use super::people::Rule;
use super::whom::{Takes, Whom};
use super::words::{self, Words};
use super::{Asked, Command, Fault, Step, Test, Time, beings, blocks, people, shown, text};
use crate::catalog::Catalog;

type Read = fn(&mut Words<'_>, &Catalog) -> Result<Command, Fault>;

/// Those that the engine has. What someone has to be for each, the game says.
pub(super) const COMMANDS: [(&str, Read); 28] = [
    ("clear", beings::clear),
    ("damage", beings::damage),
    ("deop", people::deop),
    ("effect", beings::effect),
    // Read by itself, for others come after it.
    ("execute", |words, _| Err(words.fault(words::UNKNOWN))),
    ("fill", blocks::fill),
    ("gamemode", read_game_mode),
    ("give", beings::give),
    ("kick", people::kick),
    ("kill", beings::kill),
    ("list", people::list),
    ("msg", read_whisper),
    ("op", people::op),
    ("particle", shown::particles),
    ("playsound", shown::sound),
    ("save-all", people::save),
    ("say", |words, _| {
        Ok(Command::Say(words.message()?.to_owned()))
    }),
    ("setblock", blocks::set_block),
    ("stop", |_, _| Ok(Command::Rule(Rule::Stop))),
    ("summon", beings::summon),
    ("teleport", beings::teleport),
    ("tell", read_whisper),
    ("tellraw", read_tell),
    ("time", |words, _| read_time(words)),
    ("title", shown::title),
    ("tp", beings::teleport),
    ("w", read_whisper),
    ("weather", |words, _| read_weather(words)),
];

/// The parts of some that the engine does not have.
pub(super) const LACKING: [(&str, &[&str]); 3] = [
    ("execute", &LACKING_STEPS),
    ("time", &LACKING_TIMES),
    ("weather", &["rain", "thunder"]),
];
const LACKING_STEPS: [&str; 7] = [
    "align", "anchored", "facing", "on", "rotated", "store", "summon",
];
const LACKING_TIMES: [&str; 4] = ["of", "pause", "rate", "resume"];

/// Reads a whole command, as far as someone of that level may use it.
pub(super) fn read(
    words: &mut Words<'_>,
    level: u8,
    catalog: &Catalog,
) -> Result<(Vec<Step>, Command), Fault> {
    let mut steps = Vec::new();
    let mut name = words.all_while(|letter| letter != ' ');
    loop {
        let plain = name.strip_prefix("minecraft:").unwrap_or(name);
        // Also of what comes after `run`, or anybody could do anything by that.
        match catalog.rules.level(plain) {
            None => return Err(words.fault(words::UNKNOWN)),
            Some(needed) if needed > level => {
                return Err(Fault::new("Only operators may use this command"));
            }
            Some(_) => {}
        }
        if plain != "execute" {
            let command = COMMANDS.iter().find(|(name, _)| *name == plain);
            let missing = || Fault::missing(&format!("the command {plain}"));
            let (_, read) = command.ok_or_else(missing)?;
            return Ok((steps, read(words, catalog)?));
        }
        if !read_steps(words, &mut steps, catalog)? {
            return Ok((steps, Command::Nothing));
        }
        name = words.word()?;
    }
}

fn read_whisper(words: &mut Words<'_>, catalog: &Catalog) -> Result<Command, Fault> {
    let whom = Whom::read(words, Takes::Players, catalog)?;
    Ok(Command::Whisper(whom, words.message()?.to_owned()))
}

fn read_tell(words: &mut Words<'_>, catalog: &Catalog) -> Result<Command, Fault> {
    let whom = Whom::read(words, Takes::Players, catalog)?;
    Ok(Command::Tell(whom, text::text(words)?))
}

fn read_weather(words: &mut Words<'_>) -> Result<Command, Fault> {
    if !words.one_of(&[("clear", true), ("rain", false), ("thunder", false)])? {
        return Err(Fault::missing("weather other than clear"));
    }
    if words.has_more() {
        words.ticks(1)?;
    }
    Ok(Command::ClearWeather)
}

fn read_game_mode(words: &mut Words<'_>, catalog: &Catalog) -> Result<Command, Fault> {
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
    // Everybody has it already.
    Ok(Command::Nothing)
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
            _ if LACKING_STEPS.contains(&name) => {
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
    if LACKING_TIMES
        .iter()
        .any(|word| words.clone().skip_word(word))
    {
        return Err(Fault::missing("clocks that go another way"));
    }
    Ok(Command::Time(match words.one_of(&does)? {
        Does::Add => Time::Add(words.ticks(i32::MIN)?),
        Does::Query => {
            words.next()?;
            let what = words.name()?;
            Time::Ask(match what.as_str() {
                "minecraft:time" => Asked::Sky,
                "minecraft:gametime" => Asked::World,
                "minecraft:day" => Asked::Day,
                _ => return Err(Fault::missing(&format!("the timeline {what}"))),
            })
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
            let (name, time) = time.ok_or_else(|| Fault::new(says()))?;
            Time::Until(*time, name)
        }
    }))
}
