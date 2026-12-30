# Making mods for kubers

A mod is a Rust library. Structs are the things that it adds to the game, their fields
are what each of them holds and remembers, and one function says what there is. There
is nothing else to fill in: your editor knows all of it, and what is misspelled does not
compile.

- [What you need](#what-you-need)
- [Your first mod](#your-first-mod)
- [Mods to start from](#mods-to-start-from)
- [How a mod is made up](#how-a-mod-is-made-up)
- [Blocks](#blocks)
- [Items](#items)
- [Recipes](#recipes)
- [Machines and screens](#machines-and-screens)
- [Fluids](#fluids)
- [Tools and armor](#tools-and-armor)
- [Ores](#ores)
- [Creatures](#creatures)
- [Commands](#commands)
- [Events of the whole game](#events-of-the-whole-game)
- [Changing Minecraft itself](#changing-minecraft-itself)
- [What a mod can do](#what-a-mod-can-do)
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
├── src/lib.rs      the mod: what it adds, and what that does
├── assets/         pictures, and the game's own kinds of files
└── Cargo.toml      the mod's version, and what it is about
```

**2. Draw it.** Save a PNG of 16 by 16 pixels as
`assets/my_gifts/textures/block/gift.png`. Until you have one, a copy of `lamp.png`,
which is in the same folder, will do.

**3. Write it.** Replace all of `src/lib.rs` with this:

```rust,ignore
use kubers_mod::kit::draw;
use kubers_mod::prelude::*;

/// What may be in it, and how likely each is next to the others.
const PRIZES: [(u16, Item); 3] = [
    (70, items::COOKIE),
    (25, items::EMERALD),
    (5, items::DIAMOND),
];

/// The block. Its picture is gift.png, after the name of the struct.
#[block(name = "Gift", hardness = 0.5, sound = Wool)]
struct Gift;

impl Gift {
    fn open(&self, place: Place) -> Result {
        place.break_block(false)?; // false: the gift itself is gone
        if let Some(prize) = draw(&PRIZES) {
            place.drop_item(prize, 1)?;
        }
        place.particles(particles::HAPPY_VILLAGER, 20)?;
        place.play_sound(sounds::ENTITY_PLAYER_LEVELUP)
    }
}

impl BlockEvents for Gift {
    // A player used the block.
    fn used(&mut self, e: &Used) -> Action {
        self.open(e.place).into()
    }
}

/// Where the mod starts: says all that it adds to the game.
#[kubers_mod::main]
fn start(game: &mut Registry) {
    game.block::<Gift>()
        .recipe(shapeless![items::PAPER, items::RED_DYE, items::STRING]);
}

#[cfg(test)]
mod tests {
    use kubers_mod::testing::Game;

    use super::*;

    #[test]
    fn a_gift_has_one_prize() {
        let mut game = Game::new(start);
        let place = Place { x: 0, y: 64, z: 0 };
        game.place_block(place, Gift);
        game.use_block(place);
        assert_ne!(place.block(), Some(Gift::BLOCK));
        assert_eq!(game.dropped().len(), 1);
    }
}
```

**4. Try it without the game.** This runs the test at the end, in a small world that
stands in for Minecraft:

```sh
cargo test
```

**5. Try it in the game.** Leave this running. It builds the mod, puts it in the
instance, and does both again whenever you save a file:

```sh
kubers dev . --game path/to/instance
```

The instance is a folder such as `~/.local/share/PrismLauncher/instances/My mods`; the
launcher opens it with *Folder*. Now open the game from the launcher. The gift is in
the creative inventory, under *kubers Mods*, or comes with `/give @s my_gifts:gift`.

**6. Change it while you play.** Put another prize in, make the `3` a `4`, and save.
The game says that the new version is running, and the next gift may have it. Only new
blocks, items, creatures and the like need the game to be opened again.

**7. Give it to others.** This makes `my_gifts-0.1.0.krs`:

```sh
kubers build .
```

Players put that file in their `mods` folder, beside mods of any other kind. It runs on
every system, but only with kubers. Raise `version` in `Cargo.toml` with each one that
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

## How a mod is made up

`use kubers_mod::prelude::*;` brings all that most mods need. Then there are three
things to write:

1. **What there is**: a struct with `#[block]`, `#[item]`, `#[mob]`, `#[fluid]`,
   `#[material]` or `#[screen]`. In brackets is what it is like, and all of that may be
   left out.
2. **What it does**: `impl BlockEvents`, `ItemEvents`, `MobEvents` or `ScreenEvents` for
   that struct, with the functions that you care about.
3. **The start**: the function with `#[kubers_mod::main]`, which adds all of it to the
   game's [`Registry`](#what-start-can-add). What it does not add is not in the game.

`kubers build` calls the start function once and writes what it adds into the mod's
file. So it only says what there is: there is no world yet to do anything with.

The struct's name is its id: `BigLamp` is `my_mod:big_lamp`, and its pictures are
`big_lamp.png`. `id = "..."` gives it another. The mod's own id is the `name` in
`Cargo.toml`.

A **name** is a text, or one for each language:
`name(en_us = "Oven", pt_br = "Forno")`. So are `title`, `tooltip` and `says`.

The **game's own** things are in `items`, `blocks`, `mobs`, `fluids`, `tags`, `sounds`,
`effects`, `particles` and `biomes`: `items::STICK`, `tags::PLANKS`,
`biomes::IS_FOREST`. Those of other mods go by their whole names:

```rust
use kubers_mod::prelude::*;

const COGWHEEL: Block = Block::named("create:cogwheel");
const INGOTS: Tag = Tag::named("#c:ingots");
```

The **mod's own** things go by their structs, wherever one of the game's could be:
`e.player.give(Bun, 1)`. Those with fields, and all of them in a `const` or a comparison,
are `Oven::BLOCK`, `Bun::ITEM`, `Syrup::FLUID`, `Syrup::BUCKET`, `Imp::MOB` or `Imp::EGG`.

**Pictures** are PNG files of 16 by 16 pixels, in `assets/<id>/textures`:

| File                                           | For                                    |
| ---------------------------------------------- | -------------------------------------- |
| `block/oven.png`                               | All sides of a block. Has to be there. |
| `block/oven_front.png`, `_side`, `_top`, `_bottom` | Those sides, if they differ.       |
| `block/oven_lit.png`                           | The block when it looks `lit`.         |
| `block/oven_lit_front.png` and so on           | One side of it then.                   |
| `item/bun.png`                                 | An item. Has to be there.              |

For what there are no words for here, write the game's own files, in `assets/` and
`data/`. They come before what kubers makes.

### What `start` can add

| | |
| --- | --- |
| `game.block::<Oven>()`, `item`, `mob`, `fluid`  | One of the mod's things. `.recipe(...)` after it says how it is made. |
| `game.screen::<Shop>()`                         | A screen that belongs to no block.             |
| `game.recipe(item, recipe)`                     | A way to make something that is there anyway.  |
| `game.remove_recipe("minecraft:tnt")`           | Takes one away.                                |
| `game.command("home", go_home)`                 | A [command](#commands).                        |
| `game.on(no_fall_damage)`                       | A function for an [event](#events-of-the-whole-game) anywhere in the game. |
| `game.change(items::ENDER_PEARL).stack(64)`     | [Changes](#changing-minecraft-itself) what others added. |
| `game.hook(class, method, function)`            | A [hook](#changing-minecraft-itself) in the game's own code. |

## Blocks

```rust
use kubers_mod::prelude::*;

#[block(
    name(en_us = "Oven", pt_br = "Forno"),
    hardness = 3.5,         // how long it takes to break; stone has 1.5
    sound = Metal,          // or Glass, Grass, Gravel, Sand, Stone, Wood, Wool
    light = 3,              // from 0 to 15
    front,                  // turns to the player who places it
    tool = Pickaxe,         // or Axe, Hoe, Shovel: breaks it faster
    tier = Stone,           // with less than that it drops nothing
    drops = [               // itself when left out, nothing when empty
        Loot::of(Oven::BLOCK),
        Loot::of(items::COAL).count(1..=3).chance(0.5),
    ],
    ticks = 20,             // calls `tick` this often; a second has 20
)]
struct Oven {
    /// Another way to look, with its own light and pictures.
    #[look(light = 13)]
    lit: Look,
    /// Each oven has its own, kept with the world.
    fuel: u32,
}

impl BlockEvents for Oven {
    fn used(&mut self, e: &Used) -> Action {
        if e.player.take(items::COAL, 1).is_err() {
            return Action::Pass; // as if the mod had done nothing
        }
        self.fuel += 80;
        self.lit.show();
        Action::Done
    }

    fn tick(&mut self, _: &Tick) -> Result {
        self.fuel = self.fuel.saturating_sub(1);
        self.lit.show_if(self.fuel > 0);
        Ok(())
    }
}
```

A field without an attribute is what each block of the kind **remembers**. It can be of
any type that serde writes and that has a default: numbers, texts, `Option`, `Vec`,
your own. It is kept with the world and goes when the block does.

| `BlockEvents` | When                                                        |
| ------------- | ----------------------------------------------------------- |
| `used`        | A player used the block.                                    |
| `placed`      | A player placed it.                                         |
| `broken`      | A player is breaking it.                                    |
| `stepped`     | A player walks over it.                                     |
| `updated`     | Something beside it has changed, such as its redstone.      |
| `tick`        | Every so many `ticks`, or once after `place.wake_after(...)`. |
| `changed`     | Players or pipes put something in it, or took some out.     |
| `pressed`     | A player pressed a button on its screen.                    |

`used` gives an `Action`: `Done` when the mod did something, `OpenScreen` to show the
block's screen, and `Pass` for the game to go on as if nothing had been done. All others
give a `Result`, so that `?` ends them where something fails. What fails goes to the
game's log. With `.into()`, a `Result` becomes an `Action`.

`Oven::at(place)` gives the oven at another place, or `None` when there is none:

```rust
use kubers_mod::prelude::*;

#[block]
struct Beacon {
    calls: u32,
}

fn call(place: Place) {
    if let Some(mut beacon) = Beacon::at(place) {
        beacon.calls += 1; // kept when `beacon` goes
    }
}
```

Blocks of **other shapes** are made up of boxes, each from one corner to the other in
sixteenths of a block:

```rust
use kubers_mod::prelude::*;

#[block(boxes = [[0, 14, 0, 16, 16, 16], [6, 0, 6, 10, 14, 10]])]
struct Table;

#[block(
    solid = false, // players walk through it
    clear,         // what is behind it shows, as with glass
)]
struct Mist;
```

## Items

```rust
use kubers_mod::prelude::*;

#[item(
    name = "Bun",
    tooltip = "Best while warm",
    stack = 16, // how many fit in one slot, up to 99
    glint,      // shines like something enchanted
    food(hunger = 5, saturation = 6, always), // always: without being hungry too
)]
struct Bun;

impl ItemEvents for Bun {
    fn eaten(&mut self, e: &Eaten) -> Result {
        e.player.effect(effects::SPEED, 10, 1) // for 10 seconds, at level 1
    }
}

#[item(name = "Whistle", durability = 50)] // wears out when it is used up
struct Whistle;

impl ItemEvents for Whistle {
    fn used(&mut self, e: &ItemUsed) -> Action {
        e.player.wear_held(1);
        // On a block, or in the air.
        let place = e.place.or(e.player.place());
        place.map_or(Action::Pass, |place| {
            place.play_sound(sounds::BLOCK_NOTE_BLOCK_FLUTE).into()
        })
    }
}
```

| `ItemEvents` | When                                                          |
| ------------ | ------------------------------------------------------------- |
| `used`       | A player used it. For tools, only with `usable` in the brackets. |
| `eaten`      | A player ate it.                                              |
| `hit`        | A player hit a creature with it.                              |
| `mined`      | A player is breaking any block with it.                       |

## Recipes

```rust
use kubers_mod::prelude::*;

#[item]
struct Bun;
#[item]
struct Bell;

fn start(game: &mut Registry) {
    // On a crafting table, lying like this.
    game.item::<Bell>().recipe(shaped![
        " G ",
        "G G",
        "GGG";
        G = items::GOLD_INGOT
    ]);
    // In any order. A thing can have several recipes.
    game.item::<Bun>()
        .recipe(shapeless![items::WHEAT, items::WHEAT, tags::EGGS].count(3))
        .recipe(Recipe::smelt(items::BREAD).seconds(5).experience(0.1)); // in a furnace

    // For what is there without the mod.
    game.recipe(items::CHARCOAL, Recipe::smelt(Bun));
}
```

A tag stands for any of its items.

## Machines and screens

Fields with an attribute are parts of the block. With slots it holds items, with
`Energy` that. Pipes, hoppers and cables of all mods work with both, and nothing gets
lost when the block is broken.

```rust
use kubers_mod::prelude::*;

const STEPS: u32 = 10;

#[block(name = "Mill", ticks = 10)]
struct Mill {
    #[slot(input, at = (38, 35), only = [items::WHEAT, tags::VILLAGER_PLANTABLE_SEEDS])]
    grain: Slot,
    #[slot(output, at = (116, 26), size = (2, 2))] // how many beside and below each other
    flour: Slot,
    #[energy(holds = 10_000, takes = 200)] // what cables bring in a tick, at most
    energy: Energy,
    #[bar(at = (72, 35))]
    progress: Bar,
    #[bar(at = (8, 18), fills = Up, shows_energy)]
    power: Bar,
    #[label(at = (62, 58), color = 0x404040, says = "Waiting")]
    status: Label,
    #[button(at = (8, 76), size = (60, 20), name = "Empty it")]
    empty: Button,
    done: u32,
}

impl BlockEvents for Mill {
    fn tick(&mut self, _: &Tick) -> Result {
        if self.grain.has(items::WHEAT) && self.energy.take(400).is_ok() {
            self.done += 1;
        }
        if self.done >= STEPS {
            // Ends here when it does not fit, and then no wheat is used up.
            self.flour.add(items::SUGAR, 1)?;
            self.grain.take(items::WHEAT, 1)?;
            self.done = 0;
        }
        self.progress.set(self.done, STEPS);
        self.status.set(if self.done > 0 { "Grinding" } else { "Waiting" });
        Ok(())
    }

    fn pressed(&mut self, e: &Pressed) -> Result {
        if e.button == self.empty {
            for stack in self.flour.contents().into_iter().flatten() {
                self.flour.take(&stack.item, stack.count)?;
                e.player.give(&stack.item, stack.count)?;
            }
        }
        Ok(())
    }
}
```

All `at` are pixels from the screen's corner. Players see the screen when they use the
block, unless `used` does something else.

| In brackets | Players         | Pipes and hoppers |
| ----------- | --------------- | ----------------- |
| nothing     | Put in and take | Put in and take   |
| `input`     | Put in and take | Put in            |
| `output`    | Take            | Take              |
| `private`   | Put in and take | Nothing           |

| Part     | What it can do                                                             |
| -------- | -------------------------------------------------------------------------- |
| `Slot`   | `has`, `count`, `first`, `contents`, `add`, `take`                          |
| `Tank`   | `amount`, `content`, `add`, `take`                                          |
| `Energy` | `amount`, `add`, `take`                                                     |
| `Bar`    | `set(done, of)`. It `fills` as an `Arrow`, to the `Right` or `Up`.          |
| `Label`  | `set(text)`                                                                 |
| `Button` | Is compared with the one in `pressed`. An `item` can be drawn on it.        |
| `Look`   | `show`, `hide`, `show_if`, `is_shown`                                       |

`add` and `take` do all of it or nothing, and then give an `Err`. Only energy is added
as much as fits, and `add` gives how much that was. Energy is in the unit that the mods
for NeoForge share. With `gives = 200`, the block gives as much to each block around it
in a tick, as generators do.

The player's own items are below, and the screen grows with what is on it.
`screen(width = 200, height = 180, inventory = false)` among the block's settings has it
otherwise. To draw all of it yourself, bring a picture: `assets/<id>/textures/gui/mill.png`,
256 by 256 pixels, with the screen in its corner.

A screen that **belongs to no block** is a struct of its own, with labels and buttons:

```rust
use kubers_mod::prelude::*;

#[screen(title = "Menu", inventory = true)] // shows what the player carries, too
struct Menu {
    #[label(at = (8, 20))]
    greeting: Label,
    #[button(at = (8, 34), item = items::BREAD, name = "Something to eat")]
    bread: Button,
}

impl ScreenEvents for Menu {
    fn pressed(&mut self, e: &Pressed) -> Result {
        if e.button == self.bread {
            e.player.give(items::BREAD, 1)?;
        }
        Ok(())
    }
}

fn start(game: &mut Registry) {
    game.screen::<Menu>();
    game.command("menu", |e| {
        let name = e.player.name();
        Menu::open(&e.player, |menu| menu.greeting.set(format!("Hello {name}")))
    });
}
```

## Fluids

Buckets fill and empty tanks, and so do the pipes of all mods. Amounts are in
thousandths of a `BUCKET`.

```rust
use kubers_mod::prelude::*;

#[fluid(
    name = "Syrup",
    light = 2,          // from 0 to 15
    thick,              // flows like lava, and not like water
    color = 0xC06A1E,   // colors its picture; without, that is taken as it is
)]
struct Syrup;

#[block(name = "Kettle", ticks = 20)]
struct Kettle {
    #[tank(input, at = (30, 18), holds = 4 * BUCKET, only = [fluids::WATER])]
    water: Tank,
    #[tank(output, at = (116, 18), holds = 4 * BUCKET)]
    syrup: Tank,
}

impl BlockEvents for Kettle {
    fn tick(&mut self, _: &Tick) -> Result {
        if self.water.amount(fluids::WATER) >= BUCKET {
            self.syrup.add(Syrup, BUCKET)?;
            self.water.take(fluids::WATER, BUCKET)?;
        }
        Ok(())
    }
}

fn start(game: &mut Registry) {
    game.fluid::<Syrup>();
    game.block::<Kettle>();
}
```

A fluid of the mod's own comes with its bucket, and players can pour it out. It needs
two pictures: `assets/<id>/textures/block/syrup.png`, of how it lies there, and
`…/item/syrup_bucket.png`. With `…/block/syrup_flow.png`, it looks different where it
flows.

## Tools and armor

They are made of a material: `Wood`, `Stone`, `Copper`, `Iron`, `Gold`, `Diamond` or
`Netherite`, or one of your own.

```rust
use kubers_mod::prelude::*;

#[item(name = "Ruby")]
struct Ruby;

#[material(
    id = "ruby",
    durability = 900,   // how often a tool can be used; iron has 250
    level = Diamond,    // breaks what diamond tools do
    speed = 7,          // iron has 6
    damage = 3,         // added to that of each tool; iron has 2
    enchanting = 16,    // iron has 14
    repair = Ruby,      // mends them on an anvil
    armor(              // in half shields
        helmet = 3, chestplate = 7, leggings = 6, boots = 3,
        lasts = 25,         // iron has 15, diamond 33
        toughness = 1,      // diamond has 2
        steadiness = 0.1,   // against being pushed; netherite has 0.1
    ),
)]
struct OfRuby;

#[item(name = "Ruby Sword", tool = Sword, material = OfRuby)]
struct RubySword;

impl ItemEvents for RubySword {
    fn hit(&mut self, e: &Hit) -> Result {
        e.mob.effect(effects::SLOWNESS, 4, 2)
    }
}

#[item(name = "Ruby Boots", armor = Boots, material = OfRuby)]
struct RubyBoots;

#[item(
    name = "Dagger",
    tool = Sword,
    material = Iron,
    damage = 4,     // as players see it, in place of the usual
    attacks = 2.5,  // in a second
)]
struct Dagger;
```

A material needs no adding to the game: it comes with what is made of it. Enchantments
and anvils know tools and armor for what they are. Armor needs a picture of how it looks
when it is worn, 64 by 32 pixels, laid out like the game's:
`assets/<id>/textures/entity/equipment/humanoid/ruby.png`, and
`…/humanoid_leggings/ruby.png` for leggings.

## Ores

```rust
use kubers_mod::prelude::*;

#[item]
struct Ruby;

#[block(
    name = "Ruby Ore",
    hardness = 3,
    tool = Pickaxe,
    tier = Iron,
    drops = [Loot::of(Ruby).count(1..=2)],  // more with fortune
    found(
        ground = [Stone, Deepslate],        // or Netherrack, EndStone
        heights = -48..=32,                 // from the lowest to the highest
        veins = 6,                          // in each piece of the world, 16 blocks wide
        size = 6,                           // blocks in a vein, at most
        biomes = biomes::IS_FOREST,         // everywhere when left out
    ),
)]
struct RubyOre;
```

Ores are only in parts of the world that nobody has been to yet. An ore that is broken
with silk touch leaves itself.

## Creatures

```rust
use kubers_mod::prelude::*;

#[mob(
    name = "Imp",
    monster,            // goes for players; an `animal` stays and has young
    body = Player,      // or Pig, Cow, Chicken, Spider, Creeper
    size = 0.6,         // beside the game's own with that body
    health = 14,        // in half hearts; a zombie has 20
    damage = 3,         // without, it never fights
    speed = 0.3,        // a zombie has 0.23
    experience = 6,
    sounds = mobs::VEX, // those of its body when left out
    drops = [Loot::of(items::COAL).count(0..=2)],
    found(biomes = biomes::IS_NETHER, often = 40, group = 1..=3),
)]
struct Imp {
    /// Each imp has its own, kept with the world.
    blows: u32,
}

impl MobEvents for Imp {
    /// All imps around come to help.
    fn hurt(&mut self, e: &MobHurt) -> Result {
        self.blows += 1;
        if let Some(player) = &e.by {
            for other in e.place.mobs(16.0, Some(Imp::MOB)) {
                other.attack(player)?;
            }
        }
        Ok(())
    }
}

#[mob(
    name = "Piggy",
    animal,
    body = Pig,
    food = items::GOLDEN_CARROT, // follows it, and has young from it
)]
struct Piggy;
```

| `MobEvents` | When                                        |
| ----------- | ------------------------------------------- |
| `used`      | A player used it, with something in hand or not. |
| `hurt`      | It was hurt, and lives.                     |
| `died`      | It died.                                    |
| `think`     | Once a second, for each.                    |

Each needs a picture, `assets/<id>/textures/entity/imp.png`, laid out like that of the
game's creature. For the body of a player, any skin of 64 by 64 pixels will do. An animal
with `damage` fights back.

Each comes with an item that brings one, `Imp::EGG`. It looks like one of the game's,
unless there is `assets/<id>/textures/item/imp_spawn_egg.png`. A `recipe` for the
creature makes that item.

By itself the game brings monsters where it is dark, and animals on grass.
`often` counts beside the others there: zombies have 95, cows 8.

### A body of its own

Make it in [Blockbench](https://www.blockbench.net), as a *Bedrock Entity* with *Box UV*,
and give it `body = Own`:

```rust
use kubers_mod::prelude::*;

#[mob(animal, body = Own, room = (0.5, 0.5))] // how wide and high it is, in blocks
struct Snail;
```

Export it to `assets/<id>/bodies/snail.geo.json`, and its animations to
`…/snail.animation.json`. The creature shows `idle` when it stands, `walk` when it walks
and `attack` with every blow, if there are such animations. All others are for the
mod: `mob.play("hide")`. Values in animations have to be numbers, not Molang.

## Commands

What the function gives is said to the player: a text, or a `Result` with one, whose
`Err` is in red.

```rust
use kubers_mod::prelude::*;

/// `/heal 4`
fn heal(e: &mut Command) -> Result<String, String> {
    let much: f32 = e.words.parse().map_err(|_| "Write how much, such as /heal 4")?;
    e.player.heal(much);
    Ok(format!("You have {} half hearts", e.player.health()))
}

fn start(game: &mut Registry) {
    game.command("heal", heal).operators_only();
    game.command("where", |e| format!("{:?}", e.player.place()));
}
```

## Events of the whole game

Blocks, items and creatures of the mod have their own events. For all else there is
`game.on`, with a function that takes the event:

```rust
use kubers_mod::prelude::*;

fn no_fall_damage(e: &mut Hurt) {
    if e.cause == Cause::Fall {
        e.cancel();
    }
}

fn keep_spawners(e: &mut Breaking) {
    if e.block == blocks::SPAWNER && !e.player.is_creative() {
        e.player.show("That one stays");
        e.cancel();
    }
}

fn start(game: &mut Registry) {
    game.on(no_fall_damage);
    game.on(keep_spawners);
    game.on(|e: &mut Joined| e.player.say("Welcome!"));
}
```

| Event         | When                                               | What can be done about it    |
| ------------- | -------------------------------------------------- | ---------------------------- |
| `Breaking`    | A player is about to break a block, of any mod.    | `cancel()`                   |
| `Placing`     | … to place one.                                    | `cancel()`                   |
| `Using`       | … to use one, or something on it.                  | `cancel()`                   |
| `Spawning`    | A creature is about to come by itself. Not for those that come with new land. | `cancel()` |
| `Hurt`        | A player or creature is about to be hurt.          | `cancel()`, or change `half_hearts` |
| `Chat`        | A player says something.                           | `cancel()`, or change `text` |
| `Joined`      | A player entered the world.                        |                              |
| `Killed`      | A player killed a creature.                        |                              |
| `EverySecond` | A second has passed.                               |                              |

Several functions can be there for the same event. They are called in the order in which
they were added.

## Changing Minecraft itself

A mod may change what is there without it, of the game or of other mods. There are four
ways, the simplest first.

**Things** are changed by what is said of them. What is not said stays:

```rust
use kubers_mod::prelude::*;

fn start(game: &mut Registry) {
    game.change(items::ENDER_PEARL).stack(64);          // also durability and glint
    game.change(items::ROTTEN_FLESH).food(|it| it.hunger(6).saturation(4));
    game.change(blocks::OBSIDIAN)
        .hardness(10)       // it has 50; -1 cannot be broken
        .resistance(6)      // against explosions; it has 1200
        .light(4)
        .drops([Loot::of(items::CRYING_OBSIDIAN)]);
    game.change(mobs::ZOMBIE)
        .health(30)         // also damage, speed and size
        .drops([Loot::of(items::EMERALD).chance(0.1)]);
    game.remove_recipe("minecraft:tnt");
}
```

**Files** of the game are replaced by those of the mod in the same place: pictures and
texts in `assets/minecraft`, recipes, loot and world generation in `data/minecraft`.

**Rules** are changed with the [events](#events-of-the-whole-game) that can be
cancelled.

**Hooks** are for all else. They sit in a method of the game, or of a mod that is
written in Java, and the function decides what comes of each call:

```rust
use kubers_mod::prelude::*;

const BLOCK: &str = "net.minecraft.world.level.block.Block";

/// Has all blocks be as slippery as ice.
fn slippery(call: &mut HookCall) {
    if let Some(Value::Decimal(friction)) = call.gives
        && friction < 0.9
    {
        call.give(0.98);
    }
}

fn start(game: &mut Registry) {
    // At its end, with what it gives. Without that, before it does anything.
    game.hook(BLOCK, "getFriction", slippery).at_end();
    // `takes` tells it from others of that name, by the short names of the classes.
    game.hook(BLOCK, "stepOn", |call| call.cancel())
        .takes(&["Level", "BlockPos", "BlockState", "Entity"]);
}
```

- `call.give(...)` is what the method gives. At its start, it does nothing else then.
  `call.cancel()` is for methods that give nothing.
- `call.takes` can be changed at the start of a method, and `call.this` is what the
  method belongs to.
- Numbers, texts, places, blocks, items, players and creatures can be read and
  changed. Anything else is a `Value::Other`, which can only be handed on.

Some things to know about hooks:

- They are for the server's side, where the rules of the game are. What players see is
  drawn in another thread, and no mod is asked there.
- They are not asked about what a mod does itself.
- Every call takes a little time. Keep away from methods that the game calls many times
  in each tick.
- The game's methods may change with every version of it. A hook that has lost its
  place does nothing, and players are told so when they enter a world.
- New changes and hooks count when the game is opened again.

## What a mod can do

With a **place**:

| | |
| --- | --- |
| `offset`, `toward`, `neighbors`, `distance` | Other places, seen from this one. |
| `block`, `set_block`, `break_block`         | What is there.                    |
| `front`                                     | How the mod's block is turned.    |
| `is_powered`, `light`                       | Redstone and light.               |
| `wake_after`                                | Has the block's `tick` called later. |
| `drop_item`                                 | Items to pick up.                 |
| `play_sound`, `particles`, `explode`        | Effects.                          |
| `offer_item`, `request_item`, `offer_energy`, `offer_fluid`, `request_fluid` | Gives to any block, or takes from it, as a pipe does. |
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
| `open_block`                                   | Shows them the screen of a block.      |

With a **creature**, of any mod or the game's own:

| | |
| --- | --- |
| `kind`, `place`, `health`                      | Which it is, where and how.            |
| `heal`, `hurt`, `effect`                       | How it gets better or worse.           |
| `walk_to`, `teleport`                          | Where it goes.                         |
| `attack`, `attack_mob`, `calm`                 | Whom it goes for.                      |
| `play`                                         | Shows one of its animations.           |
| `set_name`, `remove`                           | Its name, and doing away with it.      |

With the **world**, from `kubers_mod`: `announce`, `players`, `now`, `random`, `is_day`,
`is_raining`, `dimension`, and `log` for whoever looks into the game's log.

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
use kubers_mod::prelude::*;

static WAITS: Saved<Cooldowns<Player>> = Saved::new("waits");

/// Has each player wait for five seconds.
fn cast(player: Player, ore: Place) -> Result {
    if let Err(left) = WAITS.get().try_use(player.clone(), 5) {
        player.show(&format!("Wait {left} seconds").red());
        return Ok(());
    }
    // The whole vein, up to 32 blocks.
    for place in connected(ore, 32) {
        place.break_block(true)?;
    }
    // One in ten times a diamond.
    let prize = draw(&[(90, "coal"), (10, "diamond")]);
    player.say(&format!("You found {}!", prize.unwrap_or(&"nothing").aqua().bold()));
    Ok(())
}

/// How much glass there is up to three blocks around.
fn glass_around(place: Place) -> usize {
    let near = Area::around(place, 3).places();
    near.filter(|place| place.block() == Some(blocks::GLASS)).count()
}
```

## Remembering things

What a **block or creature** remembers are its fields, as shown above. What is for the
**whole mod** goes in a `Saved`, with places, players and creatures in it if you like:

```rust
use std::collections::BTreeMap;

use kubers_mod::prelude::*;

/// Kept with the world by this name.
static VISITS: Saved<BTreeMap<Player, u32>> = Saved::new("visits");

fn welcome(e: &mut Joined) {
    let mut visits = VISITS.get();
    let times = visits.entry(e.player.clone()).or_default();
    *times += 1;
    e.player.say(&format!("Visit number {times}"));
}
```

Do not `get` it again while you have it: the mod ends with an error then. For a type of
your own, derive serde's `Serialize` and `Deserialize` and put `#[serde(default)]` on
it, so that a newer version of the mod may remember more.

All of it also goes to a new version of the mod, when `kubers dev` brings one. A field
that was not there before starts with its default.

## Trying it without the game

`kubers_mod::testing::Game` stands in for the game in `cargo test`. It has a player
who uses blocks, eats, writes commands and walks about, and time that passes at once:

```rust
use kubers_mod::prelude::*;
use kubers_mod::testing::Game;

#[block]
struct Bomb;

impl BlockEvents for Bomb {
    fn used(&mut self, e: &Used) -> Action {
        e.place.wake_after(60).into()
    }

    fn tick(&mut self, e: &Tick) -> Result {
        e.place.explode(4.0)
    }
}

fn start(game: &mut Registry) {
    game.block::<Bomb>();
}

let mut game = Game::new(start);
let place = Place { x: 0, y: 64, z: 0 };
game.place_block(place, Bomb);
game.use_block(place);
game.pass(59);
assert_eq!(place.block(), Some(Bomb::BLOCK));
game.pass(1);
assert_ne!(place.block(), Some(Bomb::BLOCK));
```

`Bomb::at(place)` gives the block with all its fields, to look into them. There is much
more for what a mod has: `put_in`, `take_out`, `charge` and `press` for machines, `pour`
and `draw` for tanks, `mine`, `dress` and `hit_mob` for gear, and `use_mob` for
creatures. `try_break`, `harm`, `chat` and the like raise events, `use_command` writes a
command, and `call_hook` calls a hook. `reopen` closes the world and opens it again.

It is not the game: what other blocks and creatures do does not happen there. The
mods to start from all have tests like this.

## When something goes wrong

| What you see | What to do |
| --- | --- |
| *the mod does not compile* | What Rust says is above it. If it cannot find `core` or `std`, run `rustup target add wasm32-unknown-unknown`. |
| *it has no function with* `#[kubers_mod::main]` | One function has to have it, in `src/lib.rs`. |
| *its start function panicked* | The line is named. *It asks for something of the game* means that it does more than say what there is. |
| *the start function does not add* `bun` | Something names it, such as a recipe, but `game.item::<Bun>()` is missing. |
| *it has no* `assets/…/gift.png` | It has to be where the message says, with the name of the struct. |
| *has no mods folder* | Open the instance once from the launcher, which makes it. |
| *close the game and open it again* | What has changed is something that the game only takes while it opens. |
| *had an error and starts over* | The mod panicked, in the line that the message names. It goes on with what was kept last. |
| *got stuck and was stopped* | One call took more than five seconds. Look for a loop that never ends. |
| Nothing happens | See whether `start` adds it, and whether the function is the right one. |

`kubers_mod::log("...")` writes to `logs/latest.log` in the game's folder, where the
errors of all mods are too, with more about them than the chat tells.

## What is not possible yet

- Other versions than Minecraft 26.1.2.
- Drawing on the screen by the mod, or asking which keys are pressed. It runs where the
  world is, on the server's side.
- Reaching files or the internet.
- Dimensions, biomes and enchantments have no structs of their own. The game's own files
  for them, in `data/`, work as in a datapack.

## On a server that is all in Rust

`kubers server --engine rust` runs the same `.krs` files without Java, and keeps what they
remember in the same form. It is new, and does not have all of the game yet:

- Mods with hooks are turned away when the server opens. It says which mod it was, and what that
  needs. Slots, tanks, energy, screens, fluids and creatures are there.
- Creatures come from their eggs, from `summon` and from being fed. None come by themselves, so
  `found` does nothing and nobody is asked about `Spawning`. Those of the game itself are not there,
  and `summon` gives an error for them. Creatures leave players alone, for these cannot be hurt.
- Slots and tanks that are only for a group, such as `#c:ores`, take what is in it only if the game itself
  has that group, as with `#minecraft:coals`. Those that begin with `c:` come from NeoForge. The server says
  so when it opens.
- Everyone builds freely, so health, hunger and experience do nothing.
- `command` knows `say`, `tell`, `tellraw`, `title`, `give`, `clear`, `tp`, `effect`, `damage`, `kill`, `summon`,
  `setblock`, `fill`, `playsound`, `particle`, `time`, and `execute` with `as`, `at`, `positioned`, `if` and
  `unless`. For all else, and for what these cannot do yet, it gives an error that says so.
- `explode` breaks blocks as in the game, but TNT that it gets to is gone and does not go off.
- `offer_item` and `request_item` reach chests, barrels, dispensers, droppers, hoppers and the blocks of
  mods. Energy and fluids go only to blocks of mods. Hoppers do not move anything by themselves.
- Operators come from `op`, typed where the server runs, or by another operator. Commands that are only for
  them are there.
- What lies outside of what any player sees is out of reach.

Handle these errors as you would any other, and one mod works with both.

Dedicated servers (`kubers server`) are new. If something else is missing, tell us in an
[issue](https://github.com/kubersmc/project-kubers/issues).
