//! What a game with mods has to be told before it plays. kubers' own mods run in
//! `NeoForge` there, which wants to agree with the server on what packets there
//! are and on the numbers of the blocks and items that mods add.

use std::collections::BTreeMap;

use crate::bytes::{Malformed, Put, Take};
use crate::catalog::Catalog;
use crate::frame::{add, packet};

/// Asks which packets of its own a game knows, and says which it knows then.
const QUESTION: &str = "neoforge:register";
const AGREEMENT: &str = "neoforge:network";
const NUMBERS_START: &str = "neoforge:frozen_registry_sync_start";
const NUMBERS: &str = "neoforge:frozen_registry";
const NUMBERS_DONE: &str = "neoforge:frozen_registry_sync_completed";
const SETTINGS: &str = "neoforge:config_file";
/// Which of these a game may be sent at all, by the older rule for that, with a
/// zero after each.
const ALLOW: &str = "minecraft:register";
const LONGEST_NAME: usize = 256;

/// The packets that a game knows by themselves, each with its version, by the
/// part of the talk that they are for.
pub(crate) type Channels = BTreeMap<i32, Vec<(String, String)>>;

/// Asks a game what it knows. One without `NeoForge` only answers the ping, which
/// every game does.
pub(crate) fn question(catalog: &Catalog) -> Vec<u8> {
    let to_player = &catalog.numbers.configuration_to;
    let mut frames = Vec::new();
    let mut allow = payload(ALLOW, catalog);
    for name in [ALLOW, QUESTION, AGREEMENT] {
        allow.raw(name.as_bytes());
        allow.byte(0);
    }
    add(&mut frames, &allow);
    let mut question = payload(QUESTION, catalog);
    // The server's own, which it goes without.
    question.count(0);
    add(&mut frames, &question);
    let mut ping = packet(to_player.ping);
    ping.int(0);
    add(&mut frames, &ping);
    frames
}

/// Reads what a game knows, if that is what it is telling.
pub(crate) fn channels(packet: &mut Take<'_>) -> Result<Option<Channels>, Malformed> {
    if packet.string(LONGEST_NAME)? != QUESTION {
        return Ok(None);
    }
    let mut channels = Channels::new();
    for _ in 0..packet.var()? {
        let part = packet.var()?;
        for _ in 0..packet.var()? {
            let name = packet.string(LONGEST_NAME)?.to_owned();
            let version = packet.string(LONGEST_NAME)?.to_owned();
            // Which way it goes, if only one, and whether it can go without.
            if packet.flag()? {
                packet.var()?;
            }
            packet.flag()?;
            channels.entry(part).or_default().push((name, version));
        }
    }
    Ok(Some(channels))
}

/// Agrees to all that a game knows. The server never sends what it does not know
/// itself, but a game does not play where one that it needs is missing.
pub(crate) fn agreement(channels: &Channels, catalog: &Catalog) -> Vec<u8> {
    let mut packet = payload(AGREEMENT, catalog);
    packet.count(channels.len());
    for (part, channels) in channels {
        packet.var(*part);
        packet.count(channels.len());
        for (name, version) in channels {
            packet.string(name);
            packet.string(name);
            packet.string(version);
        }
    }
    let mut frames = Vec::new();
    add(&mut frames, &packet);
    frames
}

/// Tells the numbers of all that mods add something to, by which the game numbers
/// its own, and the settings that a server decides.
pub(crate) fn numbers(catalog: &Catalog) -> Vec<u8> {
    let in_order = |names: &[String]| -> Vec<_> { (0..).zip(names.iter().cloned()).collect() };
    let known = |registry| -> Vec<_> {
        let all = catalog.all(registry).into_iter();
        all.map(|(number, name)| (number, name.to_owned()))
            .collect()
    };
    let registries = [
        ("minecraft:block", in_order(&catalog.blocks)),
        ("minecraft:item", in_order(&catalog.items)),
        ("minecraft:fluid", known("fluid")),
        ("minecraft:menu", known("menu")),
        ("minecraft:block_entity_type", known("block_entity_type")),
        ("minecraft:entity_type", known("entity_type")),
    ];
    let mut frames = Vec::new();
    let mut start = payload(NUMBERS_START, catalog);
    start.count(registries.len());
    for (registry, _) in &registries {
        start.string(registry);
    }
    add(&mut frames, &start);
    for (registry, names) in registries {
        let mut packet = payload(NUMBERS, catalog);
        packet.string(registry);
        packet.count(names.len());
        for (number, name) in names {
            packet.var(number);
            packet.string(&name);
        }
        // No other names for any.
        packet.count(0);
        add(&mut frames, &packet);
    }
    add(&mut frames, &payload(NUMBERS_DONE, catalog));
    // Without any settings it fails later on, and with none in the file it takes
    // its own.
    let mut settings = payload(SETTINGS, catalog);
    settings.string("neoforge-server.toml");
    settings.count(0);
    add(&mut frames, &settings);
    frames
}

fn payload(name: &str, catalog: &Catalog) -> Vec<u8> {
    let mut packet = packet(catalog.numbers.configuration_to.custom_payload);
    packet.string(name);
    packet
}
