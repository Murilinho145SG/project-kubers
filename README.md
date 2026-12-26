# kubers

A Minecraft mod loader, written in Rust, that tells players what is wrong
in words they can act on, instead of a stack trace.

It does not load mods itself yet: NeoForge (Minecraft 1.20.5 or newer) or
Fabric still does. kubers works beside them, before and after the game runs.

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

See [AGENTS.md](AGENTS.md) for how the project is built.
