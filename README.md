# kubers

A Minecraft mod loader, written in Rust, that tells players what is wrong
in words they can act on, instead of a stack trace.

It loads Fabric and NeoForge mods by itself, from Minecraft 26.1 on, and on
26.1.2 both in the same game. For everything else it works beside NeoForge
(Minecraft 1.20.5 or newer) or Fabric Loader, before and after the game runs.

kubers is young: expect rough edges, and keep backups of your worlds.

## Before the game opens

`kubers check` says what keeps the mods from running together:

```sh
kubers check ~/path/to/instance
```

```
✗ Falta instalar o mod "create"
  • Create Addons precisa de: 6.0 ou mais nova
  Outros 14 mods não carregam só por causa disso.
  → Baixe "create", versão: 6.0 ou mais nova
    https://modrinth.com/mods?q=create
```

CurseForge, Prism Launcher and PolyMC instances are recognized. For any other
folder, say which game it is for:

```sh
kubers check ./mods --minecraft 1.21.1 --loader neoforge@21.1.224
```

`--server` checks for a dedicated server. The exit code is 0 when the mods can
run, 1 when they cannot or the check itself failed.

## When the game crashes

`kubers run` runs the game and, if it crashes, says which mod is behind it. In
Prism Launcher or PolyMC, set it as the wrapper command (Settings → Custom
Commands), with the full path to the program:

```
/path/to/kubers run --
```

The explanation shows at the end of the instance's log window. To explain a
crash that already happened, in any launcher:

```sh
kubers explain ~/path/to/instance        # its latest crash
kubers explain ./crash-reports/crash.txt
```

## Loading mods without installing a loader

With `kubers run` as the wrapper command, an instance of plain Minecraft 26.1 or
newer needs no mod loader: put Fabric or NeoForge mods in its `mods` folder and
play. Mods that need Fabric API still need it there too.

On Minecraft 26.1.2 the two kinds also run together, and work with each other:
power, items and fluids go from the machines of one to those of the other. Put
[Forgified Fabric API](https://modrinth.com/mod/forgified-fabric-api) in the
folder instead of Fabric API.

NeoForge mods need NeoForge's own code. The first time, kubers downloads it and
puts it together with your copy of the game, in `.kubers`. This works with
Minecraft 26.1.2, 26.2, 26.3 and 26.4.1.

This is new. Dedicated servers and older versions of Minecraft are not supported
this way. An instance with a loader installed keeps using it.

## Loading faster

`kubers run` also makes the game load faster, on Minecraft 1.21.1 or newer with
NeoForge: it stops the game from reading through every mod's files again and
again, prepares the blocks of different mods at the same time, and spares Java
from comparing every mod with all others. The mods and
the instance are not changed. `kubers run --no-boost --` turns it off.

Every command takes `--lang en|pt`; the system's language is the default.

## Building

Needs a JDK, 21 or newer, besides Rust.

```sh
cargo build --release   # target/release/kubers
```

Tested on Linux. On Windows and macOS, stopping the game from the launcher may
stop kubers but leave the game open.

## Contributing

[AGENTS.md](AGENTS.md) holds the rules of the project: how it is divided, what
is known about the loaders, and what has to pass before a commit.

## License

kubers is free software under the
[GNU Lesser General Public License](LICENSE), version 2.1 or, at your option,
any later version. The libraries in `vendor/` keep their own licenses, listed in
[their README](vendor/README.md).

kubers is not made by, or affiliated with, Mojang, Microsoft, NeoForged or
FabricMC. No code of Minecraft or NeoForge is in this repository, only outlines
of the parts that kubers calls.
