//! What kubers and a kubers server say to each other before the game opens:
//! which game the server runs, with which mods, and the files that no site has.
//!
//! It goes over the same port as the game. A connection begins with
//! [`GREETING`], which no Minecraft ever sends, and the revision of the
//! protocol. The server answers with the same two. From then on the player's
//! side asks and the server answers, each time with four bytes for the length
//! and as many of JSON. A file follows its answer as it is.
//!
//! Servers and players do not update together. New questions and new fields are
//! fine, for the other side says [`ProtocolError::NotKnown`] to the one and
//! passes over the other. Anything else raises [`REVISION`].

mod about;
mod client;
mod server;
mod wire;

use std::io;

use thiserror::Error;

pub use about::{About, FileName, ModFile, Origin};
pub use client::Connection;
pub use server::{Files, answer, is_kubers};

/// How a connection of kubers begins. Minecraft's second byte is the number of
/// its first packet, which is always 0.
pub const GREETING: [u8; 6] = *b"KUBERS";

/// The form of the protocol that this kubers speaks.
pub const REVISION: u16 = 1;

/// The other side could not be understood or reached.
#[derive(Debug, Error)]
pub enum ProtocolError {
    /// The connection failed.
    #[error("the connection failed: {0}")]
    Connection(#[from] io::Error),
    /// Something else than kubers answers there.
    #[error("this is not a kubers server")]
    NotKubers,
    /// The other side speaks a form of the protocol that this one does not.
    #[error("the server speaks revision {0} of the protocol, and this kubers {REVISION}")]
    Revision(u16),
    /// The other side said something that has no meaning.
    #[error("the answer makes no sense: {0}")]
    Nonsense(#[from] serde_json::Error),
    /// The other side sends more than it may.
    #[error("the answer is too large")]
    TooLarge,
    /// The server does not have the file.
    #[error("the server does not have this file")]
    Missing,
    /// The server does not know the question.
    #[error("the server is too old for this question")]
    NotKnown,
    /// The file is not the one that the server told of.
    #[error("the file did not come through as it should")]
    Damaged,
}
