# Mindustry Rust Edition

A from-scratch Rust port of [Mindustry](https://github.com/Anuken/Mindustry) **v160.8** and of its engine
[Arc](https://github.com/Anuken/Arc) **v160.8**. The goal is a 100 % port of the Java code, with **full binary compatibility**:
same `.msav` / `.msch` formats, same settings, same network protocol, same mod format (JSON/HJSON). A Rust client can join a Java
160.8 server and the other way round.

> This project is an unofficial, community port. It is not affiliated with or endorsed by Anuken or the Mindustry project.
> All credit for the game, its design, assets and original code goes to Anuken and the Mindustry / Arc contributors.

## Status

About **85 % of the Java files** are ported (`python3 tools/port-status.py` prints the exact coverage per crate).

| Part | State |
|---|---|
| Arc engine (`arc/`) | complete outside the deferred targets (android, iOS). The audio mixer backend is still missing, so sound is disabled |
| Dedicated server (`mindustry-server`) | runs; hosts maps and accepts a Rust client |
| Desktop client (`mindustry-desktop`) | starts, shows the original loading screen and the main menu, plays maps (campaign, custom games), has the schematics/logic/map editors, joins a server |
| Mods | folder/zip mods are discovered, ordered and enabled/disabled; **loading their JSON content and running their JS scripts is not done yet** |
| Not done yet | mod content parser and JS scripting (rquickjs), audio mixer, mobile input, Steam, the sprite-packing tools (`mindustry/tools`), part of the JUnit test suite |

Rendering, simulation (units, bullets, blocks, AI, pathfinding), saves, schematics, the mlog logic engine and the network layer are
checked against the Java implementation with differential tests ("oracles", see below).

## What you need

This repository contains **only the Rust code**. The port reads the original game data in place and its tools use the original Java
sources as the reference, so you also need the upstream sources of the same version, checked out **next to this folder**:

```
some-folder/
  Arc-160.8/          ← Arc at tag v160.8 (https://github.com/Anuken/Arc)
  Mindustry-160.8/    ← Mindustry at tag v160.8 (https://github.com/Anuken/Mindustry)
  mindustry-rs/       ← this repository
```

Requirements: a recent stable Rust toolchain (edition 2024), a C compiler, the system `libSDL2` and `libfreetype` (development
packages), and a JDK 17+ only for the oracles and the sprite pipeline.

The game's sprite atlas is produced by Gradle in the upstream project and is not in its sources. Until the Rust sprite packer exists,
generate it once with the original Java pipeline: `tools/java-sprites.sh --install` (the header of the script lists its prerequisites,
`tools/java-gen.sh` and `tools/oracle.sh`).

## Build and run

```sh
cargo build --workspace
cargo test --workspace

# dedicated server (stdin is the console: `host Fortress`, `status`, `runwave`, `exit`…)
cargo run -p mindustry-server

# desktop client (run from the desktop crate)
cd mindustry/desktop && cargo run --bin mindustry-desktop
```

## Repository layout

```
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
distributed under the GPL v3. The game assets are those of Mindustry and keep their original license.
