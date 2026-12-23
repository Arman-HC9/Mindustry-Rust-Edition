// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/SettingsMenuDialog.java

//! Port notes: the `keyboard` setting of `MobileInput` and the Steam `playerlimit` are deferred with their platforms.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::files::fi::Fi;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::texture::TextureFilter;
use arc_core::input::key_code::KeyCode;
use arc_core::scene::element::{ElementExt, ElementRef};
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::style::drawable::DrawableRef;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::label::Label;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::slider::Slider;
use arc_core::scene::ui::text_area::TextArea;
use arc_core::scene::ui::text_field::TextField;
use arc_core::settings::SettingValue;
use arc_core::util::os::OS;
use arc_core::util::scaling::Scaling;

use crate::content::planets::Planets;
use crate::content::tech_tree::TechTree;
use crate::ctype::unlockable_content::{UnlockableContent, UnlockableExt};
use crate::game::event_type::Trigger;
use crate::gen_::{Icon, Tex};
use crate::input::desktop_input::DesktopInput;
use crate::input::mobile_input::MobileInput;
use crate::type_::planet::Planet;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::elems::Elems;
use crate::ui::file_chooser::FileChooser;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `SettingsMenuDialog.StringProcessor`
pub type StringProcessor = Rc<dyn Fn(i32) -> String>;

/// `SettingsTable.Setting` (its subclasses are variants)
pub enum SettingKind {
    Check { def: bool, changed: Option<Rc<dyn Fn(bool)>> },
    Slider { def: i32, min: i32, max: i32, step: i32, sp: StringProcessor, changed: Option<Rc<dyn Fn(i32)>> },
    Text { def: String, changed: Option<Rc<dyn Fn(String)>> },
    AreaText { def: String, changed: Option<Rc<dyn Fn(String)>> },
}

/// `SettingsTable.Setting`
pub struct Setting {
    pub name: String,
    pub title: String,
    pub description: Option<String>,
    pub kind: SettingKind,
}

impl Setting {
    fn new(name: &str, kind: SettingKind) -> Setting {
        let bundle = Core::bundle();
        let winkey = format!("setting.{name}.name.windows");
        let title = if OS::get().is_windows && bundle.has(&winkey) { bundle.get(&winkey) } else { bundle.get_or(&format!("setting.{name}.name"), name) };
        let description = bundle.get_or_null(&format!("setting.{name}.description"));
        Setting { name: name.to_string(), title, description, kind }
    }

    /// `addDesc(Element elem)`
    fn add_desc(&self, elem: &ElementRef) {
        Vars::ui().add_desc_tooltip(elem, self.description.as_deref());
    }

    /// `add(SettingsTable table)`
    fn add(self: &Rc<Self>, table: &SettingsTable) {
        let t = &table.table;
        match &self.kind {
            SettingKind::Check { changed, .. } => {
                let name = self.name.clone();
                let name2 = self.name.clone();
                let changed = changed.clone();
                let box_ = Elems::check(
                    &self.title,
                    Some(Rc::new(move || Core::settings().get_bool(&name))),
                    Rc::new(move |value| {
                        Core::settings().put(&name2, value);
                        if let Some(c) = &changed {
                            c(value);
                        }
                    }),
                );
                let cell = t.add(box_).min_width((Core::graphics().get_width() as f32 / 1.2 / Scl::scl1()).min(500.0)).fill_x().height(45.0).left().pad_top(7.0);
                self.add_desc(&(cell.get() as ElementRef));
                t.row();
            }
            SettingKind::Slider { min, max, step, sp, changed, .. } => {
                let slider = Slider::new(*min as f32, *max as f32, *step as f32, false);

                slider.set_value(Core::settings().get_int(&self.name) as f32);

                let value = Label::new_style(Some(""), Some(&Styles::outline_label()));
                let content = Table::create();
                content.add_str_style(&self.title, &Styles::outline_label()).left().grow_x().wrap();
                content.add(value.clone()).pad_left(10.0).right();
                content.margin4(3.0, 33.0, 3.0, 33.0);
                content.set_touchable(Touchable::disabled);

                let (sw, name, sp, changed) = (Rc::downgrade(&slider), self.name.clone(), sp.clone(), changed.clone());
                slider.changed(Rc::new(move || {
                    let Some(s) = sw.upgrade() else { return };
                    let v = s.get_value() as i32;
                    Core::settings().put(&name, v);
                    value.set_text(&sp(v));
                    if let Some(c) = &changed {
                        c(v);
                    }
                }));

                slider.change();

                let cell = t.stack(vec![slider as ElementRef, content as ElementRef]).width((Core::graphics().get_width() as f32 / 1.2 / Scl::scl1()).min(500.0)).left().pad_top(4.0);
                self.add_desc(&(cell.get() as ElementRef));
                t.row();
            }
            SettingKind::Text { changed, .. } => {
                let field = TextField::new_empty();

                let (fw, name) = (Rc::downgrade(&field), self.name.clone());
                field.update(Rc::new(move || {
                    if let Some(f) = fw.upgrade() {
                        f.set_text(Some(&Core::settings().get_string(&name).unwrap_or_default()));
                    }
                }));

                let (fw, name, changed) = (Rc::downgrade(&field), self.name.clone(), changed.clone());
                field.changed(Rc::new(move || {
                    let Some(f) = fw.upgrade() else { return };
                    Core::settings().put(&name, f.get_text());
                    if let Some(c) = &changed {
                        c(f.get_text());
                    }
                }));

                let pref_table = t.table().left().pad_top(3.0).get();
                pref_table.add(field);
                let title = self.title.clone();
                pref_table.label(Rc::new(move || title.clone()));
                self.add_desc(&(pref_table.clone() as ElementRef));
                t.row();
            }
            SettingKind::AreaText { changed, .. } => {
                let area = TextArea::new(Some(""));
                area.set_pref_rows(5.0);

                let (aw, name, tw) = (Rc::downgrade(&area), self.name.clone(), Rc::downgrade(t));
                area.update(Rc::new(move || {
                    let Some(a) = aw.upgrade() else { return };
                    a.set_text(Some(&Core::settings().get_string(&name).unwrap_or_default()));
                    if let Some(t) = tw.upgrade() {
                        a.set_width(t.get_width());
                    }
                }));

                let (aw, name, changed) = (Rc::downgrade(&area), self.name.clone(), changed.clone());
                area.changed(Rc::new(move || {
                    let Some(a) = aw.upgrade() else { return };
                    Core::settings().put(&name, a.get_text());
                    if let Some(c) = &changed {
                        c(a.get_text());
                    }
                }));

                let title = self.title.clone();
                self.add_desc(&(t.label(Rc::new(move || title.clone())).left().pad_top(3.0).get() as ElementRef));
                t.row().add(area).left();
                t.row();
            }
        }
    }
}

/// `SettingsMenuDialog.SettingsTable`
pub struct SettingsTable {
    pub table: Rc<Table>,
    list: RefCell<Vec<Rc<Setting>>>,
}

impl SettingsTable {
    /// `new SettingsTable()`
    pub fn new() -> Rc<SettingsTable> {
        let table = Table::create();
        table.left();
        Rc::new(SettingsTable { table, list: RefCell::new(Vec::new()) })
    }

    /// `getSettings()`
    pub fn get_settings(&self) -> Vec<Rc<Setting>> {
        self.list.borrow().clone()
    }

    /// `pref(Setting setting)`
    pub fn pref(self: &Rc<Self>, setting: Rc<Setting>) {
        self.list.borrow_mut().push(setting);
        self.rebuild();
    }

    /// `sliderPref(String name, int def, int min, int max, StringProcessor s)`
    pub fn slider_pref(self: &Rc<Self>, name: &str, def: i32, min: i32, max: i32, s: StringProcessor) -> Rc<Setting> {
        self.slider_pref_step(name, def, min, max, 1, s, None)
    }

    /// `sliderPref(String name, int def, int min, int max, int step, StringProcessor s, Intc changed)`
    #[allow(clippy::too_many_arguments)]
    pub fn slider_pref_step(self: &Rc<Self>, name: &str, def: i32, min: i32, max: i32, step: i32, s: StringProcessor, changed: Option<Rc<dyn Fn(i32)>>) -> Rc<Setting> {
        let res = Rc::new(Setting::new(name, SettingKind::Slider { def, min, max, step, sp: s, changed }));
        self.list.borrow_mut().push(res.clone());
        Core::settings().defaults(vec![(name, SettingValue::Int(def))]);
        self.rebuild();
        res
    }

    /// `checkPref(String name, boolean def)`
    pub fn check_pref(self: &Rc<Self>, name: &str, def: bool) {
        self.check_pref_changed(name, def, None);
    }

    /// `checkPref(String name, boolean def, Boolc changed)`
    pub fn check_pref_changed(self: &Rc<Self>, name: &str, def: bool, changed: Option<Rc<dyn Fn(bool)>>) {
        self.list.borrow_mut().push(Rc::new(Setting::new(name, SettingKind::Check { def, changed })));
        Core::settings().defaults(vec![(name, SettingValue::Bool(def))]);
        self.rebuild();
    }

    /// `textPref(String name, String def, Cons<String> changed)`
    pub fn text_pref(self: &Rc<Self>, name: &str, def: &str, changed: Option<Rc<dyn Fn(String)>>) {
        self.list.borrow_mut().push(Rc::new(Setting::new(name, SettingKind::Text { def: def.to_string(), changed })));
        Core::settings().defaults(vec![(name, SettingValue::Str(def.to_string()))]);
        self.rebuild();
    }

    /// `areaTextPref(String name, String def, Cons<String> changed)`
    pub fn area_text_pref(self: &Rc<Self>, name: &str, def: &str, changed: Option<Rc<dyn Fn(String)>>) {
        self.list.borrow_mut().push(Rc::new(Setting::new(name, SettingKind::AreaText { def: def.to_string(), changed })));
        Core::settings().defaults(vec![(name, SettingValue::Str(def.to_string()))]);
        self.rebuild();
    }

    /// `rebuild()`
    pub fn rebuild(self: &Rc<Self>) {
        self.table.clear_children();

        for setting in self.list.borrow().clone() {
            setting.add(self);
        }

        let me = self.clone();
        self.table
            .button(
                &Core::bundle().get_or("settings.reset", "Reset to Defaults"),
                Some(Rc::new(move || {
                    for setting in me.list.borrow().iter() {
                        if setting.name.is_empty() || setting.title.is_empty() {
                            continue;
                        }
                        Core::settings().remove(&setting.name);
                    }
                    me.rebuild();
                })),
            )
            .margin(14.0)
            .width(240.0)
            .pad(6.0);
    }
}

/// `SettingsMenuDialog.SettingsCategory`
pub struct SettingsCategory {
    pub name: String,
    pub icon: Option<DrawableRef>,
    pub builder: Rc<dyn Fn(&Rc<SettingsTable>)>,
    pub table: Rc<SettingsTable>,
}

impl SettingsCategory {
    /// `new SettingsCategory(String name, Drawable icon, Cons<SettingsTable> builder)`
    pub fn new(name: &str, icon: Option<DrawableRef>, builder: Rc<dyn Fn(&Rc<SettingsTable>)>) -> SettingsCategory {
        let table = SettingsTable::new();
        builder(&table);
        SettingsCategory { name: name.to_string(), icon, builder, table }
    }
}

struct State {
    graphics: Rc<SettingsTable>,
    game: Rc<SettingsTable>,
    sound: Rc<SettingsTable>,
    dev: Rc<SettingsTable>,
    main: Rc<SettingsTable>,
    prefs: Rc<Table>,
    menu: Rc<Table>,
    data_dialog: RefCell<Option<Rc<BaseDialog>>>,
    categories: RefCell<Vec<SettingsCategory>>,
    last_rebuild_size: Cell<(i32, i32)>,
}

/// `SettingsMenuDialog`
pub struct SettingsMenuDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

impl SettingsMenuDialog {
    /// The sector reset of the campaign data buttons: statistics, sector info and saves of one planet.
    fn clear_planet_campaign(planet: &'static Planet) {
        planet.clear_stats();
        let mut any = false;
        let sectors = planet.sectors.borrow().clone();
        for sec in sectors {
            sec.clear_info();
            let save = sec.save.borrow_mut().take();
            if let Some(save) = save {
                any = true;
                save.delete();
            }
        }
        if any {
            planet.reload_mesh_async();
        }
    }

    /// `planetDataDialog`: the research and campaign data of one planet.
    fn planet_data_dialog() -> Rc<BaseDialog> {
        let dialog = BaseDialog::new("@settings.data");
        dialog.add_close_button();
        let selected: Rc<Cell<&'static Planet>> = Rc::new(Cell::new(Planets::serpulo()));

        dialog.cont.table_background_cons(Some(Tex::button()), move |t| {
            t.defaults().size_wh(280.0, 60.0).left();
            let style = Styles::flatt();

            let text = {
                let selected = selected.clone();
                move || {
                    let planet = selected.get();
                    Core::bundle().format("settings.planetselect", &[(&format!("[#{}]{}", planet.icon_color.get(), planet.localized_name.borrow())).into()])
                }
            };
            let choose = {
                let selected = selected.clone();
                Rc::new(move || {
                    let chooser = BaseDialog::new("");
                    let (selected, weak) = (selected.clone(), Rc::downgrade(&chooser));
                    chooser.cont.pane_cons(move |p| {
                        p.set_background(Some(Tex::button()));
                        let mut i = 0;
                        for plan in Vars::content().planets() {
                            if plan.generator.get().is_none() || plan.sectors.borrow().is_empty() || !plan.accessible.get() {
                                continue;
                            }
                            let (selected2, weak) = (selected.clone(), weak.clone());
                            p.button_style(&plan.localized_name.borrow(), Styles::flat_togglet(), Some(Rc::new(move || {
                                selected2.set(plan);
                                if let Some(d) = weak.upgrade() {
                                    d.hide();
                                }
                            })))
                            .size_wh(110.0, 45.0)
                            .checked(std::ptr::eq(selected.get(), plan));
                            i += 1;
                            if i % 4 == 0 {
                                p.row();
                            }
                        }
                    });
                    arc_core::scene::ui::layout::widget_group::WidgetGroup::set_fill_parent(&*chooser, false);
                    chooser.add_close_button();
                    chooser.show();
                })
            };
            let button = t.button_image_style(&text(), Icon::planet(), style.clone(), choose).margin_left(4.0).get();
            button.get_label().set_text_prov(Rc::new(text));

            t.row();

            {
                let selected = selected.clone();
                t.button_image_style("@settings.clearplanetresearch", Icon::trash(), style.clone(), Rc::new(move || {
                    let planet = selected.get();
                    let message = Core::bundle().format("settings.clearplanetresearch.confirm", &[(&planet.localized_name.borrow().clone()).into()]);
                    Vars::ui().show_confirm("@confirm", &message, Rc::new(move || {
                        Vars::universe().clear_loadout_info();
                        for node in TechTree::all() {
                            let root = node.root_node.unwrap_or(node);
                            if planet.tech_tree.get().is_some_and(|tree| std::ptr::eq(tree, root)) {
                                node.reset();
                            }
                        }
                        for list in Vars::content().get_content_map().iter() {
                            for c in list {
                                if let Some(u) = c.as_unlockable() {
                                    let shown = u.unlockable_part().database_tabs.borrow().iter().any(|tab| std::ptr::addr_eq(tab.unlockable_part() as *const UnlockableContent, &planet.unlockable as *const UnlockableContent));
                                    if shown {
                                        u.clear_unlock();
                                    }
                                }
                            }
                        }
                        Core::settings().remove("unlocks");
                    }));
                }))
                .margin_left(4.0);
            }

            t.row();

            {
                let selected = selected.clone();
                t.button_image_style("@settings.clearplanetcampaignsaves", Icon::trash(), style.clone(), Rc::new(move || {
                    let planet = selected.get();
                    let message = Core::bundle().format("settings.clearplanetcampaignsaves.confirm", &[(&planet.localized_name.borrow().clone()).into()]);
                    Vars::ui().show_confirm("@confirm", &message, Rc::new(move || {
                        Self::clear_planet_campaign(planet);

                        for slot in Vars::control().saves.get_save_slots() {
                            if slot.is_sector() && slot.get_sector().is_some_and(|s| std::ptr::eq(s.planet, planet)) {
                                slot.delete();
                            }
                        }
                    }));
                }))
                .margin_left(4.0);
            }

            t.row();
        });

        dialog
    }

    /// `new SettingsMenuDialog()`
    pub fn new() -> SettingsMenuDialog {
        let dialog = BaseDialog::new(&Core::bundle().get_or("settings", "Settings"));
        let s = Rc::new(State {
            graphics: SettingsTable::new(),
            game: SettingsTable::new(),
            sound: SettingsTable::new(),
            dev: SettingsTable::new(),
            main: SettingsTable::new(),
            prefs: Table::create(),
            menu: Table::create_background(Some(Tex::button())),
            data_dialog: RefCell::new(None),
            categories: RefCell::new(Vec::new()),
            last_rebuild_size: Cell::new((Core::graphics().get_width(), Core::graphics().get_height())),
        });
        Self::add_close_button(&dialog, &s);

        dialog.cont.add(s.main.table.clone());
        dialog.should_pause.set(true);

        {
            let (s2, dw) = (s.clone(), Rc::downgrade(&dialog));
            dialog.shown(Rc::new(move || {
                let _ = &dw;
                Self::back(&s2);
                Self::rebuild_menu(&s2);
            }));
        }

        {
            let (s2, dw) = (s.clone(), Rc::downgrade(&dialog));
            BaseDialog::on_resize(
                &dialog.dialog.self_ref(),
                Rc::new(move || {
                    let (w, h) = (Core::graphics().get_width(), Core::graphics().get_height());
                    if s2.last_rebuild_size.get() != (w, h) {
                        s2.graphics.rebuild();
                        s2.sound.rebuild();
                        s2.game.rebuild();
                        s2.dev.rebuild();
                        if let Some(d) = dw.upgrade() {
                            d.update_scroll_focus();
                        }
                        s2.last_rebuild_size.set((w, h));
                    }
                }),
            );
        }

        dialog.cont.clear_children();
        dialog.cont.remove();
        dialog.buttons.remove();

        s.prefs.top();
        s.prefs.margin(14.0);

        Self::rebuild_menu(&s);

        s.prefs.clear_children();
        s.prefs.add(s.menu.clone());

        // the data dialog
        let data_dialog = BaseDialog::new("@settings.data");
        data_dialog.add_close_button();
        Self::build_data_dialog(&data_dialog);
        *s.data_dialog.borrow_mut() = Some(data_dialog);

        dialog.row();
        dialog.pane(s.prefs.clone()).grow().top();
        dialog.row();
        dialog.add(dialog.buttons.clone()).fill_x();

        Self::add_settings(&s);

        SettingsMenuDialog { dialog, s }
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }

    fn build_data_dialog(data_dialog: &Rc<BaseDialog>) {
        data_dialog.cont.table_background_cons(Some(Tex::button()), |t| {
            t.defaults().size_wh(280.0, 60.0).left();
            let style = Styles::flatt();

            t.button_image_style(
                "@settings.cleardata",
                Icon::trash(),
                style.clone(),
                Rc::new(|| {
                    Vars::ui().show_confirm(
                        "@confirm",
                        "@settings.clearall.confirm",
                        Rc::new(|| {
                            let mut map = Vec::new();
                            let keys: Vec<String> = Core::settings().keys().cloned().collect();
                            for value in keys {
                                if value.contains("usid") || value.contains("uuid") {
                                    if let Some(v) = Core::settings().get_string(&value) {
                                        map.push((value, v));
                                    }
                                }
                            }
                            Core::settings().clear();
                            for (k, v) in map {
                                Core::settings().put(&k, v);
                            }

                            for file in Vars::data_directory().list() {
                                file.delete_directory();
                            }

                            Core::app().exit();
                        }),
                    )
                }),
            )
            .margin_left(4.0);

            t.row();

            {
                let planet_data = Self::planet_data_dialog();
                t.button_image_style("@settings.clearplanetdata", Icon::trash(), style.clone(), Rc::new(move || {
                    planet_data.show();
                }))
                .margin_left(4.0);
            }
            t.row();

            t.button_image_style(
                "@settings.clearsaves",
                Icon::trash(),
                style.clone(),
                Rc::new(|| {
                    Vars::ui().show_confirm("@confirm", "@settings.clearsaves.confirm", Rc::new(|| Vars::control().saves.delete_all()));
                }),
            )
            .margin_left(4.0);

            t.row();

            t.button_image_style("@settings.clearresearch", Icon::trash(), style.clone(), Rc::new(|| {
                Vars::ui().show_confirm("@confirm", "@settings.clearresearch.confirm", Rc::new(|| {
                    Vars::universe().clear_loadout_info();
                    for node in TechTree::all() {
                        node.reset();
                    }
                    for list in Vars::content().get_content_map().iter() {
                        for c in list {
                            if let Some(u) = c.as_unlockable() {
                                u.clear_unlock();
                            }
                        }
                    }
                    Core::settings().remove("unlocks");
                }));
            }))
            .margin_left(4.0);

            t.row();

            t.button_image_style("@settings.clearcampaignsaves", Icon::trash(), style.clone(), Rc::new(|| {
                Vars::ui().show_confirm("@confirm", "@settings.clearcampaignsaves.confirm", Rc::new(|| {
                    for planet in Vars::content().planets() {
                        Self::clear_planet_campaign(planet);
                    }

                    for slot in Vars::control().saves.get_save_slots() {
                        if slot.is_sector() {
                            slot.delete();
                        }
                    }
                }));
            }))
            .margin_left(4.0);

            t.row();

            t.button_image_style(
                "@data.export",
                Icon::upload(),
                style.clone(),
                Rc::new(|| {
                    FileChooser::export("mindustry-data-export", "zip", Rc::new(|f: &Fi| Self::export_data(f).map_err(|e| e.to_string())));
                }),
            )
            .margin_left(4.0);

            t.row();

            t.button_image_style(
                "@data.import",
                Icon::download(),
                style.clone(),
                Rc::new(|| {
                    Vars::ui().show_confirm(
                        "@confirm",
                        "@data.import.confirm",
                        Rc::new(|| {
                            FileChooser::open(&["zip"]).submit(Rc::new(|file: Fi| match arc_core::rt::throwable::try_catch(|| Self::import_data(&file)) {
                                Ok(()) => {
                                    Vars::map_preview_directory().delete_directory();
                                    Vars::control().saves.reset_save();
                                    Vars::set_state(crate::core::game_state::GameState::new());
                                    Core::app().exit();
                                }
                                Err(e) if e.class_name.ends_with("IllegalArgumentException") || e.get_message().is_some_and(|m| m.contains("too short")) => Vars::ui().show_error_message("@data.invalid"),
                                Err(e) => {
                                    arc_core::util::log::Log::err("@", &[&e.stack_trace_string()]);
                                    Vars::ui().show_exception("", e);
                                }
                            }));
                        }),
                    )
                }),
            )
            .margin_left(4.0);

            if !Vars::mobile() {
                t.row();
                t.button_image_style(
                    "@data.openfolder",
                    Icon::folder(),
                    style.clone(),
                    Rc::new(|| {
                        let dir = Core::settings().get_data_directory().absolute_path();
                        Core::app().open_folder(&dir);
                    }),
                )
                .margin_left(4.0);
            }

            t.row();

            t.button_image_style(
                "@crash.export",
                Icon::upload(),
                style,
                Rc::new(|| {
                    let dir = Core::settings().get_data_directory();
                    if dir.child("crashes").list().is_empty() && !dir.child("last_log.txt").exists() {
                        Vars::ui().show_info("@crash.none");
                    } else {
                        FileChooser::export("logs", "txt", Rc::new(|f: &Fi| {
                            f.write_string(&Self::get_logs());
                            Ok(())
                        }));
                    }
                }),
            )
            .margin_left(4.0);
        });
    }

    /// `getLogs()`
    fn get_logs() -> String {
        let dir = Core::settings().get_data_directory();
        let log = dir.child("last_log.txt");

        let mut out = String::new();
        for fi in dir.child("crashes").list() {
            out.push_str(&fi.name());
            out.push_str("\n\n");
            out.push_str(&fi.read_string());
            out.push('\n');
        }

        if log.exists() {
            out.push_str("\nlast log:\n");
            out.push_str(&log.read_string());
        }

        out
    }

    /// `addCategory(String name, Drawable icon, Cons<SettingsTable> builder)`
    pub fn add_category(&self, name: &str, icon: Option<DrawableRef>, builder: Rc<dyn Fn(&Rc<SettingsTable>)>) {
        self.s.categories.borrow_mut().push(SettingsCategory::new(name, icon, builder));
    }

    /// `addCategory(String name, String region, Cons<SettingsTable> builder)`
    pub fn add_category_region(&self, name: &str, region: Option<&str>, builder: Rc<dyn Fn(&Rc<SettingsTable>)>) {
        let icon = region.map(|r| Core::atlas().get_drawable::<arc_core::scene::style::texture_region_drawable::TextureRegionDrawable>(r) as DrawableRef);
        let _ = TextureRegion::default;
        self.add_category(name, icon, builder);
    }

    /// `rebuildMenu()`
    fn rebuild_menu(s: &Rc<State>) {
        s.menu.clear_children();

        let style = Styles::flatt();

        let (marg, isize) = (8.0f32, Vars::iconMed);

        s.menu.defaults().size_wh(300.0, 60.0);
        for (text, icon, idx) in [("@settings.game", Icon::settings(), 0), ("@settings.graphics", Icon::image(), 1), ("@settings.sound", Icon::volumeUp(), 2)] {
            let s2 = s.clone();
            s.menu.button_image_style_size(text, icon, style.clone(), isize, Rc::new(move || Self::visible(&s2, idx))).margin_left(marg).row();
        }
        s.menu.button_image_style_size("@settings.language", Icon::chat(), style.clone(), isize, Rc::new(|| Vars::ui().language.borrow().as_ref().unwrap().dialog.show())).margin_left(marg).row();
        if !Vars::mobile() || Core::settings().get_bool("keyboard") {
            s.menu.button_image_style_size("@settings.controls", Icon::r#move(), style.clone(), isize, Rc::new(|| Vars::ui().controls.borrow().as_ref().unwrap().show())).margin_left(marg).row();
        }

        let s2 = s.clone();
        s.menu
            .button_image_style_size(
                "@settings.data",
                Icon::save(),
                style.clone(),
                isize,
                Rc::new(move || {
                    if let Some(d) = s2.data_dialog.borrow().as_ref() {
                        d.show();
                    }
                }),
            )
            .margin_left(marg)
            .row();
        let s2 = s.clone();
        s.menu.button_image_style_size("@settings.dev", Icon::fileCode(), style.clone(), isize, Rc::new(move || Self::visible(&s2, 3))).margin_left(marg).row();

        for (index, cat) in (4..).zip(s.categories.borrow().iter()) {
            let s2 = s.clone();
            match &cat.icon {
                None => {
                    s.menu.button_style(&cat.name, style.clone(), Some(Rc::new(move || Self::visible(&s2, index)))).margin_left(marg).row();
                }
                Some(icon) => {
                    s.menu
                        .button_image_style_size(&cat.name, icon.clone(), style.clone(), isize, Rc::new(move || Self::visible(&s2, index)))
                        .with(|b| {
                            if let Some(image) = b.get_children()[1].find_class::<Image>() {
                                image.set_scaling(Scaling::fit);
                            }
                        })
                        .margin_left(marg)
                        .row();
                }
            }
        }
    }

    /// `addSettings()`
    fn add_settings(s: &Rc<State>) {
        let pct: StringProcessor = Rc::new(|i| format!("{i}%"));
        let (sound, game, graphics, dev) = (&s.sound, &s.game, &s.graphics, &s.dev);
        let mobile = Vars::mobile();

        sound.check_pref("alwaysmusic", false);
        sound.slider_pref_step("musicvol", 100, 0, 100, 1, pct.clone(), None);
        sound.slider_pref_step("sfxvol", 100, 0, 100, 1, pct.clone(), None);
        sound.slider_pref_step("ambientvol", 100, 0, 100, 1, pct.clone(), None);

        game.slider_pref_step("saveinterval", 60, 10, 5 * 120, 10, Rc::new(|i| Core::bundle().format("setting.seconds", &[arc_core::rt::message_format::FmtArg::Long(i as i64)])), None);

        if mobile {
            game.check_pref("autotarget", true);
            game.check_pref_changed(
                "keyboard",
                false,
                Some(Rc::new(|val| {
                    Vars::control().set_input(if val { DesktopInput::new() } else { MobileInput::new() });
                    Core::input().set_use_keyboard(val);
                })),
            );
            if Core::settings().get_bool("keyboard") {
                Vars::control().set_input(DesktopInput::new());
                Core::input().set_use_keyboard(true);
            }
        }
        // the issue with touchscreen support on desktop is that:
        // 1) I can't test it
        // 2) the SDL backend doesn't support multitouch

        game.check_pref_changed(
            "communityservers",
            true,
            Some(Rc::new(|val| {
                Vars::default_servers().clear();
                if val {
                    crate::ui::dialogs::join_dialog::JoinDialog::fetch_servers();
                }
            })),
        );

        game.check_pref("savecreate", true);
        game.check_pref("blockreplace", true);
        game.check_pref("conveyorpathfinding", true);
        game.check_pref("hints", true);

        if !mobile {
            game.check_pref("backgroundpause", true);
            game.check_pref("buildautopause", false);
            game.check_pref("distinctcontrolgroups", true);
        }

        game.check_pref("doubletapmine", false);
        game.check_pref("commandmodehold", true);

        if Vars::steam() {
            game.slider_pref_step(
                "playerlimit",
                16,
                2,
                32,
                1,
                Rc::new(|i| {
                    Vars::platform().update_lobby();
                    i.to_string()
                }),
                None,
            );
        }

        graphics.slider_pref_step(
            "uiEdgePadding",
            0,
            0,
            100,
            1,
            Rc::new(|s| format!("{s}px")),
            Some(Rc::new(|_s| {
                if let Some(ui) = Vars::ui_opt() {
                    ui.update_margins();
                    Core::scene().resize(Core::graphics().get_width(), Core::graphics().get_height());
                }
            })),
        );

        let last_ui_scale = Core::settings().get_int_or("uiscale", 100);

        graphics.slider_pref_step(
            "uiscale",
            100,
            25,
            300,
            5,
            Rc::new(move |s| {
                // if the user changed their UI scale, but then put it back, don't consider it 'changed'
                Core::settings().put("uiscalechanged", s != last_ui_scale);
                format!("{s}%")
            }),
            None,
        );

        graphics.slider_pref_step("screenshake", 4, 0, 8, 1, Rc::new(|i| format!("{}x", arc_core::rt::java::float_to_string(i as f32 / 4.0))), None);

        graphics.slider_pref_step("bloomintensity", 6, 0, 16, 1, Rc::new(|i| format!("{}%", (i as f32 / 4.0 * 100.0) as i32)), None);
        graphics.slider_pref_step("bloomblur", 2, 1, 16, 1, Rc::new(|i| format!("{i}x")), None);

        graphics.slider_pref_step(
            "fpscap",
            240,
            10,
            245,
            5,
            Rc::new(|s| {
                if Vars::ios() {
                    Core::graphics().set_preferred_fps(if s > 240 { 0 } else { s });
                }
                if s > 240 {
                    Core::bundle().get("setting.fpscap.none")
                } else {
                    Core::bundle().format("setting.fpscap.text", &[arc_core::rt::message_format::FmtArg::Long(s as i64)])
                }
            }),
            None,
        );

        if Vars::ios() {
            let value = Core::settings().get_int_or("fpscap", 240);
            Core::graphics().set_preferred_fps(if value > 240 { 0 } else { value });
        }

        graphics.slider_pref_step("chatopacity", 100, 0, 100, 5, pct.clone(), None);
        graphics.slider_pref_step(
            "lasersopacity",
            100,
            0,
            100,
            5,
            Rc::new(|s| {
                if Vars::ui_opt().is_some_and(|u| u.settings.borrow().is_some()) {
                    Core::settings().put("preferredlaseropacity", s);
                }
                format!("{s}%")
            }),
            None,
        );

        graphics.slider_pref_step("unitlaseropacity", 100, 0, 100, 5, pct.clone(), None);
        graphics.slider_pref_step("bridgeopacity", 100, 0, 100, 5, pct.clone(), None);

        graphics.slider_pref_step(
            "maxmagnificationmultiplierpercent",
            100,
            100,
            200,
            25,
            Rc::new(|s| {
                if Vars::ui_opt().is_some_and(|u| u.settings.borrow().is_some()) {
                    Core::settings().put("maxzoomingamemultiplier", s as f32 / 100.0);
                }
                format!("{s}%")
            }),
            None,
        );

        graphics.slider_pref_step(
            "minmagnificationmultiplierpercent",
            100,
            100,
            300,
            25,
            Rc::new(|s| {
                if Vars::ui_opt().is_some_and(|u| u.settings.borrow().is_some()) {
                    Core::settings().put("minzoomingamemultiplier", s as f32 / 100.0);
                }
                format!("{s}%")
            }),
            None,
        );

        if !mobile {
            graphics.check_pref_changed("vsync", true, Some(Rc::new(|b| Core::graphics().set_vsync(b))));
            graphics.check_pref_changed(
                "fullscreen",
                false,
                Some(Rc::new(|b| {
                    Core::graphics().set_fullscreen(b);
                })),
            );

            Core::graphics().set_vsync(Core::settings().get_bool("vsync"));

            if Core::settings().get_bool("fullscreen") {
                arc_core::rt::main_post::post(|| {
                    Core::graphics().set_fullscreen(true);
                });
            }
        } else if !Vars::ios() {
            graphics.check_pref_changed(
                "landscape",
                false,
                Some(Rc::new(|b| {
                    if b {
                        Vars::platform().begin_force_landscape();
                    } else {
                        Vars::platform().end_force_landscape();
                    }
                })),
            );

            if Core::settings().get_bool("landscape") {
                Vars::platform().begin_force_landscape();
            }
        }

        graphics.check_pref("effects", true);
        graphics.check_pref("atmosphere", true);
        graphics.check_pref("drawlight", true);
        graphics.check_pref("destroyedblocks", true);
        graphics.check_pref("blockstatus", false);
        graphics.check_pref("playerchat", true);
        if !mobile {
            graphics.check_pref("coreitems", true);
        }
        graphics.check_pref("minimap", !mobile);
        graphics.check_pref("smoothcamera", true);
        if !mobile {
            graphics.check_pref("detach-camera", false);
        }
        graphics.check_pref("position", false);
        if !mobile {
            graphics.check_pref("mouseposition", false);
        }
        graphics.check_pref("fps", false);
        graphics.check_pref("playerindicators", true);
        graphics.check_pref("showpings", true);
        graphics.check_pref("showotherbuildplans", true);
        graphics.check_pref("indicators", true);
        graphics.check_pref("showweather", true);
        graphics.check_pref("animatedwater", true);

        graphics.check_pref_changed("bloom", true, Some(Rc::new(|val| Vars::renderer().toggle_bloom(val))));

        graphics.check_pref_changed(
            "pixelate",
            false,
            Some(Rc::new(|val| {
                if val {
                    Events::fire_enum(Trigger::enablePixelation);
                }
            })),
        );

        // iOS (and possibly Android) devices do not support linear filtering well, so disable it
        graphics.check_pref_changed(
            "linear",
            !mobile,
            Some(Rc::new(|b| {
                for tex in Core::atlas().get_textures().iter() {
                    let filter = if b { TextureFilter::linear } else { TextureFilter::nearest };
                    tex.set_filter_min_mag(filter, filter);
                }
            })),
        );

        if Core::settings().get_bool("linear") {
            for tex in Core::atlas().get_textures().iter() {
                tex.set_filter_min_mag(TextureFilter::linear, TextureFilter::linear);
            }
        }

        graphics.check_pref("skipcoreanimation", false);
        graphics.check_pref("hidedisplays", false);
        graphics.check_pref("logiclocalization", true);

        if OS::get().is_mac {
            graphics.check_pref("macnotch", false);
        }

        if !mobile {
            Core::settings().put("swapdiagonal", false);
        }

        dev.check_pref_changed(
            "console",
            false,
            Some(Rc::new(|val| {
                if !val {
                    if let Some(c) = Vars::ui().consolefrag.borrow().as_ref() {
                        c.close();
                    }
                }
            })),
        );
        dev.check_pref("drawhitboxes", false);
        dev.check_pref("showperformance", false);

        if !Vars::ios() {
            dev.check_pref("modcrashdisable", true);
        }
    }

    /// `exportData(Fi file)`
    pub fn export_data(file: &Fi) -> std::io::Result<()> {
        use arc_core::rt::zip_output::ZipOutputStream;
        use std::io::Write;
        let mut files: Vec<Fi> = Vec::new();
        files.push(Core::settings().get_settings_file());
        files.extend(Vars::custom_map_directory().list());
        files.extend(Vars::save_directory().list());
        files.extend(Vars::mod_directory().list());
        files.extend(Vars::schematic_directory().list());
        files.extend(Vars::asset_cache_directory().list()); // important for saves
        let data_dir = Core::settings().get_data_directory();
        let base = data_dir.path();

        // add directories
        for other in files.clone() {
            let mut parent = other.parent();
            while !files.iter().any(|f| f.path() == parent.path()) && parent.path() != data_dir.path() {
                files.push(parent.clone());
                parent = parent.parent();
            }
        }

        let fos = file.write();
        let mut zos = ZipOutputStream::new(fos);
        for add in files {
            let mut path = add.path()[base.len().min(add.path().len())..].to_string();
            if add.is_directory() {
                path.push('/');
            }
            // fix trailing / in path
            if path.starts_with('/') {
                path.remove(0);
            }
            zos.put_next_entry(&path)?;
            if !add.is_directory() {
                zos.write_all(&add.read_bytes())?;
            }
            zos.close_entry()?;
        }
        zos.finish()
    }

    /// `importData(Fi file)`
    pub fn import_data(file: &Fi) {
        let dest = Core::files().local("zipdata.zip");
        file.copy_to(&dest);
        let zipped = arc_core::files::zip_fi::ZipFi::new(&dest);

        let base = Core::settings().get_data_directory();
        if !zipped.child("settings.bin").exists() {
            panic!("IllegalArgumentException: Not valid save data.");
        }

        // delete old saves so they don't interfere
        Vars::save_directory().delete_directory();

        // clear old assets cache
        Vars::asset_cache_directory().delete_directory();

        // purge existing tmp data, keep everything else
        Vars::tmp_directory().delete_directory();

        zipped.walk(&mut |f| f.copy_to(&base.child(&f.path())));
        dest.delete();

        // clear old data
        Core::settings().clear();
        // load data so it's saved on exit
        Core::settings().load();
    }

    fn back(s: &Rc<State>) {
        Self::rebuild_menu(s);
        s.prefs.clear_children();
        s.prefs.add(s.menu.clone());
    }

    fn visible(s: &Rc<State>, index: usize) {
        s.prefs.clear_children();

        let mut tables: Vec<Rc<SettingsTable>> = vec![s.game.clone(), s.graphics.clone(), s.sound.clone(), s.dev.clone()];
        for custom in s.categories.borrow().iter() {
            tables.push(custom.table.clone());
        }

        s.prefs.add(tables[index].table.clone());
    }

    /// `addCloseButton()`
    fn add_close_button(dialog: &Rc<BaseDialog>, s: &Rc<State>) {
        let (dw, s2) = (Rc::downgrade(dialog), s.clone());
        dialog
            .buttons
            .button_image(
                "@back",
                Icon::left(),
                Rc::new(move || {
                    if !Self::showing_menu(&s2) {
                        Self::back(&s2);
                    } else if let Some(d) = dw.upgrade() {
                        d.hide();
                    }
                }),
            )
            .size_wh(210.0, 64.0);

        let (dw, s2) = (Rc::downgrade(dialog), s.clone());
        dialog.key_down(move |key| {
            if key == KeyCode::escape || key == KeyCode::back {
                if !Self::showing_menu(&s2) {
                    Self::back(&s2);
                } else if let Some(d) = dw.upgrade() {
                    d.hide();
                }
            }
        });
    }

    /// `prefs.getChildren().first() == menu`
    fn showing_menu(s: &Rc<State>) -> bool {
        s.prefs.get_children().first().is_some_and(|c| std::ptr::addr_eq(&**c as *const dyn arc_core::scene::element::Element, &*s.menu as *const Table as *const dyn arc_core::scene::element::Element))
    }
}

impl Default for SettingsMenuDialog {
    fn default() -> Self {
        Self::new()
    }
}
