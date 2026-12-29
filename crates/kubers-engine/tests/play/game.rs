//! A game that plays without showing anything, and files like those that a real
//! one writes about itself.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::Duration;

use flate2::read::ZlibDecoder;
use kubers_engine::Sources;
use serde_json::json;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

pub(crate) const STONE_ITEM: u8 = 1;
pub(crate) const STONE_STATE: u8 = 4;
/// Something special about an item that the engine understands, and something that
/// it does not.
pub(crate) const DAMAGE: u8 = 3;
pub(crate) const DYE: u8 = 43;
/// The number of items among creatures and things.
pub(crate) const ITEM: u8 = 1;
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
            "block_update",
            "chunk_batch_finished",
            "chunk_batch_start",
            "commands",
            "container_set_content",
            "container_set_slot",
            "disconnect",
            "entity_event",
            "entity_position_sync",
            "forget_level_chunk",
            "game_event",
            "keep_alive",
            "level_chunk_with_light",
            "level_event",
            "level_particles",
            "login",
            "move_entity_pos_rot",
            "player_abilities",
            "player_info_remove",
            "player_info_update",
            "player_position",
            "remove_entities",
            "rotate_head",
            "set_chunk_cache_center",
            "set_default_spawn_position",
            "set_entity_data",
            "set_entity_motion",
            "set_held_slot",
            "set_subtitle_text",
            "set_time",
            "set_title_text",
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
            "chat",
            "chat_command",
            "chunk_batch_received",
            "client_information",
            "keep_alive",
            "move_player_pos",
            "move_player_pos_rot",
            "move_player_rot",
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

fn number(part: &str, way: &str, name: &str) -> u8 {
    let (.., names) = PACKETS
        .iter()
        .find(|(a_part, a_way, _)| (*a_part, *a_way) == (part, way))
        .unwrap();
    let at = names.iter().position(|a_name| *a_name == name);
    u8::try_from(at.unwrap_or_else(|| panic!("no packet {name}"))).unwrap()
}

/// Writes what the made-up game says of itself.
pub(crate) fn sources(folder: &Path, version: &str) -> Sources {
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
    let names = ["air", "bedrock", "dirt", "grass_block", "stone"];
    let blocks: HashMap<_, _> = names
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
    let numbered = names.iter().enumerate();
    let numbered: HashMap<_, _> = numbered
        .map(|(id, name)| (format!("minecraft:{name}"), json!({ "protocol_id": id })))
        .collect();
    let registries = json!({
        "minecraft:block": { "entries": numbered },
        "minecraft:item": { "entries": {
            "minecraft:air": { "protocol_id": 0 },
            "minecraft:stone": { "protocol_id": STONE_ITEM },
        }},
        "minecraft:data_component_type": { "entries": {
            "minecraft:custom_data": { "protocol_id": 0 },
            "minecraft:damage": { "protocol_id": DAMAGE },
            "minecraft:dye": { "protocol_id": DYE },
        } },
        "minecraft:entity_type": { "entries": {
            "minecraft:item": { "protocol_id": ITEM },
            "minecraft:player": { "protocol_id": 3 },
        } },
    });
    for (name, report) in [
        ("packets", json!(packets)),
        ("blocks", json!(blocks)),
        ("registries", registries),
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

fn put_var(to: &mut Vec<u8>, number: usize) {
    let mut left = number;
    while left > 0x7f {
        to.push(u8::try_from(left & 0x7f).unwrap() | 0x80);
        left >>= 7;
    }
    to.push(u8::try_from(left).unwrap());
}

fn put_string(to: &mut Vec<u8>, text: &str) {
    put_var(to, text.len());
    to.extend(text.as_bytes());
}

/// A place in the world as the game writes it.
pub(crate) fn place(x: i64, y: i64, z: i64) -> [u8; 8] {
    (((x & 0x3ff_ffff) << 38) | ((z & 0x3ff_ffff) << 12) | (y & 0xfff)).to_be_bytes()
}

/// Reads such a place, and gives what comes after it.
pub(crate) fn take_place(packet: &[u8]) -> ((i64, i64, i64), &[u8]) {
    let (place, rest) = packet.split_first_chunk().unwrap();
    let place = i64::from_be_bytes(*place);
    ((place >> 38, place << 52 >> 52, place << 26 >> 38), rest)
}

/// Reads where something is.
pub(crate) fn take_at(packet: &[u8]) -> [f64; 3] {
    let at = |axis: usize| packet[axis * 8..][..8].try_into().unwrap();
    [0, 1, 2].map(|axis| f64::from_be_bytes(at(axis)))
}

/// One that plays.
#[derive(Debug)]
pub(crate) struct Game {
    stream: TcpStream,
    is_compressing: bool,
    /// Where the server put the player.
    pub(crate) at: [f64; 3],
}

impl Game {
    fn connect(address: SocketAddr, protocol: usize, intention: u8) -> Self {
        let stream = TcpStream::connect(address).unwrap();
        let limit = Some(Duration::from_secs(15));
        stream.set_read_timeout(limit).unwrap();
        let mut game = Self {
            stream,
            is_compressing: false,
            at: [0.0; 3],
        };
        let mut greeting = Vec::new();
        put_var(&mut greeting, protocol);
        put_string(&mut greeting, "localhost");
        greeting.extend([0, 0, intention]);
        game.put(0, &greeting);
        game
    }

    /// Asks what the list of servers shows.
    pub(crate) fn ask(address: SocketAddr) -> String {
        let mut game = Self::connect(address, 0, 1);
        game.put(0, &[]);
        let (_, status) = game.next().unwrap();
        game.put(1, &7_i64.to_be_bytes());
        assert_eq!(game.next().unwrap(), (1, 7_i64.to_be_bytes().to_vec()));
        String::from_utf8_lossy(&status).into_owned()
    }

    /// Sends anything at all, and does not wait for an answer.
    pub(crate) fn shout(address: SocketAddr, bytes: &[u8]) {
        let mut stream = TcpStream::connect(address).unwrap();
        stream.write_all(bytes).unwrap();
    }

    /// Asks to be let in, and gives the words of a refusal.
    pub(crate) fn knock(address: SocketAddr, protocol: usize, name: &str) -> Result<Self, String> {
        let mut game = Self::connect(address, protocol, 2);
        let mut hello = Vec::new();
        put_string(&mut hello, name);
        hello.extend([0; 16]);
        game.put(number("login", "serverbound", "hello"), &hello);
        let (id, words) = game.next().unwrap();
        if id == number("login", "clientbound", "login_disconnect") {
            return Err(String::from_utf8_lossy(&words).into_owned());
        }
        game.is_compressing = true;
        let (id, _) = game.next().unwrap();
        assert_eq!(id, number("login", "clientbound", "login_finished"));
        game.put(number("login", "serverbound", "login_acknowledged"), &[]);
        Ok(game)
    }

    /// Joins, up to the place where the player stands.
    pub(crate) fn join(address: SocketAddr, name: &str) -> Self {
        let mut game = Self::knock(address, 775, name).unwrap();
        game.configure(true).unwrap();
        let packet = game.wait_for("player_position", |_| true);
        // Behind the number that it goes by.
        game.at = take_at(&packet[1..]);
        game.send("accept_teleportation", &[0]);
        game
    }

    /// Hears all that the server says before the world, and gives the words of a
    /// refusal. Only a game with kubers knows what mods need.
    pub(crate) fn configure(&mut self, has_kubers: bool) -> Result<(), String> {
        let own = |name| number("configuration", "serverbound", name);
        let theirs = |name| number("configuration", "clientbound", name);
        let mut information = Vec::new();
        put_string(&mut information, "en_us");
        information.push(8);
        self.put(own("client_information"), &information);
        loop {
            let (id, packet) = self.next().unwrap();
            if id == theirs("select_known_packs") {
                self.put(own("select_known_packs"), &packet);
            } else if id == theirs("ping") {
                if has_kubers {
                    let mut known = Vec::new();
                    put_string(&mut known, "neoforge:register");
                    known.push(0);
                    self.put(own("custom_payload"), &known);
                }
                self.put(own("pong"), &packet);
            } else if id == theirs("disconnect") {
                return Err(String::from_utf8_lossy(&packet).into_owned());
            } else if id == theirs("finish_configuration") {
                self.put(own("finish_configuration"), &[]);
                return Ok(());
            }
        }
    }

    pub(crate) fn send(&mut self, name: &str, packet: &[u8]) {
        self.put(number("play", "serverbound", name), packet);
    }

    pub(crate) fn go(&mut self, x: f64, y: f64, z: f64) {
        let mut packet = [x, y, z].map(f64::to_be_bytes).concat();
        packet.push(1);
        self.send("move_player_pos", &packet);
    }

    pub(crate) fn chat(&mut self, text: &str) {
        let mut packet = Vec::new();
        put_string(&mut packet, text);
        self.send("chat", &packet);
    }

    pub(crate) fn command(&mut self, line: &str) {
        let mut packet = Vec::new();
        put_string(&mut packet, line);
        self.send("chat_command", &packet);
    }

    /// Waits until the chat says that.
    pub(crate) fn hear(&mut self, words: &str) {
        self.wait_for("system_chat", |packet| {
            String::from_utf8_lossy(packet).contains(words)
        });
    }

    pub(crate) fn say_batches_arrived(&mut self) {
        self.send("chunk_batch_received", &64_f32.to_be_bytes());
    }

    /// Takes an item in the hand.
    pub(crate) fn hold(&mut self, item: u8) {
        self.put_in_hand(&[1, item, 0, 0]);
    }

    /// Takes so many of an item in the hand, as the game writes them.
    pub(crate) fn put_in_hand(&mut self, stack: &[u8]) {
        self.send("set_creative_mode_slot", &[&[0, 36], stack].concat());
    }

    /// Builds with it on top of a block.
    pub(crate) fn build(&mut self, against: [u8; 8], order: u8) {
        let mut packet = vec![0];
        packet.extend(against);
        packet.push(1);
        packet.extend([0; 3 * 4 + 2]);
        packet.push(order);
        self.send("use_item_on", &packet);
    }

    /// Throws away all that is in the hand.
    pub(crate) fn throw(&mut self) {
        const DROPS_ALL: u8 = 3;
        let mut packet = vec![DROPS_ALL];
        packet.extend([0; 8 + 2]);
        self.send("player_action", &packet);
    }

    pub(crate) fn dig(&mut self, at: [u8; 8], order: u8) {
        let mut packet = vec![0];
        packet.extend(at);
        packet.extend([1, order]);
        self.send("player_action", &packet);
    }

    pub(crate) fn wait(&mut self, name: &str) {
        self.wait_for(name, |_| true);
    }

    /// Passes over all packets until one of that name is the right one, and gives
    /// that.
    pub(crate) fn wait_for(&mut self, name: &str, is_it: impl Fn(&[u8]) -> bool) -> Vec<u8> {
        let wanted = number("play", "clientbound", name);
        loop {
            let (id, packet) = self
                .next()
                .unwrap_or_else(|error| panic!("no {name}: {error}"));
            if id == wanted && is_it(&packet) {
                return packet;
            }
        }
    }

    fn put(&mut self, id: u8, packet: &[u8]) {
        let mut frame = Vec::new();
        put_var(
            &mut frame,
            1 + packet.len() + usize::from(self.is_compressing),
        );
        if self.is_compressing {
            // Short enough to go as it is.
            frame.push(0);
        }
        frame.push(id);
        frame.extend(packet);
        self.stream.write_all(&frame).unwrap();
    }

    fn next(&mut self) -> std::io::Result<(u8, Vec<u8>)> {
        let length = take_var(&mut self.stream)?;
        let mut frame = vec![0; length];
        self.stream.read_exact(&mut frame)?;
        let mut packet = frame.as_slice();
        let mut long = Vec::new();
        if self.is_compressing && take_var(&mut packet)? > 0 {
            ZlibDecoder::new(packet).read_to_end(&mut long)?;
            packet = &long;
        }
        Ok((packet[0], packet[1..].to_vec()))
    }
}

fn take_var(from: &mut impl Read) -> std::io::Result<usize> {
    let mut number = 0;
    for at in 0.. {
        let mut byte = [0];
        from.read_exact(&mut byte)?;
        number |= usize::from(byte[0] & 0x7f) << (7 * at);
        if byte[0] < 0x80 {
            break;
        }
    }
    Ok(number)
}
