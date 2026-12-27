//! What mods for kubers are written with.
//!
//! ```
//! use kubers_mod::{BlockUse, Mod, recall, register, remember};
//! use serde::{Deserialize, Serialize};
//!
//! #[derive(Default, Serialize, Deserialize)]
//! #[serde(default)]
//! struct Counter {
//!     clicks: u32,
//! }
//!
//! impl Mod for Counter {
//!     fn start() -> Self {
//!         Self::default()
//!     }
//!
//!     fn save(&self) -> Vec<u8> {
//!         remember(self)
//!     }
//!
//!     fn load(&mut self, saved: &[u8]) {
//!         *self = recall(saved);
//!     }
//!
//!     fn block_used(&mut self, used: BlockUse) -> bool {
//!         self.clicks += 1;
//!         used.player.say(&format!("{} clicks", self.clicks));
//!         true
//!     }
//! }
//!
//! register!(Counter);
//! ```
//!
//! Which blocks and items there are is told in the mod's `mod.toml`, and
//! [`names!`] gives each a constant. `kubers new` starts a mod, `kubers build`
//! makes the file that players get, and `kubers dev` keeps a running game up to
//! date with it. [`testing`] tries a mod without the game, and [`kit`] has ready
//! what many mods need.

mod event;
mod host;
pub mod kit;
mod name;
mod player;
mod program;
mod saved;
#[cfg(not(target_arch = "wasm32"))]
pub mod testing;
mod wire;
mod world;

pub use kubers_mod_macros::names;

pub use event::{
    BlockBreak, BlockPlace, BlockStep, BlockTimer, BlockUpdate, BlockUse, CommandUse, ItemEat,
    ItemUse, MobKill,
};
pub use name::{Block, Item, Look};
pub use player::{Player, players};
#[doc(hidden)]
pub use program::{REVISION, buffer, fill_buffer, report_panics, take_buffer, tell};
pub use saved::{recall, remember};
pub use world::{
    Direction, Place, WorldError, announce, command, dimension, is_day, is_raining, log, now,
    random,
};

/// A mod: what it remembers, and what it does.
///
/// There is one for each world that is opened, and another whenever a new
/// version takes over or the last one panicked. What goes from one to the next
/// is only what [`save`](Mod::save) gives.
///
/// All of it runs on the server's side, one call at a time, and the game waits
/// meanwhile. A mod that takes longer than five seconds is stopped. What comes of
/// the mod's own doing, such as a creature that dies in its explosion, it gets to
/// know after it has finished.
pub trait Mod {
    /// Makes the mod. There is no world yet.
    fn start() -> Self;

    /// Gives what is to be kept: with the world, and for a new version of the
    /// mod. Nothing, unless the mod says otherwise. [`remember`](crate::remember)
    /// makes it out of the mod itself.
    fn save(&self) -> Vec<u8> {
        Vec::new()
    }

    /// Takes back what [`save`](Mod::save) gave, maybe that of an older version.
    /// Comes right after [`start`](Mod::start), if there is anything.
    ///
    /// A panic here keeps what was saved from being written over.
    fn load(&mut self, saved: &[u8]) {
        let _ = saved;
    }

    /// A player used one of the mod's blocks, with a right click. Gives
    /// whether that did anything; if not, the player uses what they hold.
    fn block_used(&mut self, used: BlockUse) -> bool {
        let _ = used;
        false
    }

    /// A player put one of the mod's blocks somewhere.
    fn block_placed(&mut self, placed: BlockPlace) {
        let _ = placed;
    }

    /// A player is breaking one of the mod's blocks, which is still there. Not
    /// called for what else takes blocks away, such as explosions.
    fn block_broken(&mut self, broken: BlockBreak) {
        let _ = broken;
    }

    /// The time that [`Place::wake_after`] was given is over.
    fn block_timer(&mut self, timer: BlockTimer) {
        let _ = timer;
    }

    /// A player used one of the mod's items, with a right click. Only for
    /// those that `mod.toml` says are `usable`. Gives whether that did anything.
    fn item_used(&mut self, used: ItemUse) -> bool {
        let _ = used;
        false
    }

    /// A player ate one of the mod's items that are food.
    fn item_eaten(&mut self, eaten: ItemEat) {
        let _ = eaten;
    }

    /// A player is walking over one of the mod's blocks. Called again and again
    /// while they do, up to 20 times a second.
    fn block_stepped_on(&mut self, stepped: BlockStep) {
        let _ = stepped;
    }

    /// Something next to one of the mod's blocks has changed, such as the
    /// redstone there: see [`Place::is_powered`].
    fn block_updated(&mut self, updated: BlockUpdate) {
        let _ = updated;
    }

    /// A player used one of the commands in the mod's `mod.toml`.
    fn command_used(&mut self, used: CommandUse) {
        let _ = used;
    }

    /// A player entered the world.
    fn player_joined(&mut self, player: Player) {
        let _ = player;
    }

    /// A player killed a creature, or another player.
    fn mob_killed(&mut self, killed: MobKill) {
        let _ = killed;
    }

    /// Another second has passed. Places are in the overworld here.
    fn every_second(&mut self) {}
}

/// Has the code in the guide compiled and run with the other tests.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/making-mods.md")]
struct Guide;
