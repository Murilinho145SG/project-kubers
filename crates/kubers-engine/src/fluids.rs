//! The fluids that there are, and what of a place each block leaves to them.

use kubers_core::KrsFluid;

use crate::chunk::State;

/// The places of the game's own among all fluids.
pub(crate) const WATER: usize = 0;
pub(crate) const LAVA: usize = 1;
/// Tells how far a fluid is from where it comes from.
pub(crate) const LEVEL: &str = "level";
/// How much there is in a place that is full.
pub(crate) const FULL: u8 = 8;

/// Kinds that a fluid takes the place of where it flows, as the game's own code
/// answers for them. It does not write that down.
const WASHED: &str = "air attached_stem azalea bamboo_sapling beetroot bush button cactus_flower carpet \
    carrot cave_vines cave_vines_plant chorus_flower chorus_plant cocoa comparator crop \
    double_plant dry_vegetation end_rod eyeblossom fire firefly_bush flower flower_bed \
    flower_pot frogspawn hanging_moss leaf_litter lever lily_pad liquid mossy_carpet mushroom \
    nether_fungus nether_roots nether_sprouts nether_wart piglinwallskull pitcher_crop \
    player_head player_wall_head potato powder_snow redstone_torch redstone_wall_torch \
    redstone_wire repeater sapling short_dry_grass skull snow_layer soul_fire spore_blossom \
    stem sweet_berry_bush tall_dry_grass tall_flower tall_grass torch torchflower_crop \
    trip_wire_hook tripwire twisting_vines twisting_vines_plant vine wall_skull wall_torch web \
    weeping_vines weeping_vines_plant wither_rose wither_skull wither_wall_skull wool_carpet";
/// Kinds that are always full of water.
const WET: &str = "bubble_column kelp kelp_plant seagrass tall_seagrass";

/// A fluid, with the block that it is in the world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Fluid {
    /// What it is called where it comes from. The block is called that too.
    pub(crate) name: String,
    /// What it is called where it flows.
    pub(crate) flowing: String,
    /// The item that has it.
    pub(crate) bucket: String,
    /// Whether it flows like lava, and not like water.
    pub(crate) is_thick: bool,
    /// The forms of the block, by the level that they say.
    pub(crate) forms: [State; 16],
}

impl Fluid {
    fn of_the_game(name: &str, is_thick: bool) -> Self {
        Self {
            name: format!("minecraft:{name}"),
            flowing: format!("minecraft:flowing_{name}"),
            bucket: format!("minecraft:{name}_bucket"),
            is_thick,
            forms: [0; 16],
        }
    }

    /// Those that every world has, in the order of [`WATER`] and [`LAVA`].
    pub(crate) fn all_of_the_game() -> Vec<Self> {
        vec![
            Self::of_the_game("water", false),
            Self::of_the_game("lava", true),
        ]
    }

    pub(crate) fn of_a_mod(id: &str, about: &KrsFluid) -> Self {
        Self {
            name: format!("{id}:{}", about.id),
            flowing: format!("{id}:{}_flowing", about.id),
            bucket: format!("{id}:{}", about.bucket),
            is_thick: about.is_thick,
            forms: [0; 16],
        }
    }

    /// The sounds of filling a bucket with it and of emptying that.
    pub(crate) fn sounds(&self) -> [&'static str; 2] {
        if self.is_thick {
            ["item.bucket.fill_lava", "item.bucket.empty_lava"]
        } else {
            ["item.bucket.fill", "item.bucket.empty"]
        }
    }

    /// How much less there is of it with every block that it flows.
    pub(crate) fn loss(&self) -> u8 {
        if self.is_thick { 2 } else { 1 }
    }

    /// The ticks that it takes to flow by a block.
    pub(crate) fn delay(&self) -> u64 {
        if self.is_thick { 30 } else { 5 }
    }

    /// How many blocks away it finds a way down.
    pub(crate) fn sight(&self) -> u8 {
        if self.is_thick { 2 } else { 4 }
    }
}

/// How much of which fluid is in a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Liquid {
    /// Its place among all fluids.
    pub(crate) fluid: usize,
    /// Up to [`FULL`].
    pub(crate) amount: u8,
    /// Whether it comes from there, and does not flow in.
    pub(crate) is_source: bool,
    /// Whether it comes from above.
    pub(crate) falls: bool,
    /// Whether it is all that is there, and not in another block.
    pub(crate) is_alone: bool,
}

impl Liquid {
    pub(crate) const fn source(fluid: usize) -> Self {
        Self {
            fluid,
            amount: FULL,
            is_source: true,
            falls: false,
            is_alone: true,
        }
    }

    pub(crate) fn flowing(fluid: usize, amount: u8, falls: bool) -> Self {
        Self {
            amount,
            is_source: false,
            falls,
            ..Self::source(fluid)
        }
    }

    /// What a block with such a level is full of.
    pub(crate) fn of_level(fluid: usize, level: usize) -> Self {
        match u8::try_from(level) {
            Ok(0) => Self::source(fluid),
            Ok(level @ 1..FULL) => Self::flowing(fluid, FULL - level, false),
            _ => Self::flowing(fluid, FULL, true),
        }
    }

    pub(crate) fn level(self) -> usize {
        let missing = FULL - self.amount.min(FULL);
        usize::from(if self.falls { missing + FULL } else { missing })
    }
}

fn is_one_of(kinds: &str, kind: &str) -> bool {
    kinds.split(' ').any(|it| it == kind)
}

/// Whether a fluid takes the place of blocks of a kind.
pub(crate) fn is_washed(kind: &str) -> bool {
    is_one_of(WASHED, kind)
}

/// Whether blocks of a kind are always full of water.
pub(crate) fn is_wet(kind: &str) -> bool {
    is_one_of(WET, kind)
}
