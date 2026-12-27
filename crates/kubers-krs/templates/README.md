# {name}

A Minecraft mod for [kubers](https://github.com/Murilinho145SG/project-kubers).

- `mod.toml` says which blocks, items, creatures, recipes and commands there are.
- `src/lib.rs` is what they do.
- `assets/` has their pictures, 16 by 16 pixels for most.
- What `mod.toml` has no words for goes in `assets/` and `data/`, the way
  Minecraft's own does.

All that `mod.toml` takes, and all that programs can do, is in
[kubers' guide](https://github.com/Murilinho145SG/project-kubers/blob/main/docs/making-mods.md).

```sh
cargo test                             # tries the mod without the game
kubers dev . --game path/to/instance   # updates the running game on every save
kubers build .                         # makes the .krs file for players
```

Compiling needs `rustup target add wasm32-unknown-unknown`, once.
