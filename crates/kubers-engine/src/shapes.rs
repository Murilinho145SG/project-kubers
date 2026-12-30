//! How much of its place each block fills, for what falls on it. The game keeps
//! that in its code, and tells only of which kind a block is. So this is a
//! simple likeness: how high a block begins and ends, over all of its place.

use std::collections::BTreeMap;

/// From where to where a block goes, in sixteenths of its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Shape {
    pub(crate) bottom: u8,
    pub(crate) top: u8,
}

impl Shape {
    pub(crate) const WHOLE: Self = Self::up_to(16);

    pub(crate) const fn up_to(top: u8) -> Self {
        Self { bottom: 0, top }
    }
}

/// Kinds that nothing can lie on, or that are so thin that most falls beside
/// them.
const NOTHING: &str = "air amethyst_cluster attached_stem bamboo_sapling bamboo_stalk banner base_coral_fan \
    base_coral_plant base_coral_wall_fan beetroot big_dripleaf_stem bubble_column bush \
    button cactus_flower candle carrot cave_vines cave_vines_plant ceiling_hanging_sign \
    chain cocoa coral_fan coral_plant coral_wall_fan crop detector_rail door \
    double_plant dry_vegetation end_gateway end_portal end_rod eyeblossom fire \
    firefly_bush flower flower_bed flower_pot frogspawn glow_lichen hanging_moss \
    hanging_roots kelp kelp_plant ladder lantern leaf_litter lever light lightning_rod \
    liquid mangrove_propagule mossy_carpet multiface mushroom nether_fungus \
    nether_portal nether_roots nether_sprouts nether_wart piglinwallskull pitcher_crop \
    player_head player_wall_head pointed_dripstone potato powder_snow powered_rail \
    pressure_plate rail redstone_torch redstone_wall_torch redstone_wire sapling \
    sculk_vein sea_pickle seagrass short_dry_grass skull small_dripleaf soul_fire \
    spore_blossom standing_sign stem structure_void sugar_cane sweet_berry_bush \
    tall_dry_grass tall_flower tall_grass tall_seagrass torch torchflower_crop \
    trip_wire_hook tripwire turtle_egg twisting_vines twisting_vines_plant vine \
    wall_banner wall_hanging_sign wall_sign wall_skull wall_torch web weeping_vines \
    weeping_vines_plant weighted_pressure_plate wither_rose wither_skull \
    wither_wall_skull";

/// The shape of a form of a block, or nothing if things fall through it. `kind`
/// is without `minecraft:`.
pub(crate) fn shape_of(kind: &str, properties: &BTreeMap<String, String>) -> Option<Shape> {
    let is = |name: &str, value: &str| properties.get(name).is_some_and(|it| it == value);
    // Copper that ages has kinds of its own.
    let kind = kind.strip_prefix("weathering_copper_").unwrap_or(kind);
    let height = match kind {
        "slab" if is("type", "bottom") => 8,
        "slab" if is("type", "top") => return Some(Shape { bottom: 8, top: 16 }),
        "trapdoor" | "trap_door" | "fence_gate" | "door" if is("open", "true") => return None,
        "trapdoor" | "trap_door" if is("half", "bottom") => 3,
        "trapdoor" | "trap_door" => {
            return Some(Shape {
                bottom: 13,
                top: 16,
            });
        }
        "fence" | "fence_gate" | "wall" => 24,
        "snow_layer" => {
            let layers = properties.get("layers").and_then(|it| it.parse().ok());
            // The first one is walked through.
            match layers.unwrap_or(1_u8).saturating_sub(1).min(7) * 2 {
                0 => return None,
                height => height,
            }
        }
        "wool_carpet" | "carpet" | "lily_pad" => 1,
        "mossy_carpet" if is("bottom", "true") => 1,
        "comparator" | "repeater" => 2,
        "daylight_detector" => 6,
        "campfire" => 7,
        "cake" | "calibrated_sculk_sensor" | "sculk_sensor" | "sculk_shrieker" => 8,
        "bed" | "stonecutter" => 9,
        "enchantment_table" => 12,
        "end_portal_frame" => 13,
        "chest" | "copper_chest" | "ender_chest" | "mud" | "soul_sand" | "trapped_chest" => 14,
        "cactus" | "dirt_path" | "farmland" | "honey" => 15,
        _ if NOTHING.split(' ').any(|it| it == kind) => return None,
        _ => return Some(Shape::WHOLE),
    };
    Some(Shape::up_to(height))
}

#[cfg(test)]
mod tests {
    use super::{Shape, shape_of};

    #[test]
    fn blocks_are_as_high_as_in_the_game() {
        let shape = |kind: &str, name: &str, value: &str| {
            shape_of(kind, &[(name.to_owned(), value.to_owned())].into())
        };
        assert_eq!(shape("block", "", ""), Some(Shape::WHOLE));
        assert_eq!(shape("slab", "type", "double"), Some(Shape::WHOLE));
        assert_eq!(shape("slab", "type", "bottom"), Some(Shape::up_to(8)));
        assert_eq!(
            shape("weathering_copper_slab", "type", "bottom"),
            Some(Shape::up_to(8))
        );
        assert_eq!(shape("snow_layer", "layers", "1"), None);
        assert_eq!(shape("snow_layer", "layers", "3"), Some(Shape::up_to(4)));
        assert_eq!(shape("torch", "", ""), None);
        assert_eq!(shape("fence_gate", "open", "true"), None);
    }
}
