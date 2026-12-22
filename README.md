# Mindustry Rust Edition

A from-scratch Rust port of [Mindustry](https://github.com/Anuken/Mindustry) **v160.8** and of its engine
[Arc](https://github.com/Anuken/Arc) **v160.8**. The goal is a 100 % port of the Java code, with **full binary compatibility**:
same `.msav` / `.msch` formats, same settings, same network protocol, same mod format (JSON/HJSON). A Rust client can join a Java
160.8 server and the other way round.

> This project is an unofficial, community port. It is not affiliated with or endorsed by Anuken or the Mindustry project.
> All credit for the game, its design, assets and original code goes to Anuken and the Mindustry / Arc contributors.

## Status

About **98 % of the Java files** of the desktop game and the server are ported (`python3 tools/port-status.py` prints the exact coverage per crate).

| Part | State |
|---|---|
| Arc engine (`arc/`) | complete outside the deferred targets (android, iOS) |
| Dedicated server (`mindustry-server`) | runs; hosts maps and accepts a Rust client |
| Desktop client (`mindustry-desktop`) | plays the campaign and custom games with sound and music, has the schematics/logic/map editors, joins servers |
| Mods | JSON/HJSON mods work (content, sprites, sounds, bundles, maps, data patches); JS scripts run with a part of the original API; Java mods (jar) cannot work |
| Not done yet | the full script API, two developer tools; Steam, Android and iOS are left out |

Rendering, simulation (units, bullets, blocks, AI, pathfinding), saves, schematics, the mlog logic engine and the network layer are
checked against the Java implementation with differential tests ("oracles", see below).

## What you need

The repository is **self-contained for building and playing**: it carries a copy of the game's data (`assets/`, `assets-raw/`, the
generated sprite atlas in `resources/sprites`, the entity `annotations/` tables), taken unmodified from Mindustry v160.8 (GPL-3.0).

Requirements: a recent stable Rust toolchain (edition 2024), a C compiler, and the development packages of `libSDL2` and `libfreetype`.

The upstream **Java sources** are only needed for the porting tools (coverage report, the differential "oracle" tests, regenerating the
sprite atlas): check out `Arc-160.8/` (tag `v160.8` of [Anuken/Arc](https://github.com/Anuken/Arc)) and `Mindustry-160.8/`
(tag `v160.8` of [Anuken/Mindustry](https://github.com/Anuken/Mindustry)) **next to** this folder, plus a JDK 17+.

```
some-folder/
  mindustry-rs/       ← this repository (build and play from here)
  Arc-160.8/          ← only for the tools / oracles
  Mindustry-160.8/    ← only for the tools / oracles
```

## Build and run

```sh
cargo build --workspace
cargo test --workspace

# dedicated server (stdin is the console: `host Fortress`, `status`, `runwave`, `exit`…)
cargo run -p mindustry-server

# desktop client
cargo run -p mindustry-desktop
```

### Saves and settings

The desktop game keeps everything it writes (saves, settings, maps, mods, schematics, logs) in **`mindustry-rust-saves`, a folder next to the
executable**, created at the first start. Move or copy that folder with the executable to take the games along. If that place cannot be written, the
data folder of the user is used (`~/.local/share/Mindustry` on Linux), and `MINDUSTRY_DATA_DIR=<folder>` chooses another one.

**To continue games of the original version**: in the original, *Settings → Game Data → Export Data* writes a zip; in this one,
*Settings → Game Data → Import Data* reads it (it replaces the saves and settings of `mindustry-rust-saves`, then the game closes; start it again).
A single `.msav` can also be imported from *Load Game → Import Save*, or dropped on the window. The other way round works too.

### Shipping the game

The game reads `assets/` and `resources/` (override: `MINDUSTRY_ASSETS`, `MINDUSTRY_RESOURCES`). A release can be:

- **a folder**: put the binary next to copies of `assets/` and `resources/` (they are found next to the executable);
- **a single file** (like the Java jar): build with the `embed-assets` feature, which compiles both folders into the executable
  (about 70 MB more; the build script re-embeds them when they change). Directories given by the environment variables still take precedence.

```sh
cargo build --release -p mindustry-desktop --features embed-assets   # target/release/mindustry-desktop
cargo build --release -p mindustry-server  --features embed-assets   # target/release/mindustry-server
```

## Repository layout

```
assets/, assets-raw/, resources/         game data (copied from Mindustry 160.8; resources/ = generated atlas, locales, version)
annotations/                             entity class ids and field revisions read by the code generators
arc/arc-core, arc/backend-*, arc/ext-*   port of Arc-160.8 (engine, SDL/headless backends, extensions)
mindustry/macros                         code generators replacing Mindustry's Java annotation processors (entities, remote calls, assets…)
mindustry/core                           port of Mindustry's `core` module (library `mindustry`)
mindustry/desktop, mindustry/server      the two executables
mindustry/tests                          port of the JUnit tests
oracle/                                  Java oracles and their golden outputs (differential tests)
tools/                                   porting tools (coverage, translators, generators)
PORTING.md                               the porting plan and translation conventions
CLAUDE.md                                working notes and the detailed progress log
```

Porting rules in short: one `.java` file = one `.rs` file (same relative path, snake_case), the first line is
`// port of: <java path>`, files that are not finished carry a `PORT-INCOMPLETE:` marker, numeric code follows Java semantics
exactly (wrapping integer arithmetic, `StrictMath` through a bit-exact fdlibm port, the same hash-table iteration order…). Every
numeric or format-related piece is validated by an oracle: the Java code is run, its output stored in `oracle/golden/`, and a Rust
test recomputes it and compares line by line. See `PORTING.md` and `CLAUDE.md`.

## Contributing

Run `python3 tools/port-status.py --missing` to list the Java files that are not ported yet, and `grep -rn PORT-INCOMPLETE` for the
files that are started. Please keep commits small (one ported sub-module each) and make sure `cargo build --workspace`,
`cargo test --workspace` and `cargo clippy --workspace --tests` stay clean. Do not run `cargo fmt` on the whole workspace.

## License

The Rust code is distributed under the **GNU GPL v3** (see `LICENSE`), like Mindustry. The parts derived from Arc, which is
licensed under the **Apache License 2.0**, remain under that license as well (see `LICENSE-ARC-APACHE-2.0`); the combined work is
distributed under the GPL v3. The game assets (`assets/`, `assets-raw/`, `resources/sprites`) are those of Mindustry and are covered by Mindustry's GPL-3.0 license.
