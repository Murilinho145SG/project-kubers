//! A column of the world, 16 blocks wide, and how the game is told of it.

use crate::bytes::{Malformed, Put};

/// The number that the game has for a block in one of its forms.
pub(crate) type State = u16;

/// The lowest block there is, and how many are above it.
pub(crate) const BOTTOM: i32 = -64;
pub(crate) const SECTIONS: usize = 24;
pub(crate) const HEIGHT: usize = SECTIONS * 16;

const AIR: State = 0;
/// Blocks in a cube of 16.
const CUBE: usize = 4096;
/// Full light for a cube, two blocks to a byte.
const LIT: [u8; CUBE / 2] = [0xff; CUBE / 2];
/// The heights that the game asks for: the surface, what stops movement, and
/// the same without leaves.
const HEIGHTMAPS: [i32; 3] = [1, 4, 5];

/// 16 by 16 by 16 blocks. Most are all the same, such as air.
#[derive(Debug, Clone)]
enum Section {
    Same(State),
    Mixed(Box<[State; CUBE]>),
}

/// The blocks of a column.
#[derive(Debug, Clone)]
pub(crate) struct Chunk {
    sections: [Section; SECTIONS],
}

/// A cube of blocks as the game's files have it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Cube {
    /// The forms of blocks that are there.
    pub(crate) kinds: Vec<State>,
    /// Which of them is where, packed. Nothing if there is only one.
    pub(crate) places: Vec<i64>,
}

/// What the game has to be told besides the blocks themselves.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Facts<'a> {
    /// For every state, whether it is water or lava.
    pub(crate) fluids: &'a [bool],
    /// The number of the only biome there is so far.
    pub(crate) biome: i32,
}

impl Facts<'_> {
    fn is_fluid(&self, state: State) -> bool {
        self.fluids.get(usize::from(state)) == Some(&true)
    }
}

/// Where in the column a block is. `x` and `z` are those in the world.
fn index(x: i32, y: i32, z: i32) -> Option<(usize, usize)> {
    let above = usize::try_from(y - BOTTOM)
        .ok()
        .filter(|&above| above < HEIGHT)?;
    let [x, z] = [x, z].map(|at| usize::try_from(at & 15).unwrap_or_default());
    Some((above / 16, (above % 16) << 8 | z << 4 | x))
}

impl Chunk {
    /// A column with nothing in it.
    pub(crate) fn empty() -> Self {
        Self {
            sections: [const { Section::Same(AIR) }; SECTIONS],
        }
    }

    /// A column with the same layers everywhere, from the bottom up.
    pub(crate) fn flat(layers: &[State]) -> Self {
        let mut chunk = Self::empty();
        for (y, &layer) in (BOTTOM..).zip(layers) {
            for at in 0..256 {
                chunk.set(at & 15, y, at >> 4, layer);
            }
        }
        chunk
    }

    /// The block at a place, or nothing above and below the world.
    pub(crate) fn get(&self, x: i32, y: i32, z: i32) -> Option<State> {
        let (section, at) = index(x, y, z)?;
        Some(match &self.sections[section] {
            Section::Same(state) => *state,
            Section::Mixed(states) => states[at],
        })
    }

    /// Puts a block somewhere, and does nothing above and below the world.
    pub(crate) fn set(&mut self, x: i32, y: i32, z: i32, state: State) {
        let Some((section, at)) = index(x, y, z) else {
            return;
        };
        let section = &mut self.sections[section];
        match section {
            Section::Same(same) if *same == state => {}
            Section::Same(same) => {
                let mut states = Box::new([*same; CUBE]);
                states[at] = state;
                *section = Section::Mixed(states);
            }
            Section::Mixed(states) => states[at] = state,
        }
    }

    /// All cubes, from the bottom up.
    pub(crate) fn cubes(&self) -> impl Iterator<Item = Cube> {
        self.sections.iter().map(|section| match section {
            Section::Same(state) => Cube {
                kinds: vec![*state],
                places: Vec::new(),
            },
            Section::Mixed(states) => cube(states),
        })
    }

    /// Puts a cube in place of one of the `SECTIONS`.
    pub(crate) fn set_cube(&mut self, number: usize, cube: &Cube) -> Result<(), Malformed> {
        self.sections[number] = match cube.kinds[..] {
            [] => return Err(Malformed),
            [state] => Section::Same(state),
            _ => {
                let bits = bits_for(cube.kinds.len());
                let mut states = Box::new([AIR; CUBE]);
                let shifts = (0..u64::BITS / bits).map(|number| number * bits);
                let longs = cube.places.iter().map(|long| long.cast_unsigned());
                let mut places = longs.flat_map(|long| shifts.clone().map(move |by| long >> by));
                for state in &mut *states {
                    let place = places.next().ok_or(Malformed)? & ((1 << bits) - 1);
                    let kind = usize::try_from(place).ok();
                    let kind = kind.and_then(|place| cube.kinds.get(place));
                    *state = *kind.ok_or(Malformed)?;
                }
                Section::Mixed(states)
            }
        };
        Ok(())
    }

    /// The lowest free place above all blocks.
    pub(crate) fn top(&self, x: i32, z: i32) -> i32 {
        let at = usize::try_from((z & 15) << 4 | x & 15).unwrap_or_default();
        BOTTOM + i32::try_from(self.heights()[at]).unwrap_or_default()
    }

    /// How many blocks from the bottom up to the highest that is not air, by `z`
    /// and then `x`.
    fn heights(&self) -> [usize; 256] {
        let mut heights = [0; 256];
        for (number, section) in self.sections.iter().enumerate() {
            match section {
                Section::Same(AIR) => {}
                Section::Same(_) => heights = [(number + 1) * 16; 256],
                Section::Mixed(states) => {
                    for (at, _) in states
                        .iter()
                        .enumerate()
                        .filter(|(_, state)| **state != AIR)
                    {
                        heights[at % 256] = number * 16 + at / 256 + 1;
                    }
                }
            }
        }
        heights
    }

    /// Writes all that comes after the column's place in the packet about it.
    pub(crate) fn write(&self, packet: &mut Vec<u8>, facts: Facts<'_>) {
        let heights = self.heights();
        packet.count(HEIGHTMAPS.len());
        // Up to 384, which takes nine bits.
        let longs = pack(heights.iter().map(|&height| height as u64), 9);
        for kind in HEIGHTMAPS {
            packet.var(kind);
            packet.count(longs.len());
            for &long in &longs {
                packet.long(long);
            }
        }

        let mut blocks = Vec::new();
        for section in &self.sections {
            section.write(&mut blocks, facts);
            // One biome for all of it.
            blocks.byte(0);
            blocks.var(facts.biome);
        }
        packet.count(blocks.len());
        packet.raw(&blocks);
        // What blocks hold.
        packet.count(0);
        write_light(packet, &heights);
    }
}

impl Section {
    fn write(&self, blocks: &mut Vec<u8>, facts: Facts<'_>) {
        // Up to 4096, for which a short is enough.
        let count = |count: usize| i16::try_from(count).unwrap_or(i16::MAX);
        match self {
            Self::Same(state) => {
                let all = |is_so: bool| if is_so { count(CUBE) } else { 0 };
                blocks.short(all(*state != AIR));
                blocks.short(all(facts.is_fluid(*state)));
                blocks.byte(0);
                blocks.var((*state).into());
            }
            Self::Mixed(states) => {
                let number = |is_so: &dyn Fn(State) -> bool| {
                    count(states.iter().filter(|state| is_so(**state)).count())
                };
                blocks.short(number(&|state| state != AIR));
                blocks.short(number(&|state| facts.is_fluid(state)));
                write_states(blocks, states, facts.fluids.len());
            }
        }
    }
}

/// How many bits it takes to tell so many kinds apart. The game never takes
/// fewer than four.
fn bits_for(kinds: usize) -> u32 {
    (kinds - 1).bit_width().max(4)
}

/// Lists the kinds that are there, and packs which is where.
fn cube(states: &[State; CUBE]) -> Cube {
    let mut kinds = states.to_vec();
    kinds.sort_unstable();
    kinds.dedup();
    let places = if kinds.len() == 1 {
        Vec::new()
    } else {
        // Every one is there, so the other answer never comes.
        let place = |state| kinds.binary_search(state).unwrap_or_default() as u64;
        pack(states.iter().map(place), bits_for(kinds.len()))
    };
    Cube { kinds, places }
}

/// Writes the blocks by their place in a list of those that are there, or by
/// their own numbers when there are too many kinds.
fn write_states(blocks: &mut Vec<u8>, states: &[State; CUBE], all: usize) {
    /// More kinds than eight bits tell apart are not listed.
    const MOST_LISTED: usize = 256;
    let Cube { kinds, places } = cube(states);
    let places = if kinds.len() > MOST_LISTED {
        let bits = bits_for(all.max(2));
        blocks.byte(bits.to_le_bytes()[0]);
        pack(states.iter().map(|&state| state.into()), bits)
    } else if let [only] = kinds[..] {
        blocks.byte(0);
        blocks.var(only.into());
        places
    } else {
        blocks.byte(bits_for(kinds.len()).to_le_bytes()[0]);
        blocks.count(kinds.len());
        for &kind in &kinds {
            blocks.var(kind.into());
        }
        places
    };
    for &long in &places {
        blocks.long(long);
    }
}

/// Packs numbers into longs, from the lowest bits up. None goes over from one
/// long into the next.
fn pack(numbers: impl Iterator<Item = u64>, bits: u32) -> Vec<i64> {
    let mut packed = Vec::new();
    let mut long = 0;
    let mut used = 0;
    for number in numbers {
        if used + bits > u64::BITS {
            packed.push(long);
            (long, used) = (0, 0);
        }
        long |= number << used;
        used += bits;
    }
    packed.push(long);
    packed.into_iter().map(u64::cast_signed).collect()
}

/// Writes the light of the sky: all of it down to the highest block, and none
/// below. The game works out the rest where something changes.
fn write_light(packet: &mut Vec<u8>, heights: &[usize; 256]) {
    let (mut lit, mut dark) = (0_i64, 0_i64);
    let mut cubes: Vec<[u8; CUBE / 2]> = Vec::new();
    let lowest = heights.iter().copied().min().unwrap_or_default();
    let highest = heights.iter().copied().max().unwrap_or_default();
    // The game also has one cube of light below the world and one above.
    for number in 0..SECTIONS + 2 {
        let (from, to) = (number * 16, number * 16 + 16);
        // Counted from the bottom of the world, from which heights are too.
        if to <= lowest + 16 {
            dark |= 1 << number;
            continue;
        }
        lit |= 1 << number;
        if from >= highest + 16 {
            cubes.push(LIT);
            continue;
        }
        let mut cube = [0; CUBE / 2];
        for at in (0..CUBE).filter(|at| from + at / 256 >= heights[at % 256] + 16) {
            cube[at / 2] |= if at % 2 == 0 { 0x0f } else { 0xf0 };
        }
        cubes.push(cube);
    }
    let masks = [lit, 0, dark, (1 << (SECTIONS + 2)) - 1];
    for mask in masks {
        packet.count(usize::from(mask != 0));
        if mask != 0 {
            packet.long(mask);
        }
    }
    packet.count(cubes.len());
    for cube in cubes {
        packet.count(cube.len());
        packet.raw(&cube);
    }
    // No block gives light so far.
    packet.count(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytes::Take;

    const FACTS: Facts<'_> = Facts {
        fluids: &{
            let mut fluids = [false; 30_000];
            fluids[86] = true;
            fluids
        },
        biome: 5,
    };

    /// Reads the blocks back, the way the game does.
    fn read(chunk: &Chunk) -> Vec<State> {
        let mut packet = Vec::new();
        chunk.write(&mut packet, FACTS);
        let mut packet = Take(&packet);
        for _ in 0..packet.var().unwrap() {
            packet.var().unwrap();
            let longs = packet.var().unwrap();
            packet.raw(usize::try_from(longs).unwrap() * 8).unwrap();
        }
        let length = usize::try_from(packet.var().unwrap()).unwrap();
        let mut blocks = Take(packet.raw(length).unwrap());
        let mut states = Vec::new();
        for _ in 0..SECTIONS {
            let filled = blocks.short().unwrap();
            let wet = blocks.short().unwrap();
            let bits = blocks.byte().unwrap();
            let mut kinds = Vec::new();
            if bits == 0 {
                kinds.push(blocks.var().unwrap());
            } else if bits <= 8 {
                for _ in 0..blocks.var().unwrap() {
                    kinds.push(blocks.var().unwrap());
                }
            }
            let mut section = Vec::new();
            if bits == 0 {
                section = vec![State::try_from(kinds[0]).unwrap(); CUBE];
            }
            while section.len() < CUBE {
                let long = blocks.long().unwrap().cast_unsigned();
                for at in 0..(64 / u32::from(bits)) {
                    let number = long >> (at * u32::from(bits)) & ((1 << bits) - 1);
                    let state = kinds.get(usize::try_from(number).unwrap());
                    let state = if bits <= 8 {
                        u64::try_from(*state.unwrap()).unwrap()
                    } else {
                        number
                    };
                    section.push(State::try_from(state).unwrap());
                }
            }
            section.truncate(CUBE);
            let number = |is_so: fn(State) -> bool| {
                i16::try_from(section.iter().filter(|state| is_so(**state)).count()).unwrap()
            };
            assert_eq!(filled, number(|state| state != AIR));
            assert_eq!(wet, number(|state| state == 86));
            assert_eq!((blocks.byte(), blocks.var()), (Ok(0), Ok(5)));
            states.extend(section);
        }
        assert!(blocks.0.is_empty());
        states
    }

    #[test]
    fn the_game_reads_the_blocks_that_were_put() {
        let mut chunk = Chunk::flat(&[79, 10, 10, 9]);
        chunk.set(-1, 100, 17, 86);
        assert_eq!(chunk.get(15, 100, 1), Some(86));
        let states = read(&chunk);
        assert_eq!(states[..1], [79]);
        assert_eq!(states[3 * 256..=3 * 256 + 255], [9; 256]);
        assert_eq!(states[4 * 256], AIR);
        assert_eq!(states[164 * 256 + 16 + 15], 86);
        assert_eq!(states.iter().filter(|state| **state != AIR).count(), 1025);
    }

    #[test]
    fn any_number_of_kinds_can_be_told() {
        for kinds in [2_u16, 16, 17, 256, 257, 4096] {
            let mut chunk = Chunk::flat(&[]);
            for (at, y) in (0..4096).zip((BOTTOM..BOTTOM + 16).flat_map(|y| [y; 256])) {
                let state = State::try_from(at).unwrap() % kinds + 1;
                chunk.set(at & 15, y, at >> 4 & 15, state);
            }
            let states = read(&chunk);
            for (at, state) in states[..CUBE].iter().enumerate() {
                assert_eq!(usize::from(*state), at % usize::from(kinds) + 1);
            }
        }
    }

    #[test]
    fn there_is_nothing_above_and_below_the_world() {
        let mut chunk = Chunk::flat(&[1]);
        for y in [BOTTOM - 1, 320, i32::MAX - 100, i32::MIN + 100] {
            chunk.set(0, y, 0, 1);
            assert_eq!(chunk.get(0, y, 0), None);
        }
        assert_eq!(chunk.get(0, 319, 0), Some(AIR));
    }
}
