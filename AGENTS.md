# AGENTS.md

Rules for AI agents and contributors working in this repository. They are
binding: follow them on every change, and update this file in the same commit
when a rule changes.

## Language

English only, everywhere: code identifiers, comments, doc comments,
documentation, commit messages, branch names, log and error messages. The
exceptions speak the player's language: the text of `kubers-report`, that of
`kubers-launcher` and `kubers-setup` in their `words` folders, and what `kubers-krs` says inside the game, in
its `lang` folder.

## Project overview

kubers is a Minecraft: Java Edition mod loader and launcher written in Rust. It is a
loader in its own right, as NeoForge and Fabric are, and a launcher that needs no other. The mods of those two run on
compatibility layers; mods made for kubers itself are to come.

**Why it exists:** when mods fail, today's loaders answer with a Java stack
trace. Average and new players cannot read it, cannot tell which mod is at
fault, and get lost when one failure drags dozens of others behind it. kubers
finds the root cause and says what to do about it.

**Where it is going**, in order:

1. **Check** (done): read the mods, resolve their dependencies and explain
   what is wrong before the game opens.
2. **Run and explain crashes** (done): start the JVM from the Rust process,
   which outlives it, catch crashes and trace them to the mod at fault.
3. **Load faster** (started): remove the work the game repeats while loading,
   and spread what it does in one thread over workers.
4. **Load Fabric mods** with kubers' own loader (started: from Minecraft 26.1 on).
5. **Load NeoForge mods** (started: without NeoForge installed, but with its own
   code).
6. **Load both kinds in one game**, and have them work with each other (started:
   Fabric mods beside NeoForge's, on Minecraft 26.1.2).
7. **Load mods of kubers' own** (started: blocks, machines with screens, fluids, items,
   tools, armor, ores and creatures, changes to the game itself, tests without the game,
   and new versions taken over while it runs, on Minecraft 26.1.2). A `.krs` file holds a
   WebAssembly program, written in Rust. Next comes help in the editor for what
   rust-analyzer cannot know, such as the names of the game's blocks.
8. **Be the launcher** (started: offline accounts, instances, mods and modpacks from
   Modrinth and CurseForge, playing). Next come Microsoft accounts.
9. **Play together** (started: `kubers server` runs a dedicated server with mods of all three
   kinds, behind a door that tells kubers which ones). Next, the launcher joins a server with
   the right mods.
10. **A server all in Rust** (started: a world where players walk, build and talk, kept in the
   game's own files, and kubers' own mods, on Minecraft 26.1.2). Next come what those mods still
   miss: hooks. Mods of Java need the classes of Minecraft's own
   server, and stay with it.

Do not build for a later stage before its turn.

**Product principles** (use them to settle design decisions):

- **Root causes, not symptoms.** One cause is one problem, however many mods
  it takes down. Mods that only stop because another did are counted, never
  listed as errors.
- **Every problem comes with a way out.** Say what to download, update or
  remove, in words a player who has never opened a log understands.
- **Never accuse wrongly.** A false alarm is worse than silence: it sends the
  player to break a working setup. When something cannot be known, do not
  report it; when it is only likely, say so.
- **Report everything at once.** Never make the player fix one problem to
  discover the next.

## How the loaders behave

kubers must agree with the loaders it stands for. What is known, and easy to
get wrong:

- NeoForge has its own manifest, `neoforge.mods.toml`, only since Minecraft
  1.20.5. A jar with just `mods.toml` is taken as a Forge mod, so older
  NeoForge versions are not supported.
- A bare version in a Maven range (`1.21.1`, not `[1.21.1]`) accepts anything.
- An optional dependency in a wrong version keeps NeoForge from starting.
- NeoForge ignores the old `mandatory` field: a missing `type` is required.
- On Minecraft 1.21.1, NeoForge also accepts mods made for 1.21
  (`kubers-resolve`'s `platform`).
- `${file.jarVersion}` stands for the jar's `Implementation-Version`.
- Players can void a dependency in `config/fml.toml`, and some mods do it to
  others in code (`kubers-resolve`'s `rewrites`).

What crashes teach:

- **The log is no evidence.** A modpack that runs perfectly logs thousands of
  errors. Blame comes from the crash report, never from an error in the log.
- Mods often use libraries they do not declare, so a sound `check` can still
  end in a `NoClassDefFoundError`.
- Where an error surfaces is often a library that was used wrongly; the mod
  that called it is the better suspect.
- Mixin names the methods it adds after their mod
  (`handler$bjb000$omegaconfig$onReturn`), though they show up in the game's
  own classes.
- Java skips missing classpath entries in silence. When the game's own files
  are not there, nothing else in the crash means anything.
- The exit code proves little: NeoForge's error screen writes a crash report
  and then ends normally.

What loading time teaches:

- **Measure first.** Guesses about what is slow are wrong. Profile a real
  modpack with Java Flight Recorder before and after, one run at a time.
- Minecraft already loads on many threads. The time goes to steps where one
  works while the others wait.
- What the loader does for each class it loads runs some 50,000 times, in
  whatever thread needs the class, during play too.
- `FilePackResources.listResources` reads through a whole zip on every call.
- Mods are written for one thread. NeoForge never runs a mod alongside itself,
  and neither may kubers.
- JEI's twelve seconds are mostly other mods' tooltips and anvil events, all
  mixed together: they cannot be spread over workers without running mods
  alongside themselves.
- FerriteCore's shape cache is not safe to use from several threads.
- NeoForge itself has races: `HolderSet.addInvalidationListener` fills a plain
  list from the threads that read datapacks, and at times ATM11's world does not
  open. A method like that can be made `synchronized` only if it waits for
  nothing else.
- Before Java's own fix, resolving modules took it time cubic in the number of
  automatic ones: 6 to 21 s with ATM10's 490 mods, on Java 21, and different on
  every run. Timings of whole loads mean little until that is out of the way.
- ModernFix for 1.21.1 already puts off each block's shapes until they are
  needed. Working them out ahead of time, even on workers, only loses time.
- In play, a tick of a big ATM10 base takes 40 to 50 ms, and all other
  dimensions together 1 to 2 ms of it: ticking dimensions side by side would
  gain next to nothing. Half goes to entities and a third to block entities.
- The game looks for each texture's place through all the full parts of the sheet: 20 of the
  55 s that FTB Evolution 2 took to its title. The larger the sheet, the worse it gets.
- To tell what a block state holds up, the game asks for its shape 18 times, and many mods put
  it together anew each time. That was the most of what blocks took.
- The loading screen stays for 2 s after all is loaded, and the title takes no clicks meanwhile.
- One mod alone can hold up all workers: a pack's vault doors take 3 s, in order. Making the game
  join boxes eight times as fast gained nothing there, so it was left out.
- What a profile shows need not be time that a player waits. Remembering the names that
  NeoForge checks for each class took them out of the profile, and no load was faster.
- Three more that gained nothing with FTB Evolution 2: the messages that NeoForge puts together for
  each event and writes nowhere; working out the shapes of the game's own blocks once instead of
  twice, which mods also rely on; and keeping changed classes on disk was left out, for by its
  profile only about a second of that can be spared.
- A new world with mods spends its time on terrain, on many threads: 24 s, in no one place.
- A mod may already have a fix but keep it off: ModernFix's zip index needs
  `stability_level=BETA`.

What loading Fabric mods teaches:

- Minecraft has its real names since 26.1. Mods for older versions are written
  against Fabric's own names and would need translating, which kubers does not
  do.
- PolyMC tells the main class to its own launcher, not on the command line. So
  kubers' loader enters as an agent and takes the main class's place.
- A bundled mod loads only if the mod around it does, unlike with NeoForge.
- Mixin works for old mods the way it did when they were made, by the Fabric
  Loader version they ask for (`MixinSetup`).
- Mixin learns its ASM's version from the jar's manifest, and refuses newer
  Java without it.
- Mods for several loaders tell Fabric by the name of its Mixin service, `Knot/Fabric`.
- Mods look for `FabricLoaderImpl`, `ModContainerImpl` and `VersionPredicateParser` by
  name, though none is public API.
- Mods extend Log4j with classes that they bring, so it has to be loaded among them.

What loading NeoForge mods teaches:

- NeoForge is a changed Minecraft, which may not be passed around: every player's
  has to be made from their own copy, with NeoForge's own tool.
- Betas of NeoForge take things away between two of the same Minecraft. 26.4.1.4 changed what
  permissions are asked with, and Xaero's Minimap closed the world, while Mekanism needed what
  was new. No version suits both.
- FML finds the changed game and NeoForge through the `libraryDirectory` property,
  and leaves the plain game on the class path alone.
- Mods bring their own tests: AE2 with `-Dappeng.tests=true`, those on
  CyclopsCore with `-Dcyclopsmc.enabledGameTestsGlobal=true`. Some fail on plain
  NeoForge too, so always compare with it.

What loading both kinds in one game teaches:

- NeoForge starts its mods before `Minecraft` exists, Fabric while it is made.
  So Fabric's `main` runs with the last registry, and `client` from a call to
  `Hooks.startClient` in the game's constructor. Mods such as owo-lib look for
  that very call, with Fabric alone too.
- The port of Fabric's API (Forgified Fabric API) keeps some things for an event
  that is over by then: command arguments, the blocks of block entities. They
  need a second turn. It gives fluids a type only for mods that ask for it.
- Attributes that a Fabric mod gives to all creatures reach only the game's and Fabric's
  with the port, for NeoForge keeps those of its mods in another list. A creature of a
  NeoForge mod then closes the world, as with Mythic Metals. The bridge does the rest.
- NeoForge drops few of the game's own members, but moves code to overloads and
  lambdas. Mixins that no longer find their place are moved along where that is
  certain, and are otherwise left out and named in the log.
- It also calls methods with more at the end, puts a longer constructor behind the game's
  (`BakedQuad`), numbers lambdas anew and adds variables. `MixinRefit` follows all of that by
  comparing with the plain game, which is still on the system's class path.
- A mixin that insists on its place (`require`, `FAILHARD`) closes the game even when the
  config of its mod says that it may be missing.
- NeoForge's coremods stop at fields that a class tweaker opened. They are opened after them
  (`GuardedFields`).
- Of the methods that a class tweaker opens, only the `extendable` ones may be replaced by a
  subclass. The game has to call those as it calls any other, or trees of Biomes O' Plenty
  close the world.
- Fabric's own API beside NeoForge's mods ends in a `ResolutionException` that names any mod
  but the API. Its port has to take its place, also when both are there.
- A jar for both loaders has `neoforge:overlays` in `pack.mcmeta`, whose conditions are read
  by Fabric's half and fail. `convert.rs` leaves them out.
- Mixin's `behaviorVersion` may be neither older than 0.17.1 nor newer than the
  Mixin that FML has. Identifiers may have no dashes in NeoForge.
- NeoForge has rules that only it knows, and stops when they are broken: enums it
  extends itself, listeners without a name, components that can be compared,
  settings read too early, registries that come late, packets nobody told it of, and parts
  of creatures that are not its own.
- NeoForge sends the recipes of mods after the game's packet about recipes, Fabric before it.
  JEI for Fabric takes that packet for the end of them, and shows none of any mod.
- Fabric Loader keeps the jars of all mods open. Its port does not, and `getPath` fails in them,
  by which Mod Menu closed the game. `GuestMods` opens them.
- A world that was made with Fabric alone meets what a new one does not, such as creatures
  that are there already. Test with both.
- A block's container is open to all with Fabric. With NeoForge a mod has to offer
  it, so kubers does that for the blocks of Fabric's mods, and for no others.
- One unit of Fabric's energy is one of NeoForge's. Each side asks the other for
  what it does not know, so a question must not be passed back.
- The parts of Fabric's API are mods of their own. A missing one is the API
  missing.

What adding blocks to the game teaches:

- The game asks a block for its states before the block's own fields are set. Only
  what an anonymous class takes from around it is there by then.
- `Block.popResource` drops nothing when a game rule says so. `Containers` does.
- A command that runs inside another is only done after it, and tells nothing.
- In `stubs/`, a `final` field with a value is put in place by `javac`, and the
  game's own is never read. Leave the value to a constructor.

What machines, gear and creatures teach:

- What a menu tells the player's side in numbers goes through 16 bits. Larger ones, such
  as energy, are sent in two halves.
- An item's name among its properties gives way to the one the game makes of its id.
  Only overriding `getName` changes it.
- The game itself drops what is in the block entity of a broken block, if that is a
  `Container`.
- NeoForge takes a `WorldlyContainer` for pipes as it is, but writes to it by a
  `setItem` of its own, and tells `setChanged` after that.
- The game asks a creature for its goals before the fields of its class are set. They
  are added in its constructor instead, on the server's side only.
- An animal that follows food needs the attribute `TEMPT_RANGE`, and the world closes
  without it. `Animal.createAnimalAttributes` has it, that of `Mob` does not.
- The `SCALE` attribute changes a creature's body, box and steps alike. One that a kind has
  from the start reaches the box only after `refreshDimensions`.
- The young of the game's creatures have models and pictures of their own since 26.1.
- The game registers fluids before blocks, and blocks before items. A fluid, its block and
  its bucket need each other, so they are made together at the first of these.
- Blockbench's files for Bedrock Edition count upwards from the ground, Java Edition's
  models downwards from 24 sixteenths of a block above it.
- What a block's picture lets through is found out by the game since 26.1. Models need
  not say it.

What launching the game teaches:

- An offline player's UUID is Java's `nameUUIDFromBytes` of `OfflinePlayer:<name>`, so
  that worlds know the player whichever launcher opened them.
- Until 1.18.1 the game needs the log settings that Mojang lists, without which strangers
  could run code through the chat. Later on those only turn the log into XML.
- On Wayland GNOME draws no bar around windows. libdecor does it for the game, but its GTK
  plugin refuses to work in Java, which runs `main` in a second thread. So the launcher has
  the game use X11 there (`SDL_VIDEO_DRIVER`). LWJGL goes by `XDG_SESSION_TYPE` for OpenGL,
  and without that saying the same there is none.
- GNOME asks a window for signs of life, and offers to end the game when none comes for five
  seconds. The game answers in the thread that opens worlds, 55 s with FTB Evolution. So its
  window says that it cannot be asked: until 26.1 by `KubersWindow`, since then by a setting of
  SDL that `kubers-launch` gives. Wayland's own windows cannot say so.
- In full screen GLFW, which opens the window until 26.1, minimizes it when another gets the
  focus, and GNOME's Alt+Tab lists minimized windows last. `KubersWindow` turns that off on X11.
  SDL does not do it under Wayland's X11.
- `gnome-shell --headless --virtual-monitor` in a `dbus-run-session` with folders of its own shows
  how windows behave, away from the player's desktop.
- The game keeps the skins it has seen in `assets/skins`, under the SHA-1 of the end of their
  address, taken over letters of two bytes. What is there it never downloads. The player's own
  need not be signed, and those of others do.
- Only since 1.20.2 is there one method that the game asks for anyone's textures
  (`getPackedTextures`). Its class has had two names, both ending in `SessionService`.
- Before 1.13 the arguments are one line of text, and before 1.19 the code for each
  system has to be unpacked from its jar.
- CurseForge allows searching apart from the rest, and a new key gets it later. Of a list
  of game versions it takes four at most, and passes over a longer one without a word.
- Fabric mods ask both sites for Fabric's own API. Where NeoForge runs the game, its port
  has to come instead.

What dedicated servers teach:

- Mojang's `server.jar` holds the game and its libraries as jars, since 1.18. They are taken out,
  for the loaders replace the main class of the inner one, `net.minecraft.server.Main`.
- Fabric starts its mods right before the last call ahead of `server.properties`
  (`Util.startTimerHackThread`), where Fabric's API closes the registries. That is before the
  terms are asked for.
- NeoForge passes over a plain client on the class path, but takes a plain server for its own
  changed one and says that it is missing. The `locator` claims it first.
- `net.minecraft.data.Main --reports` writes the numbers of all packets, blocks and items in under a
  second. The numbers of what is in `data/` are their places in the order of their names.
- Since 26.1 the overworld is in `world/dimensions/minecraft/overworld/region`, and where players appear
  is in `spawn` of `level.dat`. The game works out light and `Heightmaps` again when they are missing.
- A game that has the same `minecraft:core` pack needs only the names of what is in it, and gets
  the world in 28 registries and one packet of tags.
- With 100 players walking close together, soon after opening, the game's own server took 3.1 cores and
  1.1 GB, that in Rust 0.15 cores and 90 MB. Java was still warming up, and it does far more.
- Simulated players have to wait for their place before they walk, and take the place that the server
  puts them back to, or it passes over all that they do and the numbers mean nothing.
- Fabric Loader takes out of each class what is marked with `@Environment` or
  `@EnvironmentInterface` for the other side, before Mixin. Without that a server ends in a
  `NoClassDefFoundError` for a class of the client, as with Farmer's Delight. Forgified Fabric's
  loader does not do it.
- A class under `net.minecraft.client` that is missing on a server says nothing of versions: the
  mod uses what only players have.
- NeoForge takes `kubers_bridge` for the mod that failed when one of Fabric's did. The first error
  behind it names the right one.

What running WebAssembly in the game teaches:

- Chicory compiles programs to Java's bytecode. A call either way takes about
  4 ns, heavy computing about three times as long as in Java, and without
  compiling about eighty times as long as with it. The first program takes 0.2 s
  to open, later ones about 12 ms.
- A thread that is interrupted leaves its program, which is how one that never
  ends is stopped.
- NeoForge has the ASM that Chicory needs. Chicory must not bring its own, for two
  modules may not hold the same package.
- Of two mods with the same id, NeoForge takes one and does not say so.

Check a loader's behaviour in its source or bytecode, never from memory, and
add what you learn here.

## Architecture: one crate per feature

Every feature is its own crate, owning its types, logic, errors and tests. A
change to a feature should land in its crate and nowhere else.

- **The binary crate** (`crates/kubers`) only wires feature crates together:
  arguments, startup, and handing one feature's result to the next. It holds
  no feature logic.
- **Shared crates** hold only what several features need, and must be more
  stable than the crates using them. Never move code there "just in case".
- **Dependency direction:** `kubers` → feature crates → shared crates. A
  feature crate never depends on another; what passes between them is a plain
  type in `kubers-core`.
- **Public surface:** a small, documented API in `lib.rs`; the rest is
  `pub(crate)` or private.

| Crate             | Kind    | Role                                                       |
| ----------------- | ------- | ---------------------------------------------------------- |
| `kubers`          | binary  | The command line; wires the feature crates together.       |
| `kubers-accounts` | feature | Keeps the accounts to play with.                           |
| `kubers-boost`    | feature | Makes the game load faster, from inside the game.           |
| `kubers-bridge`   | feature | Loads Fabric mods beside NeoForge's and connects the two.   |
| `kubers-crash`    | feature | Works out from a crash report which mod is behind it.       |
| `kubers-engine`   | feature | Runs a server's world without Java.                        |
| `kubers-fabric`   | feature | Loads Fabric mods without Fabric Loader.                    |
| `kubers-instance` | feature | Finds the game, loader and overrides of a launcher's instance. |
| `kubers-jars`     | feature | Reads a mods folder: jars, bundled jars and their manifests. |
| `kubers-krs`      | feature | Loads, builds and reloads mods made for kubers, `.krs` files. |
| `kubers-launch`   | feature | Runs the game, stays beside it and gathers what it leaves.  |
| `kubers-launcher` | feature | The window of kubers' own launcher.                         |
| `kubers-library`  | feature | Keeps the launcher's instances and their mods' files.       |
| `kubers-market`   | feature | Finds mods, modpacks and their files on Modrinth and CurseForge. |
| `kubers-minecraft` | feature | Gets Minecraft and Java from Mojang, and tells how to start them. |
| `kubers-pack`     | feature | Reads a modpack: its version, its loader and its files.      |
| `kubers-resolve`  | feature | Decides whether mods can run together and finds root causes. |
| `kubers-screen`   | feature | Shows kubers' screen while the game loads, and its name.      |
| `kubers-server`   | feature | A server's folder, and the door that its players come in by. |
| `kubers-setup`    | feature | The window that turns kubers on in a launcher's instances.  |
| `kubers-skins`   | feature | Keeps the player's skins and has the game show them.        |
| `kubers-update`   | feature | Finds, checks and installs new versions of kubers itself.   |
| `kubers-neoforge` | feature | Gets NeoForge and starts the game with it.                  |
| `kubers-report`   | feature | Puts a diagnosis in the player's language.                 |
| `kubers-core`     | shared  | Common types: mods, environment, diagnosis, crash.         |
| `kubers-files`    | shared  | Where the files that kubers keeps go, and writing them.     |
| `kubers-look`     | shared  | How windows look: colors, letters, icons, logo, frame.     |
| `kubers-manifest` | shared  | Reads `fabric.mod.json` the way Fabric does.                |
| `kubers-net`      | shared  | Downloads files and checks them.                            |
| `kubers-protocol` | shared  | What kubers and a kubers server say to each other before the game. |
| `kubers-version`  | shared  | Versions and ranges, by Maven's rules and Fabric's.        |
| `kubers-mod`      | library | What mods for kubers are written with; no other crate uses it. |
| `kubers-mod-macros` | library | The part of `kubers-mod` that runs while a mod compiles.  |
| `kubers-java`     | build   | Compiles and packs the Java parts, for build scripts only.  |

Keep this table current when a crate is added, renamed or removed.

A check flows one way: `kubers-instance` tells the `Environment`,
`kubers-jars` reads the folder into a `ModFolder`, `kubers-resolve` turns both
into a `Diagnosis`, and `kubers-report` puts it in words.

A run checks the mods first, but opens the game whatever it finds.
`kubers-launch` then follows the game to its end and gives an `Outcome`;
`kubers-crash` reads the crash report, `kubers-jars` finds who holds the
classes it names, and `kubers-crash` turns both into a `Crash`.

An instance that has mods but no loader gets one from kubers, of the kind most of
its mods need. For NeoForge, `kubers-neoforge` adds it to the command. For Fabric,
`kubers-resolve` selects the mods, `kubers-jars` unpacks the bundled ones, and
`kubers-fabric` adds the loader to the command. An instance with mods of both
kinds gets NeoForge, with Fabric as its `Guest`: `kubers-bridge` turns the Fabric
mods into ones that NeoForge loads. An instance with a loader keeps it.

`kubers-resolve`, `kubers-crash` and `kubers-report` do no I/O, so every case
can be tested with plain values.

`kubers run` stands between a launcher and the game, so:

- Nothing that goes wrong in kubers may keep the game from opening. The one
  exception: when kubers itself has to load the mods and cannot, since without
  them the game would drop all that is theirs from the player's worlds.
- The game must see what it would without kubers: same folder, input, output
  and exit code.
- The game must end when kubers is killed, since that is how launchers stop
  it. On Linux kubers starts itself again as `become-game`, which ties itself
  to its parent and then turns into the game. That needs no `unsafe`; macOS
  and Windows have no equivalent yet.

`kubers-boost`, `kubers-bridge`, `kubers-fabric`, `kubers-krs`, `kubers-minecraft`,
`kubers-neoforge`, `kubers-screen` and `kubers-skins` have Java in them, for what has to run inside the game: agents added to the game's
command, and mods. Third-party jars sit in `vendor/`, each listed in its README with
its origin, checksum and license.

`shared/` in `kubers-java` has the sources that more than one of these jars needs.

`stubs/` in `kubers-java` has just the signatures of the game, NeoForge and Fabric's
API that the Java parts call, since none of them may be in the repository. Check a
new one with `javap`.

`kubers-boost` edits classes as they load:

- Each edit is small, comes after the mods' own, and leaves the class alone
  when it does not find what it expects.
- What an edit calls must fall back to the game's own way when it fails, and
  give the same results in the same order.
- It needs Java 21, which Minecraft has from 1.20.5 on. On an older one the
  agent does nothing.
- ASM does the editing, from `vendor/`. It is loaded where the game cannot see
  it (`EditorLoader`), since the game brings an ASM of its own. What the edits
  call sits in `kubers.boost`, which every class of the game can see.
- An edit replaces calls and adds no branches, so that stack frames stay valid. The one
  exception, `SupportEdit`, branches where a method begins and writes that frame itself.

`kubers-fabric` is a loader of its own:

- `GameClassLoader` holds the game, its libraries and the mods. Only what the
  loader itself runs on comes from Java's own class loader.
- A class goes through kubers' hooks, then access wideners, then Mixin.
- What mods can see behaves, and words its errors, as Fabric Loader does.
  `vendor/fabric-loader` is its public API, unchanged; do not edit it.
- Its files go in `.kubers` in the game's folder. Nothing else is touched.

`kubers-neoforge` runs NeoForge's own code, unchanged:

- The releases it uses are fixed in `releases.rs`, with their checksums. What the
  installer lists is checked against the checksums it gives.
- It installs into `.kubers/neoforge/<version>`, under another name until done.
- Its agent takes the main class's place, for the same reason as Fabric's.
- Mods that were built before such a change are edited as they load (`OldMods`), and only where
  the NeoForge that runs has the new form. NeoForge itself stays as it is.
- Mods from elsewhere than the mods folder, which `kubers-bridge` and `kubers-krs`
  have, are shown to NeoForge by its `locator`. Without any it is not loaded, for it
  depends on NeoForge's version.

`kubers-bridge` has two jars, for FML keeps loading and the game apart:

- `kubers.bridge` is an agent that takes part in FML's loading: it edits classes. `kubers.bridge.game` is a mod, which starts Fabric's mods and
  passes energy and items on.
- Everything it does is for games that have Fabric mods. One with NeoForge's alone
  never sees it.
- Fabric's API comes from its port, which players install. Fluids, and items that
  are not in a container, are passed on by it.

`kubers-screen` is there whenever kubers loads the mods itself. Two screens make one:

- NeoForge's window, before the game is there, shows what a theme says. kubers' takes
  the place of the default one by coming first on the class path. A theme that the
  player has set still counts.
- The game's own `LoadingOverlay` comes after, with every loader. Calls in it are
  replaced, and it fades in half a second instead of two; when that starts stays the game's. `KubersScreen` draws the same as
  `theme-default.json`: change both together.
- The window's title, the title screen and F3 say kubers. What servers are told is
  `kubers,neoforge` or `kubers,fabric`, for they look for the name they know. Logs
  and crash reports still tell NeoForge's version.
- Its ASM is the loader's, which with NeoForge is older than the one in `vendor/`.
- Minecraft 26.4 takes textures in another way (`registerProvider`), so there is one class
  of ours for each way, and the overlay gets the one that it calls.
- NeoForge's warning of a beta is left out of the title screen.
- The list of mods is kubers' own (`KubersMods`), with either loader. `KubersMenu` puts its
  button in the place of NeoForge's on the title and the pause screen. When a mod such as Mod
  Menu has a button of its own, only that one stays.
- That button is called by NeoForge's key, `fml.menu.mods`. FancyMenu tells buttons by their
  keys, and modpacks that lay out the title with it would leave one that it does not know
  in the middle of theirs. They also give it pictures and words of their own, so the game writes
  its name, and our logo is there only while that is still ours.
- That list is made of the game's own widgets and words. What draws has one form until 26.3
  and another since 26.4, so our widgets have both.
- It leaves out what came inside other mods. `kubers-bridge` marks those of Fabric with
  `kubers:bundled`, for their jars no longer show it.
- Java looks for some of the classes that one names as soon as it gets it, so their order in
  `MenuEdit` matters, and only the source of the loader that is there is brought.
- When the size of a window changes, a screen is put together twice in a row, and mods with
  Fabric's events come only the second time.
- Mods that are there to change the loading screen, such as Puzzle, win over kubers'.

`kubers-krs` makes each `.krs` file a jar that NeoForge loads, and brings a mod that
runs their programs:

- All that a mod adds, its `start` function says, in Rust. Authors have nothing to fill
  in beside it: no manifest, no names that the compiler does not check.
- `kubers build` calls `start` once, in wasmi, and writes what it says into the `.krs` as
  `mod.json` (`describe.rs`; the other half is `registry.rs` in `kubers-mod`). So kubers
  knows it without running anything of a mod, and the blocks stay in the world when the
  program fails.
- A program reaches only what `World.java` offers. It and `kubers-mod` are two halves
  of one thing: `Wire`, `Event` and `Calls` are in both.
- Mods that are out there must go on working. New calls, new kinds of events, and more
  at the end of an event are fine, for older mods pass over them. Anything else
  raises the revision in both halves, and all mods have to be built again.
- `World.java` has parts of its own for what blocks hold (`Stores.java`) and for
  creatures (`Mobs.java`).
- `testing.rs` in `kubers-mod` is the game for a mod's own tests. What is added to
  `World.java` is added there too, with the same answers.
- `templates/` has what `kubers new` makes, and the first thing that authors read.
  Their tests run with kubers' own. So does the code in `docs/making-mods.md`, which
  tells all that mods can do: what is added is added there too.
- What a thing is like stands in the brackets of its struct: each setting is a method in
  `settings.rs` of `kubers-mod`, and `kubers-mod-macros` only turns brackets into calls.
  `looks.rs`, `data.rs`, `gear.rs`, `ground.rs`, `mobs.rs`, `bodies.rs`, `fluids.rs` and
  `changes.rs` here make the game's own files of it. What authors wrote themselves comes
  before that.
- The names of the game's own things are in `names/` of `kubers-mod`, and become
  constants. They are those of one version of Minecraft.
- What is wrong with a mod is worded the way its author writes it, not as in `mod.json`.
- What many mods need and the game has nothing to do with goes in `kit.rs`.
- What a mod does can bring about more for it to know, such as its explosion killing
  a monster. That waits in `Turns` until the end of the tick: a program is never
  called while one runs, and two blocks that set each other off do not hang the game.
- A program is asked only in the server's thread, and not while one runs. Then, and when
  it fails, what it would have been asked about goes on as without the mod
  (`Questions.java`, `Hooks.java`).
- Hooks sit around a whole method, after all mixins. `MethodHooks` moves what the method
  did to another one beside it and writes the stack frames itself. The agent for it is
  only there when a mod has hooks, so that otherwise no class of the game is touched.
- What `game.change` does to the numbers of blocks is written to fields that
  `accesstransformer.cfg` opens. All else goes through NeoForge's events and files.
- The time limit does not interrupt the game's own code, only programs.
- A program that fails or takes too long is stopped and starts afresh. The game goes
  on, and the player is told which mod it was.
- Programs run on the server's side alone, one call at a time.
- What a mod remembers are the fields of its blocks and creatures, and each `Saved`. It
  is in `kubers/<id>.dat` in the world's folder, and goes to a new version of the program
  too. What a program refuses to load is not written over.
- The game tells when a block or a creature is gone for good (`blockGone`, `mobGone`),
  whatever did it. Only then are its fields forgotten.
- `kubers dev` builds a mod into the mods folder and into `.kubers/krs/reload`, and
  then writes `changed.txt` there. The game looks for that, so neither waits for the
  other. Opening the game empties the folder, for the mods folder has it all.
- A new version may change everything but blocks, fluids, items, creatures, commands,
  changes and hooks, which the game takes only while it opens. Screens may change.

The launcher is what opens when kubers is started without a command, as by a double
click. So players download one file:

- It depends on no other launcher. Bringing an instance from one makes a copy, and the
  other launcher's files are only read.
- `kubers-launcher` only draws. What its window asks for is the `Backend` trait, which
  the binary crate hands on to the features (`launcher.rs`). All of it is called away
  from the window's thread.
- All is in the folder `kubers` among the data of programs: `instances`, and what they
  share. An instance is a folder with `kubers.json` and the game in `game`.
- Playing is `kubers run`, as for any launcher, writing to `kubers.log` in the instance.
  The game goes on when the launcher is closed.
- The launcher gets the port of Fabric's API by itself once an instance has mods of both
  kinds, when a mod is added and before playing (`bring_port`).
- On Linux, closing the window leaves kubers in the system's bar (`tray.rs`), if there
  is one. On Wayland no program can hide its window or bring it to the front, so `stay.rs`
  closes it and shows the same `Window` in another. It comes back by itself when a game
  crashed. Elsewhere there is no icon yet, and closing the window ends the launcher.
- Once the system moves or resizes a window, it does not tell that the button was let go.
  `frame.rs` forgets the button then, or nothing would be hovered until the next click.
- A second launcher calls the first by `launcher.sock` and ends (`door.rs`).
- What has no picture is painted by `scenery.rs`: a landscape for an instance and a face
  for an account, always the same for a name. Mods show the icon in their jar (`iconFile` with NeoForge),
  then the one of their site, and only then their `logoFile`, which is often a banner.
- Icons are SVG files in `kubers-look/icons`, one for each `Icon`. Every screen has to look
  right from 860 by 560 up to a whole big screen: `tiles.rs` makes as many columns as fit.
- Lists that may be long go through `Tiles::scroll`, which makes only what is in sight. The
  search asks for the next mods before the player gets to the end, and `pictures.rs` lets go
  of those out of sight for longest.
- Screens do not know which one the player came from. They ask `ways.rs` to go somewhere, and
  `trail.rs` changes the screen once it is not being shown any more.
- What the mouse does has the right button (`menu::on`), and says in a tip (`Tip`) what it is when
  no words stand on it. What has keys is in `keys.rs`, from which tips and the list of keys take them.
- What moves takes at most a fifth of a second and never holds up a click (`motion.rs`): screens
  are only painted elsewhere while they come. Whatever is lit when pointed at asks `tiles::light`.
- News lie over the screen (`news.rs`). Good ones go by themselves, bad ones once they are read.
- Mods have a page inside kubers (`mod_page.rs`), found on a site or installed. An installed
  one is looked up by its file's checksum: SHA-1 on Modrinth, `MurmurHash2` without white
  space on CurseForge. What neither site knows shows what its jar says.
- What an instance has already is found out the same way for all its files at once
  (`installed.rs`), and again whenever they may have changed.
- A modpack becomes an instance of its own, with nothing left behind if it cannot be had
  whole. Its files may only go inside the game's folder, and come only from the sites that
  Modrinth allows. What it calls optional is there, but off (`packs.rs`).
- An instance made from a modpack is locked: `Desk::unlocked` refuses to change its mods until the
  player unlocks it. Fabric's port still comes, for the pack would not run without it.
- What an author allows only on `CurseForge`'s site comes from Modrinth, where the very same
  file is there. For the rest the browser is opened, and `by_hand.rs` takes each file from
  the player's downloads by its checksum. Never work out an address that the site withholds.
- What authors write is HTML that may hold anything. `prose.rs` takes words, pictures and links
  out of it; only addresses on the internet are ever opened.
- The splash plays only when kubers starts, takes no longer than its 1.5 s, and ends at a
  click or a key.
- `CurseForge`'s key is in `kubers/curseforge.key` among the user's settings, or built in
  through `KUBERS_CURSEFORGE_KEY`. It never goes into the repository, a log or an error.

`kubers-skins` gives offline accounts a skin, which only the player sees, for other games ask
Mojang. The window has to say so.

- The picture goes where the game would keep it, and an agent has Mojang's own library tell
  of it when there is none. That library has the same names with every loader and version. What
  the edit calls is added to the same class, so that no loader has to let kubers' through.
- A skin is known by the checksum of its pixels. Old ones, half as high, are made like new ones
  when they are added.
- `body.rs` in `kubers-launcher` paints players by the boxes and places of the game's own model.

`kubers-update` brings kubers itself up to date, and `packaging/` makes what it installs:

- Whoever can change a release can change its checksums too. So `SHA256SUMS` is signed with a
  key that is not on GitHub, for one version (`kubers <version>`), and nothing is installed
  without that. The public half is `release.pub`, and `packaging/linux/install.sh` has it too.
- Each package has a file `install-kind`, by which kubers knows what a new version has to come
  as. A copy without one, as built by `cargo`, is only told of new versions. Files of a release
  are found by the ends of their names, so those must never change.
- While kubers opens, a new version is installed at once, and the splash shows it. Later on it is
  only downloaded, and the player restarts when they like. One that did not take is not tried
  by itself again, or kubers would never open. What fails its check is never offered either.
- On Linux and macOS the launcher turns into the new version (`exec`), for a second one would
  find the first open and end. On Windows an installer waits for it to end.
- Games run in kubers too. Files are replaced by renaming, so that those that are open go on, and
  the launcher does not restart while it has a game open. An `AppImage` is started by its own path
  each time (`kubers_update::program`), for its files are gone once its first process ends.
- `kubersw` is there for Windows only, where `kubers.exe` always has a console.
- To release: raise the version in `Cargo.toml`, push the tag `v<version>`, wait for the workflow
  `release.yml` to leave a draft, and have the holder of the key run
  `packaging/sign-release.sh v<version>`, which publishes it. A pull request that changes the
  packaging builds all of it and publishes nothing.

`kubers-server` stands in front of the game that `kubers server` runs:

- The game listens only on this computer, at a port that is free. The door has the server's
  address and passes players on as they are, so the game sees all of them come from here.
- kubers and Minecraft come in by the same port. `kubers-protocol` tells them apart by the first
  bytes, and has the rules for what may change in it.
- Mods in Java can do anything to a player's computer. So a server only tells their checksums, for
  players to get them from a site that knows them. It hands out `.krs` files itself.
- Nobody but the owner agrees to Mojang's terms, and `online-mode` is theirs to decide.
- A server whose mods cannot be loaded stays closed, or it would drop what is theirs from the world.
- It has neither `kubers-boost` nor `kubers-screen`.

`kubers-engine` is the server without Java, which `kubers server --engine rust` runs:

- It is for one version, `Numbers::VERSION`, for how packets are laid out is written in its code.
  Numbers and names are not: they come from the reports that the player's own copy of the game
  writes about itself (`prepare_data`), once, which takes the only Java there is.
- Nothing waits for all players. Each has a task of their own, each column of the world a lock of
  its own, and no lock is held while something is sent.
- What many are told is put together once and shared (`Frames`). A tick only notes where everyone
  is (`Moment`). What of it a player sees is worked out in that player's task.
- An `Outbox` never waits: one who reads too slowly is let go.
- Whatever a game sends may be a lie. Numbers have to be finite, places within reach, and what
  makes no sense ends that one connection.
- The world is in the game's own files, so either engine opens what the other left. What the engine has
  no use for in a column goes back as it was (`nbt.rs`), all but what was in chests that are gone.
- A column that cannot be read, as one with blocks of mods, is shown empty and never written over.
- What players had is in `players/data` of the world (`people.rs`). An item goes from a packet to a file
  and back without losing anything (`stack.rs`): what the engine does not understand of it is kept in the
  item's `custom_data`, for the other side to find.
- A changed column goes to a free place in its file, and the file points to it only once it is safely
  there (`region.rs`). Never write over what is still pointed to.
- Nothing that one game sends of an item may close another. Others get only what the engine has checked
  (`Stack::for_others`), and the rest goes along where no game looks at it.
- Items that lie around move in one place, once a tick, and only where somebody is (`ground.rs`). Who
  leaves one puts it down for the next tick, and may hold any lock. What is in `Moment` is seen like players.
- Creatures are looked after the same way (`mobs.rs`), those of mods alone. `kept.rs` is what both have in
  common: the columns, the disk, and what came meanwhile. Both are in the same files (`entities.rs`), where
  each writes over its own and leaves all else, such as the game's own creatures, as it was.
- What a creature's tick means for others is a `Deed`, done once all have had their turn and nothing is locked.
  What hurts one goes through `Shared::strike`, which asks mods first, or `Shared::hurt` when a mod did it.
- Creatures do as the game's goals have it (`mind.rs`), by the game's numbers for steps (`step.rs`). A way is
  given up after 300 places (`path.rs`). Games are told of them every third tick, as by Java's server, and
  play the sounds of being hurt and dying themselves.
- Explosions (`blast.rs`) go by the game's own numbers. How well blocks stand them is in none of its reports, so
  `prepare_data` has a small program of ours ask the game (`Facts.java` in `kubers-minecraft`). What else is only
  in its code can be had the same way.
- The game's commands (`command.rs`) are for mods, for operators and for whoever types where the server runs.
  Each is read as a whole before anything is done, and what goes wrong is said in the game's own words. What is
  missing says so (`Fault::missing`), and never passes for done.
- What someone has to be for a command, and what games are told so that they help with writing it, comes from the
  game's own report `commands.json` (`command/tree.rs`). The level is asked again for what comes after `run`, or
  anybody could do anything by `execute`.
- What a command did is a `Phrase`: each game says it in its own language, and the owner reads it in English. What
  went wrong is English for all so far.
- Operators are in the game's own `ops.json`, so both engines know the same ones. A file that cannot be read makes
  nobody an operator and is never written over. As the engine asks nobody who they are, whoever takes the name of
  an operator is one: the owner is told so each time.
- The time of day is in `world_clocks.dat`, apart from the ticks of the world, and both engines go on with it.
- Many blocks that change at once go to games as one (`change_many`): an `Outbox` holds 8192 frames, and one more
  makes the player leave.
- The game works out by itself how items fall, so it is told where they are only once a second and when they
  come to rest. The game does not write down which shapes blocks have: `shapes.rs` is a simple likeness.
- What blocks leave comes from the game's own tables (`loot.rs`), as without a tool. What such a table asks
  that the engine does not understand is not met: rather nothing than too much.
- What blocks hold is in their column (`holder.rs`), with a lock of its own that is taken after the
  column's, and for two chests in the order of their places. `Shared::change` spills it when the block goes.
- What a click does is decided here (`menu.rs`), by the game's own rules. A game does it too, says what came
  of it, and is told only of what differs. Each item in a chest says whose it was (`kubers:by`): that one
  gets it back as it was, and others only what is checked.
- A column too long for its place in the file gets one of its own (`.mcc`), as in the game.
- The game draws chests, signs, beds and the like only when it is told of each (`drawn_as`), and Java's server
  only when the file has something of them. Blocks that do not fill their place need light in it (`light.rs`).
- Fluids flow by the game's own rules (`flow.rs`), once something beside them has changed, and only where
  somebody is. What each is, and which blocks it washes away, is in `fluids.rs`: that list was made by asking
  the game's code. What is in other blocks, such as fences, feeds what flows and stays there itself.
- A fluid of a mod has a block without an item, and a bucket. Its block is numbered behind the other blocks of
  all mods.
- A bucket is used where the player looks (`sight.rs`), for the game does not say which block that is.
- What the game's own server has not made yet is flat, for the engine makes no terrain.
- It asks nobody who players are yet, so a new one listens only on its own computer.
- It refuses to open with Java's mods in the folder, or with a `.krs` that needs what it does not have
  (`beyond_the_engine` in `kubers-krs`), or what is theirs would be missing.
- `mods/` runs the programs of `.krs` files: the same calls, events and files as `World.java`, in Rust.
  What is added there is added here, if only with the code for what cannot be had (`calls.rs`, whose
  test reads the names from `kubers-mod`).
- What a mod's block holds is a `Machine` (`machine.rs`), and lies in the file as `World.java` writes it, so
  either engine opens what the other left. What a player may put where is asked by `menu.rs`, and what pipes
  may, by `mods/stores.rs`: change neither without the rules of `KrsMenu` and `Stores.java`.
- The screens of mods are drawn by the player's game, from the mod's file. It is told only numbers and texts
  (`screens.rs`), in the order of `KrsMenu`, and knows how to open one by NeoForge's own packet.
- NeoForge's groups, such as `#c:ores`, are not known here, for they are not in the game's own files.
- Each mod has a thread of its own, which does one thing after another. A player waits only for the mod
  that they use. What comes about by itself never waits for a mod.
- That a block is gone is noted while its column is locked, or mods would hear of things in the wrong
  order. No program is called while a lock is held.
- Mods that set each other off without end are slowed down to one step a tick (`CHAIN`), not stopped.
- A game with mods has to be told, by NeoForge's own packets, that all of its channels are fine and which
  numbers blocks, items and creatures have (`forge.rs`). It also needs `neoforge-server.toml`, even an empty one:
  without it, it closes with "Cannot get config value before config is loaded".
- Blocks of mods are numbered behind all of the game's, and items likewise: first those of all blocks,
  then the others, by the ids of the mods.

`kubers-setup` is what `kubers setup` opens, for those who stay with another launcher:

- It copies the program to `kubers/` in the launcher's own folder, for a launcher in
  Flatpak sees no other, and puts it in the instance's wrapper command. What the player
  had there goes on working, and comes back when kubers is turned off.
- Launchers keep their settings in memory and write whole files. Nothing is changed while
  one is open.
- Prism Launcher's settings are in Qt's format, those of PolyMC and MultiMC in another
  (`settings.rs`). A path goes between single quotes, which both leave alone.
- `desk.rs` does everything, `window.rs` only draws it. What the window knows of games
  comes from the binary crate.

`kubers-report` keeps each language in its own file implementing `Phrases`, and
`kubers-setup` and `kubers-launcher` in one implementing `Words`.
Languages own whole sentences: never build one by joining translated pieces.

Jars are untrusted input: read them, never run anything in them, and a broken
one must become a problem in the report, not an error that stops the check.

The README's images are in `docs/images`. `source/render.sh` draws those with text
from the pages beside it. Pictures of the game show what really ran, and what
kubers says in them is its real output.

## Workspace conventions

Cargo workspace (resolver 3, edition 2024); every crate lives in `crates/`.

- kubers is under LGPL-2.1-or-later. Take code from others only when its license
  allows that, and list it in `vendor/README.md`.
- Shared metadata is inherited with `x.workspace = true`.
- Every dependency is declared once in the root `[workspace.dependencies]` and
  pulled in with `dep.workspace = true`.
- Every crate but `kubers-mod` has `[lints] workspace = true`. Do not weaken lints per crate; if
  an exception is truly needed, use a narrow `#[expect(lint, reason = "...")]`
  at the item.
- Do not create crates, modules or traits for features that do not exist yet.

## Design rules (untangle principles)

The guiding question for every change is: **should these pieces change
together?** Pieces that change together live together; pieces that do not are
not tied; everything depends on what changes less.

- **No copies** of logic, constants or lists. One source of truth.
- **No global mutable state.** Pass dependencies explicitly.
- **Colocate by domain, not by layer.** No `utils/`, `models/`, `services/`.
- **Explicit over implicit.** Encode required call orders and conventions in
  the type system instead of documenting them.
- **Encapsulate.** Expose the smallest surface that works.
- **Caller vocabulary.** A general function must not take parameters only one
  caller understands.
- **Deep modules.** Small interface, substantial behavior.
- **No surplus:** no pass-through wrappers, no speculative extension points,
  no dead code. Git remembers.
- **Special cases are design feedback.** Before adding an `if` for one value,
  look for the design change that makes it unnecessary. If it must stay,
  comment on the external reason.

## Rust practices

- Before every commit, all of these must pass with zero warnings:

  ```sh
  cargo fmt --all --check
  cargo clippy --workspace --all-targets -- -D warnings
  cargo test --workspace
  ```

- **Errors:** library crates define typed errors with `thiserror`; the binary
  may use `anyhow`. Propagate with `?` and add context. Never swallow an error
  silently.
- **No panics in normal paths:** no `unwrap`/`expect` outside tests. When an
  invariant truly cannot fail, use `expect` with a message stating it, under
  `#[expect(clippy::expect_used, reason = "...")]`.
- **No `unsafe`** (forbidden at workspace level). The one exception is
  `kubers-mod`, whose calls into the game need it.
- **Types over primitives:** use newtypes and enums to make invalid states
  unrepresentable; prefer `&str`/`&[T]` in parameters.
- **Dependencies:** add one only when it earns its weight; enable only the
  features you use.

## File size

Keep source files at **500 lines or fewer**. Going well beyond (roughly 600+)
means the file holds more than one concern: split it by responsibility.

## Comments and documentation

- Every `pub` item gets a `///` doc comment saying what it is for and any
  contract the type system cannot express (`# Errors`, `# Panics`).
- Every crate root has a `//!` comment describing the crate's role.
- Comments explain **why**, never **what**: loader quirks, workarounds and
  their cause.

## Tests

- Test behavior through public interfaces, not internals.
- A test must be able to fail on a real regression.
- Unit tests live next to the code; end-to-end tests live in the crate's
  `tests/` directory.
- Build jars inside the tests; never commit a real mod, which belongs to its
  author.
- After changing `kubers-version`, `kubers-jars` or `kubers-resolve`, also run
  `kubers check` on a real modpack that is known to start: it must report no
  problems. If it does, compare with NeoForge's own `logs/latest.log`.
- After changing `kubers-boost`, load a real modpack with and without
  `--no-boost`: the counts of recipes, advancements and errors in the log must
  be the same.
- After changing `kubers-fabric`, open a clean Minecraft with real mods, Fabric
  API and one with mixins among them, and enter a world.
- After changing `kubers-neoforge`, open a clean Minecraft with big mods, enter a
  world, and compare the mods' own tests with plain NeoForge.
- After changing `kubers-bridge`, open a clean Minecraft with big mods of both
  kinds, enter a world and connect their machines: power, items and fluids, both
  ways. Then open one with each kind alone.
- After changing `kubers-krs` or `kubers-mod`, open Minecraft with
  `examples/counter` alone and beside mods of both other kinds, and use its block.
  Change it with `kubers dev` meanwhile, and leave the world and come back. Do the same
  with the starters `machine`, `press`, `gear`, `creature` and `rules`, and connect the
  machines to the pipes and cables of Java mods.
- After changing `kubers-server`, or how a loader starts, run `kubers server` with each kind of
  mods and with all of them, and join it with the same mods.
- After changing `mods/` in `kubers-engine`, join with a real game and use the block of `examples/counter`
  before and after opening the server again, and try the starters `lamp`, `homes`, `lucky`, `wand`, `shop` and `machine`.
  After changing `blast.rs`, have a mod blow up a box of some blocks on both engines and count what is gone.
  After changing `mods/command`, have a mod run many commands, right and wrong ones, on both engines and compare
  what each says.
  With `creature`, hatch, feed and hit some, and open the world in Java's server and here again.
- After changing `flow.rs`, have Java's server prepare some fluids with `tick freeze`, let both engines go on
  with a copy of that world, and compare all blocks.
- After changing `kubers-engine`, join it with a real game, build and dig there with others about, and
  compare the load of a hundred simulated players with before. Open a world of the game's own
  server too, change it, and open it there again.
- After changing `kubers-screen`, watch a game with NeoForge's mods and one with
  Fabric's alone open, from the first window to the title.
- After changing `kubers-launcher` or what is behind it, open it with `XDG_DATA_HOME` set
  to an empty folder: add an account, make an instance, install a mod and a modpack from
  each site, and play and close the game. Close the window too, and use every line of the icon's menu,
  on Wayland and on X11.
- After changing `kubers-update` or `packaging/`, have a copy with a key of your own update itself from
  a release on your computer: while it opens, while it is open, and with a file that was changed.
- After changing `kubers-skins`, wear a skin with slim arms and enter a world with F5, with
  Fabric's mods, with NeoForge's and without any, on the oldest and newest version there is.
- After changing `kubers-setup`, open the window with `XDG_DATA_HOME` set to a folder
  with copies of a launcher's settings, never on a player's own, and look at the files.
- Open one game at a time: several at once have overheated a computer.
- After changing `kubers-crash`, run `kubers explain` on real crash reports.
- Never disable a test to get a change through; fix the cause.

## Commits

Follow [Conventional Commits](https://www.conventionalcommits.org/):
`<type>(<optional scope>): <imperative summary>`, with a body saying why.

- **Types:** `feat`, `fix`, `refactor`, `perf`, `test`, `docs`, `style`,
  `build`, `ci`, `chore`, `revert`.
- **Scope:** the crate without its prefix, e.g. `feat(resolve): ...`.
- **Imperative mood**, lowercase, no trailing period, at most ~72 characters.
- **Atomic:** one logical change per commit, which builds and passes the
  checks above on its own.
- Breaking changes use `!` and a `BREAKING CHANGE:` footer.
