//! What waits to be sent to a player.

use std::io;
use std::sync::Arc;

use tokio::io::{AsyncWrite, AsyncWriteExt, BufWriter};
use tokio::sync::Notify;
use tokio::sync::mpsc::{Receiver, Sender, channel};

use crate::frame::Frames;

/// How much may wait. Whoever takes longer than that to read has lost the
/// connection, and must not fill up the memory.
const MOST: usize = 8192;

/// Where others put what a player is to be told. Never waits.
#[derive(Debug, Clone)]
pub(crate) struct Outbox {
    queue: Sender<Frames>,
    is_over: Arc<Notify>,
}

impl Outbox {
    /// Makes one, with the end that is to be sent from.
    pub(crate) fn new() -> (Self, Receiver<Frames>) {
        let (queue, waiting) = channel(MOST);
        let is_over = Arc::new(Notify::new());
        (Self { queue, is_over }, waiting)
    }

    pub(crate) fn send(&self, frames: Frames) {
        if self.queue.try_send(frames).is_err() {
            self.is_over.notify_one();
        }
    }

    /// Has the player leave.
    pub(crate) fn close(&self) {
        self.is_over.notify_one();
    }

    /// Waits until the player can no longer be told anything.
    pub(crate) async fn over(&self) {
        self.is_over.notified().await;
    }
}

/// Sends what is put in, as much at once as there is.
pub(crate) async fn deliver(
    mut waiting: Receiver<Frames>,
    to: impl AsyncWrite + Unpin,
) -> io::Result<()> {
    let mut to = BufWriter::with_capacity(32 * 1024, to);
    while let Some(frames) = waiting.recv().await {
        to.write_all(&frames).await?;
        while let Ok(frames) = waiting.try_recv() {
            to.write_all(&frames).await?;
        }
        to.flush().await?;
    }
    to.shutdown().await
}
