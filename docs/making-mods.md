# Making mods for kubers

A mod is a folder with a `mod.toml`, which says what it adds to the game, and a Rust
program, which says what that does. Much needs no program at all.

- [What you need](#what-you-need)
- [Your first mod](#your-first-mod)
- [Mods to start from](#mods-to-start-from)
- [What `mod.toml` takes](#what-modtoml-takes)
- [Machines and screens](#machines-and-screens)
- [Fluids](#fluids)
- [Tools and armor](#tools-and-armor)
- [Ores, and blocks of other shapes](#ores-and-blocks-of-other-shapes)
- [Creatures](#creatures)
- [Changing Minecraft itself](#changing-minecraft-itself)
- [What a program gets to know](#what-a-program-gets-to-know)
- [What a program can do](#what-a-program-can-do)
- [Ready-made parts](#ready-made-parts)
- [Remembering things](#remembering-things)
- [Trying it without the game](#trying-it-without-the-game)
- [When something goes wrong](#when-something-goes-wrong)
- [What is not possible yet](#what-is-not-possible-yet)

## What you need

- **[Rust](https://rustup.rs)**, and what it needs to make programs for the game:

  ```sh
  rustup target add wasm32-unknown-unknown   # once
  ```

- **kubers**, [built as the README says](../README.md#getting-started). Below, `kubers`
  stands for the full path to that program, unless it is on your `PATH`.
- **An instance to try mods in**, in Prism Launcher or PolyMC: plain Minecraft 26.1.2,
  without a mod loader, with kubers as its wrapper command. The README tells how.

You need to know a little Rust. The first chapters of
[its book](https://doc.rust-lang.org/book/) are enough to begin.

## Your first mod

This makes a present, a block that leaves a surprise when someone opens it.

**1. Start it.** The name of the folder becomes the mod's id: small letters, digits
and `_`.

```sh
kubers new my_gifts
cd my_gifts
```

What you have now is a whole mod, with a lamp:

```text
my_gifts/
├── mod.toml        what the mod adds to the game
├── src/lib.rs      what that does
├── assets/         pictures, and the game's own kinds of files
└── Cargo.toml      for Rust; you rarely need to touch it
```

**2. Say what there is.** Replace all of `mod.toml` with this:

```toml
id = "my_gifts"
name = "My Gifts"
version = "0.1.0"
description = "Presents with a surprise in them."

[blocks.gift]
name = "Gift"
hardness = 0.5
sound = "wool"

[[recipes]]
makes = "gift"
from = ["minecraft:paper", "minecraft:red_dye", "minecraft:string"]
```

**3. Draw it.** Save a PNG of 16 by 16 pixels as
`assets/my_gifts/textures/block/gift.png`. Until you have one, a copy of `lamp.png`,
which is in the same folder, will do.

**4. Say what it does.** Replace all of `src/lib.rs` with this:

```rust,ignore
use kubers_mod::kit::draw;
use kubers_mod::{BlockUse, Item, Mod, WorldError, names, register};

// Makes blocks::GIFT out of what mod.toml has.
names!();

/// What may be in it, and how likely each is next to the others.
static PRIZES: [(u16, Item); 3] = [
    (70, Item::named("minecraft:cookie")),
    (25, Item::named("minecraft:emerald")),
    (5, Item::named("minecraft:diamond")),
];

fn open(gift: &BlockUse) -> Result<(), WorldError> {
    let place = gift.place;
    place.break_block(false)?; // false: the gift itself is gone
    if let Some(prize) = draw(&PRIZES) {
        place.drop_item(prize, 1)?;
    }
    place.particles("minecraft:happy_villager", 20)?;
    place.play_sound("minecraft:entity.player.levelup")
}

struct Gifts;

impl Mod for Gifts {
    fn start() -> Self {
        Self
    }

    // A player used one of the mod's blocks.
    fn block_used(&mut self, used: BlockUse) -> bool {
        if let Err(error) = open(&used) {
            used.player.say(&format!("It does not open: {error}"));
        }
        true // the player did something, so nothing else happens
    }
}

register!(Gifts);

#[cfg(test)]
mod tests {
    use kubers_mod::Place;
    use kubers_mod::testing::Game;

    use super::*;

    #[test]
    fn a_gift_has_one_prize() {
        let mut game = Game::<Gifts>::new();
        let place = Place { x: 0, y: 64, z: 0 };
        game.place_block(place, &blocks::GIFT);
        game.use_block(place);
        assert_ne!(place.block(), Some(blocks::GIFT));
        assert_eq!(game.dropped().len(), 1);
    }
}
```

**5. Try it without the game.** This runs the test at the end of the program, in a
small world that stands in for Minecraft:

```sh
cargo test
```

**6. Try it in the game.** Leave this running. It builds the mod, puts it in the
instance, and does both again whenever you save a file:

```sh
kubers dev . --game path/to/instance
```

The instance is a folder such as `~/.local/share/PrismLauncher/instances/My mods`; the
launcher opens it with *Folder*. Now open the game from the launcher. The gift is in
the creative inventory, under *kubers Mods*, or comes with `/give @s my_gifts:gift`.

**7. Change it while you play.** Put another prize in, make the `3` a `4`, and save.
The game says that the new version is running, and the next gift may have it. Only new
blocks, items, creatures and the like need the game to be opened again.

**8. Give it to others.** This makes `my_gifts-0.1.0.krs`:

```sh
kubers build .
```

Players put that file in their `mods` folder, beside mods of any other kind. It runs on
every system, but only with kubers. Raise `version` in `mod.toml` with each one that
you give away.

## Mods to start from

`kubers new my_mod --from machine` starts with another mod than the lamp. All of them
are done, work, and have tests:

| `--from`  | What it shows                                                          |
| --------- | ---------------------------------------------------------------------- |
| `lamp`    | A block with two looks, redstone, and an item that works from afar.     |
| `machine` | Machines with slots, energy and a screen, for the pipes of all mods.    |
| `gear`    | An ore to find, and tools and armor that can do more than others.       |
| `press`   | A machine with tanks, and a fluid that players can pour out.            |
| `creature` | A monster that calls for help, and animals, one with a body of its own. |
| `rules`   | Changes to Minecraft itself: its items, creatures, rules and methods.   |
| `wand`    | An item with spells that need rest, mining whole veins, and food.       |
| `lucky`   | A block full of surprises, and monsters that drop something new.        |
| `homes`   | Commands for a server, `/sethome` and `/home`. Players need no mod.     |
| `shop`    | A screen with buttons that trade emeralds for things.                   |

The code in them is explained, and yours to take apart.

## What `mod.toml` takes

This is what most mods need, and more comes below. All but the first three lines, and
the names of things, may be left out.

```toml
id = "bakery"
name = "Bakery"
version = "1.0.0"
description = "Bread, and what bakes it."

[blocks.oven]
name = { en_us = "Oven", pt_br = "Forno" }   # or just "Oven"
hardness = 3.5          # how long it takes to break; stone has 1.5
sound = "metal"         # glass, grass, gravel, metal, sand, stone, wood or wool
light = 0               # from 0 to 15
front = true            # turns to the player who places it
looks.lit.light = 13    # another way to look, with its own light
looks.cold = {}         # and one more, with the block's
tool = "pickaxe"        # axe, hoe, pickaxe or shovel: breaks it faster
tier = "stone"          # wood, stone, iron, diamond or netherite: with less it drops nothing
drops = [               # itself when left out, nothing when empty
    { item = "oven" },
    { item = "minecraft:coal", count = [1, 3], chance = 0.5 },
]

[items.bun]
name = "Bun"
tooltip = "Best while warm"
stack = 16              # how many fit in one slot, up to 99
glint = true            # shines like something enchanted
food = { hunger = 5, saturation = 6.0, always = true }

[items.bell]
name = "Baker's Bell"
usable = true           # has item_used called; not for food

[[recipes]]             # on a crafting table, lying like this
makes = "oven"
shape = [
    "BBB",
    "B B",
    "BBB",
]
where = { B = "minecraft:bricks" }

[[recipes]]             # on a crafting table, in any order
makes = "bun"
count = 3
from = ["minecraft:wheat", "minecraft:wheat", "#minecraft:eggs"]

[[recipes]]             # in a furnace
makes = "minecraft:charcoal"
smelt = "bun"
seconds = 10
experience = 0.1

[commands.bake]         # /bake, for everyone
[commands.closeshop]    # /closeshop, for operators only
op = true
```

What has no `:` in its name is the mod's own. A `#` stands for any of a tag's items.

**Pictures** are PNG files of 16 by 16 pixels:

| File                                      | For                                    |
| ----------------------------------------- | -------------------------------------- |
| `assets/bakery/textures/block/oven.png`   | All sides of a block. Has to be there. |
| `…/oven_front.png`, `_side`, `_top`, `_bottom` | Those sides, if they differ.      |
| `…/oven_lit.png`                          | The block when it looks `lit`.         |
| `…/oven_lit_front.png` and so on          | One side of it then.                   |
| `assets/bakery/textures/item/bun.png`     | An item. Has to be there.              |

For what `mod.toml` has no words for, write the game's own files, in `assets/` and
`data/`. They come before what kubers makes of `mod.toml`.

## Machines and screens

A block with slots holds items, and one with energy holds that. Pipes, hoppers and
cables of all mods work with both, and nothing gets lost when the block is broken.

```toml
[blocks.mill]
name = "Mill"
energy = { holds = 10000, takes = 200 }     # what cables bring in a tick, at most

[blocks.mill.slots.grain]
at = [38, 35]           # where on the screen, from its corner
size = [1, 1]           # how many beside and below each other
kind = "input"          # see below; storage when left out
takes = ["minecraft:wheat", "#c:seeds"]     # everything when left out

[blocks.mill.slots.flour]
at = [116, 26]
size = [2, 2]
kind = "output"

[blocks.mill.screen]    # what players see when they use it
bars.progress = { at = [72, 35] }
bars.power = { at = [8, 18], fills = "up", shows = "energy" }
texts.status = { at = [62, 58], color = "#404040", says = "Waiting" }
buttons.grind = { at = [8, 76], size = [60, 20], name = "Grind" }
```

| `kind`    | Players        | Pipes and hoppers |
| --------- | -------------- | ----------------- |
| `storage` | Put in and take | Put in and take  |
| `input`   | Put in and take | Put in           |
| `output`  | Take           | Take              |
| `private` | Put in and take | Nothing          |

Energy is in the unit that the mods for NeoForge share. With `gives = 200`, the block
gives as much to each block around it in a tick, as generators do.

A bar `fills` like an `arrow`, to the `right` or `up`. A button may have an `item` drawn
on it; its name shows when players point at it. The player's own items are below, and
the screen grows with what is on it. To draw all of it yourself, bring a picture:
`assets/bakery/textures/gui/mill.png`, 256 by 256 pixels, with the screen in its corner.

A screen that belongs to no block goes in `[screens.menu]`, with a `title` and the same
`bars`, `texts` and `buttons`. The program opens it with `open_screen`. With
`inventory = true` it shows what the player carries.

What the machine does is for the program:

```rust
use kubers_mod::{Bar, BlockTimer, Item, Mod, Slots, WorldError};

// With names!(), these are blocks::mill::slots::GRAIN and so on.
const GRAIN: Slots = Slots::named("grain");
const FLOUR: Slots = Slots::named("flour");
const PROGRESS: Bar = Bar::named("progress");
const WHEAT: Item = Item::named("minecraft:wheat");
const SUGAR: Item = Item::named("minecraft:sugar");

struct Mills;

/// Makes one, if there is all it takes.
fn grind(at: kubers_mod::Place) -> Result<(), WorldError> {
    at.insert(&FLOUR, &SUGAR, 1)?;                  // fails when it does not fit
    let paid = at.use_energy(400).and_then(|()| at.extract(&GRAIN, &WHEAT, 1));
    if paid.is_err() {
        at.extract(&FLOUR, &SUGAR, 1)?;             // so there is none for free
    }
    at.set_bar(&PROGRESS, 1, 4)                     // a quarter is done
}

impl Mod for Mills {
    fn start() -> Self {
        Self
    }

    fn block_timer(&mut self, timer: BlockTimer) {
        if let Err(error) = grind(timer.place) {
            kubers_mod::log(&error.to_string());
        }
    }
}
```

## Fluids

A block with `tanks` holds fluids. Buckets fill and empty them, and so do the pipes of
all mods. Amounts are in thousandths of a bucket.

```toml
[fluids.syrup]
name = "Syrup"
light = 2               # from 0 to 15
thick = true            # flows like lava, and not like water
color = "#c06a1e"       # colors its picture; without, that is taken as it is

[blocks.kettle]
name = "Kettle"

[blocks.kettle.tanks.water]
at = [30, 18]           # where on the screen
size = [18, 54]         # this when left out
holds = 4000            # four buckets
kind = "input"          # as with slots; storage when left out
takes = ["minecraft:water"]     # everything when left out

[blocks.kettle.tanks.syrup]
at = [116, 18]
holds = 4000
kind = "output"
```

A fluid of the mod's own comes with its bucket, `syrup_bucket`, and players can pour
it out. It needs two pictures: `assets/<id>/textures/block/syrup.png`, of how it lies
there, and `…/item/syrup_bucket.png`. With `…/block/syrup_flow.png`, it looks different
where it flows.

```rust
use kubers_mod::{BUCKET, Fluid, Place, Tank, WorldError};

// With names!(), these are fluids::SYRUP and blocks::kettle::tanks::WATER.
const SYRUP: Fluid = Fluid::named("bakery:syrup");
const FROM: Tank = Tank::named("water");
const TO: Tank = Tank::named("syrup");

/// Makes a bucket of syrup out of one of water, if both tanks allow it.
fn boil(at: Place) -> Result<(), WorldError> {
    let water = at.fluid(&FROM).map_or(0, |fluid| fluid.amount);
    if water < BUCKET {
        return Err(WorldError::NotEnough);
    }
    at.add_fluid(&TO, &SYRUP, BUCKET)?;
    at.use_fluid(&FROM, &Fluid::WATER, BUCKET)
}
```

## Tools and armor

They are made of a material: one of the game's (`wood`, `stone`, `copper`, `iron`,
`gold`, `diamond` or `netherite`), or one of your own.

```toml
[materials.ruby]
durability = 900        # how often a tool can be used; iron has 250
level = "diamond"       # breaks what diamond tools do
speed = 7               # iron has 6
damage = 3              # added to that of each tool; iron has 2
enchanting = 16         # iron has 14
repair = "ruby"         # mends them on an anvil

[materials.ruby.armor]  # in half shields
helmet = 3
chestplate = 7
leggings = 6
boots = 3
lasts = 25              # iron has 15, diamond 33
toughness = 1           # diamond has 2
steadiness = 0.1        # against being pushed; netherite has 0.1

[items.ruby]
name = "Ruby"

[items.sword]
name = "Ruby Sword"
tool = "sword"          # or pickaxe, axe, shovel or hoe
material = "ruby"

[items.dagger]
name = "Dagger"
tool = "sword"
material = "iron"
damage = 4              # as players see it, in place of the usual
attacks = 2.5           # in a second

[items.boots]
name = "Ruby Boots"
armor = "boots"         # or helmet, chestplate or leggings
material = "ruby"

[items.whistle]         # no tool, but it wears out too
name = "Whistle"
usable = true
durability = 50
```

Enchantments and anvils know them for what they are. Armor needs a picture of how it
looks when it is worn, 64 by 32 pixels, laid out like the game's:
`assets/<id>/textures/entity/equipment/humanoid/ruby.png`, and
`…/humanoid_leggings/ruby.png` for leggings.

The program gets to know when they are used, with `item_hit` and `item_mined`.

## Ores, and blocks of other shapes

```toml
[blocks.ruby_ore]
name = "Ruby Ore"
hardness = 3
tool = "pickaxe"
tier = "iron"
drops = [{ item = "ruby", count = [1, 2] }]     # more with fortune

[blocks.ruby_ore.found]
in = ["stone", "deepslate"]     # or netherrack, or end_stone
heights = [-48, 32]             # from the lowest to the highest
veins = 6                       # in each piece of the world, 16 blocks wide
size = 6                        # blocks in a vein, at most
biomes = "#minecraft:is_forest" # everywhere when left out

[blocks.table]
name = "Table"
boxes = [                       # each from one corner to the other, in sixteenths
    [0, 14, 0, 16, 16, 16],
    [6, 0, 6, 10, 14, 10],
]

[blocks.mist]
name = "Mist"
solid = false                   # players walk through it
clear = true                    # what is behind it shows, as with glass

[items.ruby]
name = "Ruby"
```

Ores are only in parts of the world that nobody has been to yet. An ore that is broken
with silk touch leaves itself.

## Creatures

```toml
[mobs.imp]
name = "Imp"
kind = "monster"        # goes for players; an animal stays and has young
body = "player"         # or pig, cow, chicken, spider or creeper
size = 0.6              # beside the game's own with that body
health = 14             # in half hearts; a zombie has 20
damage = 3              # without, it never fights
speed = 0.3             # a zombie has 0.23
experience = 6
sounds = "minecraft:vex"    # those of its body when left out
thinks = true           # has mob_thinks called once a second, for each
drops = [{ item = "minecraft:coal", count = [0, 2] }]
found = { biomes = "#minecraft:is_nether", often = 40, group = [1, 3] }

[mobs.piggy]
name = "Piggy"
kind = "animal"
body = "pig"
food = "minecraft:golden_carrot"    # follows it, and has young from it
```

Each needs a picture, `assets/<id>/textures/entity/imp.png`, laid out like that of the
game's creature. For the body of a player, any skin of 64 by 64 pixels will do. An animal
with `damage` fights back.

Each comes with an item that brings one, `imp_spawn_egg`. It looks like one of the
game's, unless there is `assets/<id>/textures/item/imp_spawn_egg.png`.

By itself the game brings monsters where it is dark, and animals on grass.
`often` counts beside the others there: zombies have 95, cows 8.

### A body of its own

Make it in [Blockbench](https://www.blockbench.net), as a *Bedrock Entity* with *Box UV*,
and give it `body = "own"`:

```toml
[mobs.snail]
name = "Snail"
kind = "animal"
body = "own"
box = [0.5, 0.5]        # how wide and high it is, in blocks
```

Export it to `assets/<id>/bodies/snail.geo.json`, and its animations to
`…/snail.animation.json`. The creature shows `idle` when it stands, `walk` when it walks
and `attack` with every blow, if there are such animations. All others are for the
program: `mob.play("hide")`. Values in animations have to be numbers, not Molang.

### What they do

The program tells them:

```rust
use kubers_mod::{MobHurt, MobKind, Mod};

const IMP: MobKind = MobKind::named("imps:imp"); // mobs::IMP with names!()

struct Imps;

impl Mod for Imps {
    fn start() -> Self {
        Self
    }

    /// All imps around come to help.
    fn mob_hurt(&mut self, hurt: MobHurt) {
        if let Some(player) = &hurt.by {
            for other in hurt.place.mobs(16.0, Some(&IMP)) {
                let _ = other.attack(player);
            }
        }
    }
}
```

## Changing Minecraft itself

A mod may change what is there without it, of the game or of other mods. There are four
ways, the simplest first.

**Things** are changed in `mod.toml`, by their whole names. What is left out stays:

```toml
[changes]
without_recipes = ["minecraft:tnt"]

[changes.items."minecraft:ender_pearl"]
stack = 64              # also durability and glint

[changes.items."minecraft:rotten_flesh"]
food = { hunger = 6, saturation = 4.0 }

[changes.blocks."minecraft:obsidian"]
hardness = 10           # it has 50; -1 cannot be broken
resistance = 6          # against explosions; it has 1200
light = 4
drops = [{ item = "minecraft:crying_obsidian" }]

[changes.mobs."minecraft:zombie"]
health = 30             # also damage, speed and size
drops = [{ item = "minecraft:emerald", chance = 0.1 }]
```

New recipes for things of others go in `[[recipes]]`, as for the mod's own.

**Files** of the game are replaced by those of the mod in the same place: pictures and
texts in `assets/minecraft`, recipes, loot and world generation in `data/minecraft`.

**Rules** are for the program. It is asked before something happens, if `mod.toml` has
it among its `asks`:

```toml
asks = ["break", "place", "use", "hurt", "spawn", "chat"]
```

| Asks    | Function    | Answer                                                        |
| ------- | ----------- | ------------------------------------------------------------- |
| `break` | `may_break` | Whether a player may break a block, of any mod.               |
| `place` | `may_place` | Whether they may place one.                                   |
| `use`   | `may_use`   | Whether they may use one, or something on it.                 |
| `spawn` | `may_spawn` | Whether a creature may come by itself. Not for those that come with new land. |
| `hurt`  | `hurting`   | How many half hearts a player or creature is to lose.         |
| `chat`  | `chat`      | What the others get to read, or `None` for nothing.           |

```rust
use kubers_mod::{Being, BlockBreak, Harm, Mod};

struct Rules;

impl Mod for Rules {
    fn start() -> Self {
        Self
    }

    fn may_break(&mut self, broken: BlockBreak) -> bool {
        broken.block.id() != "minecraft:spawner"
    }

    fn hurting(&mut self, harm: Harm) -> f32 {
        match harm.whom {
            Being::Player(_) if harm.cause == "minecraft:fall" => 0.0,
            _ => harm.half_hearts,
        }
    }
}
```

**Hooks** are for all else. They sit in a method of the game, or of a mod that is
written in Java, and the program decides what comes of each call:

```toml
[hooks.slippery]
class = "net.minecraft.world.level.block.Block"
method = "getFriction"
takes = []              # only needed when there are several of that name:
                        # takes = ["BlockState", "int"]
at = "end"              # or start, before the method does anything
```

```rust
use kubers_mod::{HookAnswer, HookCall, Mod};

struct Ice;

impl Mod for Ice {
    fn start() -> Self {
        Self
    }

    fn hooked(&mut self, call: HookCall) -> HookAnswer {
        // With several hooks, call.hook tells which: hooks::SLIPPERY.
        let friction = call.gives.and_then(|gives| gives.decimal());
        match friction {
            Some(friction) if friction < 0.9 => HookAnswer::Give(0.98.into()),
            _ => HookAnswer::GoOn,
        }
    }
}
```

- `Give` is what the method gives. At its start, it does nothing else then;
  `Give(Value::Nothing)` is for methods that give nothing.
- `Take` has it take other values, at its start.
- Numbers, texts, places, blocks, items, players and creatures can be read and
  changed. Anything else is a `Value::Other`, which can only be handed on.

Some things to know about hooks:

- They are for the server's side, where the rules of the game are. What players see is
  drawn in another thread, and no program is asked there.
- They are not asked about what a mod does itself.
- Every call takes a little time. Keep away from methods that the game calls many times
  in each tick.
- The game's methods may change with every version of it. A hook that has lost its
  place does nothing, and players are told so when they enter a world.
- What is new in `[changes]` and `[hooks]` counts when the game is opened again.

## What a program gets to know

A mod is a type that implements `Mod`. It takes from it what it cares about:

| Function           | When                                                           |
| ------------------ | -------------------------------------------------------------- |
| `block_used`       | A player used one of the mod's blocks.                         |
| `block_placed`     | A player placed one.                                           |
| `block_broken`     | A player is breaking one.                                      |
| `block_stepped_on` | A player walks over one.                                       |
| `block_updated`    | Something beside one has changed, such as its redstone.        |
| `block_timer`      | The time that `wake_after` was asked for is over.              |
| `item_used`        | A player used an item with `usable = true`.                    |
| `item_eaten`       | A player ate an item with `food`.                              |
| `command_used`     | A player used one of the mod's commands.                       |
| `player_joined`    | A player entered the world.                                    |
| `mob_killed`       | A player killed a creature.                                    |
| `every_second`     | A second has passed.                                           |
| `button_pressed`   | A player pressed a button on one of the mod's screens.         |
| `contents_changed` | Players or pipes put items in a block, or took some out.       |
| `item_hit`         | A player hit a creature with one of the mod's items.           |
| `item_mined`       | A player is breaking any block with one of them.               |
| `mob_used`         | A player used one of the mod's creatures.                      |
| `mob_hurt`         | One of them was hurt, and lives.                               |
| `mob_died`         | One of them died.                                              |
| `mob_thinks`       | One with `thinks = true` may do something, once a second.      |

What it is asked before something happens is
[above](#changing-minecraft-itself).

```rust
use kubers_mod::{BlockUse, CommandUse, Mod, register};

struct Bakery;

impl Mod for Bakery {
    fn start() -> Self {
        Self
    }

    fn block_used(&mut self, used: BlockUse) -> bool {
        used.player.say("The oven is hot!");
        true // the player did something, so nothing else happens
    }

    fn command_used(&mut self, used: CommandUse) {
        used.player.say(&format!("You wrote {}", used.words));
    }
}

register!(Bakery);
```

`names!();` at the top gives the program what `mod.toml` has: `blocks::OVEN`,
`blocks::oven::LIT`, `items::BUN` and `mobs::IMP`. What a block holds and shows goes by
what it is: `blocks::mill::slots::GRAIN`, `tanks`, `bars`, `texts` and `buttons`. There
are `fluids` and `hooks` too. A name that is not there does not compile.

## What a program can do

With a **place**:

| | |
| --- | --- |
| `offset`, `toward`, `neighbors`, `distance` | Other places, seen from this one. |
| `block`, `set_block`, `break_block`         | What is there.                    |
| `look`, `set_look`, `front`                 | How it looks and is turned.       |
| `is_powered`, `light`                       | Redstone and light.               |
| `wake_after`                                | Has `block_timer` called later.   |
| `drop_item`                                 | Items to pick up.                 |
| `play_sound`, `particles`, `explode`        | Effects.                          |
| `contents`, `stored`, `insert`, `extract`   | What is in the slots of a block of the mod. |
| `energy`, `add_energy`, `use_energy`        | The energy of one.                |
| `offer_item`, `request_item`, `offer_energy` | Gives to any block, or takes from it, as a pipe does. |
| `fluid`, `add_fluid`, `use_fluid`           | What is in its tanks.             |
| `offer_fluid`, `request_fluid`              | The same for any block, as pipes do. |
| `set_bar`, `set_text`                       | What the screen of a block shows. |
| `mobs`, `summon`                            | Creatures around, and new ones.   |

With a **player**:

| | |
| --- | --- |
| `say`, `show`, `title`                         | In the chat, above the hand, or large. |
| `place`, `teleport`                            | Where they are.                        |
| `held`, `holds`, `count`, `give`, `take`       | What they carry.                       |
| `health`, `heal`, `hurt`, `effect`, `experience` | How they are.                        |
| `is_sneaking`, `is_creative`, `name`           | What they do, and who they are.        |
| `wears`, `wear_held`                           | Armor, and using up the tool in hand.  |
| `open_block`, `open_screen`                    | Shows them a screen.                   |

With a **creature**, of any mod or the game's own:

| | |
| --- | --- |
| `kind`, `place`, `health`                      | Which it is, where and how.            |
| `heal`, `hurt`, `effect`                       | How it gets better or worse.           |
| `walk_to`, `teleport`                          | Where it goes.                         |
| `attack`, `attack_mob`, `calm`                 | Whom it goes for.                      |
| `play`                                         | Shows one of its animations.           |
| `set_name`, `remove`                           | Its name, and doing away with it.      |

With the **world**: `announce`, `players`, `now`, `random`, `is_day`, `is_raining`,
`dimension`, and `log` for whoever looks into the game's log.

`command` runs any of the game's own commands, for what is missing here:

```rust
use kubers_mod::{Place, command};

fn strike(place: Place) -> Result<(), String> {
    let Place { x, y, z } = place;
    command(&format!("summon minecraft:lightning_bolt {x} {y} {z}"))
}
```

What can fail gives a `Result`, whose error says why in words. A mod reaches only
what is loaded, and never makes the game load more.

## Ready-made parts

`kubers_mod::kit` has what many mods need:

```rust
use kubers_mod::kit::{Area, Cooldowns, Paint, connected, draw};
use kubers_mod::{Block, Place, Player};

struct Spells {
    waits: Cooldowns<Player>,
}

impl Spells {
    /// Has each player wait for five seconds.
    fn cast(&mut self, player: Player, ore: Place) {
        if let Err(left) = self.waits.try_use(player.clone(), 5) {
            player.show(&format!("Wait {left} seconds").red());
            return;
        }
        // The whole vein, up to 32 blocks.
        for place in connected(ore, 32) {
            let _ = place.break_block(true);
        }
        // One in ten times a diamond.
        let prize = draw(&[(90, "coal"), (10, "diamond")]);
        player.say(&format!("You found {}!", prize.unwrap_or(&"nothing").aqua().bold()));
    }
}

/// How much glass there is up to three blocks around.
fn glass_around(place: Place) -> usize {
    const GLASS: Block = Block::named("minecraft:glass");
    let near = Area::around(place, 3).places();
    near.filter(|place| place.block() == Some(GLASS)).count()
}
```

## Remembering things

What `save` gives is kept with the world. It also goes to a new version of the mod,
when `kubers dev` brings one. `remember` and `recall` make it out of any type, with
places, players and creatures in it:

```rust
use std::collections::BTreeMap;

use kubers_mod::{BlockUse, Mod, Player, recall, register, remember};
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)] // so that a newer version may remember more
struct Guests {
    visits: BTreeMap<Player, u32>,
}

impl Mod for Guests {
    fn start() -> Self {
        Self::default()
    }

    fn save(&self) -> Vec<u8> {
        remember(self)
    }

    fn load(&mut self, saved: &[u8]) {
        *self = recall(saved);
    }

    fn block_used(&mut self, used: BlockUse) -> bool {
        *self.visits.entry(used.player).or_default() += 1;
        true
    }
}

register!(Guests);
```

## Trying it without the game

`kubers_mod::testing::Game` stands in for the game in `cargo test`. It has a player
who uses blocks, eats, writes commands and walks about, and time that passes at once:

```rust
use kubers_mod::testing::Game;
use kubers_mod::{Block, BlockTimer, BlockUse, Mod, Place};

const BOMB: Block = Block::named("bakery:bomb");

struct Bombs;

impl Mod for Bombs {
    fn start() -> Self {
        Self
    }

    fn block_used(&mut self, used: BlockUse) -> bool {
        used.place.wake_after(60).is_ok()
    }

    fn block_timer(&mut self, timer: BlockTimer) {
        let _ = timer.place.explode(4.0);
    }
}

let mut game = Game::<Bombs>::new();
let place = Place { x: 0, y: 64, z: 0 };
game.place_block(place, &BOMB);
game.use_block(place);
game.pass(59);
assert_eq!(place.block(), Some(BOMB));
game.pass(1);
assert_ne!(place.block(), Some(BOMB));
```

There is much more for what a mod has: `put_in`, `take_out`, `charge` and `press` for
machines, `pour` and `draw` for tanks, `mine`, `dress` and `hit_mob` for gear, and
`use_mob` for creatures. `try_break`, `harm`, `chat` and the like ask the mod for its
rules, and `call_hook` calls one of its hooks.

It is not the game: what other blocks and creatures do does not happen there. The
mods to start from all have tests like this.

## When something goes wrong

| What you see | What to do |
| --- | --- |
| *the mod does not compile* | What Rust says is above it. If it cannot find `core` or `std`, run `rustup target add wasm32-unknown-unknown`. |
| *cannot find* `GIFT` *in* `blocks` | `mod.toml` has no such block. Names are in capitals in the program: `gift` is `GIFT`. |
| *it has no* `assets/…/gift.png` | It has to be where the message says, with the very name that `mod.toml` has. |
| *has no mods folder* | Open the instance once from the launcher, which makes it. |
| *close the game and open it again* | What has changed is something that the game only takes while it opens. |
| *had an error and starts over* | The program panicked, in the line that the message names. The mod goes on with what `save` gave last. |
| *got stuck and was stopped* | One call took more than five seconds. Look for a loop that never ends. |
| Nothing happens | See whether the function is the right one, and whether an item has `usable = true` or the question is in `asks`. |

`log("...")` writes to `logs/latest.log` in the game's folder, where the errors of all
mods are too, with more about them than the chat tells.

## What is not possible yet

- Other versions than Minecraft 26.1.2.
- Drawing on the screen by the program, or asking which keys are pressed. It runs where
  the world is, on the server's side.
- Reaching files or the internet.
- Dimensions, biomes and enchantments have no words of their own in `mod.toml`. The
  game's own files for them, in `data/`, work as in a datapack.

Dedicated servers have not been tried. If something else is missing, tell us in an
[issue](https://github.com/Murilinho145SG/project-kubers/issues).
