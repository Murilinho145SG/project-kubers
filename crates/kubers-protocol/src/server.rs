use std::io::{self, Read};
use std::net::TcpStream;
use std::thread;
use std::time::{Duration, Instant};

use crate::wire::{Answer, Question, be_greeted, greet, receive, send};
use crate::{About, GREETING, ProtocolError};

/// How long a connection may stay silent, so that those that were forgotten do
/// not pile up.
const PATIENCE: Duration = Duration::from_secs(30);
/// How long the first bytes may take.
const FIRST: Duration = Duration::from_secs(5);

/// What a server tells and hands out.
pub trait Files {
    /// What the server runs right now.
    fn about(&self) -> About;

    /// Opens the file with this SHA-1 and gives its size too, or nothing when
    /// the server does not hand out such a file. The checksum comes from a
    /// stranger: it is to be looked up, never made part of a path.
    ///
    /// # Errors
    ///
    /// Fails when the file is there but cannot be read.
    fn open(&self, sha1: &str) -> io::Result<Option<(u64, Box<dyn Read + '_>)>>;
}

/// Whether kubers is calling, and not a game. Nothing is taken from the
/// connection, so a game's can be handed on as it is.
///
/// # Errors
///
/// Fails when the connection does, or says nothing for too long.
pub fn is_kubers(stream: &TcpStream) -> io::Result<bool> {
    let until = Instant::now() + FIRST;
    stream.set_read_timeout(Some(FIRST))?;
    let mut first = [0; GREETING.len()];
    let is_kubers = loop {
        let there = stream.peek(&mut first)?;
        if there == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if first[..there] != GREETING[..there] {
            break false;
        }
        if there == GREETING.len() {
            break true;
        }
        if Instant::now() > until {
            return Err(io::ErrorKind::TimedOut.into());
        }
        // Looking again gives the same bytes at once until more are there.
        thread::sleep(Duration::from_millis(5));
    };
    stream.set_read_timeout(None)?;
    Ok(is_kubers)
}

/// Answers a kubers until it leaves.
///
/// # Errors
///
/// Fails when the connection or a file does, or the other side breaks the
/// rules. That ends this connection, and says nothing about others.
pub fn answer(mut stream: TcpStream, files: &impl Files) -> Result<(), ProtocolError> {
    stream.set_read_timeout(Some(PATIENCE))?;
    stream.set_write_timeout(Some(PATIENCE))?;
    let stream = &mut stream;
    be_greeted(stream)?;
    // Also to one of another revision, which can then say what is wrong.
    greet(stream)?;
    while let Some(question) = receive(stream, Question::LARGEST)? {
        match question {
            Question::About => send(stream, &Answer::About(files.about()))?,
            Question::Unknown => send(stream, &Answer::Unknown)?,
            Question::File { sha1 } => match files.open(&sha1)? {
                None => send(stream, &Answer::Missing)?,
                Some((size, file)) => {
                    send(stream, &Answer::File { size })?;
                    // One that grew meanwhile must not run into the next answer.
                    if io::copy(&mut file.take(size), stream)? != size {
                        return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
                    }
                }
            },
        }
    }
    Ok(())
}
