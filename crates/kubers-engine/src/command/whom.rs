//! Whom a command is about: a name, or a sign such as `@a` with what narrows it
//! down between brackets.

use std::sync::Arc;

use super::words::Words;
use super::{Fault, Runner, Source};
use crate::catalog::Catalog;
use crate::chance::Chance;
use crate::mobs::{Marked, far};
use crate::phrase::Phrase;
use crate::players::Player;

const PLAYER: &str = "minecraft:player";
const ITEM: &str = "minecraft:item";

/// Someone or something that a command is about.
#[derive(Debug, Clone)]
pub(super) enum One {
    Player(Arc<Player>),
    Mob(Marked),
    /// What lies around, by the number that games know it by.
    Item(i32, [f64; 3]),
}

impl One {
    pub(super) fn at(&self) -> [f64; 3] {
        match self {
            Self::Player(player) => {
                let spot = player.spot();
                [spot.x, spot.y, spot.z]
            }
            Self::Mob(mob) => mob.at,
            Self::Item(_, at) => *at,
        }
    }

    /// What it is called where commands say what they did.
    pub(super) fn phrase(&self) -> Phrase {
        let of_its_kind = || Catalog::phrase("entity", self.kind());
        self.name().map_or_else(of_its_kind, Phrase::plain)
    }

    fn kind(&self) -> &str {
        match self {
            Self::Player(_) => PLAYER,
            Self::Mob(mob) => &mob.kind.name,
            Self::Item(..) => ITEM,
        }
    }

    /// What it is called, if it is by anything.
    pub(super) fn name(&self) -> Option<&str> {
        match self {
            Self::Player(player) => Some(&player.name),
            Self::Mob(mob) => mob.name.as_deref(),
            Self::Item(..) => None,
        }
    }
}

/// Who it was done to, as far as that is said.
pub(super) fn told(all: &[One]) -> (Phrase, usize) {
    let first = all.first().map(One::phrase);
    (first.unwrap_or_else(|| Phrase::plain("")), all.len())
}

/// The same for players.
pub(super) fn told_players(all: &[Arc<Player>]) -> (Phrase, usize) {
    let first = all.first().map(|player| player.name.as_str());
    (Phrase::plain(first.unwrap_or_default()), all.len())
}

#[derive(Debug, Clone, PartialEq)]
enum Among {
    Players,
    All,
    /// Whoever runs the command.
    Itself,
    Named(String),
    Known(u128),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Order {
    AsTheyCome,
    Nearest,
    Furthest,
    Random,
}

const ORDERS: [(&str, Order); 4] = [
    ("arbitrary", Order::AsTheyCome),
    ("nearest", Order::Nearest),
    ("furthest", Order::Furthest),
    ("random", Order::Random),
];

/// Something that has to be so, or must not be.
#[derive(Debug, Clone, PartialEq)]
struct Test {
    is_about_name: bool,
    is_so: bool,
    text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Whom {
    among: Among,
    tests: Vec<Test>,
    /// What the place is to be instead of where the command is run.
    from: [Option<f64>; 3],
    distance: [f64; 2],
    order: Order,
    most: usize,
}

/// What a command can be about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Takes {
    Players,
    One,
    All,
}

impl Whom {
    fn new(among: Among, order: Order, most: usize) -> Self {
        Self {
            among,
            tests: Vec::new(),
            from: [None; 3],
            distance: [0.0, f64::INFINITY],
            order,
            most,
        }
    }

    /// Reads the next word.
    pub(super) fn read(
        words: &mut Words<'_>,
        takes: Takes,
        catalog: &Catalog,
    ) -> Result<Self, Fault> {
        words.next()?;
        let whom = if words.rest().starts_with('@') {
            if !words.may_select {
                return Err(words.fault("Selector not allowed"));
            }
            Self::sign(words, catalog)?
        } else {
            let start = words.at();
            let name = words.text()?;
            let id = name.replace('-', "");
            match u128::from_str_radix(&id, 16) {
                Ok(id) if name.len() == 36 => Self::new(Among::Known(id), Order::AsTheyCome, 1),
                _ if name.is_empty() || name.len() > 16 => {
                    return Err(words.fault_at(start, "Invalid name or UUID"));
                }
                _ => Self::new(Among::Named(name), Order::AsTheyCome, 1),
            }
        };
        let is_only_players = match whom.among {
            Among::All => {
                let is_it = |it: &Test| !it.is_about_name && it.is_so && it.text == PLAYER;
                whom.tests.iter().any(is_it)
            }
            _ => true,
        };
        if takes == Takes::Players && !is_only_players {
            return Err(words.fault_at(
                0,
                "Only players may be affected by this command, but the provided selector \
                 includes entities",
            ));
        }
        if takes == Takes::One && whom.most > 1 {
            return Err(words.fault_at(
                0,
                "Only one entity is allowed, but the provided selector allows more than one",
            ));
        }
        Ok(whom)
    }

    /// The name, if it is one.
    pub(super) fn named(&self) -> Option<&str> {
        match &self.among {
            Among::Named(name) => Some(name),
            _ => None,
        }
    }

    fn sign(words: &mut Words<'_>, catalog: &Catalog) -> Result<Self, Fault> {
        const ALL: usize = usize::MAX;
        let start = words.at();
        words.skip('@');
        let sign = words.all_while(|letter| !" [".contains(letter));
        let mut whom = match sign {
            "a" => Self::new(Among::Players, Order::AsTheyCome, ALL),
            "e" => Self::new(Among::All, Order::AsTheyCome, ALL),
            "n" => Self::new(Among::All, Order::Nearest, 1),
            "p" => Self::new(Among::Players, Order::Nearest, 1),
            "r" => Self::new(Among::Players, Order::Random, 1),
            "s" => Self::new(Among::Itself, Order::AsTheyCome, 1),
            "" => return Err(words.fault_at(start, "Missing selector type")),
            _ => {
                let says = format!("Unknown selector type '@{sign}'");
                return Err(words.fault_at(start, says));
            }
        };
        if !words.skip('[') {
            return Ok(whom);
        }
        loop {
            words.spaces();
            if words.skip(']') {
                return Ok(whom);
            }
            let start = words.at();
            let name = words.text()?;
            words.spaces();
            if !words.skip('=') {
                let says = format!("Expected value for option '{name}'");
                return Err(words.fault_at(start, says));
            }
            words.spaces();
            whom.narrow(&name, start, words, catalog)?;
            words.spaces();
            if !words.skip(',') && !words.rest().starts_with(']') {
                return Err(words.fault("Expected end of options"));
            }
        }
    }

    fn narrow(
        &mut self,
        name: &str,
        start: usize,
        words: &mut Words<'_>,
        catalog: &Catalog,
    ) -> Result<(), Fault> {
        let not_here = |words: &Words<'_>| {
            Err(words.fault_at(start, format!("Option '{name}' isn't applicable here")))
        };
        match name {
            "x" => self.from[0] = Some(words.decimal()?),
            "y" => self.from[1] = Some(words.decimal()?),
            "z" => self.from[2] = Some(words.decimal()?),
            "distance" => self.distance = distance(words)?,
            "limit" | "sort" if self.among == Among::Itself => return not_here(words),
            "limit" => {
                let start = words.at();
                let most = usize::try_from(words.whole()?).unwrap_or_default();
                if most == 0 {
                    return Err(words.fault_at(start, "Limit must be at least 1"));
                }
                self.most = most;
            }
            "sort" => {
                let start = words.at();
                let sort = words.text()?;
                let order = ORDERS.iter().find(|(name, _)| *name == sort);
                let says = || format!("Invalid or unknown sort type '{sort}'");
                self.order = order.ok_or_else(|| words.fault_at(start, says()))?.1;
            }
            "name" => {
                let is_so = !words.skip('!');
                let text = words.text()?;
                self.tests.push(Test {
                    is_about_name: true,
                    is_so,
                    text,
                });
            }
            "type" if self.among == Among::Players => return not_here(words),
            "type" => {
                let is_so = !words.skip('!');
                let start = words.at();
                let is_group = words.skip('#');
                let kind = words.name()?;
                if !is_group && !catalog.has_entity(&kind) {
                    let says = format!("Invalid or unknown entity type '{kind}'");
                    return Err(words.fault_at(start, says));
                }
                self.tests.push(Test {
                    is_about_name: false,
                    is_so,
                    text: if is_group { format!("#{kind}") } else { kind },
                });
            }
            "advancements" | "dx" | "dy" | "dz" | "gamemode" | "level" | "nbt" | "predicate"
            | "scores" | "tag" | "team" | "x_rotation" | "y_rotation" => {
                return Err(Fault::missing(&format!("the option {name}")));
            }
            _ => return Err(words.fault_at(start, format!("Unknown option '{name}'"))),
        }
        Ok(())
    }

    /// All that there are, which may be nobody.
    pub(super) fn find(&self, runner: &Runner<'_>, source: &Source) -> Vec<One> {
        let mut found = self.among(runner, source);
        let mut from = source.at;
        for (at, other) in from.iter_mut().zip(self.from) {
            *at = other.unwrap_or(*at);
        }
        let catalog = &runner.shared.catalog;
        let [least, most] = self.distance;
        found.retain(|it| {
            let far = far(it.at(), from);
            far >= least && far <= most && self.tests.iter().all(|test| test.is_met(it, catalog))
        });
        let nearest =
            |one: &One, other: &One| far(one.at(), from).total_cmp(&far(other.at(), from));
        match self.order {
            Order::AsTheyCome => {}
            Order::Nearest => found.sort_by(nearest),
            Order::Furthest => found.sort_by(|one, other| nearest(other, one)),
            Order::Random => {
                let mut chance = Chance::new();
                found.sort_by_cached_key(|_| chance.number());
            }
        }
        found.truncate(self.most);
        found
    }

    fn among(&self, runner: &Runner<'_>, source: &Source) -> Vec<One> {
        let shared = runner.shared;
        let players = || shared.players.all().into_iter().map(One::Player);
        let mobs = || shared.mobs.all().into_iter().map(One::Mob);
        match &self.among {
            Among::Players => players().collect(),
            Among::All => {
                let items = shared.ground.all().into_iter();
                let items = items.map(|(id, at)| One::Item(id, at));
                players().chain(mobs()).chain(items).collect()
            }
            Among::Itself => source.who.iter().cloned().collect(),
            Among::Named(name) => {
                let is_it = |it: &One| it.name().is_some_and(|it| it.eq_ignore_ascii_case(name));
                players().filter(is_it).collect()
            }
            Among::Known(id) => match shared.players.find(*id) {
                Some(player) => vec![One::Player(player)],
                None => mobs()
                    .filter(|it| matches!(it, One::Mob(mob) if mob.uuid == *id))
                    .collect(),
            },
        }
    }

    /// The same, but there has to be somebody.
    pub(super) fn some(&self, runner: &Runner<'_>, source: &Source) -> Result<Vec<One>, Fault> {
        let found = self.find(runner, source);
        if found.is_empty() {
            return Err(Fault::new("No entity was found"));
        }
        Ok(found)
    }

    pub(super) fn players(
        &self,
        runner: &Runner<'_>,
        source: &Source,
    ) -> Result<Vec<Arc<Player>>, Fault> {
        let found = self.find(runner, source).into_iter();
        let players = found.filter_map(|it| match it {
            One::Player(player) => Some(player),
            _ => None,
        });
        let players: Vec<_> = players.collect();
        if players.is_empty() {
            return Err(Fault::new("No player was found"));
        }
        Ok(players)
    }
}

impl Test {
    fn is_met(&self, one: &One, catalog: &Catalog) -> bool {
        let is_it = if self.is_about_name {
            one.name().unwrap_or_default() == self.text
        } else if self.text.starts_with('#') {
            let number = catalog.known("entity_type", one.kind());
            number.is_some_and(|number| catalog.is_called("entity_type", number, &self.text))
        } else {
            one.kind() == self.text
        };
        is_it == self.is_so
    }
}

/// Reads one number, or two with dots between them of which one may be missing.
fn distance(words: &mut Words<'_>) -> Result<[f64; 2], Fault> {
    let start = words.at();
    let range = words.all_while(|letter| letter.is_ascii_digit() || ".-".contains(letter));
    let number = |text: &str| {
        let wrong = |_| words.fault_at(start, format!("Invalid double '{text}'"));
        text.parse::<f64>().map_err(wrong)
    };
    let range = match range.split_once("..") {
        _ if matches!(range, "" | "..") => {
            return Err(words.fault_at(start, "Expected value or range of values"));
        }
        None => [number(range)?; 2],
        Some(("", most)) => [0.0, number(most)?],
        Some((least, "")) => [number(least)?, f64::INFINITY],
        Some((least, most)) => [number(least)?, number(most)?],
    };
    if range.iter().any(|it| *it < 0.0) {
        return Err(words.fault_at(start, "Distance cannot be negative"));
    }
    if range[0] > range[1] {
        return Err(words.fault_at(start, "Min cannot be bigger than max"));
    }
    Ok(range)
}
