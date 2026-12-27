//! What mods for kubers are written with.
//!
//! ```
//! use kubers_mod::prelude::*;
//!
//! /// Counts how often it was clicked.
//! #[block(name = "Counter", hardness = 2, sound = Wood, tool = Axe)]
//! struct Counter {
//!     clicks: u32, // each block has its own, kept with the world
//! }
//!
//! impl BlockEvents for Counter {
//!     fn used(&mut self, e: &Used) -> Action {
//!         self.clicks += 1;
//!         e.player.show(&format!("{} clicks", self.clicks));
//!         Action::Done
//!     }
//! }
//!
//! #[kubers_mod::main]
//! fn start(game: &mut Registry) {
//!     game.block::<Counter>()
//!         .recipe(shaped!["PPP", "PRP", "PPP"; P = tags::PLANKS, R = items::REDSTONE]);
//! }
//! ```
//!
//! A mod is a Rust library. [`#[block]`](macro@block), [`#[item]`](macro@item),
//! [`#[mob]`](macro@mob) and [`#[fluid]`](macro@fluid) make things for the game out
//! of structs, [`BlockEvents`] and the others say what they do, and the function
//! with [`#[kubers_mod::main]`](macro@main) adds all of it to the game. The mod's
//! id, version and description are those in its `Cargo.toml`.
//!
//! `kubers new` starts a mod, `kubers build` makes the file that players get, and
//! `kubers dev` keeps a running game up to date with it. [`testing`] tries a mod
//! without the game, and [`kit`] has ready what many mods need.

// Mods name this crate, and so do the examples here.
extern crate self as kubers_mod;

#[doc(hidden)]
pub mod content;
mod dispatch;
mod event;
mod hook;
mod host;
pub mod kit;
mod mob;
mod name;
mod neighbor;
mod part;
mod player;
#[doc(hidden)]
pub mod program;
mod registry;
mod saved;
mod settings;
mod state;
#[cfg(not(target_arch = "wasm32"))]
pub mod testing;
mod vanilla;
mod watch;
mod wire;
mod world;

/// Makes a kind of block out of a struct.
///
/// What it can have in its brackets are the methods of [`BlockSettings`]. Its id is
/// the name of the struct: `BigLamp` is `big_lamp`, whose picture is
/// `assets/<mod>/textures/block/big_lamp.png`. `id = "..."` gives it another.
///
/// Its fields are what each block of the kind remembers, kept with the world: all
/// that serde can write and that has a default. Those with an attribute stand for
/// something of the block instead: a [`Slot`], a [`Tank`], its [`Energy`], a
/// [`Look`], and a [`Bar`], a [`Label`] or a [`Button`] on its screen.
///
/// ```
/// use kubers_mod::prelude::*;
///
/// #[block(name(en_us = "Oven", pt_br = "Forno"), front, sound = Metal, tool = Pickaxe)]
/// struct Oven {
///     #[slot(input, at = (56, 35), only = [items::POTATO])]
///     food: Slot,
///     #[bar(at = (80, 35))]
///     progress: Bar,
///     #[look(light = 12)]
///     hot: Look,
///     done: u32,
/// }
/// ```
pub use kubers_mod_macros::block;
/// Makes a kind of fluid out of a struct without fields, with its bucket.
///
/// What it can have in its brackets are the methods of [`FluidSettings`]. Its
/// pictures are `textures/block/juice.png` and `textures/item/juice_bucket.png` for
/// a struct `Juice`.
pub use kubers_mod_macros::fluid;
/// Makes a kind of item out of a struct without fields.
///
/// What it can have in its brackets are the methods of [`ItemSettings`]. Its
/// picture is `assets/<mod>/textures/item/<id>.png`.
///
/// ```
/// use kubers_mod::prelude::*;
///
/// #[item(name = "Berry Pie", food(hunger = 6, saturation = 7.2, always))]
/// struct Pie;
/// ```
pub use kubers_mod_macros::item;
/// Marks the function where a mod starts, in the crate's root.
///
/// What it can have in its brackets are the methods of [`ModSettings`].
pub use kubers_mod_macros::main;
/// Makes a material for tools and armor out of a struct without fields.
///
/// What it can have in its brackets are the methods of [`MaterialSettings`]. It
/// comes along with the items that are made of it.
///
/// ```
/// use kubers_mod::prelude::*;
///
/// #[item(name = "Ruby")]
/// struct Ruby;
///
/// #[material(id = "ruby", durability = 900, level = Diamond, repair = Ruby)]
/// struct OfRuby;
///
/// #[item(name = "Ruby Sword", tool = Sword, material = OfRuby)]
/// struct RubySword;
/// ```
pub use kubers_mod_macros::material;
/// Makes a kind of creature out of a struct.
///
/// What it can have in its brackets are the methods of [`MobSettings`], of which
/// `monster` or `animal` is needed. Its fields are what each creature of the kind
/// remembers. Its picture is `assets/<mod>/textures/entity/<id>.png`.
pub use kubers_mod_macros::mob;
/// Makes a screen out of a struct that belongs to no block, and that the mod opens.
///
/// What it can have in its brackets are the methods of [`ScreenSettings`]. Its
/// fields are [`Label`]s and [`Button`]s.
///
/// ```
/// use kubers_mod::prelude::*;
///
/// #[screen(title = "Shop", inventory = true)]
/// struct Shop {
///     #[label(at = (8, 20))]
///     money: Label,
///     #[button(at = (8, 34), item = items::BREAD, name = "Bread for an emerald")]
///     bread: Button,
/// }
///
/// fn open(player: &Player) -> Result {
///     Shop::open(player, |shop| shop.money.set("You have nothing"))
/// }
/// ```
pub use kubers_mod_macros::screen;

pub use content::{BlockType, FluidType, ItemType, MobType, ScreenType};
pub use event::{
    Action, BlockEvents, Broken, Changed, Died, Eaten, Hit, ItemEvents, ItemUsed, Mined, MobEvents,
    MobHurt, MobUsed, Placed, Pressed, ScreenEvents, Stepped, Think, Tick, Updated, Used,
};
pub use hook::{HookCall, Value};
pub use mob::Mob;
pub use name::{Biome, Block, Effect, Fluid, Item, MobKind, Particle, Sound, Tag};
pub use part::{BUCKET, Bar, Button, Energy, FluidAmount, Label, Look, Slot, Stack, Tank};
pub use player::{Player, players};
pub use registry::{
    Added, AddedCommand, AddedHook, BlockChange, Changeable, ItemChange, MobChange, Recipe,
    Registry,
};
pub use settings::{
    Armor, ArmorSettings, BarSettings, BlockSettings, BlockSound, Body, ButtonSettings, Color,
    Cuboid, EnergySettings, Fills, FluidSettings, FoodSettings, Ground, Ingredient, ItemSettings,
    LabelSettings, LookSettings, Loot, Material, MaterialSettings, MobSettings, ModSettings, Name,
    Number, OreSettings, ScreenSettings, SlotSettings, SpawnSettings, TankSettings, Tier, Tool,
};
pub use state::{Here, Lent, Saved};
pub use vanilla::{Cause, biomes, blocks, effects, fluids, items, mobs, particles, sounds, tags};
pub use watch::{
    Being, Breaking, Chat, Command, Event, EverySecond, Hurt, Joined, Killed, Placing, Reply,
    Spawning, Using,
};
pub use world::{
    Direction, Place, WorldError, announce, command, dimension, is_day, is_raining, log, now,
    random,
};

/// What comes of trying something in the game. With `?`, a function that gives one
/// ends where something fails.
pub type Result<T = (), E = WorldError> = std::result::Result<T, E>;

/// All that most mods need: `use kubers_mod::prelude::*;`
pub mod prelude {
    pub use crate::{
        Action, BUCKET, Bar, Being, Biome, Block, BlockEvents, BlockType, Breaking, Broken, Button,
        Cause, Changed, Chat, Command, Died, Direction, Eaten, Effect, Energy, EverySecond, Fluid,
        FluidType, Hit, HookCall, Hurt, Item, ItemEvents, ItemType, ItemUsed, Joined, Killed,
        Label, Look, Loot, Mined, Mob, MobEvents, MobHurt, MobKind, MobType, MobUsed, Particle,
        Place, Placed, Placing, Player, Pressed, Recipe, Registry, Result, Saved, ScreenEvents,
        ScreenType, Slot, Sound, Spawning, Stack, Stepped, Tag, Tank, Think, Tick, Updated, Used,
        Using, Value, WorldError, biomes, block, blocks, effects, fluid, fluids, item, items,
        material, mob, mobs, particles, screen, shaped, shapeless, sounds, tags,
    };
}

/// Has the code in the guide compiled and run with the other tests.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/making-mods.md")]
struct Guide;
