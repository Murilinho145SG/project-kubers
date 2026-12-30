//! Files like those that a real game writes about itself.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

use kubers_engine::Sources;
use serde_json::json;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::game::{
    BUCKET, CHEST, CHEST_ITEM, DAMAGE, DYE, ITEM, LARGE, SMALL, STONE_ITEM, WATER, WATER_BUCKET,
    WATER_STATE,
};

const PROTOCOL: i32 = 775;

type Packets = (&'static str, &'static str, &'static [&'static str]);

/// The packets of the made-up game, each numbered by its place.
const PACKETS: [Packets; 6] = [
    (
        "login",
        "clientbound",
        &["login_disconnect", "login_finished", "login_compression"],
    ),
    ("login", "serverbound", &["hello", "login_acknowledged"]),
    (
        "configuration",
        "clientbound",
        &[
            "custom_payload",
            "disconnect",
            "finish_configuration",
            "ping",
            "registry_data",
            "select_known_packs",
            "update_enabled_features",
            "update_tags",
        ],
    ),
    (
        "configuration",
        "serverbound",
        &[
            "client_information",
            "custom_payload",
            "finish_configuration",
            "pong",
            "select_known_packs",
        ],
    ),
    (
        "play",
        "clientbound",
        &[
            "add_entity",
            "animate",
            "block_changed_ack",
            "block_event",
            "block_update",
            "chunk_batch_finished",
            "chunk_batch_start",
            "clear_titles",
            "commands",
            "container_close",
            "container_set_content",
            "container_set_data",
            "container_set_slot",
            "custom_payload",
            "damage_event",
            "disconnect",
            "entity_event",
            "entity_position_sync",
            "explode",
            "forget_level_chunk",
            "game_event",
            "keep_alive",
            "level_chunk_with_light",
            "level_event",
            "level_particles",
            "login",
            "move_entity_pos_rot",
            "open_screen",
            "player_abilities",
            "player_info_remove",
            "player_info_update",
            "player_position",
            "remove_entities",
            "remove_mob_effect",
            "rotate_head",
            "set_chunk_cache_center",
            "set_cursor_item",
            "set_default_spawn_position",
            "set_entity_data",
            "set_entity_motion",
            "set_held_slot",
            "set_subtitle_text",
            "set_time",
            "set_title_text",
            "set_titles_animation",
            "sound",
            "system_chat",
            "take_item_entity",
            "update_mob_effect",
        ],
    ),
    (
        "play",
        "serverbound",
        &[
            "accept_teleportation",
            "attack",
            "chat",
            "chat_command",
            "chunk_batch_received",
            "client_information",
            "container_button_click",
            "container_click",
            "container_close",
            "interact",
            "keep_alive",
            "move_player_pos",
            "move_player_pos_rot",
            "move_player_rot",
            "player_abilities",
            "player_action",
            "player_input",
            "set_carried_item",
            "set_creative_mode_slot",
            "swing",
            "use_item",
            "use_item_on",
        ],
    ),
];

pub(crate) fn number(part: &str, way: &str, name: &str) -> u8 {
    let (.., names) = PACKETS
        .iter()
        .find(|(a_part, a_way, _)| (*a_part, *a_way) == (part, way))
        .unwrap();
    let at = names.iter().position(|a_name| *a_name == name);
    u8::try_from(at.unwrap_or_else(|| panic!("no packet {name}"))).unwrap()
}

/// What the made-up game says of its chests.
fn chest() -> serde_json::Value {
    let mut states = Vec::new();
    for facing in ["north", "south", "west", "east"] {
        for half in ["single", "left", "right"] {
            let id = usize::from(CHEST) + states.len();
            let properties = json!({ "facing": facing, "type": half });
            states
                .push(json!({ "id": id, "properties": properties, "default": states.is_empty() }));
        }
    }
    json!({ "definition": { "type": "minecraft:chest" }, "states": states })
}

/// How well blocks stand explosions, as the real game has it.
fn resistances() -> serde_json::Value {
    json!({
        "minecraft:bedrock": 3_600_000.0,
        "minecraft:dirt": 0.5,
        "minecraft:grass_block": 0.6,
        "minecraft:stone": 6.0,
        "minecraft:chest": 2.5,
    })
}

/// How it says some things in English.
const ENGLISH: &str = r#"{
    "block.minecraft.stone": "Stone",
    "chat.square_brackets": "[%s]",
    "chat.type.admin": "[%s: %s]",
    "commands.give.success.single": "Gave %s %s to %s"
}"#;

/// The commands, as the real game writes them.
fn commands() -> serde_json::Value {
    let level = |level: &str| {
        json!({
            "type": "minecraft:require",
            "permission": { "type": "minecraft:command_level", "level": level },
        })
    };
    let for_builders = |children: serde_json::Value| json!({ "type": "literal", "children": children, "permissions": level("gamemasters") });
    let players = json!({ "type": "players", "amount": "multiple" });
    let count = json!({
        "type": "argument", "parser": "brigadier:integer", "properties": { "min": 1 },
        "executable": true,
    });
    let item = json!({
        "type": "argument", "parser": "minecraft:item_stack", "executable": true,
        "children": { "count": count },
    });
    let mut all: HashMap<&str, serde_json::Value> = [
        "clear",
        "damage",
        "effect",
        "fill",
        "gamemode",
        "kill",
        "particle",
        "playsound",
        "say",
        "setblock",
        "summon",
        "teleport",
        "tellraw",
        "time",
        "title",
        "weather",
        "bossbar",
        "gamerule",
    ]
    .map(|name| (name, for_builders(json!({}))))
    .into();
    let targets = json!({
        "type": "argument", "parser": "minecraft:entity", "properties": players,
        "children": { "item": item },
    });
    all.insert("give", for_builders(json!({ "targets": targets })));
    all.insert(
        "execute",
        for_builders(json!({
            "run": { "type": "literal" },
            "store": { "type": "literal", "executable": true },
        })),
    );
    let mut other_name = for_builders(json!({}));
    other_name["redirect"] = json!(["teleport"]);
    all.insert("tp", other_name);
    for name in ["msg", "tell", "w", "list"] {
        all.insert(name, json!({ "type": "literal", "executable": true }));
    }
    for (name, who) in [
        ("op", "admins"),
        ("deop", "admins"),
        ("kick", "admins"),
        ("stop", "owners"),
        ("save-all", "owners"),
    ] {
        all.insert(
            name,
            json!({ "type": "literal", "executable": true, "permissions": level(who) }),
        );
    }
    json!({ "type": "root", "children": all })
}

/// The number of each packet, as the real game writes it.
fn packets() -> serde_json::Value {
    let mut packets: HashMap<&str, HashMap<&str, serde_json::Value>> = HashMap::new();
    for (part, way, names) in PACKETS {
        let numbered = names.iter().enumerate();
        let numbered = numbered.map(|(at, name)| {
            let name = format!("minecraft:{name}");
            (name, json!({ "protocol_id": at }))
        });
        let ways = packets.entry(part).or_default();
        ways.insert(way, numbered.collect());
    }
    json!(packets)
}

/// Writes what the made-up game says of itself.
pub(crate) fn sources(folder: &Path, version: &str) -> Sources {
    let levels: Vec<_> = (0..16)
        .map(|level| {
            let properties = json!({ "level": level.to_string() });
            json!({ "id": WATER_STATE + level, "properties": properties, "default": level == 0 })
        })
        .collect();
    let water = json!({ "definition": { "type": "minecraft:liquid" }, "states": levels });
    let names = ["air", "bedrock", "dirt", "grass_block", "stone"];
    let mut blocks: HashMap<_, _> = names
        .iter()
        .enumerate()
        .map(|(id, name)| {
            let kind = if *name == "air" { "air" } else { "block" };
            let block = json!({
                "definition": { "type": format!("minecraft:{kind}") },
                "states": [{ "id": id, "default": true }],
            });
            (format!("minecraft:{name}"), block)
        })
        .collect();
    blocks.insert("minecraft:chest".to_owned(), chest());
    blocks.insert("minecraft:water".to_owned(), water);
    let numbered = names.iter().chain(&["chest", "water"]).enumerate();
    let numbered: HashMap<_, _> = numbered
        .map(|(id, name)| (format!("minecraft:{name}"), json!({ "protocol_id": id })))
        .collect();
    let registries = json!({
        "minecraft:block": { "entries": numbered },
        "minecraft:item": { "entries": {
            "minecraft:air": { "protocol_id": 0 },
            "minecraft:stone": { "protocol_id": STONE_ITEM },
            "minecraft:chest": { "protocol_id": CHEST_ITEM },
            "minecraft:bucket": { "protocol_id": BUCKET },
            "minecraft:water_bucket": { "protocol_id": WATER_BUCKET },
        }},
        "minecraft:command_argument_type": { "entries": {
            "brigadier:string": { "protocol_id": 5 },
            "brigadier:integer": { "protocol_id": 3 },
            "minecraft:entity": { "protocol_id": 6 },
            "minecraft:item_stack": { "protocol_id": 14 },
        } },
        "minecraft:fluid": { "entries": {
            "minecraft:empty": { "protocol_id": 0 },
            "minecraft:water": { "protocol_id": WATER },
            "minecraft:flowing_water": { "protocol_id": 1 },
        }},
        "minecraft:data_component_type": { "entries": {
            "minecraft:custom_data": { "protocol_id": 0 },
            "minecraft:damage": { "protocol_id": DAMAGE },
            "minecraft:dye": { "protocol_id": DYE },
        } },
        "minecraft:block_entity_type": { "entries": {
            "minecraft:chest": { "protocol_id": 1 },
        } },
        "minecraft:menu": { "entries": {
            "minecraft:generic_9x3": { "protocol_id": SMALL },
            "minecraft:generic_9x6": { "protocol_id": LARGE },
        } },
        "minecraft:entity_type": { "entries": {
            "minecraft:pig": { "protocol_id": 2 },
            "minecraft:item": { "protocol_id": ITEM },
            "minecraft:player": { "protocol_id": 3 },
        } },
    });
    for (name, report) in [
        ("resistances", resistances()),
        ("packets", packets()),
        ("blocks", json!(blocks)),
        ("registries", registries),
        ("commands", commands()),
    ] {
        let file = folder.join(name).with_extension("json");
        fs::write(file, report.to_string()).unwrap();
    }
    let jar = folder.join("server.jar");
    let mut zip = ZipWriter::new(File::create(&jar).unwrap());
    let about =
        json!({ "name": version, "protocol_version": PROTOCOL, "world_version": 1 }).to_string();
    for (name, text) in [
        ("version.json", about.as_str()),
        ("data/minecraft/worldgen/biome/plains.json", "{}"),
        ("data/minecraft/dimension_type/overworld.json", "{}"),
        ("data/minecraft/world_clock/overworld.json", "{}"),
        ("assets/minecraft/lang/en_us.json", ENGLISH),
    ] {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    Sources {
        reports: folder.to_owned(),
        jar,
    }
}
