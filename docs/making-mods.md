# Making mods for kubers

A mod is a folder with a `mod.toml`, which says what it adds to the game, and a Rust
program, which says what that does. Much needs no program at all.

- [Starting](#starting)
- [What `mod.toml` takes](#what-modtoml-takes)
- [What a program gets to know](#what-a-program-gets-to-know)
- [What a program can do](#what-a-program-can-do)
- [Ready-made parts](#ready-made-parts)
- [Remembering things](#remembering-things)
- [Trying it without the game](#trying-it-without-the-game)

## Starting

```sh
rustup target add wasm32-unknown-unknown   # once
kubers new my_mod --from machine
```

That makes a mod which is done and works, for you to change. These are the ones to
start from:

| `--from`  | What it shows                                                          |
| --------- | ---------------------------------------------------------------------- |
| `lamp`    | A block with two looks, redstone, and an item that works from afar.     |
| `machine` | A block that turns ore into dust, with a front, a tool and recipes.     |
| `wand`    | An item with spells that need rest, mining whole veins, and food.       |
| `lucky`   | A block full of surprises, and monsters that drop something new.        |
| `homes`   | Commands for a server, `/sethome` and `/home`. Players need no mod.     |

Then, in its folder:

```sh
cargo test                             # tries the mod without the game
kubers dev . --game path/to/instance   # updates the running game on every save
kubers build .                         # makes the .krs file for players
```

## What `mod.toml` takes

This one has everything there is. All but the first three lines, and the names of
things, may be left out.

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
tier = "stone"          # wood, stone, iron or diamond: with less it drops nothing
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
`blocks::oven::LIT` and `items::BUN`. A name that is not there does not compile.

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

With a **player**:

| | |
| --- | --- |
| `say`, `show`, `title`                         | In the chat, above the hand, or large. |
| `place`, `teleport`                            | Where they are.                        |
| `held`, `holds`, `count`, `give`, `take`       | What they carry.                       |
| `health`, `heal`, `hurt`, `effect`, `experience` | How they are.                        |
| `is_sneaking`, `is_creative`, `name`           | What they do, and who they are.        |

With the **world**: `announce`, `players`, `now`, `random`, `is_day`, `is_raining`,
`dimension`, and `log` for whoever looks into the game's log.

`command` runs any of the game's own commands, for what is missing here:

```rust
use kubers_mod::{Place, command};

fn send_pig(place: Place) -> Result<(), String> {
    let Place { x, y, z } = place;
    command(&format!("summon minecraft:pig {x} {y} {z}"))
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
places and players in it:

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

It is not the game: what other blocks and creatures do does not happen there. The
mods to start from all have tests like this.
