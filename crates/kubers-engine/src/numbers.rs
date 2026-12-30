//! The numbers of the packets. How each is laid out is known only for one
//! version, so the engine is for that one.

use std::collections::HashMap;

use serde::Deserialize;

use crate::catalog::CatalogError;

/// What the game's report says of a packet.
#[derive(Debug, Deserialize)]
pub(crate) struct Packet {
    protocol_id: i32,
}

/// The packets by the part of the talk they belong to, by who gets them, and by
/// name.
pub(crate) type Report = HashMap<String, HashMap<String, HashMap<String, Packet>>>;

macro_rules! numbers {
    ($($part:ident $way:ident { $($name:ident)* })*) => {
        /// The numbers of the packets that the engine knows. Those that players
        /// get are in `to_player`, those that they send in `from_player`.
        #[derive(Debug)]
        pub(crate) struct Numbers {
            $(pub(crate) $part: $part,)*
        }

        $(
            #[derive(Debug)]
            #[allow(
                non_camel_case_types,
                clippy::struct_field_names,
                reason = "each is named as its field is, and its fields as the game names packets"
            )]
            pub(crate) struct $part {
                $(pub(crate) $name: i32,)*
            }
        )*

        impl Numbers {
            pub(crate) fn read(report: &Report) -> Result<Self, CatalogError> {
                Ok(Self {
                    $($part: $part {
                        $($name: number(report, stringify!($part), stringify!($way), stringify!($name))?,)*
                    },)*
                })
            }
        }
    };
}

numbers! {
    login_to clientbound {
        login_disconnect login_finished login_compression
    }
    login_from serverbound {
        hello login_acknowledged
    }
    configuration_to clientbound {
        custom_payload disconnect finish_configuration ping registry_data select_known_packs
        update_enabled_features update_tags
    }
    configuration_from serverbound {
        client_information custom_payload finish_configuration pong select_known_packs
    }
    play_to clientbound {
        add_entity animate block_changed_ack block_event block_update chunk_batch_finished
        chunk_batch_start clear_titles commands container_close container_set_content container_set_data
        container_set_slot custom_payload damage_event disconnect entity_event entity_position_sync explode forget_level_chunk game_event keep_alive
        level_chunk_with_light level_event level_particles login move_entity_pos_rot open_screen
        player_abilities player_info_remove player_info_update player_position remove_entities remove_mob_effect
        rotate_head set_chunk_cache_center set_cursor_item set_default_spawn_position
        set_entity_data set_entity_motion set_held_slot set_subtitle_text set_time set_title_text set_titles_animation
        sound system_chat take_item_entity update_mob_effect
    }
    play_from serverbound {
        accept_teleportation attack chat chat_command chunk_batch_received client_information
        container_button_click container_click container_close interact keep_alive move_player_pos move_player_pos_rot
        move_player_rot player_abilities player_action player_input set_carried_item set_creative_mode_slot swing
        use_item use_item_on
    }
}

impl Numbers {
    /// The version that the engine knows the packets of.
    pub(crate) const VERSION: &str = "26.1.2";
}

fn number(report: &Report, part: &str, way: &str, name: &str) -> Result<i32, CatalogError> {
    let part = part.split('_').next().unwrap_or(part);
    let packet = report
        .get(part)
        .and_then(|ways| ways.get(way))
        .and_then(|packets| packets.get(&format!("minecraft:{name}")));
    packet
        .map(|packet| packet.protocol_id)
        .ok_or_else(|| CatalogError::Missing(format!("the packet {name}")))
}
