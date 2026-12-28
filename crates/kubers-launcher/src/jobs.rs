//! Asking the backend for things without keeping the window waiting.

use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use eframe::egui::Context;

/// Has the window look again. What was asked for may be there only after the
/// window was closed and another one opened, so this always means the last.
#[derive(Clone, Default)]
pub(crate) struct Wake(Arc<Mutex<Option<Context>>>);

impl Wake {
    /// Tells which window is open now.
    pub(crate) fn set(&self, window: Option<Context>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = window;
    }

    pub(crate) fn wake(&self) {
        let window = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(window) = window.as_ref() {
            window.request_repaint();
        }
    }
}

/// Something that was asked for: on its way, or there.
pub(crate) enum Asked<T> {
    Waiting(Receiver<T>),
    There(T),
}

impl<T: Send + 'static> Asked<T> {
    /// Asks in a thread of its own, and has the window look again after.
    pub(crate) fn new(wake: &Wake, ask: impl FnOnce() -> T + Send + 'static) -> Self {
        let (send, answer) = channel();
        let wake = wake.clone();
        thread::spawn(move || {
            // Nobody waits any more when the player has gone elsewhere.
            let _ = send.send(ask());
            wake.wake();
        });
        Self::Waiting(answer)
    }

    /// The answer, once it is there.
    pub(crate) fn get(&mut self) -> Option<&mut T> {
        if let Self::Waiting(answer) = self {
            let there = answer.try_recv().ok()?;
            *self = Self::There(there);
        }
        match self {
            Self::There(there) => Some(there),
            Self::Waiting(_) => None,
        }
    }

    /// The answer, to keep.
    pub(crate) fn take(self) -> Result<T, Self> {
        match self {
            Self::There(there) => Ok(there),
            Self::Waiting(answer) => answer.try_recv().map_err(|_| Self::Waiting(answer)),
        }
    }
}

/// Takes the answers that are there out of a list, leaving the others.
pub(crate) fn finished<K, T: Send + 'static>(list: &mut Vec<(K, Asked<T>)>) -> Vec<(K, T)> {
    let mut done = Vec::new();
    for (key, asked) in std::mem::take(list) {
        match asked.take() {
            Ok(there) => done.push((key, there)),
            Err(asked) => list.push((key, asked)),
        }
    }
    done
}
