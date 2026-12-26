use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

/// How much of the output is kept: plenty for the error that ends a game.
const KEPT: usize = 256 * 1024;

/// How long to wait for the last of the output once the game is gone. Mods
/// may leave processes running that hold it open for good.
const LAST_WORDS: Duration = Duration::from_millis(500);

/// Passes the game's output on as it comes, remembering the end of it.
pub(crate) struct Relay {
    kept: Arc<Mutex<VecDeque<u8>>>,
    /// Closes once every stream has.
    ended: Receiver<()>,
}

impl Relay {
    pub(crate) fn start(
        out: Option<impl Read + Send + 'static>,
        err: Option<impl Read + Send + 'static>,
    ) -> Self {
        let kept = Arc::default();
        let (alive, ended) = mpsc::channel();
        if let Some(out) = out {
            relay(out, io::stdout(), Arc::clone(&kept), alive.clone());
        }
        if let Some(err) = err {
            relay(err, io::stderr(), Arc::clone(&kept), alive);
        }
        Self { kept, ended }
    }

    /// The end of the output, once there is no more of it.
    pub(crate) fn finish(self) -> String {
        // Either way the wait ends, there is nothing more to wait for.
        let _ = self.ended.recv_timeout(LAST_WORDS);
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(kept.make_contiguous()).into_owned()
    }
}

fn relay(
    mut from: impl Read + Send + 'static,
    mut to: impl Write + Send + 'static,
    kept: Arc<Mutex<VecDeque<u8>>>,
    alive: Sender<()>,
) {
    thread::spawn(move || {
        let _alive = alive;
        let mut buffer = [0; 8192];
        loop {
            let bytes = match from.read(&mut buffer) {
                Ok(0) => break,
                Ok(count) => &buffer[..count],
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            };
            // The launcher may close its end first; the game must still be
            // read from, or it would hang on a full pipe.
            let _ = to.write_all(bytes).and_then(|()| to.flush());
            let mut kept = kept.lock().unwrap_or_else(PoisonError::into_inner);
            kept.extend(bytes);
            let excess = kept.len().saturating_sub(KEPT);
            kept.drain(..excess);
        }
    });
}
