//! How messages go over a connection.

use std::io::{Read, Write};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::{About, GREETING, ProtocolError, REVISION};

/// More than a thousand mods take, and too little to fill anyone's memory.
const LARGEST_ANSWER: u32 = 4 << 20;
/// Questions are short, and come from anyone.
const LARGEST_QUESTION: u32 = 4 << 10;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "ask", rename_all = "snake_case")]
pub(crate) enum Question {
    About,
    File {
        sha1: String,
    },
    /// One that only newer kubers know.
    #[serde(other)]
    Unknown,
}

impl Question {
    pub(crate) const LARGEST: u32 = LARGEST_QUESTION;
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "answer", rename_all = "snake_case")]
pub(crate) enum Answer {
    About(About),
    /// As many bytes of the file come next.
    File {
        size: u64,
    },
    Missing,
    Unknown,
}

impl Answer {
    pub(crate) const LARGEST: u32 = LARGEST_ANSWER;
}

pub(crate) fn greet(to: &mut impl Write) -> Result<(), ProtocolError> {
    let mut greeting = GREETING.to_vec();
    greeting.extend(REVISION.to_be_bytes());
    to.write_all(&greeting)?;
    Ok(to.flush()?)
}

/// Gives the other side's revision.
pub(crate) fn be_greeted(from: &mut impl Read) -> Result<u16, ProtocolError> {
    let mut greeting = [0; GREETING.len()];
    from.read_exact(&mut greeting)?;
    if greeting != GREETING {
        return Err(ProtocolError::NotKubers);
    }
    let mut revision = [0; 2];
    from.read_exact(&mut revision)?;
    Ok(u16::from_be_bytes(revision))
}

pub(crate) fn send(to: &mut impl Write, message: &impl Serialize) -> Result<(), ProtocolError> {
    let text = serde_json::to_vec(message)?;
    let length = u32::try_from(text.len()).map_err(|_| ProtocolError::TooLarge)?;
    // In one piece, or the system would send the length alone and wait.
    let mut bytes = length.to_be_bytes().to_vec();
    bytes.extend(text);
    to.write_all(&bytes)?;
    Ok(to.flush()?)
}

/// Gives nothing when the other side has left.
pub(crate) fn receive<T: DeserializeOwned>(
    from: &mut impl Read,
    largest: u32,
) -> Result<Option<T>, ProtocolError> {
    let mut length = [0; 4];
    if from.read(&mut length[..1])? == 0 {
        return Ok(None);
    }
    from.read_exact(&mut length[1..])?;
    let length = u32::from_be_bytes(length);
    if length > largest {
        return Err(ProtocolError::TooLarge);
    }
    let mut text = Vec::new();
    from.take(length.into()).read_to_end(&mut text)?;
    Ok(Some(serde_json::from_slice(&text)?))
}
