//! Commands that show or play something.

use super::text::text;
use super::whom::{One, Takes, Whom, told_players};
use super::words::{Position, Words};
use super::{Command, Fault, Runner, Source};
use crate::catalog::Catalog;
use crate::mobs::far;
use crate::phrase::Phrase;
use crate::show::{self, Cloud, HEARD, Heard, SEEN};

/// What titles do, each to some players.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Title {
    Large(String),
    Small(String),
    AboveHand(String),
    /// The ticks that it takes to come, stays and takes to go.
    Times([i32; 3]),
    Clear,
    Reset,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Sound {
    name: String,
    /// What it is of, as the game numbers that.
    of: i32,
    whom: Option<Whom>,
    at: Position,
    volume: f32,
    pitch: f32,
    /// How loud it is at least, however far away.
    least: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Particles {
    name: String,
    kind: i32,
    at: Position,
    around: Position,
    speed: f32,
    count: i32,
    is_forced: bool,
    whom: Option<Whom>,
}

#[derive(Debug, Clone, Copy)]
enum Part {
    Large,
    Small,
    AboveHand,
    Times,
    Clear,
    Reset,
}

pub(super) fn title(words: &mut Words<'_>, catalog: &Catalog) -> Result<Command, Fault> {
    const PARTS: [(&str, Part); 6] = [
        ("title", Part::Large),
        ("subtitle", Part::Small),
        ("actionbar", Part::AboveHand),
        ("times", Part::Times),
        ("clear", Part::Clear),
        ("reset", Part::Reset),
    ];
    let whom = Whom::read(words, Takes::Players, catalog)?;
    let title = match words.one_of(&PARTS)? {
        Part::Large => Title::Large(text(words)?),
        Part::Small => Title::Small(text(words)?),
        Part::AboveHand => Title::AboveHand(text(words)?),
        Part::Times => Title::Times([words.ticks(0)?, words.ticks(0)?, words.ticks(0)?]),
        Part::Clear => Title::Clear,
        Part::Reset => Title::Reset,
    };
    Ok(Command::Title(whom, title))
}

pub(super) fn sound(words: &mut Words<'_>, catalog: &Catalog) -> Result<Command, Fault> {
    const OF: [(&str, i32); 11] = [
        ("master", 0),
        ("music", 1),
        ("record", 2),
        ("weather", 3),
        ("block", 4),
        ("hostile", 5),
        ("neutral", 6),
        ("player", 7),
        ("ambient", 8),
        ("voice", 9),
        ("ui", 10),
    ];
    words.next()?;
    let mut sound = Sound {
        name: words.name()?,
        of: 0,
        whom: None,
        at: Position::HERE,
        volume: 1.0,
        pitch: 1.0,
        least: 0.0,
    };
    sound.of = words.one_of_or(&OF, 0)?;
    if words.has_more() {
        sound.whom = Some(Whom::read(words, Takes::Players, catalog)?);
    }
    if words.has_more() {
        sound.at = words.position()?;
    }
    if words.has_more() {
        sound.volume = words.float_in([0.0, f32::MAX])?;
    }
    if words.has_more() {
        sound.pitch = words.float_in([0.0, 2.0])?;
    }
    if words.has_more() {
        sound.least = words.float_in([0.0, 1.0])?;
    }
    Ok(Command::Sound(sound))
}

pub(super) fn particles(words: &mut Words<'_>, catalog: &Catalog) -> Result<Command, Fault> {
    words.next()?;
    let name = words.name()?;
    if catalog.known("particle_type", &name).is_none() {
        return Err(words.fault(format!("Unknown particle: {name}")));
    }
    let kind = show::plain_particle(&name, catalog);
    let missing = || Fault::missing(&format!("the particle {name}"));
    let mut it = Particles {
        name: name.clone(),
        kind: kind.ok_or_else(missing)?,
        at: Position::HERE,
        around: Position::HERE,
        speed: 0.0,
        count: 0,
        is_forced: false,
        whom: None,
    };
    if words.has_more() {
        it.at = words.position()?;
    }
    if words.has_more() {
        it.around = words.distances()?;
        it.speed = words.float_in([0.0, f32::MAX])?;
        it.count = words.whole_in([0, i32::MAX])?;
    }
    it.is_forced = words.one_of_or(&[("normal", false), ("force", true)], false)?;
    if words.has_more() {
        it.whom = Some(Whom::read(words, Takes::Players, catalog)?);
    }
    Ok(Command::Particles(it))
}

impl Runner<'_> {
    pub(super) fn run_title(
        &self,
        whom: &Whom,
        title: &Title,
        source: &Source,
    ) -> Result<Phrase, Fault> {
        let numbers = &self.shared.catalog.numbers;
        let shown = match title {
            Title::Large(text) => show::large(text, numbers),
            Title::Small(text) => show::small(text, numbers),
            Title::AboveHand(text) => show::above_hand(text, numbers),
            Title::Times(times) => show::title_times(*times, numbers),
            Title::Clear => show::no_title(false, numbers),
            Title::Reset => show::no_title(true, numbers),
        };
        let players = whom.players(self, source)?;
        for player in &players {
            player.outbox.send(shown.clone());
        }
        let said = match title {
            Title::Large(_) => "show.title",
            Title::Small(_) => "show.subtitle",
            Title::AboveHand(_) => "show.actionbar",
            Title::Times(_) => "times",
            Title::Clear => "cleared",
            Title::Reset => "reset",
        };
        let said = format!("commands.title.{said}");
        Ok(Phrase::of_all(&said, [], told_players(&players), []))
    }

    pub(super) fn run_sound(&self, it: &Sound, source: &Source) -> Result<Phrase, Fault> {
        /// How far from a player it is when it is really too far away to be heard.
        const NEAR: f64 = 2.0;
        let players = match (&it.whom, &source.who) {
            (Some(whom), _) => whom.players(self, source)?,
            (None, Some(One::Player(player))) => vec![player.clone()],
            // Nobody hears it, which is said below.
            (None, _) => Vec::new(),
        };
        let at = it.at.from(source.at);
        let reaches = HEARD * f64::from(it.volume.max(1.0));
        let mut heard_by = Vec::new();
        for player in players {
            let spot = player.spot();
            let ears = [spot.x, spot.y, spot.z];
            let far = far(at, ears);
            let (mut at, mut volume) = (at, it.volume);
            if far > reaches {
                if it.least <= 0.0 {
                    continue;
                }
                for (at, ears) in at.iter_mut().zip(ears) {
                    *at = ears + (*at - ears) / far * NEAR;
                }
                volume = it.least;
            }
            let heard = Heard {
                at,
                of: it.of,
                volume,
                pitch: it.pitch,
            };
            let numbers = &self.shared.catalog.numbers;
            player
                .outbox
                .send(show::named_sound(&it.name, heard, numbers));
            heard_by.push(player);
        }
        let fault = || Fault::new("The sound is too far away to be heard");
        let says = || {
            let sound = [Phrase::plain(&it.name)];
            let said = "commands.playsound.success";
            Phrase::of_all(said, sound, told_players(&heard_by), [])
        };
        (!heard_by.is_empty()).then(says).ok_or_else(fault)
    }

    pub(super) fn run_particles(&self, it: &Particles, source: &Source) -> Result<Phrase, Fault> {
        /// As many as a game can show at once anyway.
        const MOST: i32 = 16_384;
        let at = it.at.from(source.at);
        #[expect(clippy::cast_possible_truncation, reason = "games want them like that")]
        let around = it.around.from([0.0; 3]).map(|far| far as f32);
        let cloud = Cloud {
            at,
            around,
            speed: it.speed,
            count: it.count.min(MOST),
            kind: it.kind,
            is_forced: it.is_forced,
        };
        let shown = show::cloud(&cloud, &self.shared.catalog.numbers);
        let reaches = if it.is_forced { 512.0 } else { SEEN / 2.0 };
        let players = match &it.whom {
            Some(whom) => whom.players(self, source)?,
            None => self.shared.players.all(),
        };
        let mut is_seen = false;
        for player in players {
            let spot = player.spot();
            if far(at, [spot.x, spot.y, spot.z]) <= reaches {
                player.outbox.send(shown.clone());
                is_seen = true;
            }
        }
        let fault = || Fault::new("The particle was not visible for anybody");
        let says = || Phrase::own("commands.particle.success", [Phrase::plain(&it.name)]);
        is_seen.then(says).ok_or_else(fault)
    }
}
