//! Drives the game through a list of screens and writes the element tree of each one (no Java equivalent). `oracle/uicheck/UiTour.java` does the same
//! with the original game; `tools/ui-compare.sh` runs both and prints the differences.
//!
//! `MINDUSTRY_UI_TOUR=<steps file>` and `MINDUSTRY_UI_TOUR_OUT=<folder>`: the trees are written in `<folder>/dump.txt` (and screenshots in
//! `<folder>/shots` if that folder exists). Run it with `ARC_FIXED_DELTA=0.016666668`, so that every frame lasts as long as in the other game.
//!
//! One step per line: `name = action; action; …`. Before a step the game goes back to the main menu, without dialog, unless the name starts with
//! `+` (only the dialogs are closed); a name that starts with `*` is replaced by one step for each clickable element of the screen (`name/0`, `name/1`…). Actions:
//! `show:<field of UI>`, `click:<text|@key|#name|~drawable>`, `nth:<n>` (the n-th clickable element), `type:<n>=<text>` (n-th text field),
//! `choose:<path>` (the answer of the next file chooser), `clip:<text>` (clipboard, with `\n`), `set:<setting>=<value>`, `unlock:<content|all>`, `content:<type>/<name>`, `planet:<planet>-<id>` (the planet map, that sector selected), `sectors:<planet>` (one step for each sector with a base, a save or a preset), `contents:<type>` (one step for each
//! content), `play:<map>`, `save:<file.msav>`, `wave:<n>`, `sector:<planet>-<id>`, `preset:<name>`, `skipland`, `pause`, `menu:<seed>` (another background of the main menu), `give:<n>`, `build:<block>,<dx>,<dy>` (from the core),
//! `empty:<w>,<h>` (an empty map), `benches:<from>,<n>`, `turrets:<from>,<n>`, `fights:<from>,<n>`, `scene:<name>`, `do:<line of a scene>`, `rules` (the rules and the markers), `name:<player>`, `fragment:<console|chat|players|minimap>`, `host:<port>`, `join:<ip>:<port>`, `chat:<text>`, `signal:<name>`, `await:<name>` (see `tools/net-compare.sh`), `gen:<planet>,<from>,<step>` (see `test_bench`), `weather`, `ai`, `paths`, `order`, `physics`, `graph:<x>,<y>` (write the AI of the units, the
//! update order of the buildings, the bodies of the physics, a power graph), `clock` (the next steps write the clock), `logic:<name>[,world]` (the logic dialog with the program of a file of `scenes`), `top:true|false` (only the last dialog of each screen is written), `bytes:true|false` (the buildings and the units are also written as in a save), `controls` (what the player does with the mouse or the fingers), `items` (what the units carry), `frames:true|false|<action>+<action>…` (writes the camera, the last id, the random numbers and the results of these actions at each frame), `random:true|false` (writes where the random numbers are drawn), `world` (the step also writes every unit, building and bullet), `config:<block>,<dx>,<dy>`, `display:<dx>,<dy>` (the panel of a hovered building), `displays:<dx>,<dy>` and `configs:<dx>,<dy>` (one step for each
//! block), `unit:<name>` (spawns it and shows its panel), `units:` (one step for each unit), `spawn:<unit>,<dx>,<dy>[,<team>]`, `select:<block>`, `key:<key>`, `mouse:<x>,<y>`, `input:move,<x>,<y>|tile,<x>,<y>|down,<button>|up,<button>|scroll,<n>|keydown,<key>|keyup,<key>` (what the mouse and the keyboard send, for the game itself), `effects:<from>,<n>` (see `test_bench`),
//! `wait:<frames>`, `tick:<n>` or `tick:+<n>` (waits for that tick of the game), `seed:<n>` (of `Mathf.rand`; also sets the clock), `view:[core,]<x>,<y>,<scale>` (the camera stays there, without the interface: to compare the drawing),
//! `slow:<ms>` (pause between two frames of the game, so that the pathfinding of the original, which runs in a thread, keeps up).

use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::input::key_code::KeyCode;
use arc_core::math::mathf::Mathf;
use arc_core::rt::scene_dump::{self, SceneDump};
use arc_core::rt::throwable::try_catch;
use arc_core::scene::element::{same, ElementExt, ElementRef};
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::style::drawable::DrawableRef;
use arc_core::scene::ui::button::Button;
use arc_core::scene::ui::dialog::Dialog;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::label::Label;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::text_field::TextField;
use arc_core::util::log::{Log, LogLevel};
use arc_core::util::strings::Strings;

use crate::core::game_state::State;
use crate::ctype::content_type::ContentType;
use crate::ctype::unlockable_content::UnlockableExt;
use crate::gen_::{Groups, Icon};
use crate::input::input_handler::InputHandler;
use crate::type_::sector_preset::SectorPreset;
use crate::ui::fonts::Fonts;
use crate::ui::styles::Styles;
use crate::vars::Vars;

struct Tour {
    steps: Vec<String>,
    out: String,
    index: usize,
    /// the actions of the current step, `None` between two steps
    actions: Option<Vec<String>>,
    action: usize,
    name: String,
    wait: i32,
    /// the permanent children of the scene root
    base: Vec<ElementRef>,
    finished: bool,
    /// the step writes the units and buildings, with that many decimals
    world: Option<usize>,
    /// the next steps write the clock of the game
    clock: bool,
    /// the step goes on when the game reaches this tick
    wait_tick: Option<i32>,
    /// milliseconds between two frames of the game: the pathfinding runs 30 times per second (in a thread in the original)
    slow: u64,
    frames: i64,
    /// the step goes on once connected
    wait_join: Option<std::time::Instant>,
    /// the step goes on when the other game writes this signal
    wait_signal: Option<String>,
    /// lines of `rules`
    extra: Vec<String>,
    /// writes the camera, the last id and the random numbers at each frame
    each_frame: bool,
    /// and the results of these actions
    frame_actions: Vec<String>,
    /// only the last dialog of the screen is written
    top_only: bool,
}

thread_local! {
    static TOUR: RefCell<Option<Tour>> = const { RefCell::new(None) };
    /// the clock of the next frame
    static NEXT_CLOCK: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
    /// the buildings and the units are also written as in a save
    static WRITE_BYTES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// the position of the camera, chosen by `view`
    static VIEW: std::cell::Cell<Option<(f32, f32)>> = const { std::cell::Cell::new(None) };
}

/// Called after each frame of the game.
pub fn frame() {
    let Some(mut tour) = TOUR.take().or_else(start) else { return };
    if !tour.finished {
        tour.frame();
    }
    TOUR.set(Some(tour));
}

fn start() -> Option<Tour> {
    let steps = std::env::var("MINDUSTRY_UI_TOUR").ok()?;
    let out = std::env::var("MINDUSTRY_UI_TOUR_OUT").expect("MINDUSTRY_UI_TOUR_OUT");
    let steps = std::fs::read_to_string(&steps).expect("steps").lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    let _ = std::fs::remove_file(format!("{out}/dump.txt"));
    scene_dump::start_recording();
    // (the background of the menu is made at random)
    Mathf::rand().set_seed(7);
    Vars::ui().menufrag.borrow().as_ref().unwrap().new_background();
    let parent = Log::logger();
    Log::set_logger(move |level: LogLevel, text: &str| {
        parent.log(level, text);
        if level == LogLevel::err || level == LogLevel::warn {
            let text = Strings::strip_colors(text);
            scene_dump::record(|| format!("log {level} {}", text.split('\n').next().unwrap_or("")));
        }
    });
    Some(Tour { steps, out, index: 0, actions: None, action: 0, name: String::new(), wait: 30, base: Core::scene().root().get_children(), finished: false, world: None, clock: false, wait_tick: None, slow: 0, frames: 0, wait_join: None, wait_signal: None, extra: Vec::new(), each_frame: false, frame_actions: Vec::new(), top_only: false })
}

/// The clock that the pathfinding must use.
pub(crate) fn pathfinding_millis() -> i64 {
    match NEXT_CLOCK.get() {
        0 => arc_core::util::time::Time::millis(),
        next => next,
    }
}

pub fn event(text: String) {
    scene_dump::record(|| text);
}

impl Tour {
    fn frame(&mut self) {
        // `Time.millis()` follows the frames instead of the real time
        self.frames += 1;
        arc_core::util::time::Time::set_fixed_millis(1_700_000_000_000 + self.frames * 1000 / 60);
        arc_core::util::timer::Timer::step();
        // (the pathfinding of the original runs between two frames, after the clock has moved; that of the port at the end of the update, before)
        NEXT_CLOCK.set(1_700_000_000_000 + (self.frames + 1) * 1000 / 60);
        if self.slow > 0 && (Vars::state().is_game() || Vars::net().active()) {
            std::thread::sleep(std::time::Duration::from_millis(self.slow));
        }
        self.trace();
        self.advance();
    }

    /// What `frames` asks for, written at each frame.
    fn trace(&mut self) {
        if self.each_frame {
            use arc_core::rt::scene_dump::num;
            let p = Core::camera().position;
            event(format!("frame tick={} time={} bullets={} shooting={} camera={},{},{} id={} rand={:x}", num(Vars::state().tick as f32), arc_core::rt::scene_dump::num3(arc_core::util::time::Time::get().time), Groups::bullet().size(), Vars::player().shooting(), num(p.x), num(p.y), num(Core::camera().width), crate::entities::entity_group::last_id(), Mathf::rand().get_state(0)));
        }
        for a in self.frame_actions.clone() {
            let wait = self.wait;
            self.run(&a);
            self.wait = wait;
        }
    }

    fn advance(&mut self) {
        // (the preview of the generation dialog is made by a thread in the original)
        if crate::editor::map_generate_dialog::MapGenerateDialog::is_generating(&*self.top()) {
            return;
        }
        self.wait -= 1;
        if self.wait >= 0 {
            return;
        }
        if let Some(since) = self.wait_join {
            let late = since.elapsed().as_secs() > 20;
            if !late && !(Vars::net().client() && Vars::state().is_playing()) {
                return;
            }
            if late {
                event("join failed".into());
            }
            self.wait_join = None;
        }
        if let Some(signal) = &self.wait_signal {
            if !std::path::Path::new(&self.out).with_file_name(format!("signal-{signal}")).exists() {
                return;
            }
            self.wait_signal = None;
        }
        if let Some(tick) = self.wait_tick {
            if !Vars::state().is_game() || Vars::state().tick < tick as f64 {
                return;
            }
            self.wait_tick = None;
        }
        let Some(actions) = self.actions.clone() else {
            let Some(line) = self.steps.get(self.index).cloned() else {
                self.finished = true;
                scene_dump::stop_recording();
                Core::app().exit();
                return;
            };
            self.index += 1;
            let (name, actions) = line.split_once('=').expect("name = actions");
            self.name = name.trim().to_string();
            self.actions = Some(actions.trim().trim_end_matches(';').split(';').map(|a| a.trim().to_string()).collect());
            self.action = 0;
            if !self.name.starts_with('+') {
                self.clean();
                self.wait = 3;
            } else {
                self.close_popups();
            }
            scene_dump::take_events();
            if self.wait <= 0 {
                self.wait = 0;
                self.advance();
            }
            return;
        };
        if let Some(a) = actions.get(self.action) {
            self.action += 1;
            self.wait = if self.action == actions.len() { 10 } else { 2 };
            if let Err(e) = try_catch(|| self.run(a)) {
                let e = Strings::get_final_cause(&e);
                event(format!("exception {}: {}", e.simple_name(), e.get_message().unwrap_or("null")));
                Log::info("@", &[&e.stack_trace_string()]);
            }
            return;
        }
        self.actions = None;
        self.wait = 0;
        if let Some(base) = self.name.strip_prefix('*') {
            // the same screen again for each clickable element of its top dialog
            // (`*name:from-to`: only some of them)
            let (base, range) = base.split_once(':').unwrap_or((base, ""));
            let (from, to) = range.split_once('-').map_or((0, usize::MAX), |(a, b)| (a.parse().unwrap(), b.parse::<usize>().unwrap() + 1));
            let more: Vec<String> = (from..self.clickable().len().min(to)).map(|i| format!("{base}/{i} = {}; nth:{i}", actions.join("; "))).collect();
            self.index -= 1;
            self.steps.splice(self.index..=self.index, more);
            return;
        }
        self.write();
    }

    fn clean(&mut self) {
        self.close_popups();
        if !Vars::state().is_menu() {
            Vars::logic().reset();
        }
        let ui = Vars::ui();
        ui.loadfrag.borrow().as_ref().unwrap().hide();
        ui.hudfrag.borrow().as_ref().unwrap().set_shown(true);
        VIEW.set(None);
        InputHandler::set_block(None);
        Core::scene().unfocus_all();
        scene_dump::set_clipboard(None);
        Mathf::rand().set_seed(7);
        crate::entities::entity_group::reset_last_id();
        // (the animations of the screens)
        arc_core::util::time::Time::set_internal_time(1000.0);
        arc_core::util::time::Time::set_internal_global_time(1000.0);
    }

    fn close_popups(&self) {
        // (no tooltip: the mouse is outside of the window)
        Core::scene().mouse_moved(-100, -100);
        for _ in 0..30 {
            let Some(e) = Core::scene().root().get_children().into_iter().rfind(|e| e.find_class::<Dialog>().is_some()) else { break };
            e.find_class::<Dialog>().unwrap().hide_action(None);
            if e.get_scene().is_some() {
                e.remove();
            }
        }
        for e in Core::scene().root().get_children() {
            if !self.is_base(&e) {
                e.remove();
            }
        }
    }

    fn is_base(&self, e: &ElementRef) -> bool {
        self.base.iter().any(|b| same(&**b, &**e))
    }

    fn run(&mut self, a: &str) {
        let (cmd, arg) = a.split_once(':').unwrap_or((a, ""));
        let ui = Vars::ui();
        macro_rules! show {
            ($f:ident) => {
                ui.$f.borrow().clone().unwrap().show()
            };
            ($f:ident dialog) => {{
                ui.$f.borrow().clone().unwrap().dialog.show();
            }};
        }
        match cmd {
            "" => {}
            "wait" => self.wait = arg.parse().unwrap(),
            "show" => match arg {
                "about" => show!(about dialog),
                "discord" => show!(discord dialog),
                "host" => show!(host dialog),
                "bans" => show!(bans dialog),
                "admins" => show!(admins dialog),
                "language" => show!(language dialog),
                "custom" => show!(custom),
                "maps" => show!(maps),
                "load" => show!(load),
                "join" => show!(join),
                "paused" => show!(paused),
                "settings" => show!(settings),
                "controls" => show!(controls),
                "editor" => show!(editor),
                "database" => show!(database),
                "planet" => show!(planet),
                "research" => show!(research),
                "schematics" => show!(schematics),
                "mods" => show!(mods),
                "effects" => show!(effects),
                _ => panic!("NoSuchFieldException: {arg}"),
            },
            "click" => {
                let mut e = Some(self.find(arg).unwrap_or_else(|| panic!("RuntimeException: no element {arg}")));
                while e.as_ref().is_some_and(|e| !clicks(e)) {
                    e = e.unwrap().parent();
                }
                let e = e.unwrap_or_else(|| panic!("RuntimeException: not clickable {arg}"));
                event(format!("clicked {}", describe(&e)));
                e.fire_click();
            }
            "nth" => {
                let Some(e) = self.clickable().get(arg.parse::<usize>().unwrap()).cloned() else {
                    event(format!("nothing to click {arg}"));
                    return;
                };
                event(format!("clicked {}", describe(&e)));
                e.fire_click();
            }
            "type" => {
                let (n, text) = arg.split_once('=').unwrap();
                let mut fields = Vec::new();
                each(&self.top(), &mut |e| {
                    if e.find_class::<TextField>().is_some() {
                        fields.push(e.clone());
                    }
                });
                let e = &fields[n.parse::<usize>().unwrap()];
                let f = e.find_class::<TextField>().unwrap();
                if !f.get_text().is_empty() {
                    f.select_all();
                }
                f.paste(Some(text), true);
            }
            "choose" => scene_dump::set_chosen_file(Some(arg.to_string())),
            "tick" => {
                self.wait_tick = Some(match arg.strip_prefix('+') {
                    Some(n) => Vars::state().tick as i32 + n.parse::<i32>().unwrap(),
                    None => arg.parse().unwrap(),
                });
                self.wait = 0;
            }
            "seed" => {
                // (and the clock, which moves the flying units)
                Mathf::rand().set_seed(arg.parse().unwrap());
                arc_core::util::time::Time::set_internal_time(1000.0);
                self.wait = 0;
            }
            "random" => {
                scene_dump::set_trace_random(arg == "true");
                self.wait = 0;
            }
            "slow" => {
                self.slow = arg.parse().unwrap();
                self.wait = 0;
            }
            "view" => {
                // (`core`: from the first core of the team of the player)
                let core = if arg.starts_with("core,") { Vars::state().rules.default_team.core().map_or((0.0, 0.0), |c| (c.x(), c.y())) } else { (0.0, 0.0) };
                let p: Vec<f32> = arg.trim_start_matches("core,").split(',').map(|x| x.parse().unwrap()).collect();
                if VIEW.get().is_none() {
                    arc_core::events::Events::run(crate::game::event_type::Trigger::preDraw, || {
                        if let Some((x, y)) = VIEW.get() {
                            Core::camera().position.set_xy(x, y);
                        }
                    });
                }
                VIEW.set(Some((p[0] * Vars::tilesize as f32 + core.0, p[1] * Vars::tilesize as f32 + core.1)));
                Vars::renderer().camerascale.set(p[2]);
                Vars::renderer().set_scale(p[2]);
                Vars::ui().hudfrag.borrow().as_ref().unwrap().set_shown(false);
                self.wait = 1;
            }
            "empty" | "benches" | "turrets" | "fights" | "effects" => {
                // the test bench
                use crate::test_bench;
                let (a, b) = arg.split_once(',').unwrap();
                let f = match cmd {
                    "empty" => test_bench::empty,
                    "benches" => test_bench::benches,
                    "turrets" => test_bench::turrets,
                    "effects" => test_bench::effects,
                    _ => test_bench::fights,
                };
                f(a.parse().unwrap(), b.parse().unwrap());
                self.wait = 0;
            }
            "gen" => {
                let p: Vec<&str> = arg.split(',').collect();
                let planet = Vars::content().planets().into_iter().find(|x| x.name == p[0]).unwrap();
                let sectors = planet.sectors.borrow().clone();
                for sector in sectors.iter().skip(p[1].parse().unwrap()).step_by(p[2].parse().unwrap()) {
                    event(crate::test_bench::generate(sector, p.get(3).copied().unwrap_or("")));
                }
                Vars::logic().reset();
                self.wait = 0;
            }
            "rules" => {
                // the rules and the markers, a value per word
                use crate::io::json_io::JsonIO;
                use arc_core::rt::reflect::{ToValue, Value};
                let flat = |json: String| -> String {
                    use arc_core::util::serialization::json_reader::JsonReader;
                    use arc_core::util::serialization::json_writer::OutputType;
                    let root = JsonReader::new().parse(&json);
                    let value = |v: &arc_core::util::serialization::json_value::JsonValue| v.to_json(OutputType::minimal).unwrap_or_default().replace(' ', "_").replace('\n', "/");
                    root.iter().map(|v| format!(" {}={}", v.name().unwrap_or_default(), value(&v))).collect()
                };
                self.extra.push(format!("rules{}", flat(JsonIO::write(&Vars::state().rules.to_value()))));
                for (id, marker) in Vars::state().markers.entries() {
                    self.extra.push(format!("marker{id}{}", flat(JsonIO::write(&Value::Obj(marker)))));
                }
                self.wait = 0;
            }
            // the parts of the screen that are not dialogs
            "fragment" => {
                let ui = Vars::ui();
                match arg {
                    "console" => {
                        let console = ui.consolefrag.borrow().clone().unwrap();
                        console.toggle_mobile();
                        console.toggle();
                    }
                    "chat" => ui.chatfrag.borrow().clone().unwrap().toggle(),
                    "players" => ui.listfrag.borrow().clone().unwrap().toggle(),
                    "minimap" => ui.minimapfrag.borrow().clone().unwrap().toggle(),
                    _ => {}
                }
            }
            "name" => {
                Vars::player().set_name(arg.to_string());
                Core::settings().put("name", arg.to_string());
                self.wait = 0;
            }
            "host" => {
                // host:<port>: opens the game to the network
                Vars::net().host(arg.parse().unwrap()).unwrap();
                Vars::player().set_admin(true);
                self.wait = 0;
            }
            "join" => {
                // join:<ip>:<port>: connects, and waits for the world
                let (ip, port) = arg.rsplit_once(':').unwrap();
                Vars::ui().join.borrow().as_ref().unwrap().connect_to(ip, port.parse().unwrap());
                self.wait_join = Some(std::time::Instant::now());
            }
            "chat" => {
                crate::gen_::Call::send_chat_message(Some(arg.to_string()));
                self.wait = 0;
            }
            // to keep two games together: a file next to the output folders
            "signal" => {
                std::fs::write(std::path::Path::new(&self.out).with_file_name(format!("signal-{arg}")), "1").unwrap();
                self.wait = 0;
            }
            "await" => {
                self.wait_signal = Some(arg.to_string());
                self.wait = 0;
            }
            "do" => {
                crate::test_bench::line(arg, std::path::Path::new(""));
                self.wait = 0;
            }
            "scene" => {
                let steps = std::env::var("MINDUSTRY_UI_TOUR").unwrap();
                crate::test_bench::scene(&std::path::Path::new(&steps).with_file_name("scenes").join(format!("{arg}.txt")));
                self.wait = 0;
            }
            "paths" => {
                // the pathfinding of the commanded units: the fields (with the sum of the weights of each cluster) and the requests
                Vars::control_path().describe().into_iter().for_each(event);
                self.wait = 0;
            }
            "weather" => {
                // the weather and what it changes, to the last bit
                let hex = |f: f32| format!("{:x}", f.to_bits());
                for w in Groups::weather().iter() {
                    let wind = *w.wind_vector();
                    event(format!("weather {} opacity={} intensity={} life={} effect={} wind={},{}", w.weather().map_or(String::new(), |t| t.name.clone()), hex(w.opacity()), hex(w.intensity()), hex(w.life()), hex(w.effect_timer()), hex(wind.x), hex(wind.y)));
                }
                let state = Vars::state();
                let time = arc_core::util::time::Time::get();
                event(format!("env light={} solar={} ambient={} lighting={} delta={} time={}", hex(state.env_attrs.get(crate::world::meta::attribute::Attribute::light())), hex(state.rules.solar_multiplier), hex(state.rules.ambient_light.a), state.rules.lighting, hex(time.delta), hex(time.time)));
                if let Some(s) = state.get_sector() {
                    let p = s.planet.position.get();
                    event(format!("universe seconds={} rotation={} light={} position={},{},{}", hex(Vars::universe().secondsf()), hex(s.planet.get_rotation()), hex(s.get_light()), hex(p.x), hex(p.y), hex(p.z)));
                }
                self.wait = 0;
            }
            "ai" => {
                self.ai();
                self.wait = 0;
            }
            "order" => {
                // the buildings in the order of their updates, with their neighbours
                for (k, b) in Groups::build().iter().enumerate() {
                    let near: String = b.proximity().iter().map(|o| format!("{},{} ", o.tile().x.get(), o.tile().y.get())).collect();
                    event(format!("order {k} {}@{},{} cdump={} near={near}", b.block().mappable.name, b.tile().x.get(), b.tile().y.get(), b.cdump()));
                }
                self.wait = 0;
            }
            "graph" => {
                // the power graph of the building at x,y
                let (x, y) = arg.split_once(',').unwrap();
                let name = |b: &Rc<dyn crate::gen_::Buildingc>| target(&Some(b.clone() as Rc<dyn crate::gen_::Teamc>));
                let g = Vars::world().build(x.parse().unwrap(), y.parse().unwrap()).unwrap().power().unwrap().graph();
                event(format!("graph all={} needed={:.5} produced={:.5} stored={:.5}", g.all.borrow().size(), g.get_power_needed(), g.get_power_produced(), g.get_battery_stored()));
                for b in g.producers.borrow().iter() {
                    event(format!("graph + {} {:.5} enabled={} eff={:.5}", name(b), b.get_power_production() * b.delta(), b.enabled(), b.efficiency()));
                }
                for b in g.consumers.borrow().iter() {
                    event(format!("graph - {} {:.5} consumes={} delta={:.5}", name(b), b.block().cons_power.get().unwrap().requested_power(&**b), b.should_consume_power(), b.delta()));
                }
                for b in g.batteries.borrow().iter() {
                    event(format!("graph = {} {:.5}", name(b), b.power().unwrap().status.get()));
                }
                self.wait = 0;
            }
            "physics" => {
                for l in Vars::unit_physics().describe() {
                    event(l);
                }
                self.wait = 0;
            }
            "clock" => self.clock = true,
            "logic" => {
                let (name, world) = arg.split_once(',').map_or((arg, false), |(name, _)| (name, true));
                let steps = std::env::var("MINDUSTRY_UI_TOUR").unwrap();
                let code = std::fs::read_to_string(std::path::Path::new(&steps).with_file_name("scenes").join(format!("{name}.txt"))).unwrap_or_default();
                let dialog = ui.logic.borrow().clone().unwrap();
                dialog.show(&code, Vec::new(), None, world, Rc::new(|text| event(format!("program {} {}", text.encode_utf16().count(), arc_core::rt::java::string_hash(&text)))));
            }
            "top" => {
                self.top_only = arg == "true";
                self.wait = 0;
            }
            "bytes" => {
                WRITE_BYTES.set(arg == "true");
                self.wait = 0;
            }
            "controls" => {
                event(controls());
                self.wait = 0;
            }
            "frames" => {
                self.each_frame = arg != "false";
                self.frame_actions = arg.split('+').filter(|a| !matches!(*a, "true" | "false")).map(|a| a.to_string()).collect();
                self.wait = 0;
            }
            "items" => {
                use arc_core::rt::scene_dump::num3;
                let units: String = Groups::unit().iter().filter(|u| u.stack().amount > 0 || u.item_time() > 0.001).map(|u| format!("{}:{}:{}|", u.id(), u.stack().amount, num3(u.item_time()))).collect();
                event(format!("items {units}"));
                self.wait = 0;
            }
            "world" => {
                self.world = Some(if arg.is_empty() { 1 } else { arg.parse().unwrap() });
                self.wait = 0;
            }
            "clip" => scene_dump::set_clipboard(Some(arg.replace("\\n", "\n"))),
            "set" => {
                let (k, v) = arg.split_once('=').unwrap();
                match (v, v.parse::<i32>()) {
                    ("true", _) => Core::settings().put(k, true),
                    ("false", _) => Core::settings().put(k, false),
                    (_, Ok(i)) => Core::settings().put(k, i),
                    _ => Core::settings().put(k, v.to_string()),
                };
            }
            "unlock" => {
                for t in ContentType::all {
                    for c in Vars::content().get_by(*t).clone() {
                        if let Some(u) = c.as_unlockable() {
                            if arg == "all" || u.name == arg {
                                u.quiet_unlock();
                            }
                        }
                    }
                }
            }
            "content" => {
                let (t, n) = arg.split_once('/').unwrap();
                let c = Vars::content().get_by_name(ContentType::value_of(t).unwrap(), Some(n)).expect("NullPointerException: content");
                ui.content.borrow().clone().unwrap().show(c.as_unlockable().unwrap());
            }
            "planet" => {
                let (planet, id) = arg.split_once('-').unwrap();
                let planet = Vars::content().planets().into_iter().find(|p| p.name == planet).unwrap();
                let sector = planet.sectors.borrow()[id.parse::<usize>().unwrap()].clone();
                let dialog = ui.planet.borrow().clone().unwrap();
                dialog.show();
                dialog.view_planet(planet, false);
                dialog.look_at(&sector);
                dialog.select_sector(Some(sector));
            }
            "sectors" => {
                let planet = Vars::content().planets().into_iter().find(|p| p.name == arg).unwrap();
                let list: Vec<String> = planet
                    .sectors
                    .borrow()
                    .iter()
                    .filter(|s| s.has_base() || s.has_save() || s.preset.get().is_some())
                    .map(|s| format!("sector/{arg}/{0} = planet:{arg}-{0}; wait:40", s.id))
                    .collect();
                self.steps.splice(self.index..self.index, list);
            }
            "contents" => {
                let list: Vec<String> =
                    Vars::content().get_by(ContentType::value_of(arg).unwrap()).clone().into_iter().filter_map(|c| c.as_unlockable()).map(|u| format!("content/{arg}/{0} = content:{arg}/{0}", u.name)).collect();
                self.steps.splice(self.index..self.index, list);
            }
            "play" => {
                let map = Vars::maps().by_name(arg).expect("NullPointerException: map");
                Vars::control().play_map_playtest(map.clone(), map.rules(), true);
            }
            "save" => {
                // a save file, like the load dialog does
                crate::io::save_io::SaveIO::load(&Fi::new(arg)).unwrap();
                Mathf::rand().set_seed(7);
                arc_core::util::time::Time::set_internal_time(1000.0);
                Vars::state().set(State::playing);
                self.wait = 0;
            }
            "wave" => {
                for _ in 0..arg.parse().unwrap() {
                    Vars::logic().run_wave();
                }
                self.wait = 0;
            }
            "sector" => {
                let (planet, id) = arg.split_once('-').unwrap();
                let planet = Vars::content().planets().into_iter().find(|p| p.name == planet).unwrap();
                let sector = planet.sectors.borrow()[id.parse::<usize>().unwrap()].clone();
                Vars::control().play_sector_only(sector);
            }
            "preset" => {
                let p = Vars::content().get_by_name(ContentType::sector, Some(arg)).expect("NullPointerException: preset");
                Vars::universe().clear_loadout_info();
                Vars::control().play_sector_only(p.find_class::<SectorPreset>().unwrap().sector());
            }
            "skipland" => {
                Vars::renderer().land_time.set(0.0);
                Vars::player().set_death_timer(crate::entities::comp::player_comp::PlayerComp::deathDelay);
            }
            "pause" => Vars::state().set(State::paused),
            "resume" => Vars::state().set(State::playing),
            "give" => {
                let core = Vars::player().core().unwrap();
                for item in Vars::content().items().iter() {
                    core.items().as_ref().unwrap().set(item, arg.parse().unwrap());
                }
            }
            "build" | "config" => {
                let p: Vec<&str> = arg.split(',').collect();
                let core = Vars::player().core().unwrap();
                let tile = Vars::world().tile(core.tile_x() + p[1].parse::<i32>().unwrap(), core.tile_y() + p[2].parse::<i32>().unwrap()).unwrap();
                if cmd == "build" {
                    tile.set_block_rot(Vars::content().block_by_name(p[0]).unwrap(), Vars::player().team(), 0);
                } else {
                    let config = Vars::control().input().config.clone();
                    crate::ui::fragments::block_config_fragment::BlockConfigFragment::show_config(&config, tile.build().unwrap());
                }
            }
            "display" => {
                let (dx, dy) = arg.split_once(',').unwrap();
                let core = Vars::player().core().unwrap();
                let tile = Vars::world().tile(core.tile_x() + dx.parse::<i32>().unwrap(), core.tile_y() + dy.parse::<i32>().unwrap()).unwrap();
                let table = Table::create();
                table.set_fill_parent(true);
                tile.build().expect("NullPointerException: build").display(&table);
                Core::scene().add(table);
            }
            "displays" => {
                let list: Vec<String> =
                    Vars::content().blocks().into_iter().filter(|b| b.has_building() && !b.is_static()).map(|b| format!("+display/{0} = build:{0},{arg}; display:{arg}", b.mappable.name)).collect();
                self.steps.splice(self.index..self.index, list);
            }
            "configs" => {
                let list: Vec<String> = Vars::content()
                    .blocks()
                    .into_iter()
                    .filter(|b| b.has_building() && b.configurable.get())
                    .map(|b| format!("+config/{0} = build:{0},{arg}; config:{0},{arg}", b.mappable.name))
                    .collect();
                self.steps.splice(self.index..self.index, list);
            }
            "unit" => {
                // (alone: units at the same place are pushed at random)
                let others: Vec<_> = Groups::unit().iter().filter(|u| !u.is_player()).collect();
                for u in others {
                    u.remove();
                }
                let ty = Vars::content().get_by_name(ContentType::unit, Some(arg)).expect("NullPointerException: unit");
                let ty = ty.find_class::<crate::type_::unit_type::UnitType>().unwrap();
                let core = Vars::player().core().unwrap();
                let unit = ty.spawn(Vars::player().team(), core.x() + 80.0, core.y());
                let table = Table::create();
                table.set_fill_parent(true);
                unit.display(&table);
                Core::scene().add(table);
            }
            "spawn" => {
                let p: Vec<&str> = arg.split(',').collect();
                let ty = Vars::content().get_by_name(ContentType::unit, Some(p[0])).expect("NullPointerException: unit");
                let core = Vars::player().core().unwrap();
                let team = p.get(3).map_or(Vars::player().team(), |t| crate::game::team::Team::get(t.parse().unwrap()));
                ty.find_class::<crate::type_::unit_type::UnitType>().unwrap().spawn(team, core.x() + p[1].parse::<f32>().unwrap(), core.y() + p[2].parse::<f32>().unwrap());
                self.wait = 0;
            }
            "units" => {
                let list: Vec<String> = Vars::content().units().into_iter().filter(|u| !u.internal.get()).map(|u| format!("+unit/{0} = unit:{0}", u.mappable.name)).collect();
                self.steps.splice(self.index..self.index, list);
            }
            "select" => InputHandler::set_block(if arg.is_empty() { None } else { Vars::content().block_by_name(arg) }),
            "key" => {
                Core::scene().key_down(KeyCode::value_of(arg).unwrap());
            }
            "mouse" => {
                let (x, y) = arg.split_once(',').unwrap();
                Core::scene().mouse_moved(x.parse().unwrap(), y.parse().unwrap());
            }
            "menu" => {
                // the background of the main menu made with that seed
                Mathf::rand().set_seed(arg.parse().unwrap());
                Vars::ui().menufrag.borrow().as_ref().unwrap().new_background();
                self.wait = 1;
            }
            "input" => {
                Self::input(arg);
                self.wait = 0;
            }
            _ => panic!("RuntimeException: unknown action {a}"),
        }
    }

    /// An event of the mouse or of the keyboard, as SDL sends it (y from the top of the window in SDL, from the bottom here).
    fn input(arg: &str) {
        let p: Vec<&str> = arg.split(',').collect();
        let h = Core::graphics().get_height();
        let (x, y) = (Core::input().mouse_x(), h - Core::input().mouse_y());
        let num = |i: usize| p[i].parse::<i32>().unwrap();
        scene_dump::push_input(match p[0] {
            "move" => vec![2, num(1), h - num(2)],
            "tile" => {
                let tile = |i: usize| p[i].parse::<f32>().unwrap() * Vars::tilesize as f32;
                let mut v = arc_core::math::geom::vec2::Vec2::new(tile(1), tile(2));
                Core::camera().project(&mut v);
                vec![2, v.x as i32, h - v.y as i32]
            }
            "down" | "up" => vec![3, (p[0] == "down") as i32, x, y, if p[1] == "right" { 3 } else if p[1] == "middle" { 2 } else { 1 }],
            "scroll" => vec![4, 0, num(1)],
            "keydown" | "keyup" => vec![5, (p[0] == "keydown") as i32, 0, 0, -1 - KeyCode::value_of(p[1]).unwrap().ordinal()],
            _ => panic!("RuntimeException: unknown input {arg}"),
        });
    }

    /// The last visible thing added to the scene, or its root.
    /// The units in the order of their updates, with what their AI does.
    fn ai(&self) {
        use crate::ai::types::{builder_ai::BuilderAI, command_ai::CommandAI, repair_ai::RepairAI};
        use crate::gen_::{Buildingc, Teamc, Unitc};
        use std::fmt::Write;
        let unit = |u: &std::cell::RefCell<Option<Rc<dyn Unitc>>>| target(&u.borrow().clone().map(|u| u as Rc<dyn Teamc>));
        let build = |b: &std::cell::RefCell<Option<Rc<dyn Buildingc>>>| target(&b.borrow().clone().map(|b| b as Rc<dyn Teamc>));
        for (k, u) in Groups::unit().iter().enumerate() {
            let vel = *u.vel();
            let f = |f: f32| half_up(f, 5);
            let mut s = format!("ai {k} id={} {} {} {},{} rot={} vel={},{}", u.id(), u.type_().mappable.name, u.team().id, f(u.x()), f(u.y()), f(u.rotation()), f(vel.x), f(vel.y));
            let ctrl = u.controller_opt();
            if let Some(c) = ctrl.as_ref().and_then(|c| (**c).controller_any().downcast_ref::<CommandAI>()) {
                let pos = c.target_pos.borrow().map_or("null".into(), |p| format!("{},{}", f(p.x), f(p.y)));
                let _ = write!(
                    s,
                    " command={} pos={pos} queue={} attack={} target={} group={}",
                    c.command.get().map_or("null".to_string(), |c| c.mappable.name.clone()),
                    c.command_queue.borrow().len(),
                    target(&c.attack_target.borrow()),
                    target(&c.base.target.borrow()),
                    c.group.borrow().as_ref().map_or("-1".to_string(), |g| {
                        let (i, p) = (c.group_index.get() as usize, g.positions.borrow());
                        format!("{i}:{},{}:{}", f(p.as_ref().unwrap()[i * 2]), f(p.as_ref().unwrap()[i * 2 + 1]), g.valid.get())
                    })
                );
                if let Some(sub) = c.command_controller.borrow().as_ref() {
                    let _ = write!(s, " sub={}", target(&sub.ai().target.borrow()));
                    if let Some(b) = sub.find_class::<BuilderAI>() {
                        let _ = write!(s, " assist={} following={} enemy={}", unit(&b.assist_following), unit(&b.following), target(&b.enemy.borrow()));
                    }
                    if let Some(b) = sub.find_class::<RepairAI>() {
                        let _ = write!(s, " avoid={} damaged={}", target(&b.avoid.borrow()), build(&b.damaged_target));
                    }
                }
            }
            event(s);
        }
    }

    fn top(&self) -> ElementRef {
        Core::scene().root().get_children().into_iter().rfind(|e| e.visible() && !self.is_base(e)).unwrap_or_else(|| Core::scene().root())
    }

    /// `#name`, `~drawable name` or the text of a label (a bundle key with `@`).
    fn find(&self, sel: &str) -> Option<ElementRef> {
        let text = sel.strip_prefix('@').map_or_else(|| sel.to_string(), |k| Core::bundle().get(k));
        let mut res: Option<ElementRef> = None;
        each(&self.top(), &mut |e| {
            if res.is_some() {
                return;
            }
            let ok = if let Some(n) = sel.strip_prefix('#') {
                e.name().as_deref() == Some(n)
            } else if let Some(d) = sel.strip_prefix('~') {
                e.find_class::<Image>().is_some_and(|i| with_dump(|s| s.drawable(&i.get_drawable())) == d)
            } else {
                e.find_class::<Label>().is_some_and(|l| l.get_text() == text)
            };
            if ok {
                res = Some(e.clone());
            }
        });
        res
    }

    fn clickable(&self) -> Vec<ElementRef> {
        let mut res = Vec::new();
        each(&self.top(), &mut |e| {
            if e.base().touchable.get() == Touchable::enabled && !e.find_class::<Button>().is_some_and(|b| b.is_disabled()) && e.find_class::<TextField>().is_none() && clicks(e) {
                res.push(e.clone());
            }
        });
        res
    }

    fn write(&mut self) {
        let root = Core::scene().root();
        let mut popups: Vec<ElementRef> = root.get_children().into_iter().filter(|e| e.visible() && !self.is_base(e)).collect();
        if self.top_only && popups.len() > 1 {
            popups.drain(..popups.len() - 1);
        }
        let tree = with_dump(|s| {
            for e in if popups.is_empty() { std::slice::from_ref(&root) } else { &popups } {
                s.element(e, 0, None, "");
            }
            std::mem::take(&mut s.out)
        });
        let mut events: String = scene_dump::take_events().iter().map(|e| format!("! {}\n", e.replace('\n', "\\n"))).collect();
        if self.clock {
            use arc_core::rt::scene_dump::num3;
            let t = arc_core::util::time::Time::get();
            events += &format!("! clock frame={} time={} global={} delta={}\n", Core::graphics().get_frame_id(), num3(t.time), num3(t.global_time), num3(t.delta));
        }
        if Vars::state().is_game() {
            events += &format!("! game {}\n", game());
        }
        for l in self.extra.drain(..) {
            events += &format!("# {l}\n");
        }
        if let Some(digits) = self.world.take() {
            events += &world_state(digits);
        }
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(format!("{}/dump.txt", self.out)).expect("dump.txt");
        write!(f, "=== {}\n{events}{tree}", self.name).expect("dump.txt");
        let shots = format!("{}/shots", self.out);
        if std::path::Path::new(&shots).exists() {
            let (w, h) = (Core::graphics().get_width(), Core::graphics().get_height());
            let pixels = arc_core::util::screen_utils::ScreenUtils::get_frame_buffer_pixels_area(0, 0, w, h, true);
            let pm = arc_core::graphics::pixmap::Pixmap::new(w, h);
            pm.pixels.as_mut_slice().copy_from_slice(&pixels);
            arc_core::graphics::pixmap_io::PixmapIO::write_png(&Fi::new(&format!("{shots}/{}.png", self.name.replace('/', "_"))), &pm);
        }
    }
}

/// The state of the game in one line.
fn game() -> String {
    use arc_core::rt::scene_dump::num;
    let (state, player, camera) = (Vars::state(), Vars::player(), Core::camera());
    let unit = player.unit().filter(|_| !player.dead()).map_or("dead".to_string(), |u| format!("{},{},{},{},{}", u.type_().mappable.name, num(u.x()), num(u.y()), num(u.rotation()), num(u.health())));
    let mut items = String::new();
    if let Some(i) = player.core().and_then(|c| c.items()) {
        i.each(|item, amount| items += &format!("{}:{amount},", item.mappable.name));
    }
    format!(
        "tick={} wave={} countdown={} enemies={} units={} builds={} bullets={} camera={},{},{},{} player={unit} items={items} id={} rand={:x}",
        num(state.tick as f32),
        state.wave,
        num(state.wavetime),
        state.enemies,
        Groups::unit().size(),
        Groups::build().size(),
        Groups::bullet().size(),
        num(camera.position.x),
        num(camera.position.y),
        num(camera.width),
        num(camera.height),
        crate::entities::entity_group::last_id(),
        Mathf::rand().get_state(0)
    )
}

/// Rounded half up, like `String.format`.
fn half_up(f: f32, digits: usize) -> String {
    let scale = 10f64.powi(digits as i32);
    let r = ((f as f64).abs() * scale + 0.5).floor() / scale;
    format!("{}{r:.digits$}", if f.is_sign_negative() { "-" } else { "" })
}

/// A target of an AI, for the events of `ai`.
fn target(t: &Option<Rc<dyn crate::gen_::Teamc>>) -> String {
    let Some(t) = t else { return "null".into() };
    if let Some(u) = t.as_unitc() {
        format!("unit#{}", u.id())
    } else if let Some(b) = t.as_buildingc() {
        format!("{}@{},{}", b.block().mappable.name, b.tile().x.get(), b.tile().y.get())
    } else {
        "other".into()
    }
}

/// The value of a configuration.
fn config(o: &Option<crate::io::type_io::JObj>) -> String {
    use crate::io::type_io::JObj;
    match o {
        None => "null".into(),
        Some(JObj::Content(c)) => c.find_class::<crate::ctype::mappable_content::MappableContent>().map_or("?".into(), |m| m.name.clone()),
        Some(JObj::UnitCommand(c)) => c.mappable.name.clone(),
        Some(JObj::Point2(p)) => format!("{}:{}", p.x, p.y),
        Some(JObj::Point2Array(a)) => a.iter().map(|p| format!("{}:{}", p.x, p.y)).collect::<Vec<_>>().join("/"),
        Some(JObj::Bytes(b)) => format!("bytes{}:{}", b.len(), b.iter().fold(1i32, |h, &x| h.wrapping_mul(31).wrapping_add(x as i8 as i32))),
        Some(JObj::Building(b)) => format!("{}:{}", b.tile().x.get(), b.tile().y.get()),
        Some(JObj::Str(s)) => s.replace(' ', "_").replace('\n', "/"),
        Some(JObj::Int(i)) => i.to_string(),
        Some(JObj::Bool(b)) => b.to_string(),
        Some(JObj::Float(f)) => arc_core::rt::java::float_to_string(*f),
        Some(JObj::Double(d)) => arc_core::rt::java::double_to_string(*d),
        Some(_) => "?".into(),
    }
}

fn plans<'a>(plans: impl Iterator<Item = &'a Rc<crate::entities::units::build_plan::BuildPlan>>) -> String {
    let each = |p: &Rc<crate::entities::units::build_plan::BuildPlan>| {
        format!("{},{},{},{}{},{},{}|", p.x.get(), p.y.get(), p.rotation.get(), p.block.get().map_or("null".into(), |b| b.block().mappable.name.clone()), if p.breaking.get() { ",break" } else { "" }, config(&p.config.borrow()), arc_core::rt::scene_dump::num3(p.anim_scale.get()))
    };
    format!("[{}]", plans.map(each).collect::<String>())
}

/// What the player does with the mouse, the keyboard or the fingers.
fn controls() -> String {
    use crate::input::{desktop_input::DesktopInput, mobile_input::{MobileInput, PayloadTarget}};
    use arc_core::rt::scene_dump::{num, num3};
    use std::fmt::Write;
    let input = Vars::control().input();
    let player = Vars::player();
    let unit = player.unit();
    let build = |b: &Option<Rc<dyn crate::gen_::Buildingc>>| target(&b.clone().map(|b| b as Rc<dyn crate::gen_::Teamc>));
    let of = |u: &Option<Rc<dyn crate::gen_::Unitc>>| target(&u.clone().map(|u| u as Rc<dyn crate::gen_::Teamc>));
    let c = Core::camera();
    let mut s = format!(
        "control block={} rot={} build={} auto={} drop={} command={} rect={} units={} buildings={} shooting={} boosting={} typing={} mouse={},{} move={} aim={} select={} line={} queue={} schem={} config={} inv={} plan={} spectate={} camera={},{},{} scale={}",
        InputHandler::block().map_or("null".into(), |b| b.block().mappable.name.clone()),
        input.rotation.get(),
        input.is_building.get(),
        input.build_was_auto_paused.get(),
        input.dropping_item.get(),
        input.command_mode.get(),
        if input.command_rect.get() { format!("{},{}", num(input.command_rect_x.get()), num(input.command_rect_y.get())) } else { "-".into() },
        input.selected_units.borrow().iter().map(|u| u.id().to_string()).collect::<Vec<_>>().join(","),
        input.command_buildings.borrow().iter().map(|b| format!("{},{}", b.tile().x.get(), b.tile().y.get())).collect::<Vec<_>>().join("|"),
        player.shooting(),
        player.boosting(),
        player.typing(),
        num3(player.mouse_x()),
        num3(player.mouse_y()),
        unit.as_ref().map_or("-".into(), |u| format!("{:x},{:x},{:x}", u.vel().x.to_bits(), u.vel().y.to_bits(), u.rotation().to_bits())),
        unit.as_ref().map_or("-".into(), |u| format!("{},{} mine={}", num3(u.aim_x()), num3(u.aim_y()), u.mine_tile().as_ref().map_or("-".into(), |t| format!("{},{}", t.x.get(), t.y.get())))),
        plans(input.select_plans.borrow().iter()),
        plans(input.line_plans.borrow().iter()),
        unit.as_ref().map_or("-".into(), |u| plans(u.plans().iter())),
        input.last_schematic.borrow().as_ref().map_or("-".into(), |s| format!("{}x{}:{}", s.width, s.height, s.tiles.len())),
        if input.config.is_shown() { build(&input.config.get_selected()) } else { "-".into() },
        build(&input.inv.current()),
        input.plan_config.is_visible(),
        of(&input.spectating.borrow()),
        num3(c.position.x),
        num3(c.position.y),
        num3(c.width),
        num3(Vars::renderer().targetscale.get()),
    );
    if MobileInput::is(&input) {
        let m = MobileInput::of(&input);
        let _ = write!(
            s,
            " mode={:?} line={},{},{},{},{} selecting={} lines={} schematics={} rebuild={} next={} down={} manual={} shift={},{} target={} payload={} tapped={},{} removals={} placed={}",
            m.mode.get(),
            m.line_start_x.get(),
            m.line_start_y.get(),
            m.last_line_x.get(),
            m.last_line_y.get(),
            num3(m.line_scale.get()),
            m.selecting.get(),
            m.line_mode.get(),
            m.schematic_mode.get(),
            m.rebuild_mode.get(),
            m.queue_command_mode.get(),
            m.down.get(),
            m.manual_shooting.get(),
            num3(m.shift_delta_x.get()),
            num3(m.shift_delta_y.get()),
            target(&m.target.borrow()),
            match &*m.payload_target.borrow() {
                None => "null".into(),
                Some(PayloadTarget::Pos(v)) => format!("{},{}", num3(v.x), num3(v.y)),
                Some(PayloadTarget::Unit(u)) => of(&Some(u.clone())),
                Some(PayloadTarget::Building(b)) => build(&Some(b.clone())),
            },
            of(&m.unit_tapped.borrow()),
            build(&m.building_tapped.borrow()),
            plans(m.removals.borrow().iter()),
            m.last_placed.borrow().as_ref().map_or("-".into(), |p| format!("{},{}", p.x.get(), p.y.get())),
        );
    } else {
        let d = DesktopInput::of(&input);
        let _ = write!(
            s,
            " mode={:?} sel={},{} schematic={},{},{},{} last={},{} splan={} deleting={} shoot={} panning={} moved={} group={}",
            d.mode.get(),
            d.select_x.get(),
            d.select_y.get(),
            d.schem_x.get(),
            d.schem_y.get(),
            d.schematic_x.get(),
            d.schematic_y.get(),
            d.last_line_x.get(),
            d.last_line_y.get(),
            d.splan.borrow().as_ref().map_or("-".into(), |p| format!("{},{}", p.x.get(), p.y.get())),
            d.deleting.get(),
            d.should_shoot.get(),
            d.panning.get(),
            d.moved_plan.get(),
            d.last_ctrl_group.get(),
        );
    }
    s
}

/// the variables of a processor
pub fn logic_vars(l: &crate::world::blocks::logic::logic_block::LogicBuild) -> String {
    use std::fmt::Write;
    let mut s = String::from("vars=");
    let e = l.executor.borrow();
    for v in e.vars.iter().map(|v| v.borrow()).filter(|v| !v.constant) {
        let value = if v.isobj { crate::logic::l_executor::PrintI::to_string(v.objval.as_ref()).replace(' ', "_") } else { arc_core::rt::java::double_to_string(v.numval) };
        let _ = write!(s, "{}:{value}|", v.name);
    }
    let _ = write!(s, " text={} graphics={}", String::from_utf16_lossy(&e.text_buffer).replace(' ', "_").replace('\n', "/"), e.graphics_buffer.len());
    s
}

/// Every unit and building, sorted by place.
fn world_state(digits: usize) -> String {
    use arc_core::rt::scene_dump::{num, num3};
    use std::fmt::Write;
    let prec = |f: f32| half_up(f, digits);
    let mut lines: Vec<String> = Vec::new();
    for u in Groups::unit().iter() {
        let (stack, vel) = (u.stack().clone(), *u.vel());
        lines.push(format!(
            "U {} {} {},{} rot={} hp={} shield={} item={}:{} vel={},{} plans={} elev={} speed={} floor={} drag={}",
            u.type_().mappable.name,
            u.team().id,
            prec(u.x()),
            prec(u.y()),
            prec(u.rotation()),
            num(u.health()),
            num(u.shield()),
            stack.item.mappable.name,
            stack.amount,
            if digits > 3 { prec(vel.x) } else { num3(vel.x) },
            if digits > 3 { prec(vel.y) } else { num3(vel.y) },
            u.plans().len(),
            num3(u.elevation()),
            num3(u.speed()),
            num3(u.floor_speed_multiplier()),
            num3(u.drag())
        ));
        if WRITE_BYTES.get() {
            *lines.last_mut().unwrap() += &hex(|w| crate::gen_::Entityc::write(&*u, w));
        }
    }
    for b in Groups::build().iter() {
        let t = b.tile();
        let mut s = format!(
            "B {} {},{} {} rot={} hp={} eff={} warmup={} progress={}",
            b.block().mappable.name,
            t.x.get(),
            t.y.get(),
            b.team().id,
            b.rotation(),
            num(b.health()),
            num3(b.efficiency()),
            num3(b.warmup()),
            num3(b.progress())
        );
        if let Some(t) = b.find_class::<crate::world::blocks::defense::turrets::base_turret::BaseTurretBuild>() {
            let _ = write!(s, " aim={}", prec(t.turret_rotation.get()));
        }
        if let Some(l) = b.find_class::<crate::world::blocks::logic::logic_block::LogicBuild>() {
            let _ = write!(s, " {}", logic_vars(l));
        }
        if let Some(m) = b.find_class::<crate::world::blocks::logic::memory_block::MemoryBuild>() {
            s += " memory=";
            for (k, v) in m.describe() {
                let _ = write!(s, "{k}:{}|", v.replace(' ', "_"));
            }
        }
        if let Some(m) = b.find_class::<crate::world::blocks::logic::message_block::MessageBuild>() {
            s += &format!(" message={}", String::from_utf16_lossy(&m.message.borrow()).replace(' ', "_").replace('\n', "/"));
        }
        if let Some(i) = b.items().filter(|i| i.any()) {
            s += " items=";
            i.each(|item, amount| s += &format!("{}:{amount},", item.mappable.name));
        }
        if let Some(l) = b.liquids().filter(|l| l.current_amount() > 0.0) {
            let _ = write!(s, " liquid={}:{}", l.current().mappable.name, num3(l.current_amount()));
        }
        if let Some(p) = b.power() {
            let _ = write!(s, " power={},links{}", num3(p.status.get()), p.links.size());
        }
        if WRITE_BYTES.get() {
            s += &hex(|w| b.write_all(w));
        }
        lines.push(s);
    }
    for b in Groups::bullet().iter() {
        lines.push(format!("b {} {},{} damage={} time={}", b.team().id, prec(b.x()), prec(b.y()), num(b.damage()), num(b.time())));
    }
    lines.sort();
    lines.iter().map(|l| format!("# {l}\n")).collect()
}

fn hex(write: impl FnOnce(&mut arc_core::util::io::writes::Writes)) -> String {
    let mut out = Vec::new();
    write(&mut arc_core::util::io::writes::Writes::new(arc_core::rt::jio::DataOutputStream::new(&mut out)));
    out.iter().fold(" data=".to_string(), |s, b| s + &format!("{b:02x}"))
}

/// Calls `f` for the visible elements of a tree.
fn each(e: &ElementRef, f: &mut dyn FnMut(&ElementRef)) {
    if !e.visible() {
        return;
    }
    f(e);
    for c in e.get_children() {
        each(&c, f);
    }
}

fn clicks(e: &ElementRef) -> bool {
    e.get_listeners().iter().any(|l| l.as_click_listener().is_some())
}

/// The class of an element and its first text or image.
fn describe(e: &ElementRef) -> String {
    let mut res = String::new();
    each(e, &mut |c| {
        if res.is_empty() {
            if let Some(l) = c.find_class::<Label>() {
                res = format!("\"{}\"", l.get_text().replace('\\', "\\\\").replace('\n', "\\n"));
            } else if let Some(i) = c.find_class::<Image>() {
                res = with_dump(|s| s.drawable(&i.get_drawable()));
            }
        }
    });
    format!("{} {res}", scene_dump::class_name(&**e))
}

/// A dump with the names of the fonts, icons and style drawables of the game.
fn with_dump<R>(f: impl FnOnce(&mut SceneDump) -> R) -> R {
    let ptr = |d: &DrawableRef| Rc::as_ptr(d) as *const ();
    let styles = [
        (Styles::black(), "black"),
        (Styles::black9(), "black9"),
        (Styles::black8(), "black8"),
        (Styles::black6(), "black6"),
        (Styles::black5(), "black5"),
        (Styles::black3(), "black3"),
        (Styles::none(), "none"),
        (Styles::gray_panel(), "grayPanel"),
        (Styles::gray_panel_dark(), "grayPanelDark"),
        (Styles::flat_down(), "flatDown"),
        (Styles::flat_over(), "flatOver"),
        (Styles::accent_drawable(), "accentDrawable"),
    ];
    let mut names: std::collections::HashMap<*const (), String> = styles.iter().map(|(d, n)| (ptr(d), n.to_string())).collect();
    Icon::icons().each(|name, d| {
        names.insert(ptr(d), name.clone());
    });
    let fonts = [
        (Fonts::def(), "def"),
        (Fonts::outline(), "outline"),
        (Fonts::icon(), "icon"),
        (Fonts::icon_large(), "iconLarge"),
        (Fonts::tech(), "tech"),
        (Fonts::logic(), "logic"),
        (Fonts::monospace(), "monospace"),
    ];
    let mut dump = SceneDump {
        out: String::new(),
        font_name: &|f| fonts.iter().find(|(o, _)| Rc::ptr_eq(o, f)).map(|(_, n)| n.to_string()),
        drawable_name: &|d| names.get(&ptr(d)).cloned(),
        extra: &|e| e.find_class::<crate::ui::bar::Bar>().map(|b| ("bar", b.describe())),
    };
    f(&mut dump)
}
