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

mod ask;
mod event;
mod fluid;
mod hook;
mod host;
pub mod kit;
mod mob;
mod name;
mod player;
mod program;
mod saved;
mod store;
#[cfg(not(target_arch = "wasm32"))]
pub mod testing;
mod wire;
mod world;

pub use kubers_mod_macros::names;

pub use ask::{Being, ChatLine, Harm, MobSpawn};
pub use event::{
    BlockBreak, BlockPlace, BlockStep, BlockTimer, BlockUpdate, BlockUse, ButtonPress, CommandUse,
    ContentsChange, ItemEat, ItemHit, ItemMine, ItemUse, MobDeath, MobHurt, MobKill, MobThink,
    MobUse,
};
pub use fluid::{BUCKET, FluidAmount};
pub use hook::{HookAnswer, HookCall, Value};
pub use mob::Mob;
pub use name::{Bar, Block, Button, Fluid, Hook, Item, Look, MobKind, Screen, Slots, Tank, Text};
pub use player::{Player, players};
#[doc(hidden)]
pub use program::{REVISION, buffer, fill_buffer, report_panics, take_buffer, tell};
pub use saved::{recall, remember};
pub use store::Stack;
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

    /// A player pressed a button on one of the mod's screens.
    fn button_pressed(&mut self, pressed: ButtonPress) {
        let _ = pressed;
    }

    /// Players or pipes put items or fluids in one of the mod's blocks, or took
    /// some out.
    /// What the mod itself does there is not told, nor what energy comes and
    /// goes.
    fn contents_changed(&mut self, changed: ContentsChange) {
        let _ = changed;
    }

    /// A player used one of the mod's creatures, with a right click. Gives
    /// whether that did anything; if not, animals take what they are fed with.
    fn mob_used(&mut self, used: MobUse) -> bool {
        let _ = used;
        false
    }

    /// One of the mod's creatures was hurt, and lives.
    fn mob_hurt(&mut self, hurt: MobHurt) {
        let _ = hurt;
    }

    /// One of the mod's creatures died, of whatever it was.
    fn mob_died(&mut self, died: MobDeath) {
        let _ = died;
    }

    /// A creature of the mod may do something. Called once a second for each of
    /// those that `mod.toml` says that `thinks`.
    fn mob_thinks(&mut self, thinks: MobThink) {
        let _ = thinks;
    }

    /// A player hit a creature with one of the mod's items in their hand.
    fn item_hit(&mut self, hit: ItemHit) {
        let _ = hit;
    }

    /// A player is breaking a block with one of the mod's items in their hand.
    /// The block is still there.
    fn item_mined(&mut self, mined: ItemMine) {
        let _ = mined;
    }

    /// A player goes about breaking a block: any, not only one of the mod's. Gives
    /// whether they may. Asked only with `"break"` among the `asks` in `mod.toml`,
    /// as it goes for all of these questions. What the mod itself does is never
    /// asked about.
    fn may_break(&mut self, broken: BlockBreak) -> bool {
        let _ = broken;
        true
    }

    /// A player goes about placing a block: any, which is there for a moment
    /// already. Gives whether they may. Asked with `"place"` among the `asks`.
    fn may_place(&mut self, placed: BlockPlace) -> bool {
        let _ = placed;
        true
    }

    /// A player goes about using a block, such as a door or a chest, or something
    /// they hold on it. Gives whether they may. Asked with `"use"` among the
    /// `asks`, and once for each hand.
    fn may_use(&mut self, used: BlockUse) -> bool {
        let _ = used;
        true
    }

    /// A creature is about to come by itself. Gives whether it may. Asked with
    /// `"spawn"` among the `asks`, but not for those that come along with new
    /// land.
    fn may_spawn(&mut self, spawn: MobSpawn) -> bool {
        let _ = spawn;
        true
    }

    /// A player or any creature is about to be hurt. Gives how many half hearts
    /// it is to take, before armor and the like: 0 for none. Asked with `"hurt"`
    /// among the `asks`.
    fn hurting(&mut self, harm: Harm) -> f32 {
        harm.half_hearts
    }

    /// A player is about to say something to all. Gives what they are to read, or
    /// `None` for nothing. Asked with `"chat"` among the `asks`.
    fn chat(&mut self, line: ChatLine) -> Option<String> {
        Some(line.text)
    }

    /// A method of the game that the mod has one of its `hooks` in is being
    /// called. Gives what is to come of it.
    fn hooked(&mut self, call: HookCall) -> HookAnswer {
        let _ = call;
        HookAnswer::GoOn
    }

    /// Another second has passed. Places are in the overworld here.
    fn every_second(&mut self) {}
}

/// Has the code in the guide compiled and run with the other tests.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/making-mods.md")]
struct Guide;
