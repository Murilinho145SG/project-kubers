//! Packets on their way: how long each one is, and small ones apart from those
//! that are compressed.

use std::io::{self, Read, Write};
use std::sync::Arc;

use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use tokio::io::{AsyncRead, AsyncReadExt};

use crate::bytes::{Malformed, Put, Take};

/// Packets as they go over the network. All who are told the same share them.
pub(crate) type Frames = Arc<[u8]>;

/// From how many bytes on packets are compressed, as in the game's own server.
pub(crate) const THRESHOLD: usize = 256;
/// The longest that a player's game may send, compressed and not. All that it
/// has to say is short.
const LONGEST: usize = 256 * 1024;

/// Begins a packet with its number.
pub(crate) fn packet(id: i32) -> Vec<u8> {
    let mut packet = Vec::new();
    packet.var(id);
    packet
}

/// Adds a packet as it was before the two agreed on compressing.
pub(crate) fn add_plain(frames: &mut Vec<u8>, packet: &[u8]) {
    frames.count(packet.len());
    frames.raw(packet);
}

/// Adds a packet to those that go together.
pub(crate) fn add(frames: &mut Vec<u8>, packet: &[u8]) {
    if packet.len() < THRESHOLD {
        frames.count(packet.len() + 1);
        frames.byte(0);
        frames.raw(packet);
        return;
    }
    let mut body = Vec::with_capacity(packet.len() / 4);
    body.count(packet.len());
    let mut encoder = ZlibEncoder::new(body, Compression::fast());
    // Writing to memory never fails.
    let done = encoder.write_all(packet).and_then(|()| encoder.finish());
    if let Ok(body) = done {
        frames.count(body.len());
        frames.raw(&body);
    }
}

/// One packet alone.
pub(crate) fn frame(packet: &[u8]) -> Frames {
    let mut frames = Vec::with_capacity(packet.len() + 4);
    add(&mut frames, packet);
    frames.into()
}

/// Takes the packets out of what a player's game sends.
#[derive(Debug)]
pub(crate) struct Incoming<R> {
    from: R,
    /// What came and was not taken yet.
    buffer: Vec<u8>,
    is_compressed: bool,
}

impl<R: AsyncRead + Unpin> Incoming<R> {
    pub(crate) fn new(from: R) -> Self {
        Self {
            from,
            buffer: Vec::new(),
            is_compressed: false,
        }
    }

    pub(crate) fn begin_compressing(&mut self) {
        self.is_compressed = true;
    }

    /// Waits for the next packet. Nothing is lost when the waiting is given up.
    pub(crate) async fn next(&mut self) -> io::Result<Vec<u8>> {
        loop {
            if let Some(packet) = self.take()? {
                return Ok(packet);
            }
            if self.from.read_buf(&mut self.buffer).await? == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
        }
    }

    fn take(&mut self) -> io::Result<Option<Vec<u8>>> {
        let mut rest = Take(&self.buffer);
        let length = match rest.var() {
            Ok(length) => usize::try_from(length)
                .ok()
                .filter(|length| (1..=LONGEST).contains(length))
                .ok_or(io::ErrorKind::InvalidData)?,
            Err(Malformed) if self.buffer.len() >= 5 => {
                return Err(io::ErrorKind::InvalidData.into());
            }
            Err(Malformed) => return Ok(None),
        };
        let Ok(body) = rest.raw(length) else {
            return Ok(None);
        };
        let packet = if self.is_compressed {
            unpack(body)?
        } else {
            body.to_vec()
        };
        let left = rest.0.len();
        self.buffer.drain(..self.buffer.len() - left);
        Ok(Some(packet))
    }
}

fn unpack(body: &[u8]) -> io::Result<Vec<u8>> {
    let mut body = Take(body);
    let length = body.var().map_err(io::Error::other)?;
    let length = usize::try_from(length).map_err(io::Error::other)?;
    if length == 0 {
        return Ok(body.0.to_vec());
    }
    if length > LONGEST {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut packet = Vec::with_capacity(length);
    // What says that it is short may still unpack to gigabytes.
    let mut decoder = ZlibDecoder::new(body.0).take(length as u64 + 1);
    decoder.read_to_end(&mut packet)?;
    if packet.len() != length {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(packet)
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn read(bytes: &[u8]) -> io::Result<Vec<Vec<u8>>> {
        let mut incoming = Incoming::new(bytes);
        incoming.begin_compressing();
        let mut packets = Vec::new();
        loop {
            match incoming.next().await {
                Ok(packet) => packets.push(packet),
                Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(packets),
                Err(error) => return Err(error),
            }
        }
    }

    #[tokio::test]
    async fn short_and_long_packets_come_out_as_they_went_in() {
        let packets = [vec![1, 2, 3], vec![7; 5000], vec![0; THRESHOLD]];
        let mut frames = Vec::new();
        for packet in &packets {
            add(&mut frames, packet);
        }
        assert!(frames.len() < 1000);
        assert_eq!(read(&frames).await.unwrap(), packets);
    }

    #[tokio::test]
    async fn lies_about_the_length_are_refused() {
        let mut body = Vec::new();
        body.var(300);
        let mut encoder = ZlibEncoder::new(body, Compression::fast());
        encoder.write_all(&vec![0; 10_000_000]).unwrap();
        let mut frames = Vec::new();
        add_plain(&mut frames, &encoder.finish().unwrap());
        assert!(read(&frames).await.is_err());

        let mut endless = Vec::new();
        endless.var(i32::MAX);
        assert!(read(&endless).await.is_err());
        assert!(read(&[0xff; 9]).await.is_err());
    }
}
