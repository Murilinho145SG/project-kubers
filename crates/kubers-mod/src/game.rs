//! The calls into the game.

use std::error::Error;
use std::fmt;

use crate::Place;

/// What kubers offers to the mod. Texts go as where they are and how long.
#[cfg(target_arch = "wasm32")]
mod host {
    #![expect(unsafe_code, reason = "how a program calls what runs it")]

    #[link(wasm_import_module = "kubers")]
    unsafe extern "C" {
        #[link_name = "log"]
        fn host_log(text: *const u8, length: usize);
        #[link_name = "panicked"]
        fn host_panicked(text: *const u8, length: usize);
        #[link_name = "say"]
        fn host_say(text: *const u8, length: usize);
        #[link_name = "block_at"]
        fn host_block_at(x: i32, y: i32, z: i32, into: *mut u8, room: usize) -> i32;
        #[link_name = "set_block"]
        fn host_set_block(x: i32, y: i32, z: i32, block: *const u8, length: usize) -> i32;
    }

    pub(super) fn log(text: &str) {
        // SAFETY: the game only reads the text, and only during the call.
        unsafe { host_log(text.as_ptr(), text.len()) }
    }

    pub(super) fn panicked(text: &str) {
        // SAFETY: as for `log`.
        unsafe { host_panicked(text.as_ptr(), text.len()) }
    }

    pub(super) fn say(text: &str) {
        // SAFETY: as for `log`.
        unsafe { host_say(text.as_ptr(), text.len()) }
    }

    pub(super) fn block_at(x: i32, y: i32, z: i32, into: &mut [u8]) -> i32 {
        // SAFETY: the game writes no more than there is room for, and only
        // during the call.
        unsafe { host_block_at(x, y, z, into.as_mut_ptr(), into.len()) }
    }

    pub(super) fn set_block(x: i32, y: i32, z: i32, block: &str) -> i32 {
        // SAFETY: as for `log`.
        unsafe { host_set_block(x, y, z, block.as_ptr(), block.len()) }
    }
}

/// Where there is no game, as in a mod's own tests: nothing is in reach, and
/// what is said gets printed.
#[cfg(not(target_arch = "wasm32"))]
mod host {
    pub(super) fn log(text: &str) {
        println!("{text}");
    }

    pub(super) fn panicked(text: &str) {
        eprintln!("{text}");
    }

    pub(super) fn say(text: &str) {
        println!("{text}");
    }

    pub(super) fn block_at(_: i32, _: i32, _: i32, _: &mut [u8]) -> i32 {
        -1
    }

    pub(super) fn set_block(_: i32, _: i32, _: i32, _: &str) -> i32 {
        2
    }
}

/// Writes to the game's log, for those who look into the mod.
pub fn log(text: &str) {
    host::log(text);
}

/// Tells the player that the mod is dealing with something, in their chat.
///
/// # Panics
///
/// Panics in [`Mod::start`](crate::Mod::start), when there is no player yet.
pub fn say(text: &str) {
    host::say(text);
}

pub(crate) fn panicked(text: &str) {
    host::panicked(text);
}

/// The block was not put there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SetBlockError {
    /// The game has no block of that name.
    UnknownBlock,
    /// The place is not in the world, or not loaded.
    OutOfReach,
}

impl fmt::Display for SetBlockError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::UnknownBlock => "there is no such block",
            Self::OutOfReach => "the place is out of reach",
        })
    }
}

impl Error for SetBlockError {}

pub(crate) fn block_at(place: Place) -> Option<String> {
    let mut name = vec![0; 64];
    loop {
        let length = host::block_at(place.x, place.y, place.z, &mut name);
        let length = usize::try_from(length).ok()?;
        let fits = length <= name.len();
        name.resize(length, 0);
        if fits {
            return String::from_utf8(name).ok();
        }
    }
}

pub(crate) fn set_block(place: Place, block: &str) -> Result<(), SetBlockError> {
    match host::set_block(place.x, place.y, place.z, block) {
        0 => Ok(()),
        1 => Err(SetBlockError::UnknownBlock),
        _ => Err(SetBlockError::OutOfReach),
    }
}
