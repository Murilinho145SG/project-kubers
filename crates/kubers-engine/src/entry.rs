//! From the first word of a game to its player being let in.

use std::io;

use serde_json::json;
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};

use crate::bytes::{Malformed, Put, Take};
use crate::catalog::Catalog;
use crate::forge;
use crate::frame::{Incoming, THRESHOLD, add, add_plain, packet};
use crate::server::Shared;

/// The first packet of every part has this number, and so have the only one of
/// the greeting, and the question and answer about the server.
const FIRST: i32 = 0;
const PING: i32 = 1;
/// The longest address that a player can have typed in.
const ADDRESS: usize = 255;

/// Who wants to play.
#[derive(Debug)]
pub(crate) struct Guest {
    pub(crate) name: String,
    pub(crate) uuid: u128,
    /// How many columns far they want to see.
    pub(crate) view: i32,
}

/// What a game may ask for with its first word.
const STATUS: i32 = 1;

/// Talks to a game until its player may come in, or gives nothing when that is
/// not what it came for.
pub(crate) async fn receive<R, W>(
    from: &mut Incoming<R>,
    to: &mut W,
    shared: &Shared,
) -> io::Result<Option<Guest>>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let catalog = &shared.catalog;
    let greeting = from.next().await?;
    let (protocol, intention) = read_greeting(&greeting).map_err(io::Error::other)?;
    if intention == STATUS {
        tell_status(from, to, shared).await?;
        return Ok(None);
    }

    let numbers = &catalog.numbers;
    let hello = from.next().await?;
    let name = read_hello(&hello, numbers.login_from.hello).map_err(io::Error::other)?;
    let refusal = if protocol != catalog.version.protocol {
        Some(format!(
            "This server is for Minecraft {}",
            catalog.version.name
        ))
    } else if !kubers_core::is_player_name(name) {
        Some("This server does not take that name".to_owned())
    } else if shared.players.count() >= shared.settings.most_players {
        Some("The server is full".to_owned())
    } else {
        None
    };
    if let Some(refusal) = refusal {
        let mut packet = packet(numbers.login_to.login_disconnect);
        packet.string(&json!({ "text": refusal }).to_string());
        let mut frames = Vec::new();
        add_plain(&mut frames, &packet);
        to.write_all(&frames).await?;
        to.shutdown().await?;
        return Ok(None);
    }
    let (name, uuid) = (name.to_owned(), kubers_core::offline_uuid(name));

    let mut frames = Vec::new();
    let mut compression = packet(numbers.login_to.login_compression);
    compression.count(THRESHOLD);
    add_plain(&mut frames, &compression);
    let mut finished = packet(numbers.login_to.login_finished);
    finished.raw(&uuid.to_be_bytes());
    finished.string(&name);
    // Nothing that Mojang would know of them.
    finished.count(0);
    add(&mut frames, &finished);
    to.write_all(&frames).await?;
    from.begin_compressing();
    wait_for(from, numbers.login_from.login_acknowledged).await?;

    let view = configure(from, to, shared).await?;
    Ok(view.map(|view| Guest { name, uuid, view }))
}

fn read_greeting(packet: &[u8]) -> Result<(i32, i32), Malformed> {
    let mut packet = Take(packet);
    if packet.var()? != FIRST {
        return Err(Malformed);
    }
    let protocol = packet.var()?;
    packet.string(ADDRESS)?;
    packet.short()?;
    Ok((protocol, packet.var()?))
}

fn read_hello(packet: &[u8], hello: i32) -> Result<&str, Malformed> {
    let mut packet = Take(packet);
    if packet.var()? != hello {
        return Err(Malformed);
    }
    packet.string(16)
}

/// Passes over packets until the one that is waited for.
async fn wait_for<R: AsyncRead + Unpin>(from: &mut Incoming<R>, id: i32) -> io::Result<Vec<u8>> {
    /// Games send a handful of others at most.
    const MOST: usize = 64;
    for _ in 0..MOST {
        let packet = from.next().await?;
        if Take(&packet).var().map_err(io::Error::other)? == id {
            return Ok(packet);
        }
    }
    Err(io::ErrorKind::InvalidData.into())
}

/// Says what players see of the server in their list.
async fn tell_status<R, W>(from: &mut Incoming<R>, to: &mut W, shared: &Shared) -> io::Result<()>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let version = &shared.catalog.version;
    // Once for what the server is, and once for how long the way takes.
    for _ in 0..2 {
        let asked = from.next().await?;
        let mut frames = Vec::new();
        if asked.first() == Some(&PING.to_le_bytes()[0]) {
            // It gets back what it sent.
            add_plain(&mut frames, &asked);
        } else {
            let status = json!({
                "version": { "name": version.name, "protocol": version.protocol },
                "players": {
                    "max": shared.settings.most_players,
                    "online": shared.players.count(),
                },
                "description": { "text": shared.settings.name },
            });
            let mut packet = packet(FIRST);
            packet.string(&status.to_string());
            add_plain(&mut frames, &packet);
        }
        to.write_all(&frames).await?;
    }
    Ok(())
}

/// Tells the game all that it needs to know before the world, and gives how far
/// its player wants to see.
async fn configure<R, W>(
    from: &mut Incoming<R>,
    to: &mut W,
    shared: &Shared,
) -> io::Result<Option<i32>>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    /// As far as a game sees that does not say it.
    const USUAL: i32 = 10;
    let to_player = &shared.catalog.numbers.configuration_to;
    let from_player = &shared.catalog.numbers.configuration_from;
    if shared.mods.is_empty() {
        to.write_all(&shared.greeting).await?;
    } else {
        to.write_all(&forge::question(&shared.catalog)).await?;
    }
    let mut view = USUAL;
    let mut channels = None;
    let refusal = loop {
        let packet = from.next().await?;
        let mut packet = Take(&packet);
        let id = packet.var().map_err(io::Error::other)?;
        if id == from_player.client_information {
            view = read_view(&mut packet).map_err(io::Error::other)?;
        } else if id == from_player.custom_payload {
            channels = forge::channels(&mut packet)
                .map_err(io::Error::other)?
                .or(channels);
        } else if id == from_player.pong {
            // What it had to say about mods came before that.
            let Some(channels) = channels.take() else {
                break "This server has mods. Join it with kubers, and with the same mods";
            };
            let agreed = forge::agreement(&channels, &shared.catalog);
            to.write_all(&agreed).await?;
            to.write_all(&shared.greeting).await?;
        } else if id == from_player.select_known_packs {
            if !knows(&mut packet, &shared.catalog).map_err(io::Error::other)? {
                break "This server needs a game with its own data in it";
            }
            to.write_all(&shared.configuration).await?;
        } else if id == from_player.finish_configuration {
            return Ok(Some(view));
        }
    };
    let mut goodbye = packet(to_player.disconnect);
    goodbye.words(refusal);
    let mut frames = Vec::new();
    add(&mut frames, &goodbye);
    to.write_all(&frames).await?;
    to.shutdown().await?;
    Ok(None)
}

/// Reads how far a player wants to see, out of all that they set.
pub(crate) fn read_view(packet: &mut Take<'_>) -> Result<i32, Malformed> {
    packet.string(16)?;
    Ok(packet.byte()?.into())
}

/// Whether the game has the same data of its own, so that names are enough.
fn knows(packet: &mut Take<'_>, catalog: &Catalog) -> Result<bool, Malformed> {
    for _ in 0..packet.var()?.min(64) {
        let pack = [packet.string(64)?, packet.string(64)?, packet.string(64)?];
        if pack == ["minecraft", "core", &catalog.version.name] {
            return Ok(true);
        }
    }
    Ok(false)
}

/// What every game is told first.
pub(crate) fn greeting(catalog: &Catalog, has_mods: bool) -> Vec<u8> {
    let to_player = &catalog.numbers.configuration_to;
    let mut frames = Vec::new();
    let mut brand = packet(to_player.custom_payload);
    brand.string("minecraft:brand");
    brand.string("kubers");
    add(&mut frames, &brand);
    let mut features = packet(to_player.update_enabled_features);
    features.count(1);
    features.string("minecraft:vanilla");
    add(&mut frames, &features);
    if has_mods {
        frames.extend(forge::numbers(catalog));
    }
    let mut packs = packet(to_player.select_known_packs);
    packs.count(1);
    for part in ["minecraft", "core", &catalog.version.name] {
        packs.string(part);
    }
    add(&mut frames, &packs);
    frames
}

/// What there is in the game, for one that has the same data.
pub(crate) fn configuration(catalog: &Catalog) -> Vec<u8> {
    let to_player = &catalog.numbers.configuration_to;
    let mut frames = Vec::new();
    for (registry, entries) in &catalog.told {
        let mut packet = packet(to_player.registry_data);
        packet.string(&format!("minecraft:{registry}"));
        packet.count(entries.len());
        for entry in entries {
            packet.string(entry);
            // The game has what is in it.
            packet.flag(false);
        }
        add(&mut frames, &packet);
    }
    let mut packet = packet(to_player.update_tags);
    packet.count(catalog.tags.0.len());
    for (registry, tags) in &catalog.tags.0 {
        packet.string(&format!("minecraft:{registry}"));
        packet.count(tags.len());
        for (tag, numbers) in tags {
            packet.string(tag);
            packet.count(numbers.len());
            for &number in numbers {
                packet.var(number);
            }
        }
    }
    add(&mut frames, &packet);
    add(
        &mut frames,
        &crate::frame::packet(to_player.finish_configuration),
    );
    frames
}
