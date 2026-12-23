// port of: Mindustry-160.8/core/src/mindustry/core/UI.java


use std::rc::Rc;

use arc_core::core::Core;
use arc_core::rt::throwable::Throwable;
use arc_core::graphics::color::Color;
use arc_core::input::key_code::KeyCode;
use arc_core::math::mathf::Mathf;
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::element::{ElementExt, ElementRef};
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::ui::dialog::Dialog;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::layout::widget_group::WidgetGroup;
use arc_core::util::align::Align;

use crate::gen_::Icon;
use crate::graphics::pal::Pal;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::fragments::loading_fragment::LoadingFragment;
use crate::ui::fragments::performance_fragment::PerformanceFragment;
use crate::ui::styles::Styles;
use crate::vars::Vars;
use arc_core::rt::global::Global;
use arc_core::util::strings::Strings;

struct UiStatics {
    /// `UI.packer`: the packer of the font glyphs (set by `Fonts.loadDefaultFont`)
    packer: Option<std::rc::Rc<std::cell::RefCell<arc_core::graphics::g2d::pixmap_packer::PixmapPacker>>>,
    billions: String,
    millions: String,
    thousands: String,
}

static STATICS: Global<UiStatics> = Global::lazy(|| UiStatics { packer: None, billions: String::new(), millions: String::new(), thousands: String::new() });

/// `UI`: the instance holds the fragments and dialogs (`Vars.ui`).
#[derive(Default)]
pub struct UI {
    /// `drillCursor`, `unloadCursor`, `targetCursor`, `repairCursor`
    pub drill_cursor: std::cell::RefCell<Option<Rc<dyn arc_core::graphics_class::Cursor>>>,
    pub unload_cursor: std::cell::RefCell<Option<Rc<dyn arc_core::graphics_class::Cursor>>>,
    pub target_cursor: std::cell::RefCell<Option<Rc<dyn arc_core::graphics_class::Cursor>>>,
    pub repair_cursor: std::cell::RefCell<Option<Rc<dyn arc_core::graphics_class::Cursor>>>,
    pub loadfrag: std::cell::RefCell<Option<Rc<LoadingFragment>>>,
    pub perffrag: std::cell::RefCell<Option<Rc<PerformanceFragment>>>,
    pub about: std::cell::RefCell<Option<Rc<crate::ui::dialogs::about_dialog::AboutDialog>>>,
    pub discord: std::cell::RefCell<Option<Rc<crate::ui::dialogs::discord_dialog::DiscordDialog>>>,
    pub host: std::cell::RefCell<Option<Rc<crate::ui::dialogs::host_dialog::HostDialog>>>,
    pub bans: std::cell::RefCell<Option<Rc<crate::ui::dialogs::bans_dialog::BansDialog>>>,
    pub admins: std::cell::RefCell<Option<Rc<crate::ui::dialogs::admins_dialog::AdminsDialog>>>,
    pub traces: std::cell::RefCell<Option<Rc<crate::ui::dialogs::trace_dialog::TraceDialog>>>,
    pub language: std::cell::RefCell<Option<Rc<crate::ui::dialogs::language_dialog::LanguageDialog>>>,
    pub full_text: std::cell::RefCell<Option<Rc<crate::ui::dialogs::full_text_dialog::FullTextDialog>>>,
    pub picker: std::cell::RefCell<Option<Rc<crate::ui::dialogs::color_picker::ColorPicker>>>,
    pub load: std::cell::RefCell<Option<Rc<crate::ui::dialogs::load_dialog::LoadDialog>>>,
    pub controls: std::cell::RefCell<Option<Rc<crate::ui::dialogs::keybind_dialog::KeybindDialog>>>,
    pub restart: std::cell::RefCell<Option<Rc<crate::ui::dialogs::game_over_dialog::GameOverDialog>>>,
    pub settings: std::cell::RefCell<Option<Rc<crate::ui::dialogs::settings_menu_dialog::SettingsMenuDialog>>>,
    pub paused: std::cell::RefCell<Option<Rc<crate::ui::dialogs::paused_dialog::PausedDialog>>>,
    pub menufrag: std::cell::RefCell<Option<Rc<crate::ui::fragments::menu_fragment::MenuFragment>>>,
    pub custom: std::cell::RefCell<Option<Rc<crate::ui::dialogs::custom_game_dialog::CustomGameDialog>>>,
    pub hudfrag: std::cell::RefCell<Option<Rc<crate::ui::fragments::hud_fragment::HudFragment>>>,
    pub chatfrag: std::cell::RefCell<Option<Rc<crate::ui::fragments::chat_fragment::ChatFragment>>>,
    pub consolefrag: std::cell::RefCell<Option<Rc<crate::ui::fragments::console_fragment::ConsoleFragment>>>,
    pub minimapfrag: std::cell::RefCell<Option<Rc<crate::ui::fragments::minimap_fragment::MinimapFragment>>>,
    pub content: std::cell::RefCell<Option<Rc<crate::ui::dialogs::content_info_dialog::ContentInfoDialog>>>,
    pub database: std::cell::RefCell<Option<Rc<crate::ui::dialogs::database_dialog::DatabaseDialog>>>,
    pub listfrag: std::cell::RefCell<Option<Rc<crate::ui::fragments::player_list_fragment::PlayerListFragment>>>,
    pub join: std::cell::RefCell<Option<Rc<crate::ui::dialogs::join_dialog::JoinDialog>>>,
    pub schematics: std::cell::RefCell<Option<Rc<crate::ui::dialogs::schematics_dialog::SchematicsDialog>>>,
    pub mods: std::cell::RefCell<Option<Rc<crate::ui::dialogs::mods_dialog::ModsDialog>>>,
    pub hints: std::cell::RefCell<Option<Rc<crate::ui::fragments::hints_fragment::HintsFragment>>>,
    pub planet: std::cell::RefCell<Option<Rc<crate::ui::dialogs::planet_dialog::PlanetDialog>>>,
    pub campaign_rules: std::cell::RefCell<Option<Rc<crate::ui::dialogs::campaign_rules_dialog::CampaignRulesDialog>>>,
    pub campaign_complete: std::cell::RefCell<Option<Rc<crate::ui::dialogs::campaign_complete_dialog::CampaignCompleteDialog>>>,
    pub research: std::cell::RefCell<Option<Rc<crate::ui::dialogs::research_dialog::ResearchDialog>>>,
    pub sector_select: std::cell::RefCell<Option<Rc<crate::ui::dialogs::sector_select_dialog::SectorSelectDialog>>>,
    pub icon_select: std::cell::RefCell<Option<Rc<crate::ui::dialogs::icon_select_dialog::IconSelectDialog>>>,
    /// `labels`
    pub labels: std::cell::RefCell<std::collections::HashMap<i32, Rc<dyn crate::gen_::WorldLabelc>>>,
    pub effects: std::cell::RefCell<Option<Rc<crate::ui::dialogs::effects_dialog::EffectsDialog>>>,
    /// `editor`
    pub editor: std::cell::RefCell<Option<Rc<crate::editor::map_editor_dialog::MapEditorDialog>>>,
    /// `maps`
    pub maps: std::cell::RefCell<Option<Rc<crate::ui::dialogs::editor_maps_dialog::EditorMapsDialog>>>,
    pub logic: std::cell::RefCell<Option<Rc<crate::logic::logic_dialog::LogicDialog>>>,
    pub menu_group: std::cell::RefCell<Option<Rc<WidgetGroup>>>,
    pub hud_group: std::cell::RefCell<Option<Rc<WidgetGroup>>>,
    last_announcement: std::cell::RefCell<Option<ElementRef>>,
    /// Maps popups to ids so that they can be removed or updated by id.
    popups: std::cell::RefCell<std::collections::HashMap<String, Rc<Table>>>,
}

impl UI {
    /// `new UI()` (the `ResetEvent` listener clears the popups)
    pub fn new() -> Rc<UI> {
        let ui = Rc::new(UI::default());
        let w = Rc::downgrade(&ui);
        std::mem::forget(arc_core::events::Events::on(move |_: &crate::game::event_type::ResetEvent| {
            if let Some(ui) = w.upgrade() {
                ui.popups.borrow_mut().clear();
            }
        }));
        ui
    }

    /// `consolefrag.shown()`
    pub fn console_shown(&self) -> bool {
        self.consolefrag.borrow().as_ref().is_some_and(|c| c.shown())
    }

    /// `init()`: the fragments that exist so far.
    pub fn init(&self) {
        let (b, m, t) = (Core::bundle().get("unit.billions"), Core::bundle().get("unit.millions"), Core::bundle().get("unit.thousands"));
        Self::set_unit_names(&b, &m, &t);

        let menu_group = WidgetGroup::create(vec![]);
        let hud_group = WidgetGroup::create(vec![]);
        *self.loadfrag.borrow_mut() = Some(Rc::new(LoadingFragment::new()));
        *self.perffrag.borrow_mut() = Some(Rc::new(PerformanceFragment::new()));

        *self.about.borrow_mut() = Some(Rc::new(crate::ui::dialogs::about_dialog::AboutDialog::new()));
        *self.discord.borrow_mut() = Some(Rc::new(crate::ui::dialogs::discord_dialog::DiscordDialog::new()));
        *self.host.borrow_mut() = Some(Rc::new(crate::ui::dialogs::host_dialog::HostDialog::new()));
        *self.bans.borrow_mut() = Some(Rc::new(crate::ui::dialogs::bans_dialog::BansDialog::new()));
        *self.admins.borrow_mut() = Some(Rc::new(crate::ui::dialogs::admins_dialog::AdminsDialog::new()));
        *self.traces.borrow_mut() = Some(Rc::new(crate::ui::dialogs::trace_dialog::TraceDialog::new()));
        *self.language.borrow_mut() = Some(Rc::new(crate::ui::dialogs::language_dialog::LanguageDialog::new()));
        *self.full_text.borrow_mut() = Some(Rc::new(crate::ui::dialogs::full_text_dialog::FullTextDialog::new()));
        *self.picker.borrow_mut() = Some(Rc::new(crate::ui::dialogs::color_picker::ColorPicker::new()));
        *self.load.borrow_mut() = Some(Rc::new(crate::ui::dialogs::load_dialog::LoadDialog::new()));
        *self.controls.borrow_mut() = Some(Rc::new(crate::ui::dialogs::keybind_dialog::KeybindDialog::new()));
        *self.restart.borrow_mut() = Some(Rc::new(crate::ui::dialogs::game_over_dialog::GameOverDialog::new()));
        *self.settings.borrow_mut() = Some(Rc::new(crate::ui::dialogs::settings_menu_dialog::SettingsMenuDialog::new()));
        *self.paused.borrow_mut() = Some(Rc::new(crate::ui::dialogs::paused_dialog::PausedDialog::new()));
        *self.menufrag.borrow_mut() = Some(Rc::new(crate::ui::fragments::menu_fragment::MenuFragment::new()));
        *self.custom.borrow_mut() = Some(Rc::new(crate::ui::dialogs::custom_game_dialog::CustomGameDialog::new()));
        *self.hudfrag.borrow_mut() = Some(Rc::new(crate::ui::fragments::hud_fragment::HudFragment::new()));
        *self.chatfrag.borrow_mut() = Some(crate::ui::fragments::chat_fragment::ChatFragment::new());
        *self.consolefrag.borrow_mut() = Some(crate::ui::fragments::console_fragment::ConsoleFragment::new());
        *self.minimapfrag.borrow_mut() = Some(Rc::new(crate::ui::fragments::minimap_fragment::MinimapFragment::new()));
        *self.content.borrow_mut() = Some(Rc::new(crate::ui::dialogs::content_info_dialog::ContentInfoDialog::new()));
        *self.database.borrow_mut() = Some(Rc::new(crate::ui::dialogs::database_dialog::DatabaseDialog::new()));
        *self.listfrag.borrow_mut() = Some(Rc::new(crate::ui::fragments::player_list_fragment::PlayerListFragment::new()));
        *self.join.borrow_mut() = Some(Rc::new(crate::ui::dialogs::join_dialog::JoinDialog::new()));
        *self.schematics.borrow_mut() = Some(Rc::new(crate::ui::dialogs::schematics_dialog::SchematicsDialog::new()));
        *self.mods.borrow_mut() = Some(crate::ui::dialogs::mods_dialog::ModsDialog::new());
        *self.hints.borrow_mut() = Some(Rc::new(crate::ui::fragments::hints_fragment::HintsFragment::new()));
        *self.planet.borrow_mut() = Some(crate::ui::dialogs::planet_dialog::PlanetDialog::new());
        *self.campaign_rules.borrow_mut() = Some(Rc::new(crate::ui::dialogs::campaign_rules_dialog::CampaignRulesDialog::new()));
        *self.campaign_complete.borrow_mut() = Some(Rc::new(crate::ui::dialogs::campaign_complete_dialog::CampaignCompleteDialog::new()));
        *self.research.borrow_mut() = Some(Rc::new(crate::ui::dialogs::research_dialog::ResearchDialog::new()));
        *self.sector_select.borrow_mut() = Some(Rc::new(crate::ui::dialogs::sector_select_dialog::SectorSelectDialog::new()));
        *self.icon_select.borrow_mut() = Some(Rc::new(crate::ui::dialogs::icon_select_dialog::IconSelectDialog::new()));
        *self.effects.borrow_mut() = Some(Rc::new(crate::ui::dialogs::effects_dialog::EffectsDialog::new()));
        *self.logic.borrow_mut() = Some(Rc::new(crate::logic::logic_dialog::LogicDialog::new()));
        *self.editor.borrow_mut() = Some(crate::editor::map_editor_dialog::MapEditorDialog::new());
        *self.maps.borrow_mut() = Some(crate::ui::dialogs::editor_maps_dialog::EditorMapsDialog::new());

        let group = Core::scene().root();

        menu_group.set_fill_parent(true);
        menu_group.set_touchable(Touchable::childrenOnly);
        menu_group.visible_by(Rc::new(|| Vars::state().is_menu()));
        hud_group.set_fill_parent(true);
        hud_group.set_touchable(Touchable::childrenOnly);
        hud_group.visible_by(Rc::new(|| Vars::state().is_game()));

        Core::scene().add(menu_group.clone());
        Core::scene().add(hud_group.clone());

        self.hudfrag.borrow().as_ref().unwrap().build(&*hud_group);
        self.menufrag.borrow().as_ref().unwrap().build(&*menu_group);
        self.chatfrag.borrow().as_ref().unwrap().build(&*hud_group);
        self.minimapfrag.borrow().as_ref().unwrap().build(&*hud_group);
        self.listfrag.borrow().as_ref().unwrap().build(&*hud_group);
        self.consolefrag.borrow().as_ref().unwrap().build(&*hud_group);
        self.loadfrag.borrow().as_ref().unwrap().build(&*group);
        self.perffrag.borrow().as_ref().unwrap().build(&*group);
        crate::ui::fragments::fade_in_fragment::FadeInFragment::new().build(&*group);
        *self.menu_group.borrow_mut() = Some(menu_group);
        *self.hud_group.borrow_mut() = Some(hud_group);
    }


    /// `loadSync()`
    pub fn load_sync(&self) {
        use arc_core::scene::actions::actions::Actions as A;
        use arc_core::scene::ui::tooltip::{Tooltip, Tooltips};
        let outline = crate::ui::fonts::Fonts::outline();
        outline.get_data().markup_enabled = true;
        let def = crate::ui::fonts::Fonts::def();
        def.get_data().markup_enabled = true;
        def.set_owns_texture(false);

        let mut fonts = arc_core::struct_::seq::Seq::new();
        Core::assets().get_all(arc_core::assets::asset_descriptor::AssetType::of::<arc_core::graphics::g2d::font::Font>(), &mut fonts);
        for f in fonts.iter() {
            if let Ok(f) = f.clone().downcast::<arc_core::graphics::g2d::font::Font>() {
                f.set_use_integer_positions(true);
            }
        }
        let scene = arc_core::scene::scene::Scene::new();
        Core::set_scene(scene.clone());
        Core::input().add_processor(Rc::new(std::cell::RefCell::new(arc_core::scene::scene::SceneInput(scene))));

        self.update_margins();

        crate::gen_::Tex::load();
        crate::gen_::Icon::load();
        Styles::load();
        crate::gen_::Tex::load_styles();
        Styles::register_default_styles();
        crate::ui::fonts::Fonts::load_content_icons();

        Dialog::set_show_action(Rc::new(|| A::sequence(vec![A::alpha(0.0), A::fade_in(0.1)])));
        Dialog::set_hide_action(Rc::new(|| A::sequence(vec![A::fade_out(0.1)])));

        let tooltips = Tooltips::get_instance();
        tooltips.animations.set(false);
        *tooltips.text_provider.borrow_mut() = Rc::new(|text: &str| {
            let text = text.to_string();
            Tooltip::new(move |t| {
                t.background(Some(Styles::black8())).margin(4.0).add_str(&text);
            })
        });
        if Vars::mobile() {
            tooltips.offset_y.set(tooltips.offset_y.get() + arc_core::scene::ui::layout::scl::Scl::scl(60.0));
        }

        Core::settings().set_error_handler(|e| {
            arc_core::util::log::Log::err_throwable(e);
            arc_core::rt::main_post::post(|| Vars::ui().show_error_message("Failed to access local storage.\nSettings will not be saved."));
        });

        arc_core::scene::event::click_listener::ClickListener::set_global_clicked(Rc::new(|| {
            crate::gen_::Sounds::uiButton().play();
        }));

        let scale = crate::ui::fonts::Fonts::cursor_scale();
        *self.drill_cursor.borrow_mut() = Core::graphics().new_cursor_scaled("drill", scale);
        *self.unload_cursor.borrow_mut() = Core::graphics().new_cursor_scaled("unload", scale);
        *self.target_cursor.borrow_mut() = Core::graphics().new_cursor_scaled("target", scale);
        *self.repair_cursor.borrow_mut() = Core::graphics().new_cursor_scaled("repair", scale);
    }

    /// `update()`
    pub fn update(&self) {
        if Vars::disable_ui() || !Core::has_scene() {
            return;
        }

        crate::core::perf_counter::PerfCounter::ui.begin();

        arc_core::events::Events::fire_enum(crate::game::event_type::Trigger::uiDrawBegin);

        let scene = Core::scene();
        scene.act0();
        scene.draw();

        if Core::input().key_tap(KeyCode::mouseLeft) && scene.has_field() {
            let e = scene.get_hover_element();
            if !e.is_some_and(|e| e.find_class::<arc_core::scene::ui::text_field::TextField>().is_some()) {
                scene.set_keyboard_focus(None);
            }
        }

        arc_core::events::Events::fire_enum(crate::game::event_type::Trigger::uiDrawEnd);

        crate::core::perf_counter::PerfCounter::ui.end();
    }

    /// Updates scene margins based on safe insets and custom edge padding setting.
    /// `updateMargins()`
    pub fn update_margins(&self) {
        let insets = Core::graphics().get_safe_insets();
        let custom_padding = arc_core::scene::ui::layout::scl::Scl::scl(Core::settings().get_int_or("uiEdgePadding", 0) as f32) as i32;

        let scene = Core::scene();
        scene.margin_left.set(insets[0] as f32);
        scene.margin_right.set(insets[1] as f32);
        scene.margin_top.set(insets[2] as f32);
        scene.margin_bottom.set(insets[3] as f32);

        if Core::graphics().get_height() > Core::graphics().get_width() {
            scene.margin_top.set(scene.margin_top.get() + custom_padding as f32);
            scene.margin_bottom.set(scene.margin_bottom.get() + custom_padding as f32);
        } else {
            scene.margin_left.set(scene.margin_left.get() + custom_padding as f32);
            scene.margin_right.set(scene.margin_right.get() + custom_padding as f32);
        }
    }

    /// `resize(int width, int height)`
    pub fn resize(&self, width: i32, height: i32) {
        if !Core::has_scene() {
            return;
        }

        self.update_margins();

        Core::scene().resize(width, height);
        arc_core::events::Events::fire(&crate::game::event_type::ResizeEvent);
    }

    /// `addDescTooltip(Element elem, String description)`
    pub fn add_desc_tooltip(&self, elem: &ElementRef, description: Option<&str>) {
        let Some(description) = description else { return };
        let description = description.to_string();

        let tooltip = arc_core::scene::ui::tooltip::Tooltip::new(move |t| {
            t.background(Some(Styles::black8())).margin(4.0).add_str(&description).color(&Color::lightGray);
        });
        tooltip.allow_mobile.set(true);
        *tooltip.container_position_hook.borrow_mut() = Some(Rc::new(|tt, element, _x, _y| {
            tt.set_target_actor(element);
            let mut pos = arc_core::math::geom::vec2::Vec2::new(0.0, 0.0);
            element.local_to_stage_coordinates(&mut pos);
            tt.container.pack();
            tt.container.set_position_align(pos.x, pos.y, Align::topLeft);
            tt.container.set_origin(0.0, element.get_height());
        }));
        elem.add_listener(tooltip);
    }

    /// `formatIcons(String s)`: replaces `:name:` icon names with their glyphs.
    pub fn format_icons(s: &str) -> String {
        if !s.contains(':') {
            return s.to_string();
        }

        let mut buffer = String::new();
        let mut changed = false;

        let mut check_icon = false;
        for token in arc_core::rt::jregex::split(s, ":") {
            if check_icon {
                let codes = crate::gen_::Iconc::codes();
                if codes.contains_key(&token.to_string()) {
                    if let Some(c) = char::from_u32(codes.get(&token.to_string()) as u32) {
                        buffer.push(c);
                    }
                    changed = true;
                    check_icon = false;
                } else if crate::ui::fonts::Fonts::has_unicode_str(&token) {
                    buffer.push_str(&crate::ui::fonts::Fonts::get_unicode_str(&token));
                    changed = true;
                    check_icon = false;
                } else {
                    buffer.push(':');
                    buffer.push_str(&token);
                }
            } else {
                buffer.push_str(&token);
                check_icon = true;
            }
        }

        if changed { buffer } else { s.to_string() }
    }

    /// `getIcon(String name)`
    pub fn get_icon(&self, name: &str) -> arc_core::scene::style::drawable::DrawableRef {
        if let Some(d) = crate::gen_::Icon::icons().get(&name.to_string()) {
            return d.clone();
        }
        Core::atlas().get_drawable::<arc_core::scene::style::texture_region_drawable::TextureRegionDrawable>("error")
    }

    /// `getIcon(String name, String def)`
    pub fn get_icon_def(&self, name: &str, def: &str) -> arc_core::scene::style::drawable::DrawableRef {
        if let Some(d) = crate::gen_::Icon::icons().get(&name.to_string()) {
            return d.clone();
        }
        self.get_icon(def)
    }

    /// `loadAnd(Runnable call)`
    pub fn load_and(&self, call: impl Fn() + 'static) {
        self.load_and_text("@loading", call);
    }

    /// `loadAnd(String text, Runnable call)`
    pub fn load_and_text(&self, text: &str, call: impl Fn() + 'static) {
        let lf = self.loadfrag.borrow().clone().expect("NullPointerException: ui.loadfrag");
        lf.show_text(text);
        arc_core::util::time::Time::run_task(7.0, move || {
            call();
            lf.hide();
        });
    }

    /// `showTextInput(String title, String text, int textLength, String def, boolean numbers, boolean allowEmpty, Cons<String> confirmed, Runnable closed)`
    pub fn show_text_input_full(&self, title_text: &str, text: &str, text_length: i32, def: &str, numbers: bool, allow_empty: bool, confirmed: Rc<dyn Fn(String)>, closed: Rc<dyn Fn()>) {
        if Vars::mobile() {
            let translate = |s: &str| s.strip_prefix('@').map_or_else(|| s.to_string(), |key| Core::bundle().get(key));
            Core::input().get_text_input(arc_core::input_class::TextInput {
                title: translate(title_text),
                text: def.to_string(),
                numeric: numbers,
                max_length: text_length,
                accepted: confirmed,
                canceled: closed,
                allow_empty,
                message: translate(text),
                ..Default::default()
            });
            return;
        }

        let dialog = Dialog::new(title_text);
        dialog.cont.image_color(Some(crate::gen_::Tex::whiteui()), Pal::accent).width(400.0).pad(2.0).height(4.0);
        dialog.cont.row();
        dialog.cont.add_str(text).row();
        let filter: arc_core::scene::ui::text_field::TextFieldFilter = if numbers { arc_core::scene::ui::text_field::digits_only() } else { Rc::new(|_, _| true) };
        let field = dialog.cont.field(Some(def), Some(Rc::new(|_| {}))).size_wh(400.0, 50.0).get();
        field.set_max_length(text_length);
        field.set_filter(Some(filter));
        dialog.buttons.defaults().size_wh(120.0, 54.0).pad(4.0);
        {
            let (d, closed) = (Rc::downgrade(&dialog), closed.clone());
            dialog.buttons.button("@cancel", Some(Rc::new(move || {
                closed();
                if let Some(d) = d.upgrade() {
                    d.hide();
                }
            })));
        }
        {
            let (d, f, confirmed) = (Rc::downgrade(&dialog), field.clone(), confirmed.clone());
            let f2 = field.clone();
            dialog.buttons.button("@ok", Some(Rc::new(move || {
                confirmed(f.get_text());
                if let Some(d) = d.upgrade() {
                    d.hide();
                }
            }))).disabled_by(move |_| !allow_empty && f2.get_text().is_empty());
        }

        {
            let (d, f, confirmed) = (Rc::downgrade(&dialog), field.clone(), confirmed);
            dialog.key_down_key(KeyCode::enter, Rc::new(move || {
                let text = f.get_text();
                if allow_empty || !text.is_empty() {
                    confirmed(text);
                    if let Some(d) = d.upgrade() {
                        d.hide();
                    }
                }
            }));
        }

        dialog.close_on_back_then(closed);
        dialog.show();

        Core::scene().set_keyboard_focus(Some(field.clone() as ElementRef));
        field.set_cursor_position(def.encode_utf16().count() as i32);
    }

    /// `showTextInput(String title, String text, String def, Cons<String> confirmed)`
    pub fn show_text_input(&self, title: &str, text: &str, def: &str, confirmed: Rc<dyn Fn(String)>) {
        self.show_text_input_len(title, text, 32, def, confirmed);
    }

    /// `showTextInput(String title, String text, int textLength, String def, Cons<String> confirmed)`
    pub fn show_text_input_len(&self, title: &str, text: &str, text_length: i32, def: &str, confirmed: Rc<dyn Fn(String)>) {
        self.show_text_input_numeric(title, text, text_length, def, false, confirmed);
    }

    /// `showTextInput(String title, String text, int textLength, String def, boolean numeric, Cons<String> confirmed)`
    pub fn show_text_input_numeric(&self, title: &str, text: &str, text_length: i32, def: &str, numeric: bool, confirmed: Rc<dyn Fn(String)>) {
        self.show_text_input_full(title, text, text_length, def, numeric, false, confirmed, Rc::new(|| {}));
    }

    /// `showInfoFade(String info)`
    pub fn show_info_fade(&self, info: &str) {
        self.show_info_fade_duration(info, 7.0);
    }

    /// `showInfoFade(String info, float duration)`
    pub fn show_info_fade_duration(&self, info: &str, duration: f32) {
        let cinfo = Core::scene().find("coreinfo");
        let table = Table::create();
        table.set_touchable(Touchable::disabled);
        table.set_fill_parent(true);
        if let Some(c) = cinfo {
            if c.visible() && !Vars::state().is_menu() {
                table.margin_top(c.get_pref_height() / arc_core::scene::ui::layout::scl::Scl::scl1() / 2.0);
            }
        }
        table.actions(vec![Actions::fade_out_interp(duration, Some(&arc_core::math::interp::fade)) as _, Actions::remove() as _]);
        table.top().add_str("").style(Some(&*Styles::outline_label() as &dyn std::any::Any)).pad_top(10.0).get().set_text(info);
        Core::scene().add(table);
    }

    /// Shows a fading label at the top of the screen.
    /// `showInfoToast(String info, float duration)`
    pub fn show_info_toast(&self, info: &str, duration: f32) {
        let cinfo = Core::scene().find("coreinfo");
        let table = Table::create();
        table.set_touchable(Touchable::disabled);
        table.set_fill_parent(true);
        if let Some(c) = cinfo {
            if c.visible() && !Vars::state().is_menu() {
                table.margin_top(c.get_pref_height() / arc_core::scene::ui::layout::scl::Scl::scl1() / 2.0);
            }
        }
        let weak = Rc::downgrade(&table);
        table.visible_by(Rc::new(move || {
            if Vars::state().is_menu() {
                if let Some(t) = weak.upgrade() {
                    t.remove();
                }
            }
            Vars::ui().hudfrag.borrow().as_ref().is_none_or(|h| h.shown_field())
        }));
        table.actions(vec![Actions::delay(duration * 0.9) as _, Actions::fade_out_interp(duration * 0.1, Some(&arc_core::math::interp::fade)) as _, Actions::remove() as _]);
        let info = info.to_string();
        table.top().table_background_cons(Some(Styles::black3()), move |t| {
            t.margin(4.0);
            t.add_str(&info).style(Some(&*Styles::outline_label() as &dyn std::any::Any));
        }).pad_top(10.0);
        Core::scene().add(table.clone());
        *self.last_announcement.borrow_mut() = Some(table);
    }

    /// Shows a label at some position on the screen. Does not fade.
    /// `showInfoPopup(String info, String id, float duration, int align, int top, int left, int bottom, int right)`
    #[allow(clippy::too_many_arguments)]
    pub fn show_info_popup(&self, info: Option<&str>, id: Option<&str>, duration: f32, align: i32, top: i32, left: i32, bottom: i32, right: i32) {
        let Some(info) = info else {
            // null info allows deletion of old popups provided they have ids
            if let Some(id) = id {
                if let Some(t) = self.popups.borrow_mut().remove(id) {
                    t.remove();
                }
            }
            return;
        };
        let table = Table::create();
        if let Some(id) = id {
            let old = self.popups.borrow_mut().insert(id.to_string(), table.clone());
            if let Some(o) = old {
                o.remove();
            }
        }
        table.set_fill_parent(true);
        table.set_touchable(Touchable::disabled);
        let (weak, id_s) = (Rc::downgrade(&table), id.map(|s| s.to_string()));
        table.visible_by(Rc::new(move || {
            if Vars::state().is_menu() {
                if let Some(t) = weak.upgrade() {
                    t.remove();
                }
                if let Some(id) = &id_s {
                    Vars::ui().popups.borrow_mut().remove(id);
                }
            }
            Vars::ui().hudfrag.borrow().as_ref().is_none_or(|h| h.shown_field())
        }));
        let id_s = id.map(|s| s.to_string());
        table.actions(vec![
            Actions::delay(duration) as _,
            Actions::remove() as _,
            Actions::run(Rc::new(move || {
                if let Some(id) = &id_s {
                    Vars::ui().popups.borrow_mut().remove(id);
                }
            })) as _,
        ]);
        let info = info.to_string();
        table.align(align).table_background_cons(Some(Styles::black3()), move |t| {
            t.margin(4.0);
            t.add_str(&info).style(Some(&*Styles::outline_label() as &dyn std::any::Any));
        }).pad4(top as f32, left as f32, bottom as f32, right as f32);
        Core::scene().add(table);
    }

    /// `showInfo(String info)`
    /// `showLabel(String info, int id, float duration, float worldx, float worldy, int flags)`
    pub fn show_label(&self, info: Option<&str>, id: i32, duration: f32, worldx: f32, worldy: f32, flags: i32) {
        use crate::gen_::{WorldLabel, WorldLabelc};
        let Some(info) = info else {
            // null info allows deletion of old labels provided they have ids
            let label = self.labels.borrow_mut().remove(&id);
            if let Some(l) = label {
                l.remove();
            }
            return;
        };

        let label: Rc<dyn WorldLabelc> = if id == -1 {
            WorldLabel::create()
        } else {
            let existing = self.labels.borrow().get(&id).cloned();
            match existing {
                Some(l) => l,
                None => {
                    let l = WorldLabel::create();
                    self.labels.borrow_mut().insert(id, l.clone());
                    l
                }
            }
        }; // todo: pool?
        label.set_id(i32::MIN); // arbitrary value that won't be synced to, it's fine if IDs conflict
        label.set_x(worldx);
        label.set_y(worldy);
        label.set_text(info.to_string());
        label.set_flags(flags as i8); // flag | flag2 at call site turns it into an int so the flags param here has to be int or casting has to be done at every call site
        label.set_duration(if duration == f32::MAX { -1.0 } else { duration }); // prefer -1 to Float.MAX_VALUE so that the update() function isn't called every tick
        if id != -1 && label.duration() >= 0.0 && label.expired().is_none() {
            label.set_expired(Some(Rc::new(move || {
                Vars::ui().labels.borrow_mut().remove(&id);
            }))); // only set once to prevent extra garbage for updated labels
        }
        label.add();
    }

    pub fn show_info(&self, info: &str) {
        let d = Dialog::new("");
        d.get_cell(&*d.cont).map(|c| arc_core::scene::ui::layout::cell::Cell::<Table>::from_data(c).grow_x());
        d.cont.margin(15.0);
        d.cont.add_str(info).width(400.0).wrap().get().set_alignment2(Align::center, Align::center);
        let w = Rc::downgrade(&d);
        d.buttons.button("@ok", Some(Rc::new(move || if let Some(d) = w.upgrade() { d.hide() }))).size_wh(110.0, 50.0).pad(4.0);
        let w = Rc::downgrade(&d);
        d.key_down_key(KeyCode::enter, Rc::new(move || if let Some(d) = w.upgrade() { d.hide() }));
        d.close_on_back();
        d.show();
    }

    /// `showInfoOnHidden(String info, Runnable listener)`
    pub fn show_info_on_hidden(&self, info: &str, listener: Rc<dyn Fn()>) {
        let d = Dialog::new("");
        d.get_cell(&*d.cont).map(|c| arc_core::scene::ui::layout::cell::Cell::<Table>::from_data(c).grow_x());
        d.cont.margin(15.0);
        d.cont.add_str(info).width(400.0).wrap().get().set_alignment2(Align::center, Align::center);
        let w = Rc::downgrade(&d);
        d.buttons.button("@ok", Some(Rc::new(move || if let Some(d) = w.upgrade() { d.hide() }))).size_wh(110.0, 50.0).pad(4.0);
        d.hidden(listener);
        d.close_on_back();
        d.show();
    }

    /// `showStartupInfo(String info)`
    pub fn show_startup_info(&self, info: &str) {
        let d = Dialog::new("");
        d.get_cell(&*d.cont).map(|c| arc_core::scene::ui::layout::cell::Cell::<Table>::from_data(c).grow_x());
        d.cont.margin(15.0);
        d.cont.add_str(info).width(400.0).wrap().get().set_alignment(Align::left);
        let w = Rc::downgrade(&d);
        d.buttons.button("@ok", Some(Rc::new(move || if let Some(d) = w.upgrade() { d.hide() }))).size_wh(110.0, 50.0).pad(4.0);
        d.close_on_back();
        d.show();
    }

    /// `showErrorMessage(String text)`
    pub fn show_error_message(&self, text: &str) {
        let d = Dialog::new("");
        d.set_fill_parent(true);
        d.cont.margin(15.0);
        d.cont.add_str("@error.title");
        d.cont.row();
        d.cont.image_color(Some(crate::gen_::Tex::whiteui()), Color::scarlet).width(300.0).pad(2.0).height(4.0);
        d.cont.row();
        d.cont.add_str(text).pad(2.0).grow_x().wrap().get().set_alignment(Align::center);
        d.cont.row();
        let w = Rc::downgrade(&d);
        d.cont.button("@ok", Some(Rc::new(move || if let Some(d) = w.upgrade() { d.hide() }))).size_wh(120.0, 50.0).pad(4.0);
        d.close_on_back();
        d.show();
    }

    /// `showException(Throwable t)`, `showException(String text, Throwable exc)` (without a text: `""`)
    pub fn show_exception(&self, text: &str, exc: impl Into<Throwable>) {
        self.show_throwable(text, &exc.into());
    }

    fn show_throwable(&self, text: &str, exc: &Throwable) {
        let Some(lf) = self.loadfrag.borrow().clone() else { return };

        lf.hide();
        let message = Strings::get_final_message(exc);
        let d = Dialog::new("");
        d.set_fill_parent(true);
        d.cont.margin(15.0);
        d.cont.add_str("@error.title").colspan(2);
        d.cont.row();
        d.cont.image_color(Some(crate::gen_::Tex::whiteui()), Color::scarlet).width(300.0).pad(2.0).colspan(2).height(4.0);
        d.cont.row();
        let shown = if let Some(k) = text.strip_prefix('@') { Core::bundle().get(k) } else { text.to_string() };
        d.cont
            .add_str(&format!("{}{}", shown, message.map_or_else(String::new, |m| format!("\n[lightgray]({m})"))))
            .colspan(2)
            .wrap()
            .grow_x()
            .center()
            .get()
            .set_alignment(Align::center);
        d.cont.row();

        let details = Strings::neat_error(exc);
        let col = arc_core::scene::ui::layout::collapser::Collapser::new_cons(move |base| {
            base.pane_cons(|t| {
                t.margin(14.0);
                t.add_str(&details).color(&Color::lightGray).left();
            });
        }, true);
        let c1 = col.clone();
        let c2 = col.clone();
        d.cont.button_style("@details", Styles::togglet(), Some(Rc::new(move || c1.toggle()))).size_wh(180.0, 50.0).checked_by(move |_| !c2.is_collapsed()).fill_x().right();
        let w = Rc::downgrade(&d);
        d.cont.button("@ok", Some(Rc::new(move || if let Some(d) = w.upgrade() { d.hide() }))).size_wh(110.0, 50.0).fill_x().left();
        d.cont.row();
        d.cont.add(col).colspan(2).pad(2.0);
        d.close_on_back();
        d.show();
    }

    /// `showText(String titleText, String text)`
    pub fn show_text(&self, title_text: &str, text: &str) {
        self.show_text_align(title_text, text, Align::center);
    }

    /// `showText(String titleText, String text, int align)`
    pub fn show_text_align(&self, title_text: &str, text: &str, align: i32) {
        let d = Dialog::new(title_text);
        d.cont.row();
        d.cont.image_color(Some(crate::gen_::Tex::whiteui()), Pal::accent).width(400.0).pad(2.0).colspan(2).height(4.0);
        d.cont.row();
        d.cont.add_str(text).width(400.0).wrap().get().set_alignment2(align, align);
        d.cont.row();
        let w = Rc::downgrade(&d);
        d.buttons.button("@ok", Some(Rc::new(move || if let Some(d) = w.upgrade() { d.hide() }))).size_wh(110.0, 50.0).pad(4.0);
        d.close_on_back();
        d.show();
    }

    /// `showInfoText(String titleText, String text)`
    pub fn show_info_text(&self, title_text: &str, text: &str) {
        let d = Dialog::new(title_text);
        d.cont.margin(15.0);
        d.cont.add_str(text).width(400.0).wrap().left().get().set_alignment2(Align::left, Align::left);
        let w = Rc::downgrade(&d);
        d.buttons.button("@ok", Some(Rc::new(move || if let Some(d) = w.upgrade() { d.hide() }))).size_wh(110.0, 50.0).pad(4.0);
        d.close_on_back();
        d.show();
    }

    /// `showSmall(String titleText, String text)`
    pub fn show_small(&self, title_text: &str, text: &str) {
        let d = Dialog::new(title_text);
        d.cont.margin(10.0);
        d.cont.add_str(text);
        d.title_table.row();
        d.title_table.image_color(Some(crate::gen_::Tex::whiteui()), Pal::accent).height(3.0).grow_x().pad(2.0);
        let w = Rc::downgrade(&d);
        d.buttons.button("@ok", Some(Rc::new(move || if let Some(d) = w.upgrade() { d.hide() }))).size_wh(110.0, 50.0).pad(4.0);
        d.close_on_back();
        d.show();
    }

    /// `showConfirm(String text, Runnable confirmed)`
    pub fn show_confirm_text(&self, text: &str, confirmed: Rc<dyn Fn()>) {
        self.show_confirm_hide("@confirm", text, None, confirmed);
    }

    /// `showConfirm(String title, String text, Runnable confirmed)`
    pub fn show_confirm(&self, title: &str, text: &str, confirmed: Rc<dyn Fn()>) {
        self.show_confirm_hide(title, text, None, confirmed);
    }

    /// `showConfirm(String title, String text, Boolp hide, Runnable confirmed)`
    pub fn show_confirm_hide(&self, title: &str, text: &str, hide: Option<Rc<dyn Fn() -> bool>>, confirmed: Rc<dyn Fn()>) {
        let dialog = BaseDialog::new(title);
        dialog.cont.add_str(text).width(if Vars::mobile() { 400.0 } else { 500.0 }).wrap().pad(4.0).get().set_alignment2(Align::center, Align::center);
        dialog.buttons.defaults().size_wh(200.0, 54.0).pad(2.0);
        dialog.set_fill_parent(false);
        let w = Rc::downgrade(&dialog);
        dialog.buttons.button_image("@cancel", Icon::cancel(), Rc::new({
            let w = w.clone();
            move || if let Some(d) = w.upgrade() { d.hide() }
        }));
        {
            let (w, confirmed) = (w.clone(), confirmed.clone());
            dialog.buttons.button_image("@ok", Icon::ok(), Rc::new(move || {
                if let Some(d) = w.upgrade() {
                    d.hide();
                }
                confirmed();
            }));
        }
        if let Some(hide) = hide {
            let w = w.clone();
            dialog.update(Rc::new(move || {
                if hide() {
                    if let Some(d) = w.upgrade() {
                        d.hide();
                    }
                }
            }));
        }
        {
            let (w, confirmed) = (w.clone(), confirmed);
            dialog.key_down_key(KeyCode::enter, Rc::new(move || {
                if let Some(d) = w.upgrade() {
                    d.hide();
                }
                confirmed();
            }));
        }
        for key in [KeyCode::escape, KeyCode::back] {
            let w = w.clone();
            dialog.key_down_key(key, Rc::new(move || if let Some(d) = w.upgrade() { d.hide() }));
        }
        dialog.show();
    }

    /// `showCustomConfirm(String title, String text, String yes, String no, Runnable confirmed, Runnable denied)`
    pub fn show_custom_confirm(&self, title: &str, text: &str, yes: &str, no: &str, confirmed: Rc<dyn Fn()>, denied: Rc<dyn Fn()>) {
        let dialog = BaseDialog::new(title);
        dialog.cont.add_str(text).width(if Vars::mobile() { 400.0 } else { 500.0 }).wrap().pad(4.0).get().set_alignment2(Align::center, Align::center);
        dialog.buttons.defaults().size_wh(200.0, 54.0).pad(2.0);
        dialog.set_fill_parent(false);
        let w = Rc::downgrade(&dialog);
        {
            let w = w.clone();
            dialog.buttons.button(no, Some(Rc::new(move || {
                if let Some(d) = w.upgrade() {
                    d.hide();
                }
                denied();
            })));
        }
        {
            let w = w.clone();
            dialog.buttons.button(yes, Some(Rc::new(move || {
                if let Some(d) = w.upgrade() {
                    d.hide();
                }
                confirmed();
            })));
        }
        for key in [KeyCode::escape, KeyCode::back] {
            let w = w.clone();
            dialog.key_down_key(key, Rc::new(move || if let Some(d) = w.upgrade() { d.hide() }));
        }
        dialog.show();
    }

    /// `hasAnnouncement()`
    pub fn has_announcement(&self) -> bool {
        self.last_announcement.borrow().as_ref().is_some_and(|e| e.has_parent())
    }

    /// Display text in the middle of the screen, then fade out.
    /// `announce(String text)`
    pub fn announce(&self, text: &str) {
        self.announce_duration(text, 3.0);
    }

    /// `announce(String text, float duration)`
    pub fn announce_duration(&self, text: &str, duration: f32) {
        let t = Table::create_background(Some(Styles::black3()));
        t.set_touchable(Touchable::disabled);
        t.margin(8.0);
        t.add_str(text).style(Some(&*Styles::outline_label() as &dyn std::any::Any)).label_align(Align::center);
        let w = Rc::downgrade(&t);
        t.update(Rc::new(move || {
            let Some(t) = w.upgrade() else { return };
            t.set_position_align(Core::graphics().get_width() as f32 / 2.0, Core::graphics().get_height() as f32 / 2.0, Align::center);
            t.to_front();

            if Vars::state().is_menu() || !Vars::ui().hudfrag.borrow().as_ref().is_none_or(|h| h.shown_field()) {
                t.remove();
            }
        }));
        t.actions(vec![Actions::fade_out_interp(duration, Some(&arc_core::math::interp::pow4In)) as _, Actions::remove() as _]);
        t.pack();
        t.act(0.1);
        Core::scene().add(t.clone());
        *self.last_announcement.borrow_mut() = Some(t);
    }

    /// `showOkText(String title, String text, Runnable confirmed)`
    pub fn show_ok_text(&self, title: &str, text: &str, confirmed: Rc<dyn Fn()>) {
        let dialog = BaseDialog::new(title);
        dialog.cont.add_str(text).width(500.0).wrap().pad(4.0).get().set_alignment2(Align::center, Align::center);
        dialog.buttons.defaults().size_wh(200.0, 54.0).pad(2.0);
        dialog.set_fill_parent(false);
        let w = Rc::downgrade(&dialog);
        dialog.buttons.button("@ok", Some(Rc::new(move || {
            if let Some(d) = w.upgrade() {
                d.hide();
            }
            confirmed();
        })));
        dialog.show();
    }
    /// `UI.packer`
    pub fn packer() -> Option<std::rc::Rc<std::cell::RefCell<arc_core::graphics::g2d::pixmap_packer::PixmapPacker>>> {
        STATICS.get().packer.clone()
    }

    /// `UI.packer = packer`
    pub fn set_packer(packer: std::rc::Rc<std::cell::RefCell<arc_core::graphics::g2d::pixmap_packer::PixmapPacker>>) {
        STATICS.get().packer = Some(packer);
    }

    /// `UI.millions`
    pub fn millions() -> String {
        STATICS.get().millions.clone()
    }

    /// `UI.thousands`
    pub fn thousands() -> String {
        STATICS.get().thousands.clone()
    }

    /// `UI.billions`
    pub fn billions() -> String {
        STATICS.get().billions.clone()
    }

    /// `loadColors()`
    pub fn load_colors() {
        use arc_core::graphics::color::Color;
        use arc_core::graphics::colors::Colors;
        use crate::graphics::pal::Pal;
        Colors::put("accent", Pal::accent);
        Colors::put("unlaunched", Color::value_of("8982ed"));
        let mut highlight = Pal::accent.cpy();
        highlight.lerp(&Color::white, 0.3);
        Colors::put("highlight", highlight);
        Colors::put("stat", Pal::stat);
        Colors::put("negstat", Pal::negativeStat);
    }

    /// `billions, millions, thousands = Core.bundle.get("unit...")` (set by `loadSync`)
    pub fn set_unit_names(billions: &str, millions: &str, thousands: &str) {
        let s = STATICS.get();
        s.billions = billions.to_string();
        s.millions = millions.to_string();
        s.thousands = thousands.to_string();
    }

    /// Formats time with hours:minutes:seconds.
    pub fn format_time(ticks: f32) -> String {
        let seconds = (ticks / 60.0) as i32;
        if seconds < 60 {
            return format!("0:{}{}", if seconds < 10 { "0" } else { "" }, seconds);
        }

        let minutes = seconds / 60;
        let mod_sec = seconds % 60;
        if minutes < 60 {
            return format!("{}:{}{}", minutes, if mod_sec < 10 { "0" } else { "" }, mod_sec);
        }

        let hours = minutes / 60;
        let mod_minute = minutes % 60;

        format!("{}:{}{}:{}{}", hours, if mod_minute < 10 { "0" } else { "" }, mod_minute, if mod_sec < 10 { "0" } else { "" }, mod_sec)
    }

    /// `formatAmount(long number)`
    pub fn format_amount(number: i64) -> String {
        // prevent things like bars displaying erroneous representations of casted infinities
        if number == i64::MAX {
            return "∞".to_string();
        }
        if number == i64::MIN {
            return "-∞".to_string();
        }

        let s = STATICS.get();
        let mag = number.wrapping_abs();
        let sign = if number < 0 { "-" } else { "" };
        if mag >= 1_000_000_000 {
            format!("{}{}[gray]{}[]", sign, Strings::fixed(mag as f32 / 1_000_000_000.0, 1), s.billions)
        } else if mag >= 1_000_000 {
            format!("{}{}[gray]{}[]", sign, Strings::fixed(mag as f32 / 1_000_000.0, 1), s.millions)
        } else if mag >= 10_000 {
            format!("{}[gray]{}[]", number / 1000, s.thousands)
        } else if mag >= 1000 {
            format!("{}{}[gray]{}[]", sign, Strings::fixed(mag as f32 / 1000.0, 1), s.thousands)
        } else {
            number.to_string()
        }
    }

    /// `roundAmount(int number)` (the two branches 1000 and 100 are the same in Java)
    #[allow(clippy::if_same_then_else)]
    pub fn round_amount(number: i32) -> i32 {
        if number >= 1_000_000_000 {
            Mathf::round_int_step(number, 100_000_000)
        } else if number >= 1_000_000 {
            Mathf::round_int_step(number, 100_000)
        } else if number >= 10_000 {
            Mathf::round_int_step(number, 1000)
        } else if number >= 1000 {
            Mathf::round_int_step(number, 100)
        } else if number >= 100 {
            Mathf::round_int_step(number, 100)
        } else if number >= 10 {
            Mathf::round_int_step(number, 10)
        } else {
            number
        }
    }
}
