// port of: Mindustry-160.8/core/src/mindustry/editor/MapEditorDialog.java

//! Deferred: the "publish on the workshop" button (Steam is not a target).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::input::key_code::KeyCode;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::element::{Element, ElementExt};
use arc_core::scene::ui::button_group::ButtonGroup;
use arc_core::scene::ui::dialog::{Dialog, DialogVt};
use arc_core::scene::ui::image_button::ImageButton;
use arc_core::scene::ui::label::Label;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::scene::ui::slider::Slider;
use arc_core::util::align::Align;
use arc_core::util::log::Log;
use arc_core::util::os::OS;
use arc_core::util::strings::Strings;
use arc_core::util::time::Time;

use crate::ctype::unlockable_content::UnlockableExt;
use crate::editor::editor_tool::EditorTool;
use crate::editor::map_editor::MapEditor;
use crate::editor::map_generate_dialog::MapGenerateDialog;
use crate::editor::map_info_dialog::MapInfoDialog;
use crate::editor::sector_generate_dialog::SectorGenerateDialog;
use crate::editor::map_load_dialog::MapLoadDialog;
use crate::editor::map_resize_dialog::MapResizeDialog;
use crate::editor::map_view::MapView;
use crate::game::rules::Rules;
use crate::gen_::{Groups, Icon, Tex};
use crate::graphics::pal::Pal;
use crate::io::map_io::MapIO;
use crate::maps::map::Map;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::dialogs::map_play_dialog::MapPlayDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

struct State {
    view: Rc<MapView>,
    info_dialog: Rc<MapInfoDialog>,
    generate_dialog: Rc<MapGenerateDialog>,
    sector_gen_dialog: Rc<SectorGenerateDialog>,
    load_dialog: RefCell<Option<MapLoadDialog>>,
    resize_dialog: RefCell<Option<MapResizeDialog>>,
    playtest_dialog: MapPlayDialog,
    pane: RefCell<Option<Rc<ScrollPane>>>,
    menu: Rc<BaseDialog>,
    block_selection: RefCell<Option<Rc<Table>>>,
    last_saved_rules: RefCell<Option<Rules>>,
    /// currently never read
    saved: Cell<bool>,
    shown_with_map: Cell<bool>,
}

/// `MapEditorDialog`
pub struct MapEditorDialog {
    pub dialog: Rc<Dialog>,
    s: Rc<State>,
}

impl MapEditorDialog {
    /// `show()` and `hide()` are immediate
    const DVT: DialogVt = DialogVt {
        show: |e: &dyn Element| {
            e.find_class::<Dialog>().expect("Dialog").show_action(&Core::scene(), Some(Actions::sequence(vec![Actions::alpha(1.0)])));
        },
        hide: |e: &dyn Element| e.find_class::<Dialog>().expect("Dialog").hide_action(Some(Actions::sequence(vec![Actions::alpha(0.0)]))),
        ..Dialog::DVT
    };

    /// `new MapEditorDialog()`
    pub fn new() -> Rc<MapEditorDialog> {
        let dialog = Dialog::new("");
        dialog.set_dialog_vt(&Self::DVT);
        dialog.set_background(Some(Styles::black()));

        let menu = BaseDialog::new("@menu");
        menu.add_close_button();

        let s = Rc::new(State {
            view: MapView::new(),
            info_dialog: MapInfoDialog::new(),
            generate_dialog: MapGenerateDialog::new(true),
            sector_gen_dialog: SectorGenerateDialog::new(),
            load_dialog: RefCell::new(None),
            resize_dialog: RefCell::new(None),
            playtest_dialog: MapPlayDialog::new(),
            pane: RefCell::new(None),
            menu: menu.clone(),
            block_selection: RefCell::new(None),
            last_saved_rules: RefCell::new(None),
            saved: Cell::new(false),
            shown_with_map: Cell::new(false),
        });
        let this = Rc::new(MapEditorDialog { dialog: dialog.clone(), s: s.clone() });

        let swidth = 180.0;

        {
            let (s2, menu2) = (s.clone(), menu.clone());
            menu.cont.table_cons(move |t| {
                t.defaults().size_wh(swidth, 60.0).pad_bottom(5.0).pad_right(5.0).pad_left(5.0);

                {
                    let s3 = s2.clone();
                    t.button_image("@editor.savemap", Icon::save(), Rc::new(move || {
                        Self::save(&s3);
                    }));
                }

                {
                    let (s3, m3) = (s2.clone(), menu2.clone());
                    t.button_image("@editor.mapinfo", Icon::pencil(), Rc::new(move || {
                        s3.info_dialog.show();
                        m3.hide();
                    }));
                }

                t.row();

                {
                    let (s3, m3) = (s2.clone(), menu2.clone());
                    t.button_image("@editor.generate", Icon::terrain(), Rc::new(move || {
                        let g = s3.generate_dialog.clone();
                        let g2 = g.clone();
                        g.show(Rc::new(move |filters| g2.apply_to_editor(filters)));
                        m3.hide();
                    }));
                }

                {
                    let (s3, m3) = (s2.clone(), menu2.clone());
                    t.button_image("@editor.resize", Icon::resize(), Rc::new(move || {
                        if let Some(r) = s3.resize_dialog.borrow().as_ref() {
                            r.show();
                        }
                        m3.hide();
                    }));
                }

                t.row();

                {
                    let (s3, m3) = (s2.clone(), menu2.clone());
                    t.button_image("@editor.import", Icon::download(), Rc::new(move || {
                        let (s4, m4) = (s3.clone(), m3.clone());
                        Self::create_dialog(
                            &m4,
                            "@editor.import",
                            vec![
                                (
                                    "@editor.importmap",
                                    "@editor.importmap.description",
                                    Icon::download(),
                                    Rc::new({
                                        let s5 = s4.clone();
                                        move || {
                                            if let Some(l) = s5.load_dialog.borrow().as_ref() {
                                                l.show();
                                            }
                                        }
                                    }) as Rc<dyn Fn()>,
                                ),
                                (
                                    "@editor.importfile",
                                    "@editor.importfile.description",
                                    Icon::file(),
                                    Rc::new(move || {
                                        crate::ui::file_chooser::FileChooser::open(&[Vars::mapExtension]).submit(Rc::new(move |file| {
                                            Vars::ui().load_and(move || {
                                                let file = file.clone();
                                                try_catch_map_error(Rc::new(move || {
                                                    if MapIO::is_image(&file) {
                                                        Vars::ui().show_info("@editor.errorimage");
                                                    } else {
                                                        match MapIO::create_map(&file, true) {
                                                            Ok(m) => Vars::editor().begin_edit_map(&m),
                                                            Err(e) => panic!("{e}"),
                                                        }
                                                    }
                                                }));
                                            });
                                        }));
                                    }),
                                ),
                                (
                                    "@editor.importimage",
                                    "@editor.importimage.description",
                                    Icon::fileImage(),
                                    Rc::new(move || {
                                        crate::ui::file_chooser::FileChooser::open(&["png"]).submit(Rc::new(move |file| {
                                            Vars::ui().load_and(move || {
                                                let r = arc_core::rt::throwable::try_catch(|| {
                                                    let pixmap = arc_core::graphics::pixmap::Pixmap::new_file(&file);
                                                    // if you want to bypass the limit, use mods or the console; larger maps are not supported
                                                    if pixmap.width > MapResizeDialog::maxSize || pixmap.height > MapResizeDialog::maxSize {
                                                        panic!("Image is too large (maximum size is {0}x{0})", MapResizeDialog::maxSize);
                                                    }
                                                    Vars::editor().begin_edit_pixmap(&pixmap);
                                                });
                                                if let Err(e) = r {
                                                    Log::err_throwable(&e);
                                                    Vars::ui().show_exception("@editor.errorload", e);
                                                }
                                            });
                                        }));
                                    }),
                                ),
                            ],
                        );
                    }));
                }

                {
                    let m3 = menu2.clone();
                    t.button_image("@editor.export", Icon::upload(), Rc::new(move || {
                        Self::create_dialog(
                            &m3,
                            "@editor.export",
                            vec![
                                (
                                    "@editor.exportfile",
                                    "@editor.exportfile.description",
                                    Icon::file(),
                                    Rc::new(|| {
                                        let name = Vars::editor().tags.borrow().get(&"name".to_string()).cloned().unwrap_or_else(|| "unknown".to_string());
                                        crate::ui::file_chooser::FileChooser::export(
                                            &name,
                                            Vars::mapExtension,
                                            Rc::new(|file| {
                                                let map = Vars::editor().create_map(file.clone());
                                                MapIO::write_map(file, &map).map_err(|e| e.to_string())
                                            }),
                                        );
                                    }) as Rc<dyn Fn()>,
                                ),
                                (
                                    "@editor.exportimage",
                                    "@editor.exportimage.description",
                                    Icon::fileImage(),
                                    Rc::new(|| {
                                        let name = Vars::editor().tags.borrow().get(&"name".to_string()).cloned().unwrap_or_else(|| "unknown".to_string());
                                        crate::ui::file_chooser::FileChooser::export(
                                            &name,
                                            "png",
                                            Rc::new(|file| {
                                                let out = MapIO::write_image(&Vars::editor().tiles());
                                                file.write_png(&out);
                                                Ok(())
                                            }),
                                        );
                                    }),
                                ),
                            ],
                        );
                    }));
                }

                t.row();

                {
                    let (s3, d3) = (s2.clone(), Rc::downgrade(&s2.menu));
                    t.button_image("@editor.ingame", Icon::right(), Rc::new(move || {
                        if let Some(d) = d3.upgrade() {
                            d.hide();
                        }
                        Self::edit_in_game(&s3);
                    }));
                }

                {
                    let s3 = s2.clone();
                    t.button_image("@editor.playtest", Icon::play(), Rc::new(move || Self::playtest(&s3)));
                }
            });
        }

        menu.cont.row();

        {
            let (s2, m2) = (s.clone(), menu.clone());
            menu.cont
                .button_image(
                    "@editor.sectorgenerate",
                    Icon::terrain(),
                    Rc::new(move || {
                        m2.hide();
                        s2.sector_gen_dialog.show();
                    }),
                )
                .pad_top(-3.0)
                .size_wh(swidth * 2.0 + 10.0, 60.0);
        }

        menu.cont.row();

        // this is gated behind a property, because it's (1) not useful to most people, (2) confusing and (3) may crash or otherwise bug out
        if OS::has_prop("mindustry.editor.simulate.button") {
            let m2 = menu.clone();
            menu.cont
                .button_image(
                    "Simulate",
                    Icon::logic(),
                    Rc::new(move || {
                        m2.hide();
                        Self::show_simulate();
                    }),
                )
                .size_wh(swidth * 2.0 + 10.0, 60.0);

            menu.cont.row();
        }

        {
            let (s2, m2) = (s.clone(), menu.clone());
            menu.cont
                .button_image(
                    "@quit",
                    Icon::exit(),
                    Rc::new(move || {
                        Self::try_exit(&s2);
                        m2.hide();
                    }),
                )
                .pad_top(1.0)
                .size_wh(swidth * 2.0 + 10.0, 60.0);
        }

        {
            let s2 = s.clone();
            *s.resize_dialog.borrow_mut() = Some(MapResizeDialog::new(Rc::new(move |width, height, shift_x, shift_y| {
                let e = Vars::editor();
                if !(e.width() == width && e.height() == height && shift_x == 0 && shift_y == 0) {
                    Vars::ui().load_and(move || {
                        Vars::editor().resize(width, height, shift_x, shift_y);
                    });
                }
                let _ = &s2;
            })));
        }

        *s.load_dialog.borrow_mut() = Some(MapLoadDialog::new(Rc::new(|map| {
            Vars::ui().load_and(move || {
                let map = map.clone();
                let r = arc_core::rt::throwable::try_catch(|| Vars::editor().begin_edit_map(&map));
                if let Err(e) = r {
                    Log::err_throwable(&e);
                    Vars::ui().show_exception("@editor.errorload", e);
                }
            });
        })));

        dialog.set_fill_parent(true);

        dialog.clear_children();
        dialog.margin(0.0);

        {
            let this2 = Rc::downgrade(&this);
            dialog.update(Rc::new(move || {
                let Some(this) = this2.upgrade() else { return };
                if this.dialog.has_keyboard() {
                    Self::do_input(&this.s);
                }
            }));
        }

        {
            let s2 = s.clone();
            dialog.shown(Rc::new(move || {
                s2.saved.set(true);
                if !Core::settings().get_bool("landscape") {
                    Vars::platform().begin_force_landscape();
                }
                Vars::editor().clear_op();
                Core::scene().set_scroll_focus(Some(s2.view.clone() as _));
                if !s2.shown_with_map.get() {
                    // clear units, rules and other unnecessary stuff
                    Vars::logic().reset();
                    Vars::state().rules = Rules::default();
                    Vars::editor().begin_edit(200, 200);
                }
                s2.shown_with_map.set(false);

                Time::run_task(10.0, || Vars::platform().update_rpc());
            }));
        }

        dialog.hidden(Rc::new(|| {
            Vars::editor().clear_op();
            Vars::platform().update_rpc();
            if !Core::settings().get_bool("landscape") {
                Vars::platform().end_force_landscape();
            }
        }));

        {
            let (s2, d2) = (s.clone(), dialog.clone());
            dialog.shown(Rc::new(move || Self::build(&d2, &s2)));
        }

        this
    }

    /// The dialog of the `Simulate` button: runs every building of the map for some seconds.
    fn show_simulate() {
        let dialog = BaseDialog::new("Simulate");

        let seconds = Rc::new(Cell::new(60));

        dialog.cont.add_str("Seconds: ");
        {
            let s2 = seconds.clone();
            dialog
                .cont
                .field(Some(&seconds.get().to_string()), Some(Rc::new(move |text: String| s2.set(Strings::parse_int_or(&text, 1)))))
                .valid(Rc::new(|s| (Strings::parse_int_or(s, 9999999) as f32) < 10.0 * 60.0));
        }

        dialog.add_close_button();

        let d2 = Rc::downgrade(&dialog);
        dialog
            .buttons
            .button_image(
                "@ok",
                Icon::ok(),
                Rc::new(move || {
                    let seconds = seconds.get();
                    Vars::ui().load_and(move || Self::simulate(seconds));

                    if let Some(d) = d2.upgrade() {
                        d.hide();
                    }
                }),
            )
            .size_wh(210.0, 64.0);

        dialog.show();
    }

    fn simulate(seconds: i32) {
        let delta_scl = 2.0f32;
        let steps = Mathf::ceil(seconds as f32 * 60.0 / delta_scl);
        let old_delta = Time::get().delta;
        Time::get().delta = delta_scl;

        let mut builds = Vec::new();
        Time::clear();

        Vars::world().tiles().each_tile(|t| {
            if let Some(build) = t.build() {
                if t.is_center() && t.block().update.get() && build.allow_update() {
                    builds.push(build.clone());
                    build.update_proximity();
                }
            }
        });

        for _ in 0..steps {
            for data in Vars::state().teams.get_active() {
                let core = if data.team.rules().fill_items { data.cores.borrow().first().cloned() } else { None };
                if let Some(core) = core {
                    for item in Vars::content().items() {
                        if item.is_on_planet(Vars::state().get_planet()) && !item.is_hidden() {
                            core.items().as_ref().unwrap().set(item, core.get_maximum_accepted(item));
                        }
                    }
                }
            }
            Time::update();
            for build in &builds {
                build.update();
            }
            Groups::power_graph().update();
            Groups::bullet().update(); // needed for mass drivers...
        }

        // spawned units will cause havoc, so clear them
        Groups::unit().clear();

        Time::clear();
        Time::get().delta = old_delta;
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }

    /// `hide()`
    pub fn hide(&self) {
        self.dialog.hide();
    }

    /// `isShown()`
    pub fn is_shown(&self) -> bool {
        self.dialog.is_shown()
    }

    /// `resumeEditing()`
    pub fn resume_editing(&self) {
        Vars::state().set(crate::core::game_state::State::menu);
        self.s.shown_with_map.set(true);
        self.show();
        Vars::state().rules = self.s.last_saved_rules.borrow_mut().take().unwrap_or_default();
        self.s.saved.set(false);
        Vars::editor().renderer.recache();
    }

    /// `editInGame()`
    fn edit_in_game(s: &Rc<State>) {
        s.menu.hide();
        let s = s.clone();
        Vars::ui().load_and(move || {
            *s.last_saved_rules.borrow_mut() = Some(Vars::state().rules.clone());
            if let Some(e) = Vars::ui().editor.borrow().as_ref() {
                e.hide();
            }
            // only reset the player; logic.reset() will clear entities, which we do not want
            Vars::state().teams = crate::game::teams::Teams::new();
            Vars::player().reset();
            {
                let mut rules = s.last_saved_rules.borrow().clone().unwrap_or_default();
                crate::game::gamemode::Gamemode::editor.apply(&mut rules);
                rules.limit_map_area = false;
                rules.sector = None.into();
                rules.fog = false;
                Vars::state().rules = rules;
            }
            let map = Map::new_tags(arc_core::struct_::string_map::StringMap::of(&[
                ("name", &"Editor Playtesting"),
                ("width", &Vars::editor().width()),
                ("height", &Vars::editor().height()),
            ]));
            Vars::state().map = Some(map);
            Vars::state().set(crate::core::game_state::State::playing);
            Vars::world().end_map_load();
            Vars::player().clear_unit();

            let units: Vec<_> = Groups::unit().iter().collect();
            for unit in units {
                if unit.spawned_by_core() {
                    unit.remove();
                }
            }

            Groups::weather().clear();
            Vars::logic().play();

            let center = s.view.project(Core::graphics().get_width() as f32 / 2.0, Core::graphics().get_height() as f32 / 2.0);

            let best = Vars::player().best_core();
            let ts = Vars::tilesize as f32;
            Vars::player().set(center.x as f32 * ts, center.y as f32 * ts);
            let ty: &'static dyn crate::type_::unit_type::UnitTypeT = match &best {
                Some(b) => (b.block() as &dyn crate::ctype::content::ContentT)
                    .find_class::<crate::world::blocks::storage::core_block::CoreBlock>()
                    .and_then(|c| c.unit_type.get())
                    .unwrap_or_else(crate::content::unit_types::UnitTypes::alpha),
                None => {
                    if Vars::state().rules.has_env(crate::world::meta::env::Env::scorching) {
                        crate::content::unit_types::UnitTypes::evoke()
                    } else {
                        crate::content::unit_types::UnitTypes::alpha()
                    }
                }
            };
            let (px, py) = (Vars::player().x(), Vars::player().y());
            let unit = ty.spawn(Vars::editor().draw_team.get(), px, py);
            unit.set_spawned_by_core(true);
            Vars::player().set_unit(Some(unit.clone()));
            Vars::player().set(unit.x(), unit.y());

            Core::camera().position.set_xy(unit.x(), unit.y());
        });
    }

    /// `resumeAfterPlaytest(Map map)`
    pub fn resume_after_playtest(&self, map: &Rc<Map>) {
        self.begin_edit_map(&map.file);
    }

    /// `playtest()`
    fn playtest(s: &Rc<State>) {
        s.menu.hide();
        let map = Self::save(s);

        if let Some(map) = map {
            // skip dialog, play immediately when shift clicked
            if Core::input().shift() {
                if let Some(e) = Vars::ui().editor.borrow().as_ref() {
                    e.hide();
                }
                // auto pick best fit
                use crate::game::gamemode::Gamemode;
                let mode = if Gamemode::survival.valid(&map) {
                    Gamemode::survival
                } else if Gamemode::attack.valid(&map) {
                    Gamemode::attack
                } else {
                    Gamemode::sandbox
                };
                Vars::control().play_map_playtest(map.clone(), map.apply_rules(mode), true);
            } else {
                let w = Rc::downgrade(&Vars::ui().editor.borrow().clone().expect("editor"));
                s.playtest_dialog.set_play_listener(Some(Rc::new(move || {
                    if let Some(e) = w.upgrade() {
                        e.hide();
                    }
                })));
                s.playtest_dialog.show_playtesting(map, true);
            }
        }
    }

    /// `save()`
    pub fn save_map(&self) -> Option<Rc<Map>> {
        Self::save(&self.s)
    }

    fn save(s: &Rc<State>) -> Option<Rc<Map>> {
        let is_editor = Vars::state().rules.editor;
        {
            let rules = &mut Vars::state().rules;
            rules.editor = false;
            rules.allow_edit_rules = false;
            rules.objective_flags.clear();
            for o in rules.objectives.all.iter() {
                crate::game::map_objectives::with_objective(o, |o| o.reset());
            }
        }
        Vars::state().stats = crate::game::game_stats::GameStats::default();
        let name = Vars::editor().tags.borrow().get(&"name".to_string()).cloned().unwrap_or_default().trim().to_string();
        let rules_json = crate::io::json_io::JsonIO::write(&arc_core::rt::reflect::Value::obj(Vars::state().rules.clone()));
        {
            let mut tags = Vars::editor().tags.borrow_mut();
            tags.put("rules".to_string(), rules_json);
            tags.remove(&"width".to_string());
            tags.remove(&"height".to_string());
        }

        Vars::player().clear_unit();

        // remove player unit
        let unit = Groups::unit().iter().find(|u| u.spawned_by_core());
        if let Some(unit) = unit {
            unit.remove();
        }

        let mut returned = None;

        if name.is_empty() {
            s.info_dialog.show();
            arc_core::rt::main_post::post(|| Vars::ui().show_error_message("@editor.save.noname"));
        } else {
            let map = Vars::maps().all().into_iter().find(|m| m.name().eq_ignore_ascii_case(&name));
            if let Some(map) = map.as_ref().filter(|m| !m.custom && !m.workshop.get()) {
                Self::handle_save_builtin(map);
            } else {
                // try to preserve Steam ID
                let mut workshop = false;
                if let Some(steamid) = map.as_ref().and_then(|m| m.tags.borrow().get(&"steamid".to_string()).cloned()) {
                    Vars::editor().tags.borrow_mut().put("steamid".to_string(), steamid);
                    workshop = true;
                }
                let tags = Vars::editor().tags.borrow().clone();
                let saved = Vars::maps().save_map_embed(&tags, false);
                if workshop {
                    saved.workshop.set(true);
                }
                returned = Some(saved);
                Vars::ui().show_info_fade("@editor.saved");
            }
        }

        s.menu.hide();
        s.saved.set(true);
        Vars::state().rules.editor = is_editor;
        returned
    }

    /// Called when a built-in map save is attempted.
    /// `handleSaveBuiltin(Map map)`
    fn handle_save_builtin(_map: &Rc<Map>) {
        Vars::ui().show_error_message("@editor.save.overwrite");
    }

    /// Argument format: (button name, description, icon, listener)
    /// `createDialog(String title, Object... arguments)`
    fn create_dialog(menu: &Rc<BaseDialog>, title: &str, arguments: Vec<(&str, &str, arc_core::scene::style::drawable::DrawableRef, Rc<dyn Fn()>)>) {
        let dialog = BaseDialog::new(title);

        let h = 90.0;

        dialog.cont.defaults().size_wh(360.0, h).pad_bottom(5.0).pad_right(5.0).pad_left(5.0);

        for (name, description, icon, listenable) in arguments {
            let (d, m) = (dialog.clone(), menu.clone());
            let button = dialog
                .cont
                .button(
                    name,
                    Some(Rc::new(move || {
                        listenable();
                        d.hide();
                        m.hide();
                    })),
                )
                .left()
                .margin(0.0)
                .get();

            button.clear_children();
            button.image(Some(icon)).pad_left(10.0);
            let (name, description) = (name.to_string(), description.to_string());
            button
                .table_cons(move |t| {
                    t.add_str(&name).grow_x().wrap();
                    t.row();
                    t.add_str(&description).color(&Color::gray).grow_x().wrap();
                })
                .grow_x()
                .pad(10.0)
                .pad_left(5.0);

            button.row();

            dialog.cont.row();
        }

        dialog.add_close_button();
        dialog.show();
    }

    /// `beginEditMap(Fi file)`
    pub fn begin_edit_map(&self, file: &arc_core::files::fi::Fi) {
        let (s, file) = (self.s.clone(), file.clone());
        Vars::ui().load_and(move || {
            let r = arc_core::rt::throwable::try_catch(|| {
                s.shown_with_map.set(true);
                match MapIO::create_map(&file, true) {
                    Ok(m) => Vars::editor().begin_edit_map(&m),
                    Err(e) => panic!("{e}"),
                }
                if let Some(e) = Vars::ui().editor.borrow().as_ref() {
                    e.show();
                }
            });
            if let Err(e) = r {
                Log::err_throwable(&e);
                Vars::ui().show_exception("@editor.errorload", e);
            }
        });
    }

    /// the map info dialog (test hook)
    pub fn get_info_dialog(&self) -> Rc<MapInfoDialog> {
        self.s.info_dialog.clone()
    }

    /// `getGenerateDialog()`
    pub fn get_generate_dialog(&self) -> Rc<MapGenerateDialog> {
        self.s.generate_dialog.clone()
    }

    /// `getView()`
    pub fn get_view(&self) -> Rc<MapView> {
        self.s.view.clone()
    }

    /// `resetSaved()`
    pub fn reset_saved(&self) {
        self.s.saved.set(false);
    }

    /// `hasPane()`
    pub fn has_pane(&self) -> bool {
        let scene = Core::scene();
        let pane = self.s.pane.borrow().clone();
        pane.is_some_and(|p| scene.get_scroll_focus().is_some_and(|f| arc_core::scene::element::same(&*f, &*p))) || !self.dialog.has_keyboard()
    }

    /// `build()`
    fn build(dialog: &Rc<Dialog>, s: &Rc<State>) {
        let size = if Vars::mobile() { 50.0 } else { 58.0 };

        dialog.clear_children();
        let (d2, s2) = (dialog.clone(), s.clone());
        dialog
            .table_cons(move |cont| {
                cont.left();

                let (d3, s3) = (d2.clone(), s2.clone());
                cont.table_cons(move |mid| {
                    mid.top();

                    let tools = Table::create();
                    tools.top();

                    let group = ButtonGroup::<ImageButton>::new();
                    let last_table: Rc<RefCell<Option<Rc<Table>>>> = Rc::new(RefCell::new(None));

                    let add_tool = {
                        let (tools, group, last_table, s4, d4) = (tools.clone(), group.clone(), last_table.clone(), s3.clone(), d3.clone());
                        move |tool: EditorTool| {
                            let button = ImageButton::new_icon_style(Some(Vars::ui().get_icon(tool.name())), Styles::square_togglei());
                            {
                                let (s5, lt) = (s4.clone(), last_table.clone());
                                button.clicked(Rc::new(move || {
                                    s5.view.set_tool(tool);
                                    if let Some(t) = lt.borrow().as_ref() {
                                        t.remove();
                                    }
                                }));
                            }
                            {
                                let (s5, bw) = (s4.clone(), Rc::downgrade(&button));
                                button.update(Rc::new(move || {
                                    if let Some(b) = bw.upgrade() {
                                        b.set_checked(s5.view.get_tool() == tool);
                                    }
                                }));
                            }
                            group.add(button.clone());

                            if !tool.alt_modes().is_empty() {
                                let (lt, bw, d5) = (last_table.clone(), Rc::downgrade(&button), d4.clone());
                                button.clicked_tweak_cons(
                                    |l| {
                                        if !Vars::mobile() {
                                            // desktop: rightclick
                                            l.set_button(Some(KeyCode::mouseRight));
                                        }
                                    },
                                    Some(Rc::new(move |e| {
                                        // need to double tap
                                        if Vars::mobile() && e.click.get_tap_count() < 2 {
                                            return;
                                        }

                                        if let Some(t) = lt.borrow().as_ref() {
                                            t.remove();
                                        }

                                        let table = Table::create_background(Some(Styles::black9()));
                                        table.defaults().size_wh(300.0, 70.0);

                                        for (i, name) in tool.alt_modes().iter().enumerate() {
                                            let mode = i as i32;
                                            let tw = Rc::downgrade(&table);
                                            let name = name.to_string();
                                            let n2 = name.clone();
                                            table
                                                .button_cons_style(
                                                    move |b| {
                                                        b.left();
                                                        b.margin_left(6.0);
                                                        b.add_str(&Core::bundle().get(&format!("toolmode.{n2}"))).left();
                                                        b.row();
                                                        b.add_str(&Core::bundle().get(&format!("toolmode.{n2}.description"))).color(&Color::lightGray).left();
                                                    },
                                                    Rc::new(Styles::flat_togglet().button.clone()),
                                                    Rc::new(move || {
                                                        tool.set_mode(if tool.mode() == mode { -1 } else { mode });
                                                        if let Some(t) = tw.upgrade() {
                                                            t.remove();
                                                        }
                                                    }),
                                                )
                                                .update(move |b| b.set_checked(tool.mode() == mode));
                                            table.row();
                                        }

                                        {
                                            let (tw, bw2, lt2, d6) = (Rc::downgrade(&table), bw.clone(), lt.clone(), d5.clone());
                                            table.update(Rc::new(move || {
                                                let (Some(t), Some(b)) = (tw.upgrade(), bw2.upgrade()) else { return };
                                                let mut v = Vec2::new(0.0, 0.0);
                                                b.local_to_stage_coordinates(&mut v);
                                                t.set_position_align(v.x, v.y, Align::topLeft);
                                                if !d6.is_shown() {
                                                    t.remove();
                                                    *lt2.borrow_mut() = None;
                                                }
                                            }));
                                        }

                                        table.pack();
                                        table.act(Core::graphics().get_delta_time());

                                        d5.add_child(table.clone());
                                        *lt.borrow_mut() = Some(table);
                                    })),
                                );
                            }

                            let mode_label = Label::new("");
                            mode_label.set_color(&Pal::remove);
                            mode_label.update(Rc::new({
                                let mw = Rc::downgrade(&mode_label);
                                move || {
                                    if let Some(l) = mw.upgrade() {
                                        l.set_text(&if tool.mode() == -1 { String::new() } else { format!("M{} ", tool.mode() + 1) });
                                    }
                                }
                            }));
                            mode_label.set_alignment2(Align::bottomRight, Align::bottomRight);
                            mode_label.set_touchable(arc_core::scene::event::touchable::Touchable::disabled);

                            tools.stack(vec![button as _, mode_label as _]);
                        }
                    };

                    tools.defaults().size_wh(size, size);

                    {
                        let m = s3.menu.clone();
                        tools.button_icon_style(Icon::menu(), Styles::flati(), Rc::new(move || m.show()));
                    }

                    let grid = {
                        let s4 = s3.clone();
                        tools.button_icon_style(Icon::grid(), Styles::square_togglei(), Rc::new(move || s4.view.set_grid(!s4.view.is_grid()))).get()
                    };

                    add_tool(EditorTool::zoom);

                    tools.row();

                    let undo = tools.button_icon_style(Icon::undo(), Styles::flati(), Rc::new(|| Vars::editor().undo())).get();
                    let redo = tools.button_icon_style(Icon::redo(), Styles::flati(), Rc::new(|| Vars::editor().redo())).get();

                    add_tool(EditorTool::pick);

                    tools.row();

                    undo.set_disabled_by(Some(Rc::new(|| !Vars::editor().can_undo())));
                    redo.set_disabled_by(Some(Rc::new(|| !Vars::editor().can_redo())));

                    {
                        let uw = Rc::downgrade(&undo);
                        undo.update(Rc::new(move || {
                            if let Some(u) = uw.upgrade() {
                                u.get_image().set_color(&if u.is_disabled() { Color::gray } else { Color::white });
                            }
                        }));
                        let rw = Rc::downgrade(&redo);
                        redo.update(Rc::new(move || {
                            if let Some(r) = rw.upgrade() {
                                r.get_image().set_color(&if r.is_disabled() { Color::gray } else { Color::white });
                            }
                        }));
                        let (gw, s4) = (Rc::downgrade(&grid), s3.clone());
                        grid.update(Rc::new(move || {
                            if let Some(g) = gw.upgrade() {
                                g.set_checked(s4.view.is_grid());
                            }
                        }));
                    }

                    add_tool(EditorTool::line);
                    add_tool(EditorTool::pencil);
                    add_tool(EditorTool::eraser);

                    tools.row();

                    add_tool(EditorTool::fill);
                    add_tool(EditorTool::spray);

                    let rotate = tools
                        .button_icon_style(Icon::right(), Styles::flati(), Rc::new(|| {
                            let e = Vars::editor();
                            e.rotation.set((e.rotation.get() + 1) % 4);
                        }))
                        .get();
                    {
                        let rw = Rc::downgrade(&rotate);
                        rotate.get_image().update(Rc::new(move || {
                            if let Some(r) = rw.upgrade() {
                                r.get_image().set_rotation(Vars::editor().rotation.get() as f32 * 90.0);
                                r.get_image().set_origin_align(Align::center);
                            }
                        }));
                    }

                    tools.row();

                    tools.image(Some(Tex::whiteui())).color(&Pal::gray).colspan(3).height(4.0).width(size * 3.0 + 3.0).row();

                    let teamgroup = ButtonGroup::<ImageButton>::new();

                    for (i, team) in crate::game::team::Team::base_teams().iter().flatten().enumerate() {
                        let team: &'static crate::game::team::Team = team;
                        let button = ImageButton::new_icon_style(Some(Tex::whiteui()), Styles::clear_none_togglei());
                        button.margin(4.0);
                        button.get_image_cell().grow();
                        {
                            let mut st = arc_core::scene::ui::image_button::ImageButtonStyle::copy(&button.get_style());
                            st.image_up_color = Some(team.color.get());
                            button.set_style(Rc::new(st));
                        }
                        button.clicked(Rc::new(move || Vars::editor().draw_team.set(team)));
                        {
                            let bw = Rc::downgrade(&button);
                            button.update(Rc::new(move || {
                                if let Some(b) = bw.upgrade() {
                                    b.set_checked(std::ptr::eq(Vars::editor().draw_team.get(), team));
                                }
                            }));
                        }
                        teamgroup.add(button.clone());
                        tools.add(button);

                        if i % 3 == 2 {
                            tools.row();
                        }
                    }

                    mid.add(tools).top().pad_bottom(-6.0);

                    mid.row();

                    mid.table_cons(|t| {
                        t.set_background(Some(Tex::underline()));
                        let slider = Slider::new(0.0, MapEditor::brushSizes.len() as f32 - 1.0, 1.0, false);
                        slider.moved(Rc::new(|f| Vars::editor().brush_size.set(MapEditor::brushSizes[f as usize])));
                        for (j, b) in MapEditor::brushSizes.iter().enumerate() {
                            if *b == Vars::editor().brush_size.get() {
                                slider.set_value(j as f32);
                            }
                        }

                        let label = Label::new("@editor.brush");
                        label.set_alignment(Align::center);
                        label.set_touchable(arc_core::scene::event::touchable::Touchable::disabled);

                        t.top().stack(vec![slider as _, label as _]).width(size * 3.0 - 20.0).pad_top(4.0);
                        t.row();
                    })
                    .pad_top(5.0)
                    .grow_x()
                    .top();

                    mid.row();

                    mid.check_checked("@editor.showblocks", Vars::editor().show_buildings.get(), Some(Rc::new(|b| {
                        Vars::editor().show_buildings.set(b);
                        Vars::editor().renderer.recache_shadows();
                    })))
                    .pad(2.0)
                    .grow_x()
                    .with(|t| {
                        t.left();
                    })
                    .row();
                    mid.check_checked("@editor.showterrain", Vars::editor().show_terrain.get(), Some(Rc::new(|b| {
                        Vars::editor().show_terrain.set(b);
                        Vars::editor().renderer.recache_terrain();
                    })))
                    .pad(2.0)
                    .grow_x()
                    .with(|t| {
                        t.left();
                    })
                    .row();
                    mid.check_checked("@editor.showfloor", Vars::editor().show_floor.get(), Some(Rc::new(|b| Vars::editor().show_floor.set(b))))
                        .pad(2.0)
                        .grow_x()
                        .with(|t| {
                            t.left();
                        })
                        .row();

                    if !Vars::mobile() {
                        let s4 = s3.clone();
                        mid.button_image_style("@editor.center", Icon::r#move(), Styles::flatt(), Rc::new(move || s4.view.center())).grow_x().margin(9.0);
                    }
                })
                .margin(0.0)
                .left()
                .grow_y();

                let s3 = s2.clone();
                cont.table_cons(move |t| {
                    t.add(s3.view.clone()).grow();
                })
                .grow();

                let s3 = s2.clone();
                cont.table_cons(move |t| Self::add_block_selection(&s3, t)).right().grow_y();
            })
            .grow();
    }

    /// `doInput()`
    fn do_input(s: &Rc<State>) {
        let input = Core::input();
        if input.ctrl() {
            // alt mode select
            for i in 0..s.view.get_tool().alt_modes().len() {
                if i + 1 < KeyCode::NUMBERS.len() && input.key_tap(KeyCode::NUMBERS[i + 1]) {
                    s.view.get_tool().set_mode(i as i32);
                }
            }
        } else {
            for tool in EditorTool::all {
                if input.key_tap(tool.key()) {
                    s.view.set_tool(*tool);
                    break;
                }
            }
        }

        if input.key_tap(KeyCode::escape) && !s.menu.dialog.is_shown() {
            s.menu.show();
        }

        if input.key_tap(KeyCode::r) {
            let e = Vars::editor();
            e.rotation.set(Mathf::mod_int(e.rotation.get() + 1, 4));
        }

        if input.key_tap(KeyCode::e) {
            let e = Vars::editor();
            e.rotation.set(Mathf::mod_int(e.rotation.get() - 1, 4));
        }

        // ctrl keys (undo, redo, save)
        if input.ctrl() {
            if input.key_tap(KeyCode::z) {
                if input.shift() {
                    Vars::editor().redo();
                } else {
                    Vars::editor().undo();
                }
            }

            if input.key_tap(KeyCode::y) {
                Vars::editor().redo();
            }

            if input.key_tap(KeyCode::s) {
                Self::save(s);
            }

            if input.key_tap(KeyCode::g) {
                s.view.set_grid(!s.view.is_grid());
            }
        }
    }

    /// `tryExit()`
    fn try_exit(_s: &Rc<State>) {
        Vars::ui().show_confirm(
            "@confirm",
            "@editor.unsaved",
            Rc::new(|| {
                // clears data patches
                Vars::logic().reset();
                if let Some(e) = Vars::ui().editor.borrow().as_ref() {
                    e.hide();
                }
            }),
        );
    }

    /// `addBlockSelection(Table cont)`
    fn add_block_selection(s: &Rc<State>, cont: &Rc<Table>) {
        let block_selection = Table::create();
        *s.block_selection.borrow_mut() = Some(block_selection.clone());
        let pane = ScrollPane::new_style(Some(block_selection), Styles::small_pane());
        pane.set_fade_scroll_bars(false);
        pane.set_overscroll(true, false);
        {
            let (pw, s2) = (Rc::downgrade(&pane), s.clone());
            pane.exited(Rc::new(move || {
                if pw.upgrade().is_some_and(|p| p.has_scroll()) {
                    Core::scene().set_scroll_focus(Some(s2.view.clone() as _));
                }
            }));
        }
        *s.pane.borrow_mut() = Some(pane.clone());

        let config_table: Rc<RefCell<Option<Rc<Table>>>> = Rc::new(RefCell::new(None));
        let last_block: Rc<Cell<Option<&'static dyn crate::world::block::BlockT>>> = Rc::new(Cell::new(None));

        {
            let s2 = s.clone();
            cont.table_cons(move |search| {
                search.image(Some(Icon::zoom())).pad_right(8.0);
                let s3 = s2.clone();
                search
                    .field(Some(""), Some(Rc::new(move |text: String| Self::rebuild_block_selection(&s3, &text))))
                    .grow_x()
                    .name("editor/search")
                    .max_text_length(crate::vars::Vars::maxNameLength)
                    .get()
                    .set_message_text(Some("@players.search"));
            })
            .grow_x()
            .pad(-2.0)
            .pad_left(6.0);
        }
        cont.row();
        cont.table_cons(|extra| {
            extra.set_background(Some(Tex::underline()));
            extra.label_wrap_prov(Rc::new(|| Vars::editor().draw_block.get().localized_name.borrow().clone())).width(200.0).center();
        })
        .grow_x();
        cont.row();
        {
            let ct = config_table.clone();
            let (ct2, lb) = (config_table.clone(), last_block.clone());
            cont.collapser_cons(move |t| *ct.borrow_mut() = Some(t.clone()), Rc::new(|| Vars::editor().draw_block.get().editor_configurable.get()))
                .with(|c| {
                    c.set_enforce_min_size(true);
                })
                .update(move |col| {
                    let cur = Vars::editor().draw_block.get();
                    if !lb.get().is_some_and(|b| crate::ctype::content::same(b, cur)) {
                        if let Some(t) = ct2.borrow().as_ref() {
                            t.clear();
                            cur.build_editor_config(t);
                        }
                        col.invalidate_hierarchy();
                        lb.set(Some(cur));
                    }
                })
                .grow_x()
                .row();
        }
        cont.add(pane).expand_y().grow_x().top().left();

        Self::rebuild_block_selection(s, "");
    }

    /// `rebuildBlockSelection()`
    pub fn rebuild_block_selection_default(&self) {
        Self::rebuild_block_selection(&self.s, "");
    }

    /// `rebuildBlockSelection(String searchText)`
    fn rebuild_block_selection(s: &Rc<State>, search_text: &str) {
        let Some(block_selection) = s.block_selection.borrow().clone() else { return };
        block_selection.clear();

        let mut blocks_out = Vars::content().blocks();
        let is_core = |b: &&'static dyn crate::world::block::BlockT| (*b as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::storage::core_block::CoreBlock>().is_some();
        let is_ore = |b: &&'static dyn crate::world::block::BlockT| (*b as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::environment::overlay_floor::OverlayFloor>().is_some();
        blocks_out.sort_by(|b1, b2| {
            // -Boolean.compare(b1 instanceof CoreBlock, b2 instanceof CoreBlock)
            let core = is_core(b2).cmp(&is_core(b1));
            if core != std::cmp::Ordering::Equal {
                return core;
            }
            let synth = b1.synthetic().cmp(&b2.synthetic());
            if synth != std::cmp::Ordering::Equal {
                return synth;
            }
            let ore = is_ore(b1).cmp(&is_ore(b2));
            if ore != std::cmp::Ordering::Equal {
                return ore;
            }
            b1.id.get().cmp(&b2.id.get())
        });

        let mut i = 0;
        let search = search_text.trim().split(' ').filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ").to_lowercase();

        for block in blocks_out {
            let region = block.ui_icon.borrow().clone();
            let Some(region) = region else { continue };

            if !Core::atlas().is_found(&region)
                || !block.in_editor.get()
                || std::ptr::eq(block.build_visibility.get(), crate::world::meta::build_visibility::BuildVisibility::debugOnly())
                || (!search_text.is_empty() && !block.localized_name.borrow().to_lowercase().contains(&search))
            {
                continue;
            }

            let button = ImageButton::new_icon_style(Some(Tex::whiteui()), Styles::clear_none_togglei());
            {
                let mut st = arc_core::scene::ui::image_button::ImageButtonStyle::copy(&button.get_style());
                st.image_up = Some(Rc::new(arc_core::scene::style::texture_region_drawable::TextureRegionDrawable::new_region(&region)));
                button.set_style(Rc::new(st));
            }
            button.clicked(Rc::new(move || Vars::editor().draw_block.set(block)));
            button.resize_image(8.0 * 4.0);
            {
                let bw = Rc::downgrade(&button);
                button.update(Rc::new(move || {
                    if let Some(b) = bw.upgrade() {
                        b.set_checked(crate::ctype::content::same(Vars::editor().draw_block.get(), block));
                    }
                }));
            }
            block_selection.add(button).size(50.0).tooltip(&block.localized_name.borrow());

            let cols = if Vars::mobile() { 4 } else { 6 };

            i += 1;
            if i % cols == 0 {
                block_selection.row();
            }
        }

        if i == 0 {
            block_selection.add_str("@none.found").pad_left(54.0).pad_top(10.0);
        }
    }
}

/// `Maps.tryCatchMapError(UnsafeRunnable run)`
pub fn try_catch_map_error(run: Rc<dyn Fn()>) {
    if let Err(e) = arc_core::rt::throwable::try_catch(|| run()) {
        arc_core::util::log::Log::err("@", &[&e.stack_trace_string()]);
        let msg = e.get_message().unwrap_or_default();
        if msg == "Outdated legacy map format" {
            Vars::ui().show_error_message("@editor.errornot");
        } else if msg.contains("Incorrect header!") {
            Vars::ui().show_error_message("@editor.errorheader");
        } else {
            Vars::ui().show_exception("@editor.errorload", e);
        }
    }
}
