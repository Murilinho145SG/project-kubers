//! `setblock` and `fill`.

use super::words::{Position, Words};
use super::{Command, Fault, Runner, Source};
use crate::bytes::Place;
use crate::catalog::Catalog;
use crate::chunk::State;
use crate::phrase::Phrase;
use crate::players::whole;
use crate::world::ColumnAt;

/// As many blocks as the game fills at once.
const MOST: i64 = 32_768;

/// A block, or a group of them, with what is said of how it stands.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Block {
    /// With a `#` before that of a group.
    name: String,
    properties: Vec<(String, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum How {
    Replace,
    /// Breaks what was there, which leaves something.
    Destroy,
    /// Only where nothing is.
    Keep,
    /// Only the outer sides.
    Outline,
    /// The same, and nothing within.
    Hollow,
}

const ONE: [(&str, How); 4] = [
    ("replace", How::Replace),
    ("strict", How::Replace),
    ("destroy", How::Destroy),
    ("keep", How::Keep),
];
const MANY: [(&str, How); 4] = [
    ("strict", How::Replace),
    ("destroy", How::Destroy),
    ("outline", How::Outline),
    ("hollow", How::Hollow),
];

#[derive(Debug, Clone, PartialEq)]
pub(super) struct SetBlock {
    at: Position,
    new: State,
    how: How,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Fill {
    corners: [Position; 2],
    new: State,
    how: How,
    /// What it takes the place of, if not of everything.
    only: Option<Block>,
}

impl Block {
    /// Reads the next word. Only what others are compared with can be a group.
    pub(super) fn read(
        words: &mut Words<'_>,
        can_be_group: bool,
        catalog: &Catalog,
    ) -> Result<Self, Fault> {
        words.next()?;
        let start = words.at();
        let is_group = words.skip('#');
        if is_group && !can_be_group {
            let says = "Tags aren't allowed here; only actual blocks are";
            return Err(words.fault_at(start, says));
        }
        let name = words.name()?;
        let usual = catalog.states.usual(&name);
        if usual.is_none() && !is_group {
            return Err(words.fault_at(start, format!("Unknown block type '{name}'")));
        }
        let mut properties = Vec::new();
        if words.skip('[') {
            loop {
                words.spaces();
                if words.skip(']') {
                    break;
                }
                let start = words.at();
                let property = words.text()?;
                words.spaces();
                let known = usual.map(|usual| catalog.states.property(usual, &property));
                if known == Some(None) {
                    let says = format!("Block {name} does not have property '{property}'");
                    return Err(words.fault_at(start, says));
                }
                if !words.skip('=') {
                    let says = format!("Expected value for property '{property}' on block {name}");
                    return Err(words.fault(says));
                }
                words.spaces();
                let start = words.at();
                let value = words.text()?;
                let is_one = |usual| catalog.states.with(usual, &property, &value).is_some();
                if !usual.is_none_or(is_one) {
                    let says =
                        format!("Block {name} does not accept '{value}' for {property} property");
                    return Err(words.fault_at(start, says));
                }
                properties.push((property, value));
                words.spaces();
                if !words.skip(',') && !words.rest().starts_with(']') {
                    return Err(words.fault("Expected closing ] for block state properties"));
                }
            }
        }
        if words.rest().starts_with('{') {
            return Err(Fault::missing("blocks with something in them"));
        }
        let sign = if is_group { "#" } else { "" };
        Ok(Self {
            name: format!("{sign}{name}"),
            properties,
        })
    }

    /// The very block, with all that is not said as it usually is.
    fn state(&self, catalog: &Catalog) -> State {
        let states = &catalog.states;
        let usual = states.usual(&self.name).unwrap_or_default();
        let with = |state, (property, value): &(String, String)| {
            states.with(state, property, value).unwrap_or(state)
        };
        self.properties.iter().fold(usual, with)
    }

    pub(super) fn is(&self, state: State, catalog: &Catalog) -> bool {
        let states = &catalog.states;
        let block = states.block(state);
        let is_in_group = || {
            let number = catalog.known("block", block);
            number.is_some_and(|number| catalog.is_called("block", number, &self.name))
        };
        (block == self.name || self.name.starts_with('#') && is_in_group())
            && self
                .properties
                .iter()
                .all(|(name, value)| states.property(state, name) == Some(value))
    }
}

pub(super) fn set_block(words: &mut Words<'_>, catalog: &Catalog) -> Result<Command, Fault> {
    Ok(Command::SetBlock(SetBlock {
        at: words.block_position()?,
        new: Block::read(words, false, catalog)?.state(catalog),
        how: words.one_of_or(&ONE, How::Replace)?,
    }))
}

pub(super) fn fill(words: &mut Words<'_>, catalog: &Catalog) -> Result<Command, Fault> {
    let corners = [words.block_position()?, words.block_position()?];
    let new = Block::read(words, false, catalog)?.state(catalog);
    let mut only = None;
    let how = if words.skip_word("keep") {
        How::Keep
    } else {
        if words.skip_word("replace") && words.has_more() {
            only = Some(Block::read(words, true, catalog)?);
        }
        words.one_of_or(&MANY, How::Replace)?
    };
    Ok(Command::Fill(Fill {
        corners,
        new,
        how,
        only,
    }))
}

impl Runner<'_> {
    /// The block at a position, if somebody sees it.
    pub(super) fn seen(&self, at: Position, source: &Source) -> Result<(Place, State), Fault> {
        let [x, y, z] = at.from(source.at).map(whole);
        let place = Place { x, y, z };
        if !place.is_in_height() {
            return Err(Fault::new("That position is out of this world!"));
        }
        let state = self.shared.world.get_seen(place);
        let state = state.ok_or_else(|| Fault::new("That position is not loaded"))?;
        Ok((place, state))
    }

    pub(super) fn run_set_block(&self, it: &SetBlock, source: &Source) -> Result<Phrase, Fault> {
        let (place, _) = self.seen(it.at, source)?;
        let states = &self.shared.catalog.states;
        let mut old = None;
        let is_done = self.shared.change(place, self.chain, |there| {
            if it.how == How::Keep && !states.is_air(there) {
                return None;
            }
            old = Some(there);
            Some(it.new)
        });
        if !is_done {
            return Err(Fault::new("Could not set the block"));
        }
        if let Some(old) = old.filter(|_| it.how == How::Destroy) {
            self.shared.leave(place, old);
        }
        let with = [place.x, place.y, place.z].map(Phrase::number);
        Ok(Phrase::own("commands.setblock.success", with))
    }

    pub(super) fn run_fill(&self, it: &Fill, source: &Source) -> Result<Phrase, Fault> {
        let [(one, _), (other, _)] = [
            self.seen(it.corners[0], source)?,
            self.seen(it.corners[1], source)?,
        ];
        let sides = [(one.x, other.x), (one.y, other.y), (one.z, other.z)];
        let [x, y, z] = sides.map(|(one, other)| one.min(other)..=one.max(other));
        let count: i64 = [&x, &y, &z]
            .map(|side| i64::from(*side.end()) - i64::from(*side.start()) + 1)
            .iter()
            .product();
        if count > MOST {
            return Err(Fault::new(format!(
                "Too many blocks in the specified area (maximum {MOST}, but specified {count})"
            )));
        }
        let columns: Vec<_> = (x.start() >> 4..=x.end() >> 4)
            .flat_map(|x| (z.start() >> 4..=z.end() >> 4).map(move |z| ColumnAt { x, z }))
            .collect();
        if !columns.iter().all(|at| self.shared.world.is_seen(*at)) {
            return Err(Fault::new("That position is not loaded"));
        }
        let catalog = &self.shared.catalog;
        let is_outside = |place: Place| {
            [(place.x, &x), (place.y, &y), (place.z, &z)]
                .iter()
                .any(|(at, side)| at == side.start() || at == side.end())
        };
        let new = |place: Place, there: State| {
            if it
                .only
                .as_ref()
                .is_some_and(|only| !only.is(there, catalog))
            {
                return None;
            }
            match it.how {
                How::Keep if !catalog.states.is_air(there) => None,
                How::Outline if !is_outside(place) => None,
                How::Hollow if !is_outside(place) => Some(0),
                _ => Some(it.new),
            }
        };
        let mut done = 0;
        for at in columns {
            let within = |side: &std::ops::RangeInclusive<i32>, at: i32| {
                *side.start().max(&(at * 16))..=*side.end().min(&(at * 16 + 15))
            };
            let (x, z) = (within(&x, at.x), within(&z, at.z));
            let places = y.clone().flat_map(|y| {
                let z = z.clone();
                x.clone()
                    .flat_map(move |x| z.clone().map(move |z| Place { x, y, z }))
            });
            let changed = self.shared.change_many(at, places, self.chain, new);
            done += changed.len();
            if it.how == How::Destroy {
                for (place, old) in changed {
                    self.shared.leave(place, old);
                }
            }
        }
        if done == 0 {
            return Err(Fault::new("No blocks were filled"));
        }
        let with = [Phrase::number(done)];
        Ok(Phrase::own("commands.fill.success", with))
    }
}
