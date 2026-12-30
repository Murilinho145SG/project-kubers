//! How long a world has been going on, and what time of day it is there. The two
//! part when somebody changes the time of day.

use std::sync::atomic::{AtomicU64, Ordering};

/// The ticks of a day.
pub(crate) const DAY: u64 = 24_000;

#[derive(Debug)]
pub(crate) struct Clock {
    /// The ticks that the world has gone through.
    now: AtomicU64,
    /// Where the sun and the moon are, in ticks since the first morning.
    sky: AtomicU64,
}

impl Clock {
    pub(crate) fn new([now, sky]: [u64; 2]) -> Self {
        Self {
            now: now.into(),
            sky: sky.into(),
        }
    }

    pub(crate) fn now(&self) -> u64 {
        self.now.load(Ordering::Relaxed)
    }

    pub(crate) fn sky(&self) -> u64 {
        self.sky.load(Ordering::Relaxed)
    }

    /// Goes on by a tick.
    pub(crate) fn tick(&self) -> u64 {
        self.sky.fetch_add(1, Ordering::Relaxed);
        self.now.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// Has the sun and the moon be somewhere else.
    pub(crate) fn turn(&self, change: impl Fn(u64) -> u64) {
        self.sky
            .update(Ordering::Relaxed, Ordering::Relaxed, change);
    }

    /// The same for games, in ticks of a day and by its moon.
    pub(crate) fn time_of_day(&self) -> i32 {
        /// After so many days the moon is the same.
        const MOONS: u64 = DAY * 8;
        i32::try_from(self.sky() % MOONS).unwrap_or_default()
    }
}
