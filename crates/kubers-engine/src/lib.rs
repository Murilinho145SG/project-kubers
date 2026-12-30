//! A Minecraft server made of Rust alone. No Java runs in it.
//!
//! It works on all cores: each player has a task of their own, each column of
//! the world its own lock, and what many are told is put together once.
//!
//! It knows how the game talks, but has nothing of the game in it. The numbers
//! and names come from what the player's own copy says of itself, in a
//! [`Catalog`].

mod affect;
mod blast;
mod buckets;
mod bytes;
mod catalog;
mod chance;
mod changes;
mod chests;
mod chunk;
mod clock;
mod command;
mod entities;
mod entry;
mod fall;
mod flow;
mod fluids;
mod forge;
mod frame;
mod ground;
mod hands;
mod held;
mod holder;
mod items;
mod kept;
mod level;
mod light;
mod litter;
mod loot;
mod lying;
mod machine;
mod menu;
mod mobs;
mod mods;
mod moment;
mod nbt;
mod numbers;
mod operators;
mod outbox;
mod people;
mod phrase;
mod placing;
mod players;
mod power;
mod region;
mod screens;
mod server;
mod session;
mod shapes;
mod shelf;
mod show;
mod sight;
mod solid;
mod stack;
mod states;
mod store;
mod tags;
mod touch;
mod toughness;
mod view;
mod waits;
mod wares;
mod whole;
mod world;

use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use kubers_core::KrsMod;
use thiserror::Error;

pub use catalog::{Catalog, CatalogError, Sources};
pub use server::Engine;
pub use store::StoreError;

/// What the owner of a server decides.
#[derive(Debug, Clone)]
pub struct Settings {
    /// What players see it called.
    pub name: String,
    /// Where players come in.
    pub address: SocketAddr,
    /// The folder of the world, which need not be there yet.
    pub world: PathBuf,
    /// The file that says who may use the game's commands, in the game's own form.
    pub operators: PathBuf,
    /// What new operators may do, from 1 to 4.
    pub operator_level: u8,
    /// The mods, which its players need too.
    pub mods: Vec<KrsMod>,
    /// How many may play at once.
    pub most_players: usize,
    /// How many columns far they see at most, of 16 blocks each.
    pub view_distance: i32,
    /// Tells the owner what goes wrong while the server runs.
    pub note: fn(&str),
}

/// How much a server has to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Load {
    /// How many play.
    pub players: usize,
    /// How many columns of the world are in memory.
    pub columns: usize,
    /// By how much the latest tick was late. Players notice from about 50 ms on.
    pub slowest_tick: Duration,
}

/// The server could not be opened.
#[derive(Debug, Error)]
pub enum EngineError {
    /// The game's data lacks something.
    #[error(transparent)]
    Catalog(#[from] CatalogError),
    /// The world cannot be opened.
    #[error(transparent)]
    Store(#[from] StoreError),
    /// The system gives no threads.
    #[error("cannot start threads: {0}")]
    Threads(io::Error),
    /// Players cannot be let in there.
    #[error("cannot listen on {address}: {source}")]
    Listen {
        /// Where players were to come in.
        address: SocketAddr,
        /// What went wrong.
        source: io::Error,
    },
}
