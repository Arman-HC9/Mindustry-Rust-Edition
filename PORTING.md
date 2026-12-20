# Mindustry Rust Edition — porting plan (Mindustry 160.8 + Arc 160.8, Java → Rust)

## Context
The goal is to rewrite in Rust all the Java code of `Arc-160.8/` (engine) and `Mindustry-160.8/` (game): about 308k lines in 1468 files, losing nothing. Everything that is not Java is kept as it is: the assets are copied unmodified into this repository (`assets/`, `assets-raw/`) and the Rust binary reads them from there: assets (png, ogg, msav, msch, json, `.vert`/`.frag` shaders, `.properties` bundles), gradle files, native C/C++, fastlane, etc.

Agreed decisions:
- **Platforms**: desktop (SDL) and server (headless). `android/` and `ios/` (~800 lines, with `backend-android` and `backend-robovm`) stay in Java for now and will be ported in a later phase.
- **Mods**: JSON/HJSON mods keep working as before. JS scripts go through an embedded engine (rquickjs) with bindings. Java JAR mods are no longer supported.
- **Full binary compatibility**: same `.msav`, `.msch`, settings formats, network protocol and packets. A Rust client must be able to join a Java server and the other way round.
- **Layout**: this Cargo workspace (`mindustry-rs/`) sits next to the original sources. The Java stays intact during the port, as the reference and for differential tests. The tools expect `Arc-160.8/` and `Mindustry-160.8/` to be siblings of this folder (the parent directory is the "project root").

Size per module: arc-core 86k · backends 14k · extensions 22k · mindustry core 173k · annotations 3.7k · desktop 1.6k · server 1.6k · tools 2.2k · tests 3k.

## Version control
`mindustry-rs/` is its own git repository (branch `main`). The original Java sources are not part of it: they are checked out next to it
and must never be modified.
- `.gitignore`: `target/`, runtime data (`config/`), generated sprites, logs.
- One commit per ported sub-module (e.g. `arc-core: struct`). Every commit builds and passes its tests.
- Commit messages end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Phases were validated with tags `phase-N` in the original development repository; that history was reset before publication.

## Workspace layout (mirrors the Gradle modules)
```
mindustry-rs/
  Cargo.toml                 (workspace)
  arc/arc-core               ← Arc-160.8/arc-core/src/arc/**
  arc/backend-sdl            ← backends/backend-sdl (sdl2 sys bindings, reuses the system libSDL2)
  arc/backend-headless       ← backends/backend-headless
  arc/ext-arcnet  ext-freetype  ext-fx  ext-g3d  ext-flabel  ext-filedialogs
  arc/ext-discord  ext-packer  ext-profiling  ext-tiled  ext-recorder
  mindustry/macros           ← annotations/ (proc-macro + codegen build.rs)
  mindustry/core             ← core/src/mindustry/**
  mindustry/desktop          ← desktop/   (bin)
  mindustry/server           ← server/    (bin)
  mindustry/tools            ← tools/     (bin: sprite packer, generators)
  mindustry/tests            ← tests/     (cargo test)
  tools/port-status.py       coverage tracking script
```
**File mapping**: every `X/Y/FooBar.java` becomes `X/y/foo_bar.rs`, at the same relative path in the matching crate. The `.rs` file starts with a `// port of: <java path>` comment. `tools/port-status.py` walks all the `.java` files and reports those that have no `.rs`, or whose `.rs` still contains `todo!()`, `unimplemented!()` or a `PORT-INCOMPLETE` marker. It is what verifies that the port is 100 % complete.

## Java → Rust translation conventions (fixed once and for all)
| Java | Rust |
|---|---|
| `Seq`, `ObjectMap`, `IntMap`, `IntSeq`, `Bits`… (arc.struct) | **ported identically** (same hashing, same iteration order), not `std::HashMap`, to keep determinism and serialization order |
| `arc.func` functional interfaces (Cons, Func, Prov, Boolf…) | `Box<dyn FnMut…>` / `Rc<dyn Fn…>` aliases in `arc_core::func` |
| Global statics (`Core`, `Vars`, `Events`) | `arc_core::Global<T>`, a single-thread `UnsafeCell` wrapper that asserts the main thread, used like `vars::state()` |
| Class hierarchies (Block → … → `ItemTurret` + inner `Building`) | a "base" data struct + a behaviour trait with default methods (`trait BlockImpl`, `trait BuildingImpl`); the subclass is a struct that embeds its base and overrides the trait methods |
| Content (Block, Item, UnitType…) | allocated once and leaked (`&'static`), mutated during `init()` through `Cell`/`RefCell` |
| References between entities | **(revised in phase 5)** shared `Rc` with `&self` methods and `Cell`/`RefCell` fields, like scene elements: the Java code reads removed entities (effects on a dead unit, `isValid()`), which an invalidated handle would not allow. Cycles (unit ↔ controller, player ↔ unit) are broken at `remove()` or go through `Weak`, case by case in phase 6 |
| `@Component` components + `EntityProcess` | **code generator** (`mindustry/macros`, `entity/entity_process.rs`, run by the `build.rs` of core, readable output in `OUT_DIR/gen/*.rs`, included as `mindustry::gen_` because `gen` is reserved in Rust 2024). **(revised in phase 6)** A component is `#[component] struct XComp { fields }` (the attribute from the `mindustry-attrs` crate turns it into a unit struct; fields may carry `#[init(expr)]`, `#[transient]`, `#[sync_field]`, `#[import]`…, checked at compile time through an `XCompFields` struct) + `impl XComp { pub fn m<E: Xc + ?Sized>(this: &E, …) }`: **the methods are real generic functions compiled as written** (no copied bodies) that go through the accessors `this.x()`/`this.set_x(v)`. Attributes: `#[implements(Posc, …, path::External)]`, `#[entity_def(Decalc; pooled = true, …)]`, `#[replace]`, `#[method_priority(n)]`, `#[internal_impl]`, `#[abstract_]`, `#[iface(Trait)]` (method of a non-component interface: Position, Scaled). The generator writes each `Xc` trait (supertraits = dependencies + base components + external interfaces; a method is declared by the first trait that has it) and, for each definition, a struct with `Cell` (copy) / `RefCell` (clone for `Rc`/`String`/`AnyObj`, `RefMut` otherwise) fields whose methods call the component functions in Java order (priority, then component name): a `return` only stops the component's part, like the Java `break label`. `Entityc` carries `as_xc()`/`rc_xc()` (instanceof, `self()`), `as_any()`, `java_to_string()`. `Groups` (`EntityGroup<dyn Xc>` groups), `EntityMapping` (ids read from `classids.properties`, key = Java component name), one pool per pooled entity type (`create`/`free`/`reset`, max 5000). Units are `Rc<dyn Unitc>`; `Building` (81 + 55 Java subclasses): one struct with a class table. IO: EntityIO with TypeIO (field order read from `annotations/src/main/resources/revisions`) |
| `@Remote` / `CallGenerator` → `Call` | same generator; packet ids follow the Java sort on the signature `name(fully.qualified.types)`: the `#[remote(…)]` attribute carries that signature (`sig = "…"`) to reproduce the exact ids |
| `AssetsProcess` (Tex, Icon, Sounds, Musics) | same generator, which reads `assets/` and `assets-raw/` of this repository |
| `@Struct`, `LogicStatementProcessor`, `LoadRegionProcessor` | same generator; `@Struct`s are Rust structs excluded from compilation (`#[cfg(any())]`), the attributes put on compiled code (`#[remote]`, `#[load]`, `#[register_statement]`) come from a small crate of inert proc-macro attributes |
| Reference for the generated code | `tools/java-gen.sh` runs the real Java processors (javac `-proc:only`) on `core/src` and writes `target/javagen/gen` (291 `mindustry.gen.*` files): the Rust output is compared against that code |
| Reflection-based serialization (`arc.util.serialization.Json`, `ContentParser`, `Settings`) | in-house `#[derive(Reflect)]`: field access by name (get/set/type), used by ContentParser, Json and the JS bindings |
| `DataInput/OutputStream`, `writeUTF` | `arc_core::io::{Reads, Writes}` big-endian + **exact Java modified UTF-8** |
| `Inflater`/`Deflater`, lz4-java | `flate2` (zlib, same levels), `lz4_flex` (compatible block format) |
| `Rand`, `Mathf` (sin tables), `Noise`, `Simplex` | ported bit for bit (`f32`, same tables) |
| Threads / `Threads.daemon`, `ExecutorService` | `std::thread` + channels; `arc.util.async` ported |
| Exceptions | `Result` at I/O and network boundaries, `panic` elsewhere (like `RuntimeException`s) |
| `int`/`long` integer arithmetic | `i32`/`i64` with `wrapping_add/sub/mul/neg`, `>>>` → `((x as u32) >> n) as i32`, masked shifts (`n & 31`) as in Java; `char` → `u16` |
| float→int casts | `java_f2i` (NaN→0, saturation): identical to Rust's `as`, to be documented |
| `Math.sin/cos/pow/atan2/exp/log` (java.lang.Math) | `arc_core::rt::fdlibm`: a port of fdlibm 5.3 verified bit for bit against `StrictMath` (the `libm` crate differs on several functions: do not use it directly) |
| `java.util.HashMap/HashSet`, `String.hashCode`, `Arrays.sort`, `Collections.sort` | `arc_core::rt` (`jhash_map`, `java::string_hash`…): ports that reproduce the Java iteration order; stable sort (`sort_by`), like Java's TimSort |

## Conventions of `mindustry/core` (fixed at the start of phase 6)
- Crate `mindustry-core`, library `mindustry`. The generated code is the module `mindustry::gen_` (`build.rs` →
  `mindustry_macros::annotations::base_processor::run`).
- **Sharing and mutability**: every object shared Java-style (content, entities, tiles, `Vars` subsystems) has `&self`
  methods and `Cell` (for `Copy` types) or `RefCell` (everything else) fields, like `arc.scene`. This is safe and
  reentrant: a Java call often re-enters the object that started it. No static `&mut` on these objects.
- **`Vars`**: constants = `pub const` of `Vars` (Java names); simple mutable statics = accessors
  `Vars::headless()` / `Vars::set_headless(v)`; subsystems (`content`, `state`, `world`, `logic`…) =
  `Vars::world() -> &'static World` (set once at startup, reassignable as in Java).
- **Content** (`Content` and subclasses: Item, Liquid, Block and its ~250 subclasses, UnitType, BulletType…):
  allocated and then **leaked** (`&'static`, Java content lives until the end), registered in `ContentLoader` by its
  constructor as in Java. Inheritance works like `arc.scene`: the subclass embeds its superclass (`Deref` to it,
  so `turret.health` works), a virtual table `const VT = ContentVt { …, ..Parent::VT }` for overridden methods,
  `find_class::<T>()` to get back the data of a class. The anonymous subclasses of `Blocks.java`
  (`new Wall("x"){{ … }}`) = construction followed by field assignments.
- **Tiles**: `Rc<Tile>` (reallocated on every map load, hence not leaked).
- **Entities** (`entities/comp`): a component = `#[component] struct XComp { fields }` + `impl XComp { pub fn
  m<E: Xc + ?Sized>(this: &E, …) }`. The generator (`build.rs`) writes the `Xc` traits, the entity structs, `Groups`,
  `EntityMapping`. Since methods are called on the concrete entity, a component may bound `E` with another trait
  (`E: Unitc`) to read an `@Import` field of another component. `self()` = `this.rc_xc()`, `instanceof` =
  `this.as_xc()`. The generator reads **all** of `mindustry/core/src`: a component that does not compile yet must stay
  outside that folder.
- **"Simple" non-content families** (Weapon, Ability, DrawPart, DrawBlock, Effect, filters…): a leaked outer object
  `&'static dyn XT`, `#[derive(Clone)]`, overridden methods = a class table `const PVT = XVt { m: Self::m,
  ..Parent::PVT }`. Exception: `Ability.copy()` returns an `Rc` (one copy per unit).
- **Shared mutable objects** (BuildPlan, unit controllers…): `Rc<T>` with `Cell`/`RefCell` fields, `&self` methods.
- **Generic Java objects**: block configs = `io::type_io::JObj`; logic values = `logic::l_var::LObj`;
  effect data = `AnyObj` (`Rc<dyn Any>`).
- **Reflection** (mod ContentParser, Json): `rt::reflect` descriptors of the content classes, to be generated by an
  in-house derive once ContentParser is ported.

## Native / external dependencies
- GL: raw function pointers loaded through SDL (`SDL_GL_GetProcAddress`), `.vert`/`.frag` shaders reused as they are.
- Window and input: the `sdl2-sys` crate linked to the system libSDL2.
- Audio: a pluggable mixer backend (`SoloudBackend`); the real mixer is still to be written.
- Freetype: `freetype-sys` on the system libfreetype. File dialogs: `tinyfiledialogs` (the same C library as `extensions/filedialogs/csrc`).
- Arcnet networking: `std::net` + `polling` (level-triggered selector like NIO, see `rt::selector`) + `socket2`, with the same TCP/UDP framing and the same LAN discovery as the Java version.
- Discord RPC: raw IPC socket. Steam (steamworks4j): `steamworks`, behind an optional feature.
- Mod JS: `rquickjs`, plus a binding layer generated from `Reflect` and equivalent to `Scripts.java` / `mindustry.mod` (package imports, `extend` limited to the exposed traits).
- Server console (jline): standard input.

## Phases (in dependency order; each must build and pass its tests before the next)
1. **Foundations**: initial commit of the existing code, workspace, `port-status.py`, `Global<T>`, `Reflect` derive, `Reads/Writes`.
2. **arc-core without rendering**: `struct`, `math` (+geom), `func`, `util` (Log, Strings, Time, Timer, serialization Json/UBJson/Jval, io), `files`, `Settings`, `Events`, `assets`, `mock`.
3. **arc-core with rendering, scene, input and audio**: `graphics` (g2d, gl, Texture, Pixmap, Batch, Shader, FrameBuffer), `scene` (ui, layout, actions, style), `input`, `audio`. Then the `backend-headless` and `backend-sdl` backends.
4. **Arc extensions**: freetype, flabel, fx, g3d, arcnet, filedialogs, discord, packer, profiling, tiled, recorder.
5. **mindustry/macros**: generator infrastructure (`syn` analysis of the core sources, formatted output, attribute reading) and the processors that are **independent of the rest of core**: `@Struct` (oracle against the generated Java classes) and `AssetsProcess`. The processors whose output depends on core APIs (entity + EntityIO, remote/Call, TypeIOResolver, logic, load-region) are ported **in phase 6, together with their consumers** (entities, net, logic, blocks): writing them earlier would freeze code against APIs that do not exist yet.
6. **mindustry/core**, in order: `ctype`, `type`, `world` (Tile, Tiles, base blocks), `entities` (comp + generation), `content` (Items, Liquids, Blocks 7k lines, UnitTypes, Bullets, Planets, SectorPresets…), `io` (TypeIO, SaveIO, SaveVersion*, MapIO, legacy versions), `logic` (mlog assembler and executor), `ai`, `async`, `maps` (generators, filters), `game`, `core` (Logic, World, Control, Renderer, NetServer, NetClient, UI, Platform), `graphics` (renderers, g3d planet), `input`, `ui` (fragments and dialogs), `editor`, `net`, `mod` (Mods, ContentParser, Scripts → rquickjs), `service`, `Vars`, `ClientLauncher`.
7. **Executables**: `desktop` (DesktopLauncher, Steam, CrashSender), `server` (ServerLauncher, ServerControl, commands), `tools` (sprite packer, icon and script generators).
8. **Tests**: port the JUnit tests of `tests/` (ApplicationTests, PatchTests, etc.) to `cargo test`.
9. **(Later)** android and ios, via `ndk` / `android-activity` and an iOS backend.

## Known limits (accepted)
- JS mods under Rhino can reach the whole JVM (`Packages.*`, `extend` of any class). Under QuickJS, only the exposed API and the exposed traits are reachable.
- `tools/` uses javaparser to analyse Java itself. In Rust these tools analyse Rust code with `syn`: this is an adaptation, not a direct translation.
- Differential tests need the Java Gradle build to work (dependencies downloaded or cached).

## Status and resuming
Detailed progress, the roadmap and the procedure for resuming work are in `CLAUDE.md` (this folder; sections "Resuming the work" and "Progress log").

## Verification
- `cargo build --workspace` and `cargo clippy` pass, `cargo test --workspace` is green, and the function equivalent to the Java `ApplicationTests` passes.
- `python tools/port-status.py` shows 100 % of the `.java` files (except android/ios) ported, without `todo!()`.
- **Differential tests against the Java** (the Java stays buildable through Gradle):
  - load every `.msav` and `.msch` of the assets with both versions, do a round trip, and check that the written bytes are identical;
  - simulate N ticks of a map deterministically (same `Rand` seed) and compare the world-state hash between Java and Rust;
  - re-encode the `Call` network packets and compare the bytes;
  - run reference mlog programs in both versions and compare the outputs.
- Real interop: the Rust server (`cargo run -p mindustry-server`) accepts a Java 160.8 client, and the Rust client joins a Java server.
- Desktop: `cargo run -p mindustry-desktop` starts the game, with menus, campaign, editor, loading a save and an example JS mod.
