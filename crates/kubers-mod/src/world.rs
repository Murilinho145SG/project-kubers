//! What a mod can do in the game.

use std::error::Error;
use std::fmt;
use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::{Block, Item, Look, host};

/// Writes to the game's log, for those who look into the mod.
pub fn log(text: &str) {
    host::log(text);
}

/// Tells every player something, in their chat.
///
/// # Panics
///
/// Panics in [`Mod::start`](crate::Mod::start), when there is no world yet.
pub fn announce(text: &str) {
    host::announce(text);
}

/// Draws a number: one of those in the range, each as likely as the others.
///
/// # Panics
///
/// Panics when there is none in the range.
#[must_use]
pub fn random(range: Range<i32>) -> i32 {
    assert!(!range.is_empty(), "no number is in {range:?}");
    let many = i64::from(range.end) - i64::from(range.start);
    // Of 32 bits, so what the division favors is far too little to notice.
    let drawn = i64::from(range.start) + i64::from(host::random()) % many;
    i32::try_from(drawn).unwrap_or(range.start)
}

/// How many ticks the world has gone through, of which there are 20 in a
/// second. Goes on where it was when the world is opened again.
#[must_use]
pub fn now() -> u64 {
    host::now()
}

/// Which of the game's worlds this is, such as `minecraft:the_nether`: the one
/// where what the mod is dealing with happened. All [`Place`]s are in it.
#[must_use]
pub fn dimension() -> String {
    host::dimension()
}

/// Whether it is light outside: a day without a thunderstorm.
#[must_use]
pub fn is_day() -> bool {
    host::is_day()
}

/// Whether it rains, or snows.
#[must_use]
pub fn is_raining() -> bool {
    host::is_raining()
}

/// Runs one of the game's own commands, with an operator's rights: for all that
/// there is no function for yet, such as `summon minecraft:pig 10 64 10`. Never
/// put what players wrote in it as it is.
///
/// # Errors
///
/// Fails with the game's own words when the command does.
pub fn command(command: &str) -> Result<(), String> {
    host::command(command).map_or(Ok(()), Err)
}

/// Something was not done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WorldError {
    /// The game has nothing of that name.
    UnknownName,
    /// The place is not in the world or not loaded, or the player or creature is
    /// not there any more.
    OutOfReach,
    /// The block there is not one of the mod's own, or has nothing of that name.
    NotYours,
    /// The player or the block does not have that much.
    NotEnough,
    /// It is more than a player could ever carry.
    TooMany,
    /// It does not fit.
    NoRoom,
}

impl WorldError {
    /// The same for what answers with how much it was, or with the number of what
    /// went wrong below zero.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn check_amount(answer: i32) -> Result<u32, Self> {
        u32::try_from(answer).or_else(|_| Self::check(-answer).map(|()| 0))
    }

    /// By the numbers in `World.java` of `kubers-krs`.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn check(answer: i32) -> Result<(), Self> {
        match answer {
            0 => Ok(()),
            1 => Err(Self::UnknownName),
            3 => Err(Self::NotYours),
            4 => Err(Self::NotEnough),
            5 => Err(Self::TooMany),
            6 => Err(Self::NoRoom),
            _ => Err(Self::OutOfReach),
        }
    }
}

impl fmt::Display for WorldError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::UnknownName => "the game has nothing of that name",
            Self::OutOfReach => "it is out of reach",
            Self::NotYours => "the block is not one of the mod's, or has nothing of that name",
            Self::NotEnough => "there are not that many",
            Self::TooMany => "it is more than a player can carry",
            Self::NoRoom => "it does not fit",
        })
    }
}

impl Error for WorldError {}

/// One of the six ways that there are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[expect(missing_docs, reason = "they say it themselves")]
pub enum Direction {
    Down,
    Up,
    North,
    South,
    West,
    East,
}

impl Direction {
    /// All of them.
    pub const ALL: [Self; 6] = [
        Self::Down,
        Self::Up,
        Self::North,
        Self::South,
        Self::West,
        Self::East,
    ];

    /// The way back.
    #[must_use]
    pub fn opposite(self) -> Self {
        match self {
            Self::Down => Self::Up,
            Self::Up => Self::Down,
            Self::North => Self::South,
            Self::South => Self::North,
            Self::West => Self::East,
            Self::East => Self::West,
        }
    }

    /// By the same order as below.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn number(self) -> i32 {
        self as i32
    }

    /// What it is in the game, which has them in the same order.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn from_number(number: i32) -> Option<Self> {
        Self::ALL.get(usize::try_from(number).ok()?).copied()
    }
}

/// A place a block in size, in the world where what the mod is dealing with
/// happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place {
    /// How far east.
    pub x: i32,
    /// How high.
    pub y: i32,
    /// How far south.
    pub z: i32,
}

impl Place {
    /// The place so many blocks further east, up and south.
    #[must_use]
    pub fn offset(self, x: i32, y: i32, z: i32) -> Self {
        Self {
            x: self.x.wrapping_add(x),
            y: self.y.wrapping_add(y),
            z: self.z.wrapping_add(z),
        }
    }

    /// The place so many blocks further that way.
    #[must_use]
    pub fn toward(self, direction: Direction, blocks: i32) -> Self {
        match direction {
            Direction::Down => self.offset(0, -blocks, 0),
            Direction::Up => self.offset(0, blocks, 0),
            Direction::North => self.offset(0, 0, -blocks),
            Direction::South => self.offset(0, 0, blocks),
            Direction::West => self.offset(-blocks, 0, 0),
            Direction::East => self.offset(blocks, 0, 0),
        }
    }

    /// The six places that touch this one.
    #[must_use]
    pub fn neighbors(self) -> [Self; 6] {
        Direction::ALL.map(|direction| self.toward(direction, 1))
    }

    /// How many blocks away another place is, in a straight line.
    #[must_use]
    pub fn distance(self, other: Self) -> f64 {
        let apart = |here: i32, there: i32| (f64::from(here) - f64::from(there)).powi(2);
        (apart(self.x, other.x) + apart(self.y, other.y) + apart(self.z, other.z)).sqrt()
    }

    /// The block here, or `None` when the place is not in the world or not
    /// loaded. Where there is nothing, it is `minecraft:air`.
    #[must_use]
    pub fn block(self) -> Option<Block> {
        host::block_at(self)
    }

    /// Puts a block here, in place of what there is.
    ///
    /// # Errors
    ///
    /// Fails when there is no such block, or the place is out of reach.
    pub fn set_block(self, block: &Block) -> Result<(), WorldError> {
        host::set_block(self, block)
    }

    /// Has [`Mod::block_timer`](crate::Mod::block_timer) called for the block
    /// here, which must be one of the mod's, when so much time has passed. The
    /// game counts in ticks: 20 are a second. That is kept with the world, and
    /// forgotten when another block takes the place. A block that is waiting
    /// already goes on as it was.
    ///
    /// # Errors
    ///
    /// Fails when the block is not the mod's, or the place is out of reach.
    pub fn wake_after(self, ticks: u32) -> Result<(), WorldError> {
        host::wake_after(self, ticks)
    }

    /// Plays a sound here for all who are near, such as
    /// `minecraft:block.bell.use`.
    ///
    /// # Errors
    ///
    /// Fails when there is no such sound, or the place is out of reach.
    pub fn play_sound(self, sound: &str) -> Result<(), WorldError> {
        host::play_sound(self, sound)
    }

    /// How the block here looks, or `None` when it is not one with looks.
    #[must_use]
    pub fn look(self) -> Option<Look> {
        host::look_at(self)
    }

    /// Has the block here look another way. It stays the same block: it goes on
    /// waiting, and keeps its front.
    ///
    /// # Errors
    ///
    /// Fails when the block has no such look, or the place is out of reach.
    pub fn set_look(self, look: &Look) -> Result<(), WorldError> {
        host::set_look(self, look)
    }

    /// Where the front of the block here is, or `None` when it has none. That is
    /// for the mod's own blocks, with `front = true` in `mod.toml`, and those of
    /// the game and others that turn the same way.
    #[must_use]
    pub fn front(self) -> Option<Direction> {
        host::front(self)
    }

    /// Whether redstone gives the block here power.
    #[must_use]
    pub fn is_powered(self) -> bool {
        host::is_powered(self)
    }

    /// How light it is here, from 0 to 15.
    #[must_use]
    pub fn light(self) -> u8 {
        host::light(self)
    }

    /// Breaks the block here, with its sound and its bits flying about. With
    /// `drops`, it leaves what it does when a player breaks it.
    ///
    /// # Errors
    ///
    /// Fails when the place is out of reach.
    pub fn break_block(self, drops: bool) -> Result<(), WorldError> {
        host::break_block(self, drops)
    }

    /// Has items lie here for whoever picks them up.
    ///
    /// # Errors
    ///
    /// Fails when there is no such item, it is too many, or the place is out of
    /// reach.
    pub fn drop_item(self, item: &Item, count: u32) -> Result<(), WorldError> {
        host::drop_item(self, item, count)
    }

    /// Shows so many particles around the middle of this place, such as
    /// `minecraft:happy_villager`. Not for those kinds that need to be told
    /// more, such as a color.
    ///
    /// # Errors
    ///
    /// Fails when there are none of that kind, or the place is out of reach.
    pub fn particles(self, kind: &str, count: u32) -> Result<(), WorldError> {
        host::particles(self, kind, count)
    }

    /// Sets off an explosion here. TNT has a power of 4. More than 16 is taken
    /// for 16.
    ///
    /// # Errors
    ///
    /// Fails when the place is out of reach.
    pub fn explode(self, power: f32) -> Result<(), WorldError> {
        host::explode(self, power.clamp(0.0, 16.0))
    }
}
