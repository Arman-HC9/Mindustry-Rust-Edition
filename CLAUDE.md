# Mindustry Rust Edition: Rust port of Mindustry 160.8 + Arc 160.8

## Goal
Rewrite **100 % of the Java code** of `Arc-160.8/` and `Mindustry-160.8/` in Rust, in this Cargo workspace (`mindustry-rs/`).
**Never modify** anything that is not Java code (assets, gradle, native C/C++, fastlane…), nor the `.java` files themselves:
they are the reference. The Rust binaries read their data from this repository (`assets/`, `resources/`).
The full plan is in `PORTING.md` (this folder): decisions, conventions, phases, verification.

Fixed decisions: desktop (SDL) and server (headless) targets; android/ios deferred · JSON/HJSON mods kept, JS mods through
rquickjs, JAR mods unsupported · **full binary compatibility** with Java (.msav, .msch, network, settings).

## Layout
This folder is the Cargo workspace. The game data is **inside this repository**: `assets/` (= `core/assets` of Mindustry plus Arc's `vfxshaders`), `assets-raw/`,
`annotations/` (class ids and revisions for the entity generator), `resources/` (generated atlas, locales, version), `arc/ext-filedialogs/csrc`,
`mindustry/tests/resources`. The original Java sources (upstream tag `v160.8` of Arc and Mindustry) are only needed by the porting tools and
oracles: they are expected **next to this folder** (the parent directory is the "project root"): `../Arc-160.8/` and `../Mindustry-160.8/`. The tools (`tools/*.py`, `tools/oracle.sh`, `tools/java-gen.sh`) resolve them from there.
The Java reference is never modified; it also feeds the differential tests ("oracles").

## Git
- This folder is its own git repository (`main` branch; the history was reset when the project was prepared for publication, so the old
  `java-reference` / `phase-N` tags no longer exist). The Java sources next to it are **not** part of the repository.
- The Java reference must stay untouched: keep a pristine checkout of the upstream tags `v160.8` of Arc and Mindustry and, if in doubt, compare
  with `diff -r`. Never edit anything under `Arc-160.8/` or `Mindustry-160.8/`.
- The remote is `origin` = `github.com/Arman-HC9/Mindustry-Rust-Edition`. Push (`git push`) after each commit so GitHub stays in sync.
- One commit per ported sub-module (`arc-core: struct`). Every commit builds and its tests pass.
- Commit messages end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Tools (from `mindustry-rs/`)
- `python3 tools/port-status.py`: coverage per crate (target: 100 % outside the deferred crates).
- `python3 tools/port-status.py --missing [prefix]`: remaining files. `--map X.java` gives the expected `.rs` path.
- `python3 tools/gen-mods.py`: regenerates the `mod.rs` files and the `@generated-mods` zone of `lib.rs`. **Run it after every file added.**
- `cargo build --workspace && cargo test --workspace && cargo clippy --workspace`
- `tools/oracle.sh <Name>`: compiles Arc's Java (javac, in `target/oracle`) then `oracle/java/<Name>.java`, and writes
  `oracle/golden/<Name>.txt`. The matching Rust test (`arc/arc-core/tests/oracle_*.rs`) redoes the same computation and compares
  line by line (`include_str!`). Any ported numeric logic or iteration-order logic must be covered by an oracle.

## Porting rules
- 1 `.java` file = 1 `.rs` file, at the path given by `port-status.py --map`. The first package segment (`arc`/`mindustry`) is dropped and names become snake_case. A name that is a Rust keyword gets a `_` suffix (`struct_`, `type_`, `mod_`, `async_`). A file with the same name as a neighbouring package gets the `_class` suffix (`graphics_class.rs`).
- Mandatory first line: `// port of: <java path from the project root>`. A file is "finished" only without `todo!()` or `unimplemented!()`.
- Port **everything**: methods, constants, useful doc comments. Do not "simplify" anything that changes behaviour, iteration order or binary formats.
- Infrastructure code with no Java equivalent goes in `arc-core/src/rt/` (`Global<T>`, `rt::java` for Java semantics).
- Java semantics to respect (see `rt/java.rs`): `wrapping_*` for int/long arithmetic, `ushr` for `>>>`, masked shifts, `string_hash` for `String.hashCode`, modified UTF-8 for `writeUTF`, **`rt::fdlibm`** (never `libm::` directly, except exact `ceil`/`copysign`/`scalbn`) for `java.lang.Math`/`StrictMath`: an fdlibm 5.3 port verified bit for bit against `StrictMath` (the `libm` crate differs on sin/cos/atan2/log/cbrt/hypot/sinh…). HotSpot x86 computes `Math.sin/cos/log/exp/pow` with intrinsics (±1 ulp): we follow `StrictMath`, the only deterministic definition.
- `arc.func` lambdas: `Rc<dyn Fn…>` (aliases in `arc_core::func`). Mutable statics: `Global<T>`.
- `arc.struct` collections ported identically (same hashing and order); no `std::HashMap` in their place.
- Inheritance: a base struct + a behaviour trait with default methods. Entities: shared `Rc`, no cyclic `Rc`.
- Java overloads: one suffixed name per method (`set_xy`, `random_int_range`, `get_or`), the Java signature in a doc comment.
- Statics: `Global<T>` (`Time::get()`, `Core::graphics()`). **Never keep the `&mut` of a `get()` across a callback**: take it again afterwards. Mathf/Angles temporaries are `thread_local`.
- Nullable Java → `Option`. Exceptions → `panic!("ArcRuntimeException: …")` (or `Result` at I/O/network boundaries).
- A file ported partially because its dependencies do not exist yet: a `PORT-INCOMPLETE: <what is missing>` comment at the top.
  `port-status.py` counts it as unfinished; come back to it once the dependency is ported (`grep -rn PORT-INCOMPLETE`).
- Hash collections (`rt/hash_table.rs`) keep Fibonacci hashing, linear probing, backward-shift deletion, `tableSize` and the `ensureCapacity` of the Java; key 0 of the primitive maps lives outside the table (`extra`) and is iterated first.
- `float_to_string`/`double_to_string` (rt/java.rs) reproduce the JDK 19+ `Float.toString` (verified by oracle).
- Fidelity clippy lints are allowed in `Cargo.toml` (approx_constant, eq_op…): do not "fix" those idioms.

## Resuming the work (read first, for any new agent or contributor)
1. Read this file entirely, then `PORTING.md` (detailed conventions). The "Progress log" section below is the logbook: its end
   describes the current step.
2. Check that `git status` is clean and check that everything is green:
   `cargo build --workspace && cargo test --workspace && cargo clippy --workspace --tests`.
   The first build is long (several minutes); `target/javagen` is recreated with `tools/java-gen.sh` (needed by the
   oracles that load Mindustry's Java classes).
3. See what is left: `python3 tools/port-status.py`, then `python3 tools/port-status.py --missing Mindustry-160.8/core`
   and `grep -rln PORT-INCOMPLETE mindustry/core/src` (files started and to be completed).
4. **Current step**: the mod system (see the end of the log), then the remaining client pieces. Planned order afterwards:
   `ContentParser` (needs reflective field descriptors for all content classes) → `Scripts` (rquickjs) → `DataPatcher` & co →
   `ConsoleFragment`, `MobileInput`, `MapObjectivesDialog`/Canvas, `editor/data/*` → audio mixer backend → crate `tools` → remaining JUnit tests → Steam.
5. Working method that has proved itself: read the `.java`, port file by file at the path of
   `port-status.py --map`, `python3 tools/gen-mods.py`, compile, write an **oracle** for any numeric logic
   or format (`oracle/java/XOracle.java` + `tools/oracle.sh XOracle` → golden, Rust test
   `mindustry/core/tests/oracle_x.rs` comparing line by line), then clippy and one commit per sub-module.
   Content lists and block classes are generated with `tools/content2rs2.py` and `tools/block2rs.py`
   (review the output; never re-run `block2rs --write` on a hand-edited file, use `tools/add-field.py`).
   Throwaway scripts of a session are not kept: any useful tool goes in `tools/`.
6. Working conventions: keep status notes short; update this file at the end of a session and commit; do not run `cargo fmt` on
   the whole workspace (it rewrites generated and hand-aligned code); never run a plain `cargo clean` (it deletes `target/javagen`,
   use `cargo clean --profile dev`); the shell used so far is zsh (use `bash -c` for loops, quote globs such as `--include='*.rs'`).
   **Before each commit**: clippy, `python3 tools/test-par.py` (all the tests, in parallel), `cargo build -p mindustry-desktop && tools/smoke.sh <outdir>`.
   A run of the desktop game must never touch the data of the player: give it `MINDUSTRY_DATA_DIR=<scratch>/Mindustry` (the scripts of `tools/` do).
7. **Scripted gameplay tests** (no Java equivalent; the screen may be off, so use these): `ARC_NO_VSYNC=1 ARC_FPS_CAP=60` (no waiting for the display),
   `ARC_INPUT_SCRIPT=<file>` (lines `<frame> move x y`, `down|up left|right x y`, `key down|up <char|shift|ctrl|esc|enter|space>`; window coordinates from the top),
   `ARC_INPUT_START=<file>` (the script frames count from the game start), `MINDUSTRY_TEST_SKIPLAND=1`, `MINDUSTRY_SHOT_FRAME=<n>` (relative to the game start when
   `ARC_INPUT_START` is set), `MINDUSTRY_TEST_PROBE=<block|->` (player/unit/bullet probe log), `MINDUSTRY_TEST_ORE=1`, `MINDUSTRY_TEST_WAVE=<n>`, `MINDUSTRY_TEST_DUMPUI=x,y`,
   `MINDUSTRY_TRACE_FX=1`, `MINDUSTRY_TRACE_INPUT=1`; `play:<map>` runs as a playtest (no save slot is created). Example:
   `ARC_FPS_CAP=60 ARC_NO_VSYNC=1 ARC_INPUT_START=/tmp/go ARC_INPUT_SCRIPT=s.txt MINDUSTRY_TEST_SKIPLAND=1 MINDUSTRY_NO_DIALOG=1 MINDUSTRY_TEST_SHOW=play:Fortress MINDUSTRY_SCREENSHOT=/tmp/x.png cargo run -q --bin mindustry-desktop`.
8. Known pitfalls: **`Events::fire(&Trigger::x)` fires by type, not by enum constant: always `Events::fire_enum(Trigger::x)`** (`Events::run(Trigger::x, ..)` only hears the latter);
   a method of a `#[component]` written **outside** `impl XComp { .. }` compiles as a free function and the generated entity never calls it (that is how bullets were invisible); `Global<T>` statics belong to the first thread that touches them (one `#[test]` per test binary); big
   generated functions overflow the stack (split them by region); an oracle name already taken overwrites another golden;
   Rust 2024 temporaries of an `if let x.borrow().clone() {` live until the end of the block (double borrow): bind first.

## Progress log
Update this section at the end of every session.
- Phase 1 (foundations): done. Workspace, `port-status.py`, `gen-mods.py`, `rt::global`, `rt::java`, `arc.func` (27/27).
- Phase 2 (arc-core without rendering): in progress.
  - Done (oracle OK): complete `arc.struct`; complete `arc.math` (geom, splines, Intersector, triangulators, quadtrees);
    `arc.util`: io (Reads/Writes, ByteBuffer*, PropertiesUtils, CRC…), noise (Simplex, Noise, Ridged, Voronoi), Log, ColorCodes,
    OS, Pack, Align, Interval, Timekeeper, Ratekeeper, TaskQueue, Bench, TextFormatter, Strings, Structs, Select, pooling.
  - `rt/` infrastructure: nio (ByteBuffer), jio (DataInput/Output, modified UTF-8), zip (Deflater/Inflater, interop tested: the
    compressed bytes are not identical to Java, which uses the system zlib), fdlibm (bit-exact StrictMath), jrandom
    (java.util.Random), locale + message_format (MessageFormat/NumberFormat per locale), system (`-D` properties, env),
    `java_enum!` macro (Java constant names kept), `thread_temp!`.
  - `util.serialization` complete (oracles JsonOracle, JvalOracle, UBJsonOracle, JsonSerOracle): JsonValue (`Rc<RefCell>` handle,
    parent/prev as `Weak`), JsonReader (Ragel machine), JsonWriter, UBJson*, Jval (Hjson), Base64Coder, Json.
  - **Reflection: `rt::reflect`**. `Class` (one `static` per Java class: binary name, superclass, interfaces, `fields: &[Field]`
    in declaration order with modifiers/generic_args, `new_instance`, `enum_names`), `Value` (boxed Java value: primitives, `Str`,
    `Enum(class, ordinal)`, `Obj(Rc<RefCell<dyn Reflect>>)`), trait `Reflect` (get_class, get_field/set_field by name, java_equals,
    java_hash_code, java_to_string, as_json_serializable). Generic collections are `DynList`/`DynMap` (Java hash iteration order
    reproduced; build only through `new`/`new_value`/`with_items`). `Class::register` feeds `Class::for_name`. Static fields
    (`Field.static_access`) and declared methods (`Class.methods`, `invoke`); `util/reflect.rs` complete.
  - Json: methods overridden by anonymous Java subclasses (writeValue, readValue, newInstance, resolveClass, convertToString,
    ignoreUnknownField) go through the `JsonHooks` trait (defaults = `*_base`, the Java `super`).
  - Rest of `arc.util` (Timer, Threads, I18NBundle, Http, CommandHandler, Buffers, viewport…, oracles Viewport/Command/I18N); `arc.files`
    (Fi, ZipFi), Settings (identical binary format, oracle), Events, Application, `assets` (AssetManager…), `mock`; graphics: GL layer (traits
    `GL20`/`GL30` with no-op default bodies, `Gl` facade with cache, `MockGL20`), Pixmap/Pixmaps/PixmapIO (oracles), Texture, Shader,
    TextureRegion, `rt::nio_typed` (FloatBuffer…). `rt`: concurrent, zip_file, jfile, charset, jhash_map (java.util.HashMap).
  - `Core.app` is a main-thread `Global`; its thread-safe side (`Application::poster`, `Core::app_post`, `Core::app_type`) serves the threads
    (Timer, Threads, HTTP). `rt::throwable::try_catch` = a silent Java try/catch. `rt::main_post::post(f)` = `Core.app.post` of a non-Send closure
    from the main thread (the closure stays in a thread-local registry, only its id goes through the application's thread-safe queue).
  - `arc.input`: KeyCode, InputProcessor (`Rc<RefCell<dyn>>`), InputMultiplexer, InputEventQueue, Input (`&self` trait + `InputBase`), KeyBind
    (thread_local), GestureDetector, MockInput, `Core.input`.
  - `arc.graphics` rendering (oracles Draw/Font/Atlas): Mesh + GPU buffers, Batch (trait with `&self` methods + `BatchBase` with interior
    mutability: `Core.batch` is reentrant during the flush of sorted requests), SpriteBatch, Draw/Fill/Lines (thread_local statics, suffixed
    overloads), TextureAtlas (interior mutability, `Core.atlas` = `Rc<TextureAtlas>` shared with the asset), NinePatch, FrameBuffers,
    ScreenQuad, ScissorStack, HdpiUtils, ScreenUtils, Font/FontData/GlyphLayout/FontCache. Text = `&[u16]` (UTF-16, Java indices) + `&str`
    wrappers. Shared `Glyph` = `Rc<RefCell<Glyph>>`; `Font` = `Rc<Font>`; FontData subclasses (FreeType) through `FontDataHooks`.
    Also PixmapPacker (oracle), SpriteCache/CacheBatch, Animation, Bloom, Cubemap/TextureArray, cursors, `arc.audio` (a `Soloud` facade over a
    pluggable `SoloudBackend`: Arc's SoLoud natives are JNI with no source, the real mixer will go in backend-sdl; without a backend `Audio`
    disables itself), the 9 default asset loaders, `Core.bundle`/`Core.assets`, `unsafe/`, Arc's JUnit tests.
  - `arc.scene` (oracles Style/Scene/Table): **design**: shared `Rc<dyn Element>` elements with `&self` methods (`Cell`/`RefCell` fields),
    created by `new_element` (weak self-reference, weak parent). Java inheritance = a struct embedding its superclass (`Table { widget:
    WidgetGroup }`) + a **per-class virtual table** `ElementVt` (function pointers `fn(&dyn Element, …)`), `const VT = ElementVt { draw:
    Self::draw, ..Parent::VT }`; `super.m()` = direct call `Parent::m(this)`; a class finds its data through `this.find_class::<T>()`. Java
    `Element` methods live in the `ElementExt` trait. `impl_element!(Type, parent_field, VT)`. Listeners: `InputListener` trait, `ClickListenerT` +
    `click_listener_input!`. Actions: `Rc<dyn Action>`. `InputEvent`/`FocusEvent` are **pooled** like Java (fields not reset, observable).
    Widgets are built in two steps (`new_part()` creates the fields without virtual calls, `init(this, …)` = the constructor body once the `Rc`
    exists; a subclass calls its parent's `init`). Protected methods overridden by subclasses = **secondary class tables** in the class data
    (`TableHooks`, `TextFieldVt`, `DialogVt`…). TextField text is UTF-16 (`Vec<u16>`). `Tooltips` = a thread_local singleton.
- **Phase 2 validated **: arc-core 401/401, no PORT-INCOMPLETE.
- Phase 3 (rest): `backend-headless` done (`HeadlessApplication::start*(factory, …)` starts the "HeadlessApplication" thread; `Global` statics
  belong to the first thread that touches them, so **one application per process**, one test per binary). `backend-sdl` done (`arc-backend-sdl`):
  `jni/sdl.rs` = the bodies of the JNI natives as `sdl2-sys` FFI; `jni/sdlgl.rs` is **generated** by `tools/gen-sdlgl.py` from SDLGL.java
  (entry points loaded with `SDL_GL_GetProcAddress`); `SdlGL20`/`SdlGL30` generated by `tools/gen-sdl-gl-impl.py`. `SdlApplication::run(listener,
  config)` blocks like the Java constructor. Examples `cargo run -p arc-backend-sdl --example sdl_smoke|sdl_render` (real window, GL 4.6).
  Still missing for desktop: an audio SoLoud backend (`SoloudBackend`), otherwise audio disables itself.
  Extensions: `ext-arcnet` (level-triggered `Selector` on `polling`, `Connection` shared as `Arc`, dual-stack `[::]` listening, loopback test),
  `ext-freetype` (system libfreetype; 10 accented glyphs differ by 1 px from Arc's bundled 2.14.3, excluded from the oracle), `ext-flabel`,
  `ext-fx` (shaders read from `extensions/fx/assets`, registered as a classpath root by the launchers; the FxProcessor priority sort has a
  constant key in Java (bug): insertion order kept), `ext-profiling`, `ext-packer` (**PackerOracle**: `.aatls` atlases byte-identical, pages
  pixel-identical; folder order follows `listFiles()`), `ext-recorder`, `ext-filedialogs`, `ext-discord`, `ext-g3d` (**G3DOracle**), `ext-tiled`
  (**TiledOracle**). `tools/method-audit.py` lists public/protected Java methods with no matching Rust fn. `tools/java2rs.py` = a rough
  Java→Rust converter for numeric code (review its output). `rt::jregex` (Pattern/Matcher on the `regex` crate with Java semantics), `rt::date`.
  Mind the oracle names: an existing name overwrites another test's golden (PackerOracle = arc-core's PixmapPacker; the extension packer's is
  TexturePackerOracle).
- **Phases 3 and 4 validated**: all of Arc ported outside the deferred targets (android, robovm, sdl3).
- **Phase 5 validated**: `mindustry/macros` = generator infrastructure + processors independent of core. **Reference**:
  `tools/java-gen.sh` runs the real Java processors and writes `target/javagen/gen` (291 `mindustry.gen.*` files). Generator:
  `base_processor::run(root, src, out)` analyses the core Rust sources with `syn`, writes formatted modules (prettyplease) + `mod.rs`; included
  as `mindustry::gen_`. `StructProcess` (**StructOracle**, 628 identical lines), `AssetsProcess` (**AssetsGen**). `@Struct`s of core are written
  as `#[cfg(any())] #[struct_]` structs.
- Phase 6 (`mindustry/core`, crate `mindustry-core`, lib `mindustry`): conventions in `PORTING.md`. Summary of what is done:
  - **Foundations**: Pal, Layer, world/meta (Stat…), ctype (**Content = class tables like arc.scene**: `ContentT`/`ContentVt`/`ContentExt`,
    `impl_content!(T, parent, VT[, unlockable])`, construction `new_part` + `init(this)` after `leak`), ContentLoader, Vars, Item/Liquid/Team…,
    EventType, Attribute, Effect, Drawf, Fx (**FxOracle**), `java_statics!`/`content_statics!` macros, translators `tools/j2r/` (drawing code) and
    `tools/content2rs.py`. Classes of Mindustry's Java are compiled by `tools/java-gen.sh` into `target/javagen/core` and added to the oracle
    classpath. Missing dependencies are omitted and listed at the top of the file (`PORT-INCOMPLETE`), never faked.
    The oracles run the JVM with `-XX:-UseLibmIntrinsic` (Math.pow/sin… = StrictMath like the port).
  - **Entities** (EntityProcess, `macros/src/annotations/entity/entity_process.rs`): a component is `#[component] struct XComp { fields }` +
    `impl XComp { pub fn m<E: Xc + ?Sized>(this: &E, …) }` (real generic functions); the generator writes the `Xc` traits (accessors `x()`/`set_x()`),
    the entity structs calling the components in Java order, `Groups`, `EntityMapping` (ids from `classids.properties`), pools. `#[component]` must be
    the **last** attribute. Attributes (crate `mindustry-attrs`): `#[implements(..)]`, `#[entity_def(Xc; pooled = true)]`, `#[replace]`,
    `#[method_priority(n)]`, `#[iface(Trait)]`, `#[abstract_]`, `#[internal_impl]`, fields `#[init(expr)]`/`#[transient]`/`#[getter(name)]`/
    `#[java_name("controller")]`/`#[no_sync]`/`#[no_serialize]`/`#[sync_clamped]`. **EntityIO** in the generator (`entity/entity_io.rs`: revisions read from
    `annotations/src/main/resources/revisions/<name>` and compared with the Rust fields — a mismatch is a generation error, Java would create a
    revision; `read`/`write` per revision, `readSync`/`writeSync`, `interpolate`, `snapSync`…), **EntityIOOracle** identical. **Legacy entity
    definitions** (`@EntityDef(legacy=true)`) are generated as standalone defs `<Base>Legacy<Name>` (class ids by naming, IO from `revisions/<naming>`),
    which lets old saves (e.g. `114.msav`) load.
  - **Building** = one struct `Building` + a `BuildingVt` table (generator `gen_entity_open`), one struct per subclass embedding its parent, `const VT:
    BuildingVt` with `..Parent::VT`, `impl_building!`; superclass called as `(Building::VT.m)(this, …)`; Java interfaces = traits + an `as_xxx` entry of
    `EntityComp`; methods overridden by building subclasses = secondary tables (`pvt`, `rvt`, `tvt`, `btvt`, `gcvt`, `cvt`, `lvt`) set by the subclass
    constructor. Config = `Block.configurations` (`ConfigKind` ↔ `JObj`). **`ItemModule` is a shared handle** (`Rc`).
  - **Blocks**: all classes (distribution, liquid, power, production, defense incl. turrets, payloads, units, sandbox, storage, logic, campaign, environment),
    `Blocks.load()` complete (**BlocksOracle**: 280 blocks + 90 bullets, 63057 identical lines), `UnitTypes.load()` complete (**UnitTypesOracle**), Bullets,
    Weapons, Abilities, DrawPart/DrawBlock (36 drawers), Weather, Planets/SectorPresets/tech trees (**CampaignOracle**), ConstructBlock + `Build`.
    Block stats (`setStats`/`setBars`, complete `StatValues`) are computed on demand (test `stats_smoke.rs`).
  - **Simulation**: UnitComp/StatusComp/WeaponsComp/BuilderComp/MinerComp…, `Damage` complete (**DamageOracle**), Fires/Puddles/Lightning, BulletType complete
    (`BulletTypeVt`, **BulletOracle/BulletTypesOracle**), Weapon (`WeaponVt`, **WeaponOracle**), AI (`ai/types/*`, Pathfinder **PathfinderOracle**,
    ControlPathfinder (HPA*), BlockIndexer, WaveSpawner, RTS/BaseBuilder/Cargo AIs), `Teams`, `FogControl`, `async_` (AsyncCore/Physics/Avoidance on the
    main thread), `Logic`, `World`, SpawnGroup, MapObjectives (13 objectives, 8 markers as `#[derive(Reflect)]` structs), `SectorInfo`, `Universe`
    (campaign turns), `SectorDamage`.
  - **IO/net**: TypeIO complete, SaveIO/SaveVersion/MapIO (test `save_io.rs` loads/rewrites real `.msav`s, all 68 maps with `SAVE_ALL=1`; **deliberate
    deviation**: each chunk is read whole and the reader gets a bounded view), Schematics (instance, `.msch`), **RemoteProcess/CallGenerator** in the generator
    (`macros/src/annotations/remote/*`, order of the 166 packets in `packet_order.txt`, `#[remote(targets = .., variants = .., called = .., forward,
    unreliable, priority = .., packet = "XxxCallPacket")]`, parameter types accepted: see `serializer_resolver::locate`), `net/*`, **ArcNetProvider**
    (frame `[id][len u16][compression][data]`, LZ4 via `lz4_flex`), NetServer, NetClient. **Pitfall**: `SaveIO.load` and `Logic.reset` replace
    `Vars.state` with a new object: never keep the `&'static mut GameState` of `Vars::state()` across a call that may load/reset.
  - **Logic**: GlobalVars, LAssembler, LParser, LStatement (`stmt_io!`), LExecutor with every instruction, LogicBlock family (LogicDisplay, MemoryBlock,
    MessageBlock, SwitchBlock), `logic_fx`, the editor UI (LCanvas, statements `build_ui`, LogicDialog); **LogicScriptOracle** identical.
  - **Dedicated server runnable** (crate `mindustry/server`: `ServerLauncher`, `ServerControl`): `cargo run -p mindustry-server` (stdin = console:
    `host Fortress`, `runwave`, `status`, `exit`; commands `mods`, `mod`, `js`…). Files that Gradle generates in `core/assets` (`version.properties`,
    `locales`, `basepartnames`) are produced by `tools/gen-resources.py` into `resources/`; the launchers register `assets/` and
    `resources/` as classpath roots (`MINDUSTRY_ASSETS`/`MINDUSTRY_RESOURCES` override). Test `server_connect.rs`: starts the binary, hosts a map,
    connects with a minimal arcnet client and receives the world stream.
  - **Rendering**: `FloorRenderer`, `BlockRenderer`, `Renderer.draw` with its layers, `Floor`/`Block`/`Building` drawing, `UnitType`/`Weapon` drawing, all
    `BulletType.draw*`, effects (`entities/effect/*`, all 267 `Fx` effects), weather, planets (g3d, `PlanetRenderer`), `EnvRenderers`, shaders
    (`graphics/shaders.rs`), `LoadRenderer` (below). **Sprite atlas**: it is not in `core/assets` (Gradle `pack` generates it). `tools/java-sprites.sh
    [--install]` replays the Java pipeline (ImagePacker + antialias + TexturePacker) in `target/spritegen/work` and copies the atlas to `resources/sprites`
    (git-ignored): the reference and a transitional solution until `mindustry/tools` is ported. **Rendering pitfall**: `Draw.scl = 1 / atlas.find("scale_marker").width`
    must be set **before** `content.load()`.
  - **Client**: **the desktop client starts, loads, shows the main menu and plays a map** (`cargo run -p mindustry-desktop --bin mindustry-desktop`, from
    `mindustry/desktop`). `ClientLauncher`, `UI`, fragments (Menu, Hud, Placement, Chat, PlayerList, Minimap, Hints, BlockInventory, BlockConfig…),
    ~35 dialogs (campaign: Planet, Research, Launch loadout…; Schematics, Join, Database, ContentInfo, Settings…), `InputHandler` (instance) +
    `DesktopInput`, the map editor (openable from the menu), `ui/builder` (UI DSL), `SoundControl`. The Rust client joins a Rust server.
    Test hooks (no Java equivalent): `MINDUSTRY_NO_DIALOG=1` (no SDL "oh no" box: always set it for automatic runs), `MINDUSTRY_SCREENSHOT=<png>`
    (writes a frame at frame 300 then exits), `MINDUSTRY_LOAD_SHOT=<png>` (writes the loading screen), `MINDUSTRY_TEST_SHOW=custom|database|planet|research|
    groundzero|editor|editormaps|logic|menubuilder|info:<block>|join:<ip:port>|play:<map>|preset:<name>`, `MINDUSTRY_TEST_HOVER=1`, `MINDUSTRY_TEST_SCHEM=1`.
    Example: `MINDUSTRY_NO_DIALOG=1 MINDUSTRY_TEST_SHOW=play:Fortress MINDUSTRY_SCREENSHOT=/tmp/x.png cargo run -q --bin mindustry-desktop`.
  - **Tests ported** (`mindustry/tests`): ApplicationTests (~55 sub-tests), LogicTests, PowerTests, ConsumeGeneratorTests, DirectConsumerTests;
    `launch_application(true)` (in `mindustry/tests/src/lib.rs`) sets up MockFiles/MockApplication/MockAudio, classpath roots, `Vars::init()`, content,
    Logic, NetServer. One binary per Java test class and one `#[test]` calling all sub-tests. Java's test World overrides `getDarkness`→0: the Rust tests call
    `no_darkness()`. Sector validity runs 5 sectors by default (`ALL_SECTORS=1` for all). Map `genfilters` tag JSON is parsed/applied at map load
    (`filter_json_fields!`, `JsonIO::{read,write}_filters`; oracles FilterJson/LegacyEntity/SectorCores).
  - **Mods (stage A)**: `mod_/mods.rs` — `ModMeta`, `LoadedMod` (`Rc`), dependency resolution (`ModResolutionContext`), states, ordering, `get_mod_strings`,
    `get_incompatibility`, `build_files`, `load_content`; `Vars::mods()`; `ModContentInfo.mod_` and `ContentLoader.current_mod` are `Rc<LoadedMod>`.
    Wired into ClientLauncher/ServerLauncher/NetServer/NetClient/ServerControl. Test `mods_smoke.rs` (fake folder mods). **Still to do for mods**:
    `ContentParser` (stub that returns an error: needs reflective field descriptors for all content classes + `ClassMap`), `Scripts` (rquickjs; stub),
    `DataPatcher/DataAudioLoader/DataBundleLoader/DataImagePacker`, `Mods.loadAsync` (sprite repacking), `ModsDialog/ModBrowserDialog`. JAR mods are
    unsupported by decision.
  - **`graphics/LoadRenderer`**: the original animated loading screen (bloom `FxProcessor`, stencil panes, wireframe planet).
- **Mods (stage B, done)**: `ContentParser` through generated field tables (`tools/gen-fields.py` → `mod_/class_tables.rs`, `parse_fields.rs`: `FieldTable`/`JsonSlot`/`FromJson`
  replace Java reflection), QuickJS scripts (`mod_/scripts.rs`, rquickjs), the audio mixer (SDL + symphonia, `SoloudBackend`), `ConsoleFragment`, the data
  loaders (`DataAudioLoader`, `DataBundleLoader`, `DataAssetCache`), `ModsDialog` (import from files/GitHub, updates, content viewer), `ModBrowserDialog`
  (online list from `Vars::modJsonURLs`), `BeControl`. The repo is self-contained: `assets/`, `assets-raw/`, `resources/` are tracked, a clean clone builds
  (`cargo build -p mindustry-desktop -p mindustry-server`).
- **Misc client/gameplay (done)**: CanvasBlock + `CanvasEditDialog`, TileableLogicDisplay, colored blocks/overlays (`build_editor_config` hook), MessageBlock UI,
  turret ammo consumers, TargetDummy, UnitAssembler display, cautious load + missing-assets dialog, mod maps, ambient/destroy sounds, bullets as
  `Senseable/Settable` (`BulletComp::sense/set_prop`, called directly from `l_executor.rs`), player name/ping drawing.
- **Map objectives UI (done)**: `editor/map_objectives_dialog.rs` + `map_objectives_canvas.rs`. Java registers `FieldInterpreter`s per `Class`/annotation: the port
  dispatches on the reflected `Class` of the value and reads the annotations from the `annos_for(field name)` table (Rust fields have no annotations); arrays are
  `DynList`s. Test hooks: `MINDUSTRY_TEST_SHOW=objectives` and `objedit` (+ `MINDUSTRY_TEST_OBJ=quad|text|timer`).
- **Data patches (done, with limits)**: `mod_/data_patcher.rs` applies content assets (parsed by a dedicated `ContentParser`) and patches `type.name.field` for the fields
  that the generated `FieldTable`s can read back as JSON (primitives/Strings), and undoes them (`unapply`); nested objects, `+` arrays, maps and `consumes` are reported
  as patch warnings (Java reaches them by reflection). `DataImagePacker` packs synchronously; `DataManager::regenerate_content_sprites` lacks `createIcons`
  (needs the sprite generation of `mindustry.tools`). The map assets dialog is `editor/data/*` (patches, content, bundles, images, audio views); test hook
  `MINDUSTRY_TEST_SHOW=assets` (+ `MINDUSTRY_TEST_ASSETS=content`). Test `data_patcher.rs`.
- **Coverage**: 1259/1415 files (89.0 %); Arc 100 % (outside deferred targets). Still missing: `MapObjectivesDialog` is done; remaining: `MobileInput`, crate `tools` (0/8), the remaining JUnit tests, Steam, and ~150 files whose `PORT-INCOMPLETE` header is stale or waits for
  those subsystems (`python3 tools/method-audit.py <java dir>` gives the real missing methods).
- **Gameplay audit with scripted input (done, ongoing)**: real bugs found and fixed by driving the game with `ARC_INPUT_SCRIPT`: `Events::fire_enum` for `Trigger`s (core landing animation, every Trigger listener),
  `BulletComp.draw` written outside its `impl` (bullets were invisible), research/planet-map buttons and key bindings of `DesktopInput`, objective markers drawn (world/minimap/lights, texture lookups),
  content icons in text (`:ore-copper:`: the UI atlas page is added as an extra font page instead of `mergeFontAtlas`), `PlacementFragment` hover info accumulating in the outer table,
  key names via `KeyCode.getName`, weapon `activeSound` and weather sound loops. Verified end to end in the campaign: research a block, build it, tutorial objectives advance.
  New test hooks (see "Scripted gameplay tests"): `MINDUSTRY_TEST_DEMO/LAUNCH/KILL/GIVE/MARKERS/WAVE/ORE`.
  Also ported since: payload commands of `CommandAI` (unload/load units/load blocks/enter/loop payload), `AIController.unloadPayloads`, payload units in team stats,
  `CoreBuild.commandPos` for wave spawns, power-generator explosions breaking boulders, console check of achievements. Coverage 1265/1415 (89.4 %).
  Remaining real gaps: `MobileInput`, Steam, crate `tools`, nested patches of `DataPatcher` (needs reflection over weapons/abilities/consumes; see `PatcherTests`),
  fog of war (Erekir), `PrebuildAI` (non-functional in Java too).

- **Crate `mindustry/tools` (done, 5/8 files + extras)**: `ImagePacker`, `Generators` (all sprite generation; `mindustry-tools pack [out dir]` = the Gradle `pack` task: output **pixel-identical** to the Java
  pipeline except the random scorch sprites), `ImageTileGenerator`, `IconConverter`, `HeadlessSetup`, `MapFixer`; diagnostics without Java equivalent: `load-save`, `dump-save`.
  Missing there: `SchemaGenerator`, `ScriptMainGenerator` (reflection/JavaParser based). `createIcons` family ported (`ContentVt.create_icons`) and `Mods.loadAsync` repacks the sprites of the mods (two-phase flush instead of the Java shadow atlas).
- **Saves vs the Java game**: `tools/save-compare.sh <Mindustry.jar> <saves>` loads the same `.msav` with the real game (`oracle/savecheck/SaveDump.java`) and with the port and diffs tiles/buildings/units/
  every region of the format as re-written (the only differences left: world-processor code compression, units killed by the unit cap at load). Bug found that way: `Rules.sector`/`Rules.planet` were not
  serialized (sector saves were not recognized as sectors by the load dialog / planet map; now Java reads the Rust-written ones). A user data export can be used as a test corpus (`XDG_DATA_HOME=<dir>` moves the data folder;
  test hooks `MINDUSTRY_TEST_SHOW=slot:<name>|sector:<planet>-<id>|loaddialog`). Other fixes: a Discord RPC error crashed the game (Java ignores it), crash reports now contain the panic location and backtrace.
- First binary release: https://github.com/Arman-HC9/Mindustry-Rust-Edition/releases (single executable, `--features embed-assets`).
- **In-game simulation of saves**: `mindustry-tools run-save <file.msav> [ticks]` loads a save headless and runs `Logic.update` (set `XDG_DATA_HOME` to a scratch folder; a copy of the
  player's `settings.bin` in `<dir>/Mindustry/` gives the campaign progression). Run it over a folder of real saves after simulation changes: it found crashes that no test saw
  (double borrows of component accessors: the generated `RefMut` accessors such as `unit.stack()` or `state.wind_vector()` must not stay borrowed inside an argument list or a tuple).
- **Data folder (deviation asked by the project owner)**: the desktop game keeps its saves and settings in `mindustry-rust-saves`, next to the executable
  (`DesktopLauncher::choose_data_directory`, `OS::set_app_data_directory`); the user's folder of the original game is only the fallback. Zip exports of the Java game are
  imported from the settings.
- **Screens compared with the original game**: `mindustry/core/src/ui_tour.rs` and `oracle/uicheck/UiTour.java` run the same list of steps (open a dialog, click, place a block,
  show its panel…) in both games, offscreen and with the same clock, and write every element of the scene (`arc_core::rt::scene_dump`); `tools/ui-diff.py <java> <rust>` prints
  the differences. The panels of the 681 contents and nearly all the menus are identical. The other hooks of the scripted tests moved to `mindustry/core/src/test_hooks.rs`.
- **Simulation compared with the original game**: the same tours write every unit, building and bullet (`world:<decimals>` in the steps) and `tools/sim-diff.py` compares them exactly.
  `tools/ui-compare.sh <Mindustry.jar> <out> oracle/uicheck/*.txt` runs both games (screens and simulation), `--saves <folder>` simulates every save of a folder. The two games get the
  same clock and random numbers; what depends on the computer in the original is made stable in the tour only (time of the pathfinding threads, hash order of `ObjectSet<Building>`).
  30 real saves (Serpulo and Erekir bases, battles) and the scenarios of `oracle/uicheck/sim-*.txt` are identical to 5 decimals for several hundred ticks. Bugs found that way: `moveTo`
  limited the wrong vector, power graphs were merged from a stale graph (machines counted twice), `Units.closest` without range used the empty unit tree after a load (the player lost
  its unit), builder AI fallback, plans removed by the player still rebuilt. Useful actions to find a cause: `ai`, `order`, `graph:x,y`, `physics`, `random:true`.
- **Random scenes compared with the original**: `tools/ui-fuzz.py <Mindustry.jar> <out> [-k kinds] [-s seed] [-n scenes]` writes random scenes (`mindustry/core/src/test_bench.rs`, the same as
  `oracle/uicheck/Bench.java`), plays them in both games and compares every unit, building, bullet and processor variable: transport, liquids, power, payloads, unit factories, crafting, battles,
  random actions of the player, weather/rules/status changes, random logic programs. All identical at the time of writing (hundreds of scenes), like the bench of every block, turret, ammo and unit
  (`oracle/uicheck/bench-*.txt`) and the generation of more than 370 campaign sectors (action `gen:<planet>,<from>,<step>`). Bugs found: `uradar` never found a unit, an ore loaded from a map
  was no longer an `OreBlock` (only its `Floor` part was kept: `find_class` now starts from the whole object), turrets ignored the size of buildings, liquid splashes, several AI details.
  Pitfalls seen: integer overloads (`Mathf.range(int)`, see `oracle/audit/IntAudit.java`), `Seq.min(Floatf)` keeps the last of equal elements, `Sized` is also a building, fields read by a Java lambda
  are read when it runs.
- **Multiplayer compared with the original**: `tools/net-compare.py <Mindustry.jar> <out> oracle/uicheck/net/*.txt` plays a host and a client of the two games together (Java-Java, Java-Rust,
  Rust-Java, Rust-Rust) and shows the differences between them that two original games do not have. `tools/packet-audit.py` compares how the 166 packets are written, read and sent
  (run it after any change of a `#[remote]` function or of `macros/src/annotations/remote`). Bugs found: every `Unit`/`Building` argument was written as an entity (blocks could not be
  configured, filled or controlled by a client, and the two games could not play together), four overloaded packets swapped, a crash while drawing the plans of another player,
  no hosting without a network card, two servers on one computer.
- **Audits against the Java classes**: `tools/super-audit.py` (a `super.method()` call that skips a class, a method missing from its class table) and `tools/override-audit.py` (a Java
  `@Override` that the port does not have), `tools/remote-audit.py` (a remote function called without `Call`: the other players would not see it). They found real bugs: the variable reactor did not save its generator fields, heat producers had no bars, hidden units were listed.
- **Pictures compared with the original**: with `SHOTS=1` `tools/ui-compare.sh` writes a picture of each step in both games and `tools/shot-diff.py` compares them pixel by pixel (the action `view:[core,]x,y,scale`
  fixes the camera and hides the interface; the port then uses the atlas of the jar, whose scorch marks are random). `tools/ui-fuzz.py --shots` does it for the random scenes, `tools/draw-compare.py` for every block, turret, unit, floor,
  placement preview, selection and effect (`--saves` for saves). Bugs found that way, invisible in the simulation: lightning was never drawn (its data was a `Vec`, not a `Seq`), ores and special floors were drawn by `Floor` instead of their
  own class, no picture of unit assemblers and payload mass drivers, doors/ducts/conduits/plastanium conveyors were not redrawn when they changed (`recache`), the fog of the minimap was upside down, no marks on the blocks to demolish, wrong glows and rotations.
- **Other audits**: `tools/shadow-audit.py` (a method that hides the virtual method of its parent: `floor.draw_base()` skipped the ores), `tools/parent-audit.py` (a class with another parent than in Java, fields that the port never uses),
  `tools/override-audit.py` compares exact names now.
- **State compared as in a save**: with `bytes:true` (`tools/ui-fuzz.py --bytes`) the tours also write every building and unit with `write(Writes)`; `tools/sim-diff.py` compares them byte by byte (last bit of the floats excepted). Bugs found: the range of a turret
  did not follow its ammo (`Ranged` of `TurretBuild`), a payload is not dropped while it pushes a unit (`Tmp.v1` is shared in Java), a processor could not read its own links, `BlockUnit`s created by the mouse, the number of an effect (they are sent by number).
  30 real saves, the 427 effects, 1145 screens and hundreds of random scenes are identical, pictures included. The mouse and the keyboard can be simulated (`input:…`), the pathfinding followed (`paths`, `frames:paths`).
- **Every click compared with the original**: a step whose name starts with `*` is played once for each element that can be clicked (`*name:from-to` limits them). `oracle/uicheck/clicks.txt` (menus), `ingame.txt`, `editor.txt` (all the dialogs of the map editor, with `SPLIT=6`),
  `logic.txt` (every instruction with all its variants, `scenes/logic-*.txt`) and `campaign.txt` (with the data folder of a player: `DATA=<folder>`) are identical, pictures included (3600 screens). The timers follow the frames in both tours (`Timer::step`). Bugs found: banned blocks (crash, white icons, wrong button),
  the wave dialog, the radio buttons (`ButtonGroup<Button>` ignored the other classes of buttons), the scroll of the dialogs over the generation dialog, order of the instructions, tooltips, names of the languages (`rt/locale_names.txt`).
- **`tools/literal-audit.py`**: what a Java file mentions and its port does not (texts, sounds, effects, icons, key bindings, events, calls): run it after porting a file.
- **Launches compared with the original**: `oracle/uicheck/launch.txt` enters sectors and launches to new ones in both games (state of the world and pictures at each moment of the flight and of the landing): identical. Bugs found: the glow of a landing core (and of the pods, `region.scale` instead of `region.scl()`, 5 places),
  the dust (two random numbers drawn in the wrong order), the sector of origin, two delays, the schematics key, the planet map opened with its key. `Math.sin` of HotSpot can differ from `StrictMath` by the last bit: the tours run the original with `-XX:-UseLibmIntrinsic`; it also moves the sectors a little each time it draws a planet
  (the tour puts them back).
- **The player compared with the original**: `tools/ui-fuzz.py -k mouse` and `-k touch` send random events of the mouse, of the keyboard and of a finger to both games (build, erase, schematics, command units, shoot, mine, carry, configure…, with random settings, rules and units) and compare
  what the input handler does (`controls`) and the whole world, at each frame with `--frames`. More than 100 games are identical. Bugs found: the order of the selected units (`new Seq<>(false)` is not ordered: use `rt::java::remove_all_unordered`), a tap on a construction did not make it the next plan, the angle of the mouse,
  a processor that bans a block did not refresh the list of blocks. `tools/ui-compare.sh` also runs the menus, the editor and the game in the interface of the phones (`MOBILE=1`, `-testMobile`) and in another language (`LOCALE=fr_FR`): identical.
- **`tools/literal-audit.py -c flag`**: how many times a Java file and its port ask about the state of the game (`mobile`, `headless`, `net.client()`, `state.rules.x`…): a condition that is missing.
- **Interface**: the actions of the scene get seconds (they were 60 times too fast), the chat and the console are real `Table` subclasses like in Java. Tours can also follow a processor instruction by instruction (`do:trace x y n`) and write each frame (`frames:true`).
- **Double borrows**: the accessors of the generated entities hand out guards that only borrow when needed (`arc_core::rt::field_ref`), and the item/liquid/power modules are shared
  handles: `unit.mounts()`, `build.power()`… can be read any number of times at once. Only a change made while a list of the same object is being read still fails.
