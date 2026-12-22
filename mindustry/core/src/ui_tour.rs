//! Drives the game through a list of screens and writes the element tree of each one (no Java equivalent). `oracle/uicheck/UiTour.java` does the same
//! with the original game; `tools/ui-compare.sh` runs both and prints the differences.
//!
//! `MINDUSTRY_UI_TOUR=<steps file>` and `MINDUSTRY_UI_TOUR_OUT=<folder>`: the trees are written in `<folder>/dump.txt` (and screenshots in
//! `<folder>/shots` if that folder exists). Run it with `ARC_FIXED_DELTA=0.016666668`, so that every frame lasts as long as in the other game.
//!
//! One step per line: `name = action; action; …`. Before a step the game goes back to the main menu, without dialog, unless the name starts with
//! `+` (only the dialogs are closed); a name that starts with `*` is replaced by one step for each clickable element of the screen (`name/0`, `name/1`…). Actions:
//! `show:<field of UI>`, `click:<text|@key|#name|~drawable>`, `nth:<n>` (the n-th clickable element), `type:<n>=<text>` (n-th text field),
//! `choose:<path>` (the answer of the next file chooser), `clip:<text>` (clipboard), `set:<setting>=<value>`, `unlock:<content|all>`, `content:<type>/<name>`, `contents:<type>` (one step for each
//! content), `play:<map>`, `sector:<planet>-<id>`, `preset:<name>`, `skipland`, `pause`, `give:<n>`, `build:<block>,<dx>,<dy>` (from the core),
//! `config:<block>,<dx>,<dy>`, `display:<dx>,<dy>` (the panel of a hovered building), `displays:<dx>,<dy>` and `configs:<dx>,<dy>` (one step for each
//! block), `unit:<name>` (spawns it and shows its panel), `units:` (one step for each unit), `select:<block>`, `key:<key>`, `mouse:<x>,<y>`,
//! `wait:<frames>`.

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
use crate::gen_::Icon;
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
}

thread_local! {
    static TOUR: RefCell<Option<Tour>> = const { RefCell::new(None) };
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
    let parent = Log::logger();
    Log::set_logger(move |level: LogLevel, text: &str| {
        parent.log(level, text);
        if level == LogLevel::err || level == LogLevel::warn {
            let text = Strings::strip_colors(text);
            scene_dump::record(|| format!("log {level} {}", text.split('\n').next().unwrap_or("")));
        }
    });
    Some(Tour { steps, out, index: 0, actions: None, action: 0, name: String::new(), wait: 30, base: Core::scene().root().get_children(), finished: false })
}

fn event(text: String) {
    scene_dump::record(|| text);
}

impl Tour {
    fn frame(&mut self) {
        self.wait -= 1;
        if self.wait >= 0 {
            return;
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
            self.actions = Some(actions.trim().split(';').map(|a| a.trim().to_string()).collect());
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
                self.frame();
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
            let more: Vec<String> = (0..self.clickable().len()).map(|i| format!("{base}/{i} = {}; nth:{i}", actions.join("; "))).collect();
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
        InputHandler::set_block(None);
        Core::scene().unfocus_all();
        scene_dump::set_clipboard(None);
        Mathf::rand().set_seed(7);
    }

    fn close_popups(&self) {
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
                let e = self.clickable()[arg.parse::<usize>().unwrap()].clone();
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
            "clip" => scene_dump::set_clipboard(Some(arg.to_string())),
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
            "contents" => {
                let list: Vec<String> =
                    Vars::content().get_by(ContentType::value_of(arg).unwrap()).clone().into_iter().filter_map(|c| c.as_unlockable()).map(|u| format!("content/{arg}/{0} = content:{arg}/{0}", u.name)).collect();
                self.steps.splice(self.index..self.index, list);
            }
            "play" => {
                let map = Vars::maps().by_name(arg).expect("NullPointerException: map");
                Vars::control().play_map_playtest(map.clone(), map.rules(), true);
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
                let ty = Vars::content().get_by_name(ContentType::unit, Some(arg)).expect("NullPointerException: unit");
                let ty = ty.find_class::<crate::type_::unit_type::UnitType>().unwrap();
                let core = Vars::player().core().unwrap();
                let unit = ty.spawn(Vars::player().team(), core.x() + 80.0, core.y());
                let table = Table::create();
                table.set_fill_parent(true);
                unit.display(&table);
                Core::scene().add(table);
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
            _ => panic!("RuntimeException: unknown action {a}"),
        }
    }

    /// The last visible thing added to the scene, or its root.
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
        let popups: Vec<ElementRef> = root.get_children().into_iter().filter(|e| e.visible() && !self.is_base(e)).collect();
        let tree = with_dump(|s| {
            for e in if popups.is_empty() { std::slice::from_ref(&root) } else { &popups } {
                s.element(e, 0, None, "");
            }
            std::mem::take(&mut s.out)
        });
        let events: String = scene_dump::take_events().iter().map(|e| format!("! {}\n", e.replace('\n', "\\n"))).collect();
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
