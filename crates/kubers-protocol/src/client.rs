use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use sha1::{Digest, Sha1};

use crate::wire::{Answer, Question, be_greeted, greet, receive, send};
use crate::{About, ModFile, ProtocolError, REVISION};

/// How long a server may stay silent.
const PATIENCE: Duration = Duration::from_secs(10);

/// The player's side of a connection to a kubers server.
#[derive(Debug)]
pub struct Connection {
    stream: TcpStream,
}

impl Connection {
    /// Connects to a server.
    ///
    /// # Errors
    ///
    /// Fails when nothing answers there, or something else than a kubers
    /// server of the same revision.
    pub fn open(address: impl ToSocketAddrs) -> Result<Self, ProtocolError> {
        let mut last = io::Error::from(io::ErrorKind::AddrNotAvailable);
        // A name may stand for several, of which some do not answer.
        for address in address.to_socket_addrs()? {
            match TcpStream::connect_timeout(&address, PATIENCE) {
                Ok(stream) => return Self::greeted(stream),
                Err(error) => last = error,
            }
        }
        Err(last.into())
    }

    fn greeted(mut stream: TcpStream) -> Result<Self, ProtocolError> {
        stream.set_read_timeout(Some(PATIENCE))?;
        stream.set_write_timeout(Some(PATIENCE))?;
        greet(&mut stream)?;
        let revision = match be_greeted(&mut stream) {
            // Minecraft's own server hangs up on what it does not understand.
            Err(ProtocolError::Connection(error)) if hung_up(&error) => {
                return Err(ProtocolError::NotKubers);
            }
            greeted => greeted?,
        };
        if revision != REVISION {
            return Err(ProtocolError::Revision(revision));
        }
        Ok(Self { stream })
    }

    /// Asks what the server runs.
    ///
    /// # Errors
    ///
    /// Fails when the connection does, or the answer makes no sense.
    pub fn about(&mut self) -> Result<About, ProtocolError> {
        match self.ask(&Question::About)? {
            Answer::About(about) => Ok(about),
            other => Err(unexpected(&other)),
        }
    }

    /// Gets the file of a mod that the server hands out itself, and checks
    /// that it is the one that was told of. What was written to `to` is of no
    /// use when this fails.
    ///
    /// # Errors
    ///
    /// Fails when the server does not have the file or sends another, or the
    /// connection or `to` fails.
    pub fn file(&mut self, file: &ModFile, to: &mut impl Write) -> Result<(), ProtocolError> {
        let question = Question::File {
            sha1: file.sha1.clone(),
        };
        let size = match self.ask(&question)? {
            Answer::File { size } => size,
            other => return Err(unexpected(&other)),
        };
        if size != file.size {
            return Err(ProtocolError::Damaged);
        }
        let mut sum = Sha1::new();
        let mut left = size;
        let mut part = vec![0; 64 << 10];
        while left > 0 {
            let most = usize::try_from(left).map_or(part.len(), |left| left.min(part.len()));
            let read = self.stream.read(&mut part[..most])?;
            if read == 0 {
                return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
            }
            sum.update(&part[..read]);
            to.write_all(&part[..read])?;
            left -= read as u64;
        }
        if format!("{:x}", sum.finalize()) != file.sha1 {
            return Err(ProtocolError::Damaged);
        }
        Ok(())
    }

    fn ask(&mut self, question: &Question) -> Result<Answer, ProtocolError> {
        send(&mut self.stream, question)?;
        let answer = receive(&mut self.stream, Answer::LARGEST)?;
        answer.ok_or_else(|| io::Error::from(io::ErrorKind::UnexpectedEof).into())
    }
}

fn hung_up(error: &io::Error) -> bool {
    use io::ErrorKind::{ConnectionAborted, ConnectionReset, UnexpectedEof};
    matches!(
        error.kind(),
        ConnectionAborted | ConnectionReset | UnexpectedEof
    )
}

fn unexpected(answer: &Answer) -> ProtocolError {
    match answer {
        Answer::Missing => ProtocolError::Missing,
        _ => ProtocolError::NotKnown,
    }
}
