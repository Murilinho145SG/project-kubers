<h1 align="center"><img src="docs/images/banner.jpg" alt="kubers: the Minecraft mod loader that runs Fabric and NeoForge mods together"></h1>

<p align="center">
  <a href="https://github.com/kubersmc/project-kubers/actions/workflows/check.yml"><img src="https://github.com/kubersmc/project-kubers/actions/workflows/check.yml/badge.svg" alt="Check"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-LGPL--2.1--or--later-blue" alt="License: LGPL-2.1-or-later"></a>
  <a href="https://discord.gg/HFmm7XczdH"><img src="https://img.shields.io/badge/Discord-Project%20Kubers-5865F2?logo=discord&logoColor=white" alt="Discord: Project Kubers"></a>
</p>

<p align="center">
  <a href="#getting-started">Getting started</a> ·
  <a href="#what-works">What works</a> ·
  <a href="#how-it-is-built">How it is built</a> ·
  <a href="#explaining-crashes">Crashes</a> ·
  <a href="#mixing-fabric-and-neoforge">Mixing mods</a> ·
  <a href="#making-mods-for-kubers">Making mods</a> ·
  <a href="#roadmap">Roadmap</a> ·
  <a href="#community">Community</a> ·
  <a href="#contributing">Contributing</a>
</p>

kubers is a mod loader and launcher for Minecraft: Java Edition, written in Rust. It
is a loader in its own right, as NeoForge and Fabric are, with **compatibility layers**
that load the mods made for those two, **even in the same game**. It also has mods
of its own: `.krs` files, [written in Rust](#making-mods-for-kubers).

- **Needs no other loader installed:** put the mods in the folder and play.
- **Is a launcher too:** instances, offline accounts with skins, mods from Modrinth and
  CurseForge along with what they need, and whole modpacks.
- **Finds problems before the game opens:** what is missing, outdated or in
  conflict, all at once, and what to download.
- **Explains crashes:** which mod is behind it, and the way out.
- **Loads faster:** with NeoForge's mods, the game no longer repeats the same work
  while it starts.
- **Has a kit for mods of its own:** blocks, machines, creatures and more in a few
  lines of Rust, which change while the game is open.

![A workshop in the game: a power cell from Powah and a pipe from Pipez, both NeoForge mods, run a grinder from Tech Reborn, a Fabric mod. Another pipe from Pipez takes what it grinds to a drawer from Extended Drawers, a Fabric mod.](docs/images/together.jpg)

*One production line out of four mods, two of each kind. The drawer is filling
with dust ground from a crystal of a fifth, Applied Energistics 2.*

> [!WARNING]
> kubers is young. Expect rough edges, and keep backups of your worlds.

## Why

When mods fail, today's loaders answer with a Java stack trace. Most players
cannot read it, cannot tell which mod is at fault, and get lost when one failure
drags dozens of others behind it. kubers looks for the root cause: one cause is
one problem, however many mods it takes down.

This is a real crash, and what kubers says about it:

![Left, a crash report full of Java class names. Right, the words of kubers: 2 mods, Naturalist and TerraBlender, were made for another version of NeoForge, and the mod Cloth Config API, needed by More Culling, is not installed. Each comes with what to do.](docs/images/crash.png)

## Getting started

Get kubers from [its site](https://kubersmc.github.io/#start), or a file of your choice from the
[newest release](https://github.com/kubersmc/project-kubers/releases/latest).
Files with `arm64` or `aarch64` in their names are for ARM processors, as in Macs since 2020. Most other computers need `x86_64` or `amd64`.

| System                | File                                                             |
| --------------------- | ---------------------------------------------------------------- |
| Windows               | `-setup.exe`, or `.msi` to install it for all users               |
| macOS                 | `.pkg`, or `.dmg` to drag it to the applications                  |
| Debian, Ubuntu, Mint  | `.deb`                                                           |
| Fedora, openSUSE      | `.rpm`                                                           |
| Arch, Manjaro         | `.pkg.tar.zst`                                                   |
| Any Linux             | `.AppImage`, which runs as it is once it may be executed          |

On any Linux, this installs it for you alone, without an administrator:

```sh
curl -fsSL https://raw.githubusercontent.com/kubersmc/project-kubers/main/packaging/linux/install.sh | sh
```

Windows and macOS warn about programs whose author has not paid for a certificate, and kubers
has none. On Windows, press *More info*, then *Run anyway*. On macOS, allow it in *System
Settings*, *Privacy & Security*.

kubers keeps itself up to date: it looks for a new version when it opens, and installs only
what was signed with its release key.

Open it, and:

![kubers' launcher, with the last played instance on top and all others below.](docs/images/launcher.png)

1. Add an account. An offline one needs only a name.
2. Press *New instance*. It takes mods of Fabric, NeoForge and kubers.
3. Find mods in *Discover*, and play. kubers downloads Minecraft and Java by itself.

On Linux, closing the window leaves kubers in the system's bar, from where you can play
too. If the game crashes, the window comes back and says why.

Accounts from Microsoft are to come. Instances of other launchers can be
copied over in *New instance*.

### With another launcher

`kubers setup` turns kubers on in [Prism Launcher](https://prismlauncher.org), PolyMC or
MultiMC instead:

![The window of kubers, with a list of instances. Each one says which mods it loads, and has a switch.](docs/images/setup.png)

1. Close the launcher.
2. Press *New instance*, or turn kubers on for one that you have.
3. Put mods in its mods folder, open the launcher and play.

Turning kubers off puts everything back as it was. For other launchers that can run the
game with another program, that command is `/path/to/kubers run --`.

An instance that has a loader installed keeps it. kubers then checks its mods,
explains its crashes and, with NeoForge, makes it load faster.

### Building it

That needs [Rust](https://rustup.rs) and a JDK, 21 or newer:

```sh
git clone https://github.com/kubersmc/project-kubers.git
cd project-kubers
cargo build --release
```

The program is then `target/release/kubers`. It does not update itself.

## What works

| | Minecraft |
| --- | --- |
| Fabric mods, without Fabric Loader | 26.1 or newer |
| NeoForge mods, without installing NeoForge | 26.1.2, 26.2, 26.3 and 26.4.1 |
| Both in one game | 26.1.2 |
| kubers' own mods | 26.1.2 |
| Checks and crash explanations, with NeoForge installed | 1.20.5 or newer |
| Checks and crash explanations, with Fabric Loader installed | any |
| Faster loading | 1.21.1 or newer, with NeoForge |

Not there yet:

- **Dedicated servers** are [new](#running-a-server). The launcher does not join them
  with the right mods by itself yet.
- **Windows and macOS** are untested. Stopping the game from the launcher may
  stop kubers there, but leave the game open.
- **Forge and Quilt** mods are not loaded.

## How it is built

![Fabric mods sit on the Fabric layer, NeoForge mods on the NeoForge layer, and the kubers mods need no layer. All of them sit on kubers, which runs Minecraft.](docs/images/layers.png)

- **kubers** is a program that starts the game and outlives it. That is why it can
  check the mods before, and still explain what happened after a crash.
- **The Fabric layer** is a loader written for kubers. It behaves as Fabric Loader
  does, and offers mods the same API.
- **The NeoForge layer** runs NeoForge's own code, which kubers downloads and puts
  together with your copy of the game.
- **Between the two**, kubers passes on power, items and fluids, so that mods which
  know nothing of each other work together.

## Checking mods

```sh
kubers check ~/path/to/instance
```

```
Minecraft 26.1.2 · NeoForge 26.1.2.130 + Fabric · 60 mods

The game will not start because of 3 problems:

✗ The mod "cyclopscore" is not installed
  • CommonCapabilities needs: 1.31.10 or newer
  • IntegratedDynamics needs: 1.32.0 or newer
  • IntegratedDynamics-Compat needs: 1.31.0 or newer
  → Download "cyclopscore", version: 1.32.0 or newer
    https://modrinth.com/mods?q=cyclopscore

…
```

CurseForge, Prism Launcher and PolyMC instances are recognized. For any other
folder, say which game it is for:

```sh
kubers check ./mods --minecraft 1.21.1 --loader neoforge@21.1.224
```

The exit code is 0 when the mods can run, and 1 when they cannot or the check
itself failed.

## Explaining crashes

With `kubers run` as the wrapper command, the explanation shows at the end of the
instance's log window. It can also explain a crash that already happened, in any
launcher:

```sh
kubers explain ~/path/to/instance        # its latest crash
kubers explain ./crash-reports/crash.txt
```

Reports are in English or Portuguese, by the system's language. Every command
takes `--lang en` or `--lang pt` to choose.

## Mixing Fabric and NeoForge

On Minecraft 26.1.2, mods of both kinds go in the same `mods` folder. Put
[Forgified Fabric API](https://modrinth.com/mod/forgified-fabric-api) there
instead of Fabric API.

The mods work with each other, too: power, items and fluids go from the machines
of one kind to those of the other, both ways.

| | |
| --- | --- |
| ![The screen of Tech Reborn's grinder, full of power and grinding fluix crystals, with the item list of JEI beside it](docs/images/grinder.jpg) | ![A machine, a pipe and a tank full of water standing on a beach, connected to each other](docs/images/mixed-mods.png) |
| A Fabric machine, on NeoForge power, grinding a NeoForge mod's crystals | Water going from a machine to a tank, in a player's world |

Some Fabric mods change parts of the game that NeoForge has changed as well.
Where such a change no longer fits, kubers leaves it out and names it in the log,
so a detail of a mod may be missing.

NeoForge mods need NeoForge's own code. The first time, kubers downloads it and
puts it together with your copy of the game, in the `.kubers` folder inside the
game's.

## Loading faster

`kubers run` also spares the game work that it repeats while loading. The mods
and the instance are not changed:

- it no longer reads through every mod's files again and again;
- it prepares the blocks of different mods at the same time, without ever running
  a mod alongside itself;
- it keeps older versions of Java from comparing every mod with all others.

`kubers run --no-boost --` turns this off.

## Making mods for kubers

A `.krs` file is a mod made for kubers itself: a program written in Rust and
compiled to WebAssembly, with its textures. One file runs on every system. When the
program has an error, kubers stops it, tells the player which mod it was and in
which line, and the game goes on.

![On a lawn in the game: a lamp, a generator, a crusher, a fruit press, a ruby lamp and a pool of apple juice, with ruby ore and a lucky block behind, and a snail, a piggy bank and a small red imp in front.](docs/images/krs-mods.jpg)

*All of this comes from the mods that `kubers new` makes for you to start from.*

This is young, and runs on Minecraft 26.1.2. It comes with much that is ready to be
used:

- **Blocks, items and creatures** in a few lines: blocks of any shape that turn to the
  player and have several looks, ores, tools, armor, food, fluids, recipes, commands, and
  creatures, with bodies and animations made in Blockbench.
- **Machines** with slots, tanks, energy and a screen of their own. The pipes and cables
  of other mods work with them.
- **What they do**: players using, placing, breaking and walking over blocks, redstone,
  timers, commands, buttons on screens, and creatures that are hurt or fed. Mods change
  the world, play sounds and particles, set off explosions, tell creatures what to do,
  and give players items, effects and titles.
- **Changes to Minecraft itself**: to its items, blocks, creatures and recipes, to what
  players may do, and by hooks to any method of the game or of a Java mod.
- **Parts that many mods need**: cooldowns, whole veins of ore, areas, prizes that are
  drawn, and colored text.
- **Ten mods that are done**, to make your own out of.

```sh
rustup target add wasm32-unknown-unknown   # once
kubers new my_mod --from lamp              # or machine, press, gear, creature, rules, wand, …
```

All of a mod is Rust. This one is whole:

```rust
use kubers_mod::prelude::*;

#[block(name = "Lamp", sound = Glass)]
struct Lamp {
    #[look(light = 15)]
    lit: Look,
    times_lit: u32, // each lamp has its own, kept with the world
}

impl BlockEvents for Lamp {
    fn used(&mut self, e: &Used) -> Action {
        self.lit.show();
        self.times_lit += 1;
        e.player.show(&format!("Lit {} times", self.times_lit));
        e.place.wake_after(20 * 30).into() // half a minute
    }

    fn tick(&mut self, _: &Tick) -> Result {
        self.lit.hide();
        Ok(())
    }
}

fn no_fall_damage(e: &mut Hurt) {
    if e.cause == Cause::Fall {
        e.cancel();
    }
}

#[kubers_mod::main]
fn start(game: &mut Registry) {
    game.block::<Lamp>()
        .recipe(shapeless![items::GLASS, items::GLOWSTONE_DUST]);
    game.on(no_fall_damage);
}
```

What is misspelled does not compile, the game's own blocks and sounds among it. And
`cargo test` tries the mod without opening the game:

```rust
let mut game = Game::new(start);
game.place_block(PLACE, Lamp::BLOCK);
game.use_block(PLACE);
assert!(Lamp::at(PLACE).unwrap().lit.is_shown());
game.pass(20 * 30);
assert!(!Lamp::at(PLACE).unwrap().lit.is_shown());
```

[**The guide**](docs/making-mods.md) makes a first mod step by step, and has all that
there is.

```sh
kubers build my_mod
```

The file it names goes in the `mods` folder, beside mods of any other kind.
[`examples/counter`](examples/counter) is the smallest one.

To work on a mod while the game is open:

```sh
kubers dev my_mod --game path/to/instance
```

Save a file, and the game runs the new version, with what the mod remembers: for a
small mod, about half a second later. New textures, texts and recipes come along.
When the new version does not compile or start, the one before goes on. New blocks
and items wait for the next time the game opens, and kubers says so.

## Running a server

```sh
kubers server my-server --minecraft 26.1.2
```

This makes the folder `my-server`. Put mods in its `mods` folder: NeoForge's, Fabric's and
kubers' own, in the versions that the game can load too. Later on, `kubers server my-server`
is enough. The name, the memory and the address are in `kubers.json`, and the game's own
settings in `server.properties`.

Minecraft's servers ask Mojang who players are, so accounts without Microsoft are turned
away. `online-mode=false` lets them in, and with them anyone under any name.

With `--engine rust` a new server runs in kubers' own engine, which is all in Rust. It is at its
beginning: players walk, build, talk, fill chests and pour out water on Minecraft 26.1.2, without the game's own creatures. It runs kubers' own
mods with their machines and creatures, each in a thread of its own, all but those with changes to the
game's code. For these, and for mods of NeoForge and Fabric, it says that the other engine is needed.
It does not ask Mojang who players are, so it lets in only those on the same computer until you
change the address in `kubers.json`. Type `op` and a name there to let someone use the game's commands, such as
`/give`, `/tp` and `/time`. While nobody is asked who they are, whoever takes that name can too. A new world is flat. For one with terrain, copy the `world`
folder of a server that ran without mods in Java; it can go back there too. The world is saved every half a minute and
when the server closes.

## Roadmap

- [x] Check mods before the game opens
- [x] Run the game and explain its crashes
- [ ] Load faster: *works with NeoForge, more to come*
- [ ] Fabric layer: *works, dedicated servers are new*
- [ ] NeoForge layer: *works, dedicated servers are new*
- [ ] Servers: *`kubers server` runs them; an engine in Rust has begun, and runs mods of kubers' own; joining from the launcher to come*
- [ ] Both kinds in one game: *works on Minecraft 26.1.2*
- [ ] **Mods of kubers' own**: *work on Minecraft 26.1.2, still young*
- [ ] kubers' own launcher: *works with offline accounts and modpacks; Microsoft accounts to come*

## Community

[Project Kubers](https://discord.gg/HFmm7XczdH) is the project's Discord server, in
English and Portuguese. Go there for help, to show a crash that kubers explained
badly, to tell which mods work, or for news of the next release.

## Contributing

[AGENTS.md](AGENTS.md) holds the rules of the project: how it is divided, what is
known about the loaders, and what has to pass before a commit.

When a mod does not work, open an
[issue](https://github.com/kubersmc/project-kubers/issues) with the versions of
Minecraft and of the mod, what kubers said, and `logs/latest.log` or the crash
report.

## License

kubers is free software under the
[GNU Lesser General Public License](LICENSE), version 2.1 or, at your option,
any later version. The libraries in `vendor/` keep their own licenses, listed in
[their README](vendor/README.md).

kubers is not made by, or affiliated with, Mojang, Microsoft, NeoForged or
FabricMC. No code of Minecraft or NeoForge is in this repository, only outlines
of the parts that kubers calls.
