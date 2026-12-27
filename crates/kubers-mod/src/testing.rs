//! A small world to try a mod in, for the mod's own tests. It takes no game, so
//! `cargo test` is all there is to it.
//!
//! ```
//! use kubers_mod::testing::Game;
//! use kubers_mod::{Block, BlockUse, Mod, Place};
//!
//! const LAMP: Block = Block::named("lamps:lamp");
//!
//! struct Lamps;
//!
//! impl Mod for Lamps {
//!     fn start() -> Self {
//!         Self
//!     }
//!
//!     fn block_used(&mut self, used: BlockUse) -> bool {
//!         used.player.say("click");
//!         true
//!     }
//! }
//!
//! let mut game = Game::<Lamps>::new();
//! let place = Place { x: 0, y: 64, z: 0 };
//! game.place_block(place, &LAMP);
//! assert!(game.use_block(place));
//! assert_eq!(game.said(), ["click"]);
//! ```
//!
//! It is air all over at first, with one player in it. It takes every name with
//! a `:` in it for one of the game's, and knows no rules: blocks do not fall, and
//! items do not run out by being used.

mod ask;
mod fluid;
pub(crate) mod host;
mod manifest;
mod mob;
mod store;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::mem;

use self::manifest::Manifest;
use self::mob::Mobs;
use self::store::Stores;
use crate::player::EntityId;
use crate::{
    Block, BlockBreak, BlockPlace, BlockStep, BlockTimer, BlockUpdate, BlockUse, CommandUse,
    Direction, Item, ItemEat, ItemMine, ItemUse, Look, MobKill, Mod, Place, Player,
};

const AIR: Block = Block::named("minecraft:air");
const PLAYER: EntityId = EntityId([7; 16]);

/// Where the worlds of the game begin and end, from below.
const HEIGHTS: std::ops::Range<i32> = -64..320;

/// As many as the game gives at once: a hundred stacks.
const MOST: u32 = 6400;

struct Timer {
    due: u64,
    place: Place,
    block: Block,
}

#[derive(Default)]
struct World {
    blocks: BTreeMap<Place, Block>,
    timers: Vec<Timer>,
    now: u64,
    items: BTreeMap<Item, u32>,
    held: Option<Item>,
    looks: BTreeMap<Place, Look>,
    fronts: BTreeMap<Place, Direction>,
    powered: BTreeSet<Place>,
    dropped: Vec<(Place, Item, u32)>,
    commands: Vec<String>,
    dimension: String,
    is_night: bool,
    is_sneaking: bool,
    health: f32,
    effects: Vec<String>,
    experience: u32,
    /// None when the player is in another world.
    stands: Option<Place>,
    said: Vec<String>,
    shown: Vec<String>,
    sounds: Vec<(Place, String)>,
    drawn: u32,
    stores: Stores,
    mobs: Mobs,
    about: Manifest,
    worn: u32,
    dressed: Vec<Item>,
}

thread_local! {
    /// What the mod's calls go to. Each test runs in a thread of its own.
    static WORLD: RefCell<World> = RefCell::default();
}

fn world<T>(does: impl FnOnce(&mut World) -> T) -> T {
    WORLD.with_borrow_mut(does)
}

/// A game with a mod in it, and nothing else.
#[derive(Debug)]
pub struct Game<M> {
    made: M,
}

impl<M: Mod> Game<M> {
    /// Opens a new world. There can be one at a time in a test.
    #[must_use]
    #[expect(
        clippy::new_without_default,
        reason = "it takes the place of the last one"
    )]
    pub fn new() -> Self {
        Self::open(Manifest::of_this_mod())
    }

    fn open(about: Manifest) -> Self {
        world(|world| {
            *world = World {
                stands: Some(Place { x: 0, y: 64, z: 0 }),
                health: 20.0,
                dimension: "minecraft:overworld".to_owned(),
                about,
                ..World::default()
            };
        });
        Self { made: M::start() }
    }

    /// Closes the world and opens it again, which leaves the mod with what it
    /// saved.
    pub fn reopen(&mut self) {
        let saved = self.made.save();
        self.made = M::start();
        if !saved.is_empty() {
            self.made.load(&saved);
        }
    }

    /// The mod itself.
    pub fn made(&self) -> &M {
        &self.made
    }

    /// The one player there is.
    #[must_use]
    pub fn player(&self) -> Player {
        player()
    }

    /// Has the player hold an item, of which they get one if they have none.
    pub fn hold(&mut self, item: &Item) {
        world(|world| {
            world.items.entry(item.clone()).or_insert(1);
            world.held = Some(item.clone());
        });
    }

    /// Has the player stand somewhere, or go to another world with `None`. They
    /// start in the middle of this one.
    pub fn move_player(&mut self, place: Option<Place>) {
        world(|world| world.stands = place);
    }

    /// The player puts a block somewhere, and the mod gets to know. For blocks
    /// that are not the mod's there is [`Place::set_block`].
    pub fn place_block(&mut self, place: Place, block: &Block) {
        world(|world| world.put(place, block));
        self.made.block_placed(BlockPlace {
            block: block.clone(),
            place,
            player: player(),
        });
    }

    /// The player breaks the block that is there, and the mod gets to know.
    pub fn break_block(&mut self, place: Place) {
        self.made.block_broken(BlockBreak {
            block: at(place),
            place,
            player: player(),
        });
        world(|world| world.put(place, &AIR));
    }

    /// The player uses the block that is there. Gives whether the mod did
    /// anything.
    pub fn use_block(&mut self, place: Place) -> bool {
        let did = self.made.block_used(BlockUse {
            block: at(place),
            place,
            player: player(),
        });
        if !did {
            // Its screen is there for when the mod does nothing else.
            let _ = self.player().open_block(place);
        }
        did
    }

    /// The player uses one of the mod's items, on a block or not. Gives whether
    /// the mod did anything.
    pub fn use_item(&mut self, item: &Item, place: Option<Place>) -> bool {
        self.hold(item);
        self.made.item_used(ItemUse {
            item: item.clone(),
            place,
            player: player(),
        })
    }

    /// Lets time pass. Blocks that were to be woken meanwhile are.
    pub fn pass(&mut self, ticks: u32) {
        for _ in 0..ticks {
            let due = world(|world| {
                world.now += 1;
                let now = world.now;
                let (due, waiting) = mem::take(&mut world.timers)
                    .into_iter()
                    .partition(|timer| timer.due <= now);
                world.timers = waiting;
                due
            });
            for Timer { place, block, .. } in due {
                // It may have gone in this very tick.
                if at(place) == block {
                    self.made.block_timer(BlockTimer { block, place });
                }
            }
            if world(|world| world.now) % 20 == 0 {
                self.made.every_second();
                self.mobs_think();
            }
            self.tell_of_mobs();
        }
    }

    /// Turns the front of a block somewhere, as the player does by where they
    /// stand when they place it.
    pub fn turn(&mut self, place: Place, front: Direction) {
        world(|world| world.fronts.insert(place, front));
    }

    /// Gives a place redstone power, or takes it away. The mod gets to know when
    /// the block there is its own.
    pub fn power(&mut self, place: Place, is_powered: bool) {
        world(|world| {
            if is_powered {
                world.powered.insert(place);
            } else {
                world.powered.remove(&place);
            }
        });
        let block = at(place);
        if !block.id().starts_with("minecraft:") {
            self.made.block_updated(BlockUpdate { block, place });
        }
    }

    /// The player walks over the block that is there.
    pub fn step_on(&mut self, place: Place) {
        self.made.block_stepped_on(BlockStep {
            block: at(place),
            place,
            player: player(),
        });
    }

    /// The player eats one of the mod's items.
    pub fn eat(&mut self, item: &Item) {
        self.made.item_eaten(ItemEat {
            item: item.clone(),
            player: player(),
        });
    }

    /// The player uses one of the mod's commands, such as `home garden`.
    pub fn use_command(&mut self, line: &str) {
        let (command, words) = line.split_once(' ').unwrap_or((line, ""));
        self.made.command_used(CommandUse {
            command: command.to_owned(),
            words: words.to_owned(),
            player: player(),
        });
    }

    /// The player enters the world. Nothing else in a test makes them.
    pub fn join(&mut self) {
        self.made.player_joined(player());
    }

    /// The player kills a creature, such as `minecraft:zombie`.
    pub fn kill(&mut self, mob: &str, place: Place) {
        self.made.mob_killed(MobKill {
            mob: mob.to_owned(),
            place,
            player: player(),
        });
    }

    /// The player breaks the block that is there with one of the mod's items. For
    /// one of the mod's blocks there is [`break_block`](Self::break_block).
    pub fn mine(&mut self, item: &Item, place: Place) {
        self.hold(item);
        self.made.item_mined(ItemMine {
            item: item.clone(),
            block: at(place),
            place,
            player: player(),
        });
        world(|world| world.put(place, &AIR));
    }

    /// Has the player wear these pieces of armor, and no others.
    pub fn dress(&mut self, armor: &[Item]) {
        world(|world| world.dressed = armor.to_vec());
    }

    /// How much the mod wore out what the player holds since this was last
    /// asked.
    #[must_use]
    pub fn worn(&mut self) -> u32 {
        world(|world| mem::take(&mut world.worn))
    }

    /// Has the player sneak, or stop to.
    pub fn sneak(&mut self, is_sneaking: bool) {
        world(|world| world.is_sneaking = is_sneaking);
    }

    /// Has what comes happen in another of the game's worlds, such as
    /// `minecraft:the_nether`. The blocks stay the same.
    pub fn travel(&mut self, dimension: &str) {
        world(|world| dimension.clone_into(&mut world.dimension));
    }

    /// Has it be night, or day again.
    pub fn night(&mut self, is_night: bool) {
        world(|world| world.is_night = is_night);
    }

    /// The items that were dropped since this was last asked, and where.
    #[must_use]
    pub fn dropped(&mut self) -> Vec<(Place, Item, u32)> {
        world(|world| mem::take(&mut world.dropped))
    }

    /// The game's commands that the mod ran since this was last asked.
    #[must_use]
    pub fn commands(&mut self) -> Vec<String> {
        world(|world| mem::take(&mut world.commands))
    }

    /// The effects that the player got since this was last asked.
    #[must_use]
    pub fn effects(&mut self) -> Vec<String> {
        world(|world| mem::take(&mut world.effects))
    }

    /// The experience that the player got since this was last asked.
    #[must_use]
    pub fn experience(&mut self) -> u32 {
        world(|world| mem::take(&mut world.experience))
    }

    /// What the player was told since this was last asked, announcements
    /// among it.
    #[must_use]
    pub fn said(&mut self) -> Vec<String> {
        world(|world| mem::take(&mut world.said))
    }

    /// What the player was shown since this was last asked.
    #[must_use]
    pub fn shown(&mut self) -> Vec<String> {
        world(|world| mem::take(&mut world.shown))
    }

    /// The sounds that were played since this was last asked, and where.
    #[must_use]
    pub fn sounds(&mut self) -> Vec<(Place, String)> {
        world(|world| mem::take(&mut world.sounds))
    }
}

fn player() -> Player {
    Player::new(PLAYER, "Tester".to_owned())
}

fn at(place: Place) -> Block {
    host::block_at(place).unwrap_or(AIR)
}

impl World {
    fn put(&mut self, place: Place, block: &Block) {
        if self.blocks.insert(place, block.clone()).as_ref() != Some(block) {
            self.empty_out(place);
            self.looks.remove(&place);
            self.fronts.remove(&place);
        }
        self.timers
            .retain(|timer| timer.place != place || timer.block == *block);
    }
}
