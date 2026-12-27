# {name}

A Minecraft mod for [kubers](https://github.com/Murilinho145SG/project-kubers).

- `src/lib.rs` is the whole mod: what it adds, and what that does. It starts at the
  function with `#[kubers_mod::main]`.
- `assets/` has the pictures, 16 by 16 pixels for most.
- `Cargo.toml` has the mod's version and what it is about.

All that mods can do is in
[kubers' guide](https://github.com/Murilinho145SG/project-kubers/blob/main/docs/making-mods.md).

```sh
cargo test                             # tries the mod without the game
kubers dev . --game path/to/instance   # updates the running game on every save
kubers build .                         # makes the .krs file for players
```

Compiling needs `rustup target add wasm32-unknown-unknown`, once.
