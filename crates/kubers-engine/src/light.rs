//! The light of the sky, as games are told of it with a column. They work out the
//! rest by themselves where something changes.

use std::collections::BTreeMap;

use crate::bytes::Put;
use crate::chunk::{CUBE, SECTIONS};
use crate::shapes::{Shape, shape_of};

/// Full light for a cube, two blocks to a byte.
const LIT: [u8; CUBE / 2] = [0xff; CUBE / 2];
/// Kinds that fill their place and let light through nevertheless.
const CLEAR: &str = "barrier beacon chorus_flower chorus_plant copper_golem_statue decorated_pot \
    dragon_egg half_transparent honey ice iron_bars mangrove_leaves mangrove_roots shulker_box \
    slime spawner stained_glass stained_glass_pane structure_void tinted_particle_leaves \
    transparent trial_spawner untinted_particle_leaves vault waterlogged_transparent \
    weathering_copper_bar weathering_copper_grate";
/// Kinds that have light in their place, and let none further down.
const ROOFS: &str = "dirt_path farmland slab stair weathering_copper_slab weathering_copper_stair";

/// What a block does to the light that comes from above: nothing, or it stops it
/// below itself (0) or already above (1).
pub(crate) fn light_of(kind: &str, properties: &BTreeMap<String, String>) -> Option<usize> {
    let is_one_of = |kinds: &str| kinds.split(' ').any(|it| it == kind);
    let is_whole = shape_of(kind, properties) == Some(Shape::WHOLE);
    if kind == "slab" && is_whole {
        Some(1)
    } else if is_one_of(ROOFS) {
        Some(0)
    } else {
        (is_whole && !is_one_of(CLEAR)).then_some(1)
    }
}

/// Writes the light of the sky: all of it down to the highest block that stops it,
/// and none below.
pub(crate) fn write_light(packet: &mut Vec<u8>, heights: &[usize; 256]) {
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

    #[test]
    fn what_does_not_fill_its_place_has_light_in_it() {
        let light = |kind: &str| light_of(kind, &BTreeMap::new());
        for (kind, expected) in [
            ("block", Some(1)),
            ("chest", None),
            ("transparent", None),
            ("torch", None),
            ("stair", Some(0)),
        ] {
            assert_eq!(light(kind), expected, "{kind}");
        }
        let double = [("type".to_owned(), "double".to_owned())].into();
        assert_eq!(light_of("slab", &double), Some(1));
    }
}
