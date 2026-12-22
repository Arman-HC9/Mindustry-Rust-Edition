// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/CustomRulesDialog.java

//! Port notes: `rules` is a shared `Rc<RefCell<Rules>>`; the `Cons<T>`/`Prov<T>` pairs of Java are closures on `&mut Rules` / `&Rules`.
//! The dialog is a composition (`Rc<BaseDialog>` + `Rc<State>`); the `check`/`number`/`numberi`/`text`/`team` helpers are public functions taking the state.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::rt::reflect::{FromValue, ToValue};
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::button_group::ButtonGroup;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::layout::cell::Cell as UiCell;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::struct_::seq::Seq;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::scene::ui::text_button::TextButton;
use arc_core::scene::ui::text_field::TextField;
use arc_core::util::log::Log;
use arc_core::util::strings::Strings;
use arc_core::util::time::toMinutes;

use crate::audio::music_container::MusicContainer;
use crate::ctype::content_type::ContentType;
use crate::editor::banned_content_dialog::{BannedContentDialog, BannedKind};
use crate::game::rules::Rules;
use crate::game::team::Team;
use crate::gen_::{Icon, Tex};
use crate::graphics::pal::Pal;
use crate::io::json_io::JsonIO;
use crate::type_::item_stack::ItemStack;
use crate::type_::weather_class::WeatherEntry;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::dialogs::loadout_dialog::LoadoutDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

type Runnable = Rc<dyn Fn()>;

/// `Rules` access: a setter (`Cons<T>`) and a getter (`Prov<T>`) over the shared rules
type Set<T> = Rc<dyn Fn(&mut Rules, T)>;
type Get<T> = Rc<dyn Fn(&Rules) -> T>;
type Cond = Rc<dyn Fn(&Rules) -> bool>;

fn always() -> Cond {
    Rc::new(|_| true)
}

pub struct State {
    rules: RefCell<Rc<RefCell<Rules>>>,
    main: RefCell<Option<Rc<Table>>>,
    resetter: RefCell<Option<Rc<dyn Fn() -> Rules>>>,
    loadout_dialog: LoadoutDialog,
    banned_blocks: BannedContentDialog,
    banned_units: BannedContentDialog,
    show_rule_edit_rule: bool,
    categories: RefCell<Vec<Rc<Table>>>,
    category_names: RefCell<Vec<String>>,
    current: RefCell<Rc<Table>>,
    current_name: RefCell<String>,
    rule_search: RefCell<String>,
    /// for modding to easily add new rules
    additional_setup: RefCell<Vec<Runnable>>,
    dialog: RefCell<std::rc::Weak<BaseDialog>>,
}

/// `CustomRulesDialog`
pub struct CustomRulesDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

/// `JsonIO.copy(from, to)` for rules
fn copy_rules(from: &Rules, to: &mut Rules) {
    let dest = to.to_value();
    JsonIO::copy_into(&from.to_value(), &dest);
    *to = Rules::from_value(&dest);
}

impl CustomRulesDialog {
    /// `new CustomRulesDialog()`
    pub fn new() -> CustomRulesDialog {
        Self::new_edit_rule(false)
    }

    /// `new CustomRulesDialog(boolean showRuleEditRule)`
    pub fn new_edit_rule(show_rule_edit_rule: bool) -> CustomRulesDialog {
        let dialog = BaseDialog::new("@mode.custom");

        let s = Rc::new(State {
            rules: RefCell::new(Rc::new(RefCell::new(Rules::default()))),
            main: RefCell::new(None),
            resetter: RefCell::new(None),
            loadout_dialog: LoadoutDialog::new(),
            banned_blocks: BannedContentDialog::new("@bannedblocks", BannedKind::Blocks, Rc::new(|c| c.find_class::<crate::world::block::Block>().is_some_and(|b| b.can_be_built()))),
            banned_units: BannedContentDialog::new("@bannedunits", BannedKind::Units, Rc::new(|c| !crate::ctype::unlockable_content::UnlockableExt::is_hidden(c))),
            show_rule_edit_rule,
            categories: RefCell::new(Vec::new()),
            category_names: RefCell::new(Vec::new()),
            current: RefCell::new(Table::create()),
            current_name: RefCell::new(String::new()),
            rule_search: RefCell::new(String::new()),
            additional_setup: RefCell::new(Vec::new()),
            dialog: RefCell::new(Rc::downgrade(&dialog)),
        });

        dialog.set_fill_parent(true);
        {
            let (dw, s2) = (Rc::downgrade(&dialog), s.clone());
            dialog.shown(Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    Self::setup(&d, &s2);
                }
            }));
        }
        dialog.add_close_button();

        {
            let (dw, s2) = (Rc::downgrade(&dialog), s.clone());
            dialog.buttons.button_image(
                "@edit",
                Icon::pencil(),
                Rc::new(move || {
                    let (Some(parent), s3) = (dw.upgrade(), s2.clone()) else { return };
                    let dialog = BaseDialog::new("@edit.menu");
                    dialog.add_close_button();
                    dialog.set_fill_parent(false);

                    let (dw2, s4) = (Rc::downgrade(&dialog), s3.clone());
                    let parent_w = Rc::downgrade(&parent);
                    dialog.cont.table_background_cons(Some(Tex::button()), move |t| {
                        let style = Styles::cleart();
                        t.defaults().size_wh(280.0, 64.0).pad(2.0);

                        {
                            let (s5, dw3) = (s4.clone(), dw2.clone());
                            t.button_image_style(
                                "@copy.clipboard",
                                Icon::copy(),
                                style.clone(),
                                Rc::new(move || {
                                    Vars::ui().show_info_fade("@copied");

                                    // hack: don't write the spawns, they just waste space
                                    let rules = s5.rules.borrow().clone();
                                    let spawns = std::mem::take(&mut rules.borrow_mut().spawns);
                                    let text = JsonIO::write(&rules.borrow().to_value());
                                    rules.borrow_mut().spawns = spawns;
                                    Core::app().set_clipboard_text(&text);
                                    if let Some(d) = dw3.upgrade() {
                                        d.hide();
                                    }
                                }),
                            )
                            .margin_left(12.0)
                            .row();
                        }

                        {
                            let clip = Core::app().get_clipboard_text();
                            let (s5, dw3, pw) = (s4.clone(), dw2.clone(), parent_w.clone());
                            t.button_image_style(
                                "@load.clipboard",
                                Icon::download(),
                                style.clone(),
                                Rc::new(move || {
                                    let r = arc_core::rt::throwable::try_catch(|| {
                                        let text = Core::app().get_clipboard_text().unwrap_or_default();
                                        let mut new_rules = Rules::from_value(&JsonIO::read(<Rules as arc_core::rt::reflect::HasClass>::class(), &text));
                                        // objectives and spawns are considered to be map-specific; don't use them
                                        let rules = s5.rules.borrow().clone();
                                        new_rules.spawns = rules.borrow().spawns.clone();
                                        new_rules.objectives = rules.borrow().objectives.clone();
                                        copy_rules(&new_rules, &mut rules.borrow_mut());
                                    });
                                    match r {
                                        Ok(()) => {
                                            if let Some(p) = pw.upgrade() {
                                                Self::refresh(&p, &s5);
                                            }
                                        }
                                        Err(e) => {
                                            Log::err("@", &[&e]);
                                            Vars::ui().show_error_message("@rules.invaliddata");
                                        }
                                    }
                                    if let Some(d) = dw3.upgrade() {
                                        d.hide();
                                    }
                                }),
                            )
                            .disabled(clip.as_ref().is_none_or(|c| !c.starts_with('{')))
                            .margin_left(12.0)
                            .row();
                        }

                        {
                            let (s5, pw) = (s4.clone(), parent_w.clone());
                            t.button_image_style(
                                "@settings.reset",
                                Icon::refresh(),
                                style,
                                Rc::new(move || {
                                    let fresh = s5.resetter.borrow().clone().map(|r| r());
                                    if let Some(fresh) = fresh {
                                        let rules = s5.rules.borrow().clone();
                                        copy_rules(&fresh, &mut rules.borrow_mut());
                                    }
                                    if let Some(p) = pw.upgrade() {
                                        Self::refresh(&p, &s5);
                                    }
                                }),
                            )
                            .margin_left(12.0);
                        }
                    });

                    dialog.show();
                }),
            );
        }

        CustomRulesDialog { dialog, s }
    }

    /// `refresh()`
    fn refresh(dialog: &Rc<BaseDialog>, s: &Rc<State>) {
        Self::setup(dialog, s);
        dialog.request_keyboard();
        dialog.request_scroll();
    }

    /// `show(Rules rules, Prov<Rules> resetter)`
    pub fn show(&self, rules: Rc<RefCell<Rules>>, resetter: Rc<dyn Fn() -> Rules>) {
        *self.s.rules.borrow_mut() = rules;
        *self.s.resetter.borrow_mut() = Some(resetter);
        self.dialog.show();
    }

    /// `setup()`
    fn setup(dialog: &Rc<BaseDialog>, s: &Rc<State>) {
        dialog.cont.clear();
        {
            let s2 = s.clone();
            dialog
                .cont
                .table_cons(move |t| {
                    t.image(Some(Icon::zoom())).pad_right(8.0);
                    let s3 = s2.clone();
                    let field = t
                        .field(
                            Some(&s2.rule_search.borrow().clone()),
                            Some(Rc::new(move |text: String| {
                                let collapsed: Vec<&str> = text.trim().split(' ').filter(|p| !p.is_empty()).collect();
                                *s3.rule_search.borrow_mut() = collapsed.join(" ").to_lowercase();
                                Self::setup_main(&s3);
                            })),
                        )
                        .grow_x()
                        .pad(8.0)
                        .get();
                    field.set_message_text(Some("@players.search"));
                    field.set_cursor_position(s2.rule_search.borrow().chars().count() as i32);
                    Core::scene().set_keyboard_focus(Some(field));
                })
                .fill_x()
                .row();
        }
        let s2 = s.clone();
        let pane_cell = dialog.cont.pane_cons(move |m| {
            *s2.main.borrow_mut() = Some(m.clone());
        });

        Self::setup_main(s);

        let main = s.main.borrow().clone().unwrap();
        pane_cell.scroll_x(main.get_pref_width() + 40.0 > Core::graphics().get_width() as f32);
    }

    /// `setupMain()`
    fn setup_main(s: &Rc<State>) {
        let Some(main) = s.main.borrow().clone() else { return };
        s.categories.borrow_mut().clear();
        s.category_names.borrow_mut().clear();
        main.clear();
        main.left().defaults().fill_x().left();
        main.row();
        main.margin_right(25.0);

        let rules_rc = s.rules.borrow().clone();

        macro_rules! check {
            ($t:expr, $f:ident) => {
                Self::check(s, $t, Rc::new(|r, b| r.$f = b), Rc::new(|r| r.$f), always())
            };
            ($t:expr, $f:ident, $c:expr) => {
                Self::check(s, $t, Rc::new(|r, b| r.$f = b), Rc::new(|r| r.$f), Rc::new($c))
            };
        }
        macro_rules! number {
            ($t:expr, $f:ident) => {
                Self::number(s, $t, false, Rc::new(|r, f| r.$f = f), Rc::new(|r| r.$f), always(), 0.0, f32::MAX)
            };
            ($t:expr, $f:ident, $min:expr, $max:expr) => {
                Self::number(s, $t, false, Rc::new(|r, f| r.$f = f), Rc::new(|r| r.$f), always(), $min, $max)
            };
        }
        macro_rules! numberi {
            ($t:expr, $f:ident, $min:expr, $max:expr) => {
                Self::numberi(s, $t, Rc::new(|r, f| r.$f = f), Rc::new(|r| r.$f), always(), $min, $max)
            };
            ($t:expr, $f:ident, $c:expr, $min:expr, $max:expr) => {
                Self::numberi(s, $t, Rc::new(|r, f| r.$f = f), Rc::new(|r| r.$f), Rc::new($c), $min, $max)
            };
        }

        Self::category(s, "waves");
        check!("@rules.waves", waves);
        check!("@rules.wavesending", wave_sending, |r: &Rules| r.waves);
        check!("@rules.wavetimer", wave_timer, |r: &Rules| r.waves);
        check!("@rules.waitForWaveToEnd", wait_enemies, |r: &Rules| r.waves && r.wave_timer);
        check!("@rules.randomwaveai", random_wave_ai, |r: &Rules| r.waves);
        check!("@rules.wavespawnatcores", waves_spawn_at_cores, |r: &Rules| r.waves);
        check!("@rules.airUseSpawns", air_use_spawns, |r: &Rules| r.waves);
        numberi!("@rules.wavelimit", win_wave, |r: &Rules| r.waves, 0, i32::MAX);
        Self::number(s, "@rules.wavespacing", false, Rc::new(|r, f| r.wave_spacing = f * 60.0), Rc::new(|r| r.wave_spacing / 60.0), Rc::new(|r| r.waves && r.wave_timer), 1.0, f32::MAX);
        Self::number(s, "@rules.initialwavespacing", false, Rc::new(|r, f| r.initial_wave_spacing = f * 60.0), Rc::new(|r| r.initial_wave_spacing / 60.0), Rc::new(|r| r.waves && r.wave_timer), 0.0, f32::MAX);
        Self::number(s, "@rules.dropzoneradius", false, Rc::new(|r, f| r.drop_zone_radius = f * Vars::tilesize as f32), Rc::new(|r| r.drop_zone_radius / Vars::tilesize as f32), Rc::new(|r| r.waves), 0.0, f32::MAX);

        Self::category(s, "resourcesbuilding");
        check!("@rules.alloweditworldprocessors", allow_edit_world_processors);
        check!("@rules.infiniteresources", infinite_resources);
        check!("@rules.corebuildandconfig", core_build_and_config);
        check!("@rules.onlydepositcore", only_deposit_core);
        check!("@rules.coreunloaders", allow_core_unloaders);
        check!("@rules.derelictrepair", derelict_repair);
        check!("@rules.reactorexplosions", reactor_explosions);
        check!("@rules.schematic", schematics_allowed);
        check!("@rules.coreincinerates", core_incinerates);
        check!("@rules.cleanupdeadteams", cleanup_dead_teams, |r: &Rules| r.pvp);
        check!("@rules.disableworldprocessors", disable_world_processors);
        Self::number(s, "@rules.buildcostmultiplier", false, Rc::new(|r, f| r.build_cost_multiplier = f), Rc::new(|r| r.build_cost_multiplier), Rc::new(|r| !r.infinite_resources), 0.0, f32::MAX);
        number!("@rules.buildspeedmultiplier", build_speed_multiplier, 0.001, 50.0);
        Self::number(s, "@rules.deconstructrefundmultiplier", false, Rc::new(|r, f| r.deconstruct_refund_multiplier = f), Rc::new(|r| r.deconstruct_refund_multiplier), Rc::new(|r| !r.infinite_resources), 0.0, 1.0);
        number!("@rules.blockhealthmultiplier", block_health_multiplier);
        number!("@rules.blockdamagemultiplier", block_damage_multiplier);

        let search = s.rule_search.borrow().clone();
        if Core::bundle().get("configure").to_lowercase().contains(&search) {
            let (s2, rules2) = (s.clone(), rules_rc.clone());
            s.current.borrow().button_image(
                "@configure",
                Icon::boxSmall(),
                Rc::new(move || {
                    // `rules.loadout` is edited through a shared list, written back when the dialog is hidden
                    let list = Rc::new(RefCell::new(rules2.borrow().loadout.iter().cloned().collect::<Vec<ItemStack>>()));
                    let (list_u, rules_u) = (list.clone(), rules2.clone());
                    let write_back: Runnable = Rc::new(move || {
                        let mut seq = arc_core::struct_::seq::Seq::new();
                        for st in list_u.borrow().iter() {
                            seq.add(st.clone());
                        }
                        rules_u.borrow_mut().loadout = seq;
                    });
                    let (list_r, rules_r) = (list.clone(), rules2.clone());
                    s2.loadout_dialog.show(
                        999999,
                        list,
                        Rc::new(|_| true),
                        Rc::new(move || {
                            let mut seq = arc_core::struct_::seq::Seq::new();
                            seq.add(ItemStack::new(crate::content::items::Items::copper(), 100));
                            rules_r.borrow_mut().loadout = seq;
                            *list_r.borrow_mut() = rules_r.borrow().loadout.iter().cloned().collect();
                        }),
                        write_back,
                        Rc::new(|| {}),
                    );
                }),
            )
            .left()
            .width(300.0)
            .row();
        }

        if Core::bundle().get("bannedblocks").to_lowercase().contains(&search) {
            let (s2, rules2) = (s.clone(), rules_rc.clone());
            s.current.borrow().button_image("@bannedblocks", Icon::cancelSmall(), Rc::new(move || s2.banned_blocks.show(rules2.clone()))).left().width(300.0).row();
        }
        check!("@rules.hidebannedblocks", hide_banned_blocks);
        check!("@bannedblocks.whitelist", block_whitelist);

        Self::category(s, "unit");
        check!("@rules.unitcapvariable", unit_cap_variable);
        check!("@rules.unitpayloadsexplode", unit_payloads_explode);
        numberi!("@rules.unitcap", unit_cap, -999, 999);

        Self::number(s, "@rules.unitfactoryactivation", false, Rc::new(|r, f| r.unit_factory_activation_delay = f * 60.0), Rc::new(|r| r.unit_factory_activation_delay / 60.0), always(), 0.0, f32::MAX);
        number!("@rules.unitdamagemultiplier", unit_damage_multiplier);
        number!("@rules.unitcrashdamagemultiplier", unit_crash_damage_multiplier);
        number!("@rules.unitminespeedmultiplier", unit_mine_speed_multiplier);
        number!("@rules.unitbuildspeedmultiplier", unit_build_speed_multiplier, 0.0, 50.0);
        number!("@rules.unitcostmultiplier", unit_cost_multiplier);
        check!("@rules.logicunitcontrol", logic_unit_control);
        check!("@rules.logicunitbuild", logic_unit_build, |r: &Rules| r.logic_unit_control);
        check!("@rules.logicunitdeconstruct", logic_unit_deconstruct, |r: &Rules| r.logic_unit_control);

        if Core::bundle().get("bannedunits").to_lowercase().contains(&search) {
            let (s2, rules2) = (s.clone(), rules_rc.clone());
            s.current.borrow().button_image("@bannedunits", Icon::unitsSmall(), Rc::new(move || s2.banned_units.show(rules2.clone()))).left().width(300.0).row();
        }
        check!("@bannedunits.whitelist", unit_whitelist);

        Self::category(s, "enemy");
        check!("@rules.attack", attack_mode);
        check!("@rules.corecapture", core_capture);
        check!("@rules.placerangecheck", place_range_check);
        check!("@rules.polygoncoreprotection", polygon_core_protection);
        Self::number(
            s,
            "@rules.enemycorebuildradius",
            false,
            Rc::new(|r, f| r.enemy_core_build_radius = f * Vars::tilesize as f32),
            Rc::new(|r| (r.enemy_core_build_radius / Vars::tilesize as f32).min(200.0)),
            Rc::new(|r| !r.polygon_core_protection),
            0.0,
            f32::MAX,
        );

        Self::category(s, "environment");
        check!("@rules.pauseDisabled", pause_disabled);
        check!("@rules.explosions", damage_explosions);
        check!("@rules.fire", fire);
        check!("@rules.fog", fog);
        check!("@rules.lighting", lighting);

        check!("@rules.limitarea", limit_map_area, |_: &Rules| !Vars::state().is_game());
        numberi!("x", limit_x, |r: &Rules| r.limit_map_area && !Vars::state().is_game(), 0, 10000);
        numberi!("y", limit_y, |r: &Rules| r.limit_map_area && !Vars::state().is_game(), 0, 10000);
        numberi!("w", limit_width, |r: &Rules| r.limit_map_area && !Vars::state().is_game(), 0, 10000);
        numberi!("h", limit_height, |r: &Rules| r.limit_map_area && !Vars::state().is_game(), 0, 10000);

        number!("@rules.solarmultiplier", solar_multiplier);

        if Core::bundle().get("rules.weather").to_lowercase().contains(&search) {
            let rules2 = rules_rc.clone();
            s.current.borrow().button_image("@rules.weather", Icon::rainSmall(), Rc::new(move || Self::weather_dialog(&rules2))).width(250.0).left().row();
        }

        Self::category(s, "light");
        if Core::bundle().get("rules.ambientlight").to_lowercase().contains(&search) {
            let rules2 = rules_rc.clone();
            let rules3 = rules_rc.clone();
            s.current
                .borrow()
                .button_cons(
                    move |b| {
                        b.left();
                        let rules4 = rules2.clone();
                        b.table_background_cons(Some(Tex::pane()), move |inn| {
                            let img = Image::new_drawable(Some(Tex::whiteui()));
                            let r5 = rules4.clone();
                            img.update(Rc::new({
                                let iw = Rc::downgrade(&img);
                                move || {
                                    if let Some(i) = iw.upgrade() {
                                        i.set_color(&r5.borrow().ambient_light);
                                    }
                                }
                            }));
                            inn.stack(vec![Image::new_drawable(Some(Tex::alphaBg())) as _, img as _]).grow();
                        })
                        .margin(4.0)
                        .size(50.0)
                        .pad_right(10.0);
                        b.add_str("@rules.ambientlight");
                    },
                    Rc::new(move || {
                        let r = rules3.clone();
                        let color = r.borrow().ambient_light;
                        Vars::ui().picker.borrow().as_ref().unwrap().show(color, Rc::new(move |c: Color| r.borrow_mut().ambient_light = c));
                    }),
                )
                .left()
                .width(250.0)
                .row();
        }
        check!("@rules.lighting.unitlight", unit_light);

        Self::category(s, "music");

        let allow_music: fn(&Rules) -> bool = |r| !r.disable_music;
        check!("@rules.alwaysplaymusic", always_play_music, allow_music);
        check!("@rules.nomusic", disable_music);

        // `parser.get(text)`: null when the list cannot be parsed
        fn parse_music(text: &str) -> Option<Seq<MusicContainer>> {
            let names = arc_core::rt::throwable::try_catch(|| arc_core::util::serialization::json_reader::JsonReader::new().parse(&format!("[{text}]")).as_string_array()).ok()?;
            Some(names.iter().map(|n| MusicContainer::new(n.as_deref().unwrap_or_default())).collect::<Vec<_>>().into())
        }
        fn show_music(music: &Option<Seq<MusicContainer>>) -> String {
            music.as_ref().map(|m| m.iter().map(|c| c.java_to_string()).collect::<Vec<_>>().join(", ")).unwrap_or_default()
        }
        fn set_music(text: &str) -> Option<Seq<MusicContainer>> {
            if text.trim().is_empty() { None } else { parse_music(text) }
        }
        let valid_music: Rc<dyn Fn(&str) -> bool> = Rc::new(|text| parse_music(text).is_some());

        Self::text(s, "@rules.ambientmusic", Rc::new(|r, t| r.ambient_music = set_music(&t)), Rc::new(|r| show_music(&r.ambient_music)), valid_music.clone(), Rc::new(allow_music));

        Self::text(s, "@rules.darkmusic", Rc::new(|r, t| r.dark_music = set_music(&t)), Rc::new(|r| show_music(&r.dark_music)), valid_music, Rc::new(allow_music));

        Self::category(s, "planet");
        if Core::bundle().get("rules.title.planet").to_lowercase().contains(&search) {
            let rules2 = rules_rc.clone();
            s.current
                .borrow()
                .table_background_cons(Some(Tex::button()), move |t| {
                    t.margin(10.0);
                    let group = ButtonGroup::<TextButton>::new();
                    let style = Styles::flat_togglet();

                    t.defaults().size_wh(140.0, 50.0);

                    for planet in Vars::content().planets() {
                        if !(planet.accessible.get() && planet.visible.get() && planet.is_landable()) {
                            continue;
                        }
                        let (r3, r4) = (rules2.clone(), rules2.clone());
                        t.button_style(
                            &planet.localized_name.borrow().clone(),
                            style.clone(),
                            Some(Rc::new(move || {
                                planet.apply_rules_custom(&mut r3.borrow_mut(), true);
                            })),
                        )
                        .group(&group)
                        .checked_by(move |_| r4.borrow().planet.is_some_and(|p| std::ptr::eq(p, planet)));

                        if t.get_children().len() % 3 == 0 {
                            t.row();
                        }
                    }

                    let (r3, r4) = (rules2.clone(), rules2.clone());
                    t.button_style(
                        "@rules.anyenv",
                        style,
                        Some(Rc::new(move || {
                            let mut r = r3.borrow_mut();
                            r.attributes.clear();
                            r.env = Vars::defaultEnv;
                            r.planet = Some(crate::content::planets::Planets::sun());
                        })),
                    )
                    .group(&group)
                    .checked_by(move |_| r4.borrow().planet.is_some_and(|p| std::ptr::eq(p, crate::content::planets::Planets::sun())));
                })
                .left()
                .fill_bool(false, false)
                .expand_bool(false, false)
                .row();
        }

        Self::category(s, "teams");
        // not sure where else to put this
        if s.show_rule_edit_rule {
            check!("@rules.allowedit", allow_edit_rules);
        }
        Self::team(s, "@rules.playerteam", Rc::new(|r, t| r.default_team = t), Rc::new(|r| r.default_team));
        Self::team(s, "@rules.enemyteam", Rc::new(|r, t| r.wave_team = t), Rc::new(|r| r.wave_team));

        for team in Team::base_teams().iter().flatten().copied() {
            let shown = Rc::new(Cell::new(false));
            let was_current = s.current.borrow().clone();

            let team_rules = Table::create(); // just button and collapser in one table
            {
                let (sh, sh2) = (shown.clone(), shown.clone());
                team_rules
                    .button_image_style(
                        &team.colored_name(),
                        Icon::downOpen(),
                        Styles::togglet(),
                        Rc::new(move || {
                            sh.set(!sh.get());
                        }),
                    )
                    .margin_left(14.0)
                    .width(260.0)
                    .height(55.0)
                    .update(move |t| {
                        let child = t.get_children().get(1).cloned();
                        if let Some(img) = child.as_ref().and_then(|c| c.find_class::<Image>()) {
                            img.set_drawable(Some(if sh2.get() { Icon::upOpen() } else { Icon::downOpen() }));
                        }
                        t.set_checked(sh2.get());
                    })
                    .left()
                    .pad_bottom(2.0)
                    .row();
            }

            let (s2, sh) = (s.clone(), shown.clone());
            let team_rules2 = team_rules.clone();
            let was_current2 = was_current.clone();
            team_rules.collapser_cons(
                move |c| {
                    c.left().defaults().fill_x().left().pad(5.0);
                    *s2.current.borrow_mut() = c.clone();

                    macro_rules! tn {
                        ($t:expr, $f:ident) => {
                            Self::number(&s2, $t, false, Rc::new(move |r, f| r.teams.get(team).$f = f), Rc::new(move |r| { let mut r = r.clone(); r.teams.get(team).$f }), always(), 0.0, f32::MAX)
                        };
                        ($t:expr, $f:ident, $min:expr, $max:expr) => {
                            Self::number(&s2, $t, false, Rc::new(move |r, f| r.teams.get(team).$f = f), Rc::new(move |r| { let mut r = r.clone(); r.teams.get(team).$f }), always(), $min, $max)
                        };
                    }
                    macro_rules! tc {
                        ($t:expr, $f:ident) => {
                            Self::check(&s2, $t, Rc::new(move |r, b| r.teams.get(team).$f = b), Rc::new(move |r| { let mut r = r.clone(); r.teams.get(team).$f }), always())
                        };
                        ($t:expr, $f:ident, $c:expr) => {
                            Self::check(&s2, $t, Rc::new(move |r, b| r.teams.get(team).$f = b), Rc::new(move |r| { let mut r = r.clone(); r.teams.get(team).$f }), Rc::new($c))
                        };
                    }

                    tn!("@rules.blockhealthmultiplier", block_health_multiplier);
                    tn!("@rules.blockdamagemultiplier", block_damage_multiplier);

                    tc!("@rules.rtsai", rts_ai, move |r: &Rules| !std::ptr::eq(team, r.default_team));
                    Self::numberi(&s2, "@rules.rtsminsquadsize", Rc::new(move |r, f| r.teams.get(team).rts_min_squad = f), Rc::new(move |r| { let mut r = r.clone(); r.teams.get(team).rts_min_squad }), Rc::new(move |r| { let mut r = r.clone(); r.teams.get(team).rts_ai }), 0, 100);
                    Self::numberi(&s2, "@rules.rtsmaxsquadsize", Rc::new(move |r, f| r.teams.get(team).rts_max_squad = f), Rc::new(move |r| { let mut r = r.clone(); r.teams.get(team).rts_max_squad }), Rc::new(move |r| { let mut r = r.clone(); r.teams.get(team).rts_ai }), 1, 1000);
                    Self::number(&s2, "@rules.rtsminattackweight", false, Rc::new(move |r, f| r.teams.get(team).rts_min_weight = f), Rc::new(move |r| { let mut r = r.clone(); r.teams.get(team).rts_min_weight }), Rc::new(move |r| { let mut r = r.clone(); r.teams.get(team).rts_ai }), 0.0, f32::MAX);

                    // disallow on Erekir (this is broken for mods I'm sure, but whatever)
                    let erekir_env = crate::content::planets::Planets::erekir().default_env.get();
                    tc!("@rules.buildai", build_ai, move |r: &Rules| !std::ptr::eq(team, r.default_team) && r.env != erekir_env && !r.pvp);
                    Self::number(
                        &s2,
                        "@rules.buildaitier",
                        false,
                        Rc::new(move |r, f| r.teams.get(team).build_ai_tier = f),
                        Rc::new(move |r| { let mut r = r.clone(); r.teams.get(team).build_ai_tier }),
                        Rc::new(move |r| { let mut r = r.clone(); r.teams.get(team).build_ai } && r.env != erekir_env && !r.pvp),
                        0.0,
                        1.0,
                    );

                    tc!("@rules.protectcores", protect_cores);
                    Self::number(
                        &s2,
                        "@rules.extracorebuildradius",
                        false,
                        Rc::new(move |r, f| r.teams.get(team).extra_core_build_radius = f * Vars::tilesize as f32),
                        Rc::new(move |r| { let mut r = r.clone(); (r.teams.get(team).extra_core_build_radius / Vars::tilesize as f32).min(200.0) }),
                        Rc::new(move |r| { let mut r2 = r.clone(); !r.polygon_core_protection && r2.teams.get(team).protect_cores }),
                        0.0,
                        f32::MAX,
                    );
                    tc!("@rules.checkplacement", check_placement);

                    tc!("@rules.infiniteresources", infinite_resources);
                    tc!("@rules.fillitems", fill_items);
                    tn!("@rules.buildspeedmultiplier", build_speed_multiplier, 0.001, 50.0);

                    Self::number(&s2, "@rules.unitfactoryactivation", false, Rc::new(move |r, f| r.teams.get(team).unit_factory_activation_delay = f * 60.0), Rc::new(move |r| { let mut r = r.clone(); r.teams.get(team).unit_factory_activation_delay / 60.0 }), always(), 0.0, f32::MAX);
                    tn!("@rules.unitdamagemultiplier", unit_damage_multiplier);
                    tn!("@rules.unitcrashdamagemultiplier", unit_crash_damage_multiplier);
                    tn!("@rules.unitminespeedmultiplier", unit_mine_speed_multiplier);
                    tn!("@rules.unitbuildspeedmultiplier", unit_build_speed_multiplier, 0.001, 50.0);
                    tn!("@rules.unitcostmultiplier", unit_cost_multiplier);
                    tn!("@rules.unithealthmultiplier", unit_health_multiplier);

                    let current = s2.current.borrow().clone();
                    if !current.has_children() {
                        team_rules2.clear();
                    } else {
                        was_current2.add(team_rules2.clone()).row();
                    }

                    *s2.current.borrow_mut() = was_current2.clone();
                },
                Rc::new(move || sh.get()),
            )
            .left()
            .grow_x()
            .row();
        }

        let additional: Vec<Runnable> = s.additional_setup.borrow().clone();
        for r in additional {
            r();
        }

        let n = s.categories.borrow().len();
        for i in 0..n {
            let (cat, name) = (s.categories.borrow()[i].clone(), s.category_names.borrow()[i].clone());
            Self::add_to_main(s, &cat, &Core::bundle().get(&format!("rules.title.{name}")));
        }
    }

    /// `category(String name)`
    pub fn category(s: &Rc<State>, name: &str) {
        let current = Table::create();
        current.left().defaults().fill_x().expand_x().left().pad(5.0);
        *s.current_name.borrow_mut() = name.to_string();
        s.categories.borrow_mut().push(current.clone());
        s.category_names.borrow_mut().push(name.to_string());
        *s.current.borrow_mut() = current;
    }

    /// `addToMain(Table category, String title)`
    fn add_to_main(s: &Rc<State>, category: &Rc<Table>, title: &str) {
        let main = s.main.borrow().clone().unwrap();
        if category.has_children() {
            main.add_str_color(title, Pal::accent).pad_top(20.0).pad_right(100.0).pad_bottom(-3.0).fill_x().left().pad(5.0).row();
            main.image_empty().color(&Pal::accent).height(3.0).pad_right(100.0).pad_bottom(20.0).fill_x().left().pad(5.0).row();
            main.add(category.clone()).row();
        }
    }

    /// `matches(text)`: whether the rule is listed by the search
    fn listed(s: &Rc<State>, text: &str) -> bool {
        Core::bundle().get(&text[1..]).to_lowercase().contains(&s.rule_search.borrow().clone())
    }

    /// `team(String text, Cons<Team> cons, Prov<Team> prov)`
    pub fn team(s: &Rc<State>, text: &str, cons: Set<&'static Team>, prov: Get<&'static Team>) {
        if !Self::listed(s, text) {
            return;
        }
        let (text, rules) = (text.to_string(), s.rules.borrow().clone());
        s.current
            .borrow()
            .table_cons(move |t| {
                t.left();
                t.add_str(&text).left().pad_right(5.0);

                for team in Team::base_teams().iter().flatten().copied() {
                    let (rules_a, rules_b, cons, prov) = (rules.clone(), rules.clone(), cons.clone(), prov.clone());
                    let button = t
                        .button_icon_style_size(Some(Tex::whiteui()), Styles::square_togglei(), 38.0, Rc::new(move || cons(&mut rules_a.borrow_mut(), team)))
                        .pad(1.0)
                        .checked_by(move |_| std::ptr::eq(prov(&rules_b.borrow()), team))
                        .size(60.0)
                        .tooltip(&team.colored_name())
                        .get();
                    let mut st = (*button.get_style()).clone();
                    st.image_up_color = Some(team.color.get());
                    button.set_style(Rc::new(st));
                }
            })
            .pad_top(0.0)
            .row();
    }

    /// `numberi(String text, Intc cons, Intp prov, Boolp condition, int min, int max)`
    pub fn numberi(s: &Rc<State>, text: &str, cons: Set<i32>, prov: Get<i32>, condition: Cond, min: i32, max: i32) {
        if !Self::listed(s, text) {
            return;
        }
        let rules = s.rules.borrow().clone();
        let (text_s, rules2) = (text.to_string(), rules.clone());
        let cond2 = condition.clone();
        let cell = s
            .current
            .borrow()
            .table_cons(move |t| {
                t.left();
                let (r3, c3) = (rules2.clone(), cond2.clone());
                t.add_str(&text_s).left().pad_right(5.0).update(move |a| a.set_color(&if c3(&r3.borrow()) { Color::white } else { Color::gray }));
                let (r4, c4, r5) = (rules2.clone(), cond2.clone(), rules2.clone());
                let init = prov(&rules2.borrow()).to_string();
                t.field(
                    Some(&init),
                    Some(Rc::new(move |s_: String| cons(&mut r5.borrow_mut(), Strings::parse_int(&s_)))),
                )
                .update(move |a| a.set_disabled(!c4(&r4.borrow())))
                .pad_right(100.0)
                .valid(Rc::new(move |f: &str| Strings::parse_int(f) >= min && Strings::parse_int(f) <= max))
                .width(120.0)
                .left();
            })
            .pad_top(0.0);
        Self::rule_info(&cell.cast::<dyn arc_core::scene::element::Element>(), text);
        s.current.borrow().row();
    }

    /// `number(String text, boolean integer, Floatc cons, Floatp prov, Boolp condition, float min, float max)`
    #[allow(clippy::too_many_arguments)]
    pub fn number(s: &Rc<State>, text: &str, integer: bool, cons: Set<f32>, prov: Get<f32>, condition: Cond, min: f32, max: f32) {
        if !Self::listed(s, text) {
            return;
        }
        let rules = s.rules.borrow().clone();
        let (text_s, rules2) = (text.to_string(), rules.clone());
        let cond2 = condition.clone();
        let cell = s
            .current
            .borrow()
            .table_cons(move |t| {
                t.left();
                let (r3, c3) = (rules2.clone(), cond2.clone());
                t.add_str(&text_s).left().pad_right(5.0).update(move |a| a.set_color(&if c3(&r3.borrow()) { Color::white } else { Color::gray }));
                let (r4, c4, r5) = (rules2.clone(), cond2.clone(), rules2.clone());
                let v = prov(&rules2.borrow());
                let init = if integer { (v as i32).to_string() } else { arc_core::rt::java::float_to_string(v) };
                t.field(Some(&init), Some(Rc::new(move |s_: String| cons(&mut r5.borrow_mut(), Strings::parse_float(&s_)))))
                    .pad_right(50.0)
                    .update(move |a| a.set_disabled(!c4(&r4.borrow())))
                    .valid(Rc::new(move |f: &str| Strings::can_parse_positive_float(f) && Strings::parse_float(f) >= min && Strings::parse_float(f) <= max))
                    .width(120.0)
                    .left();
            })
            .pad_top(0.0);
        Self::rule_info(&cell.cast::<dyn arc_core::scene::element::Element>(), text);
        s.current.borrow().row();
    }

    /// `text(String text, Cons<String> cons, Prov<String> prov, Boolf<String> valid, Boolp condition)`
    pub fn text(s: &Rc<State>, text: &str, cons: Set<String>, prov: Get<String>, valid: Rc<dyn Fn(&str) -> bool>, condition: Cond) {
        if !Self::listed(s, text) {
            return;
        }
        let rules = s.rules.borrow().clone();
        let (text_s, rules2) = (text.to_string(), rules.clone());
        let cond2 = condition.clone();
        let cell = s
            .current
            .borrow()
            .table_cons(move |t| {
                t.left();
                let (r3, c3) = (rules2.clone(), cond2.clone());
                t.add_str(&text_s).left().pad_right(5.0).update(move |a| a.set_color(&if c3(&r3.borrow()) { Color::white } else { Color::gray }));
                let (r4, c4, r5) = (rules2.clone(), cond2.clone(), rules2.clone());
                let init = prov(&rules2.borrow());
                t.field(Some(&init), Some(Rc::new(move |s_: String| cons(&mut r5.borrow_mut(), s_))))
                    .pad_right(50.0)
                    .update(move |a| a.set_disabled(!c4(&r4.borrow())))
                    .valid(valid)
                    .width(300.0)
                    .left();
            })
            .pad_top(0.0);
        Self::rule_info(&cell.cast::<dyn arc_core::scene::element::Element>(), text);
        s.current.borrow().row();
    }

    /// `check(String text, Boolc cons, Boolp prov, Boolp condition)`
    pub fn check(s: &Rc<State>, text: &str, cons: Set<bool>, prov: Get<bool>, condition: Cond) {
        if !Self::listed(s, text) {
            return;
        }
        let rules = s.rules.borrow().clone();
        let r5 = rules.clone();
        let cell = s.current.borrow().check(text, Some(Rc::new(move |b: bool| cons(&mut r5.borrow_mut(), b))));
        cell.get().set_checked(prov(&rules.borrow()));
        let (r4, c4) = (rules.clone(), condition);
        let cell = cell.update(move |a| a.set_disabled(!c4(&r4.borrow())));
        cell.get().left();
        Self::rule_info(&cell.cast::<dyn arc_core::scene::element::Element>(), text);
        s.current.borrow().row();
    }

    /// `ruleInfo(Cell<?> cell, String text)`
    pub fn rule_info(cell: &UiCell<dyn arc_core::scene::element::Element>, text: &str) {
        if Core::bundle().has(&format!("{}.info", &text[1..])) {
            if Vars::mobile() && !Core::graphics().is_portrait() {
                // disabled in portrait - broken and goes offscreen
                let table = Table::create();
                if let Some(e) = cell.element() {
                    table.add_ref(e).left().expand_x().fill_x();
                }
                cell.clear_element();
                let info = text.to_string();
                table.button_icon_style(Icon::infoSmall(), Styles::emptyi(), Rc::new(move || Vars::ui().show_info(&format!("{info}.info")))).size(32.0).right();
                cell.set_element(Some(table)).left().expand_x().fill_x();
            } else {
                cell.tooltip(&format!("{text}.info"));
            }
        }
    }

    /// `field(Table table, float value, Floatc setter)`
    fn field(table: &Rc<Table>, value: f32, setter: impl Fn(f32) + 'static) -> UiCell<TextField> {
        table
            .field(Some(&Strings::auto_fixed(value, 2)), Some(Rc::new(move |v: String| setter(Strings::parse_float(&v)))))
            .valid(Rc::new(Strings::can_parse_positive_float))
            .size_wh(90.0, 40.0)
            .pad(2.0)
    }

    /// `weatherDialog()`
    fn weather_dialog(rules: &Rc<RefCell<Rules>>) {
        let dialog = BaseDialog::new("@rules.weather");
        let rebuild: Rc<RefCell<Option<Runnable>>> = Rc::new(RefCell::new(None));

        {
            let (rules, rebuild2) = (rules.clone(), rebuild.clone());
            dialog
                .cont
                .pane_cons(move |base| {
                    let (base2, rules2, rebuild3) = (base.clone(), rules.clone(), rebuild2.clone());
                    let f: Runnable = Rc::new(move || {
                        base2.clear_children();
                        let cols = ((Core::graphics().get_width() as f32 / Scl::scl(450.0)) as i32).max(1);
                        let mut idx = 0;

                        rules2.borrow_mut().weather.retain_all(|w: &WeatherEntry| w.weather.is_some());

                        let n = rules2.borrow().weather.size();
                        for i in 0..n {
                            let (entry_name, _) = {
                                let r = rules2.borrow();
                                (r.weather.get(i).weather.map(|w| w.localized_name.borrow().clone()).unwrap_or_default(), ())
                            };
                            base2.top();
                            // main container
                            let (rules3, rebuild4) = (rules2.clone(), rebuild3.clone());
                            base2
                                .table_background_cons(Some(Tex::pane()), move |c| {
                                    c.margin(0.0);

                                    // icons to perform actions
                                    let (rules4, rebuild5) = (rules3.clone(), rebuild4.clone());
                                    c.table_background_cons(Some(Tex::whiteui()), move |t| {
                                        t.set_color(&Pal::gray);

                                        t.top().left();
                                        t.add_str(&entry_name).left().pad_left(6.0);

                                        t.add_empty().grow_x();

                                        t.defaults().size(42.0);

                                        t.button_icon_style(
                                            Icon::cancel(),
                                            Styles::geni(),
                                            Rc::new(move || {
                                                rules4.borrow_mut().weather.remove(i);
                                                if let Some(r) = rebuild5.borrow().clone() {
                                                    r();
                                                }
                                            }),
                                        );
                                    })
                                    .grow_x();

                                    c.row();

                                    // all the options
                                    let rules4 = rules3.clone();
                                    c.table_cons(move |f| {
                                        f.margin_left(4.0);
                                        f.left().top();

                                        f.defaults().pad_right(4.0).left();

                                        let get = |rules: &Rc<RefCell<Rules>>| rules.borrow().weather.get(i).clone();
                                        let always_of = {
                                            let r = rules4.clone();
                                            move |_: &TextField| r.borrow().weather.get(i).always
                                        };

                                        macro_rules! wfield {
                                            ($f:ident) => {{
                                                let (rs, a) = (rules4.clone(), always_of.clone());
                                                let value = get(&rules4).$f / toMinutes;
                                                Self::field(f, value, move |v| rs.borrow_mut().weather.get_mut(i).$f = v * toMinutes).disabled_by(move |t| a(t));
                                            }};
                                        }

                                        f.add_str("@rules.weather.duration");
                                        wfield!(min_duration);
                                        f.add_str("@waves.to");
                                        wfield!(max_duration);
                                        f.add_str("@unit.minutes");

                                        f.row();

                                        f.add_str("@rules.weather.frequency");
                                        wfield!(min_frequency);
                                        f.add_str("@waves.to");
                                        wfield!(max_frequency);
                                        f.add_str("@unit.minutes");

                                        f.row();

                                        let (rs, rs2) = (rules4.clone(), rules4.clone());
                                        f.check("@rules.weather.always", Some(Rc::new(move |val: bool| rs.borrow_mut().weather.get_mut(i).always = val)))
                                            .checked_by(move |_| rs2.borrow().weather.get(i).always)
                                            .pad_bottom(4.0);

                                        // intensity can't currently be customized
                                    })
                                    .grow()
                                    .left()
                                    .pad(6.0)
                                    .top();
                                })
                                .width(410.0)
                                .pad(3.0)
                                .top()
                                .left()
                                .fill_y();

                            idx += 1;
                            if idx % cols == 0 {
                                base2.row();
                            }
                        }
                    });
                    *rebuild2.borrow_mut() = Some(f.clone());
                    f();
                })
                .grow();
        }

        dialog.add_close_button();

        {
            let (rules, rebuild2) = (rules.clone(), rebuild.clone());
            dialog
                .buttons
                .button_image(
                    "@add",
                    Icon::add(),
                    Rc::new(move || {
                        let add = BaseDialog::new("@add");
                        let (rules2, rebuild3, aw) = (rules.clone(), rebuild2.clone(), Rc::downgrade(&add));
                        add.cont.pane_cons(move |t| {
                            t.background(Some(Tex::button()));
                            let mut i = 0;
                            let weathers: Vec<_> = Vars::content().get_by(ContentType::weather).clone();
                            for c in weathers {
                                let Some(weather) = c.find_class::<crate::type_::weather_class::Weather>() else { continue };
                                if weather.hidden.get() {
                                    continue;
                                }
                                let w: &'static dyn crate::type_::weather_class::WeatherT = weather.this();
                                let (rules3, rebuild4, aw2) = (rules2.clone(), rebuild3.clone(), aw.clone());
                                t.button_style(
                                    &weather.localized_name.borrow().clone(),
                                    Styles::flatt(),
                                    Some(Rc::new(move || {
                                        rules3.borrow_mut().weather.add(WeatherEntry::new(w));
                                        if let Some(r) = rebuild4.borrow().clone() {
                                            r();
                                        }

                                        if let Some(a) = aw2.upgrade() {
                                            a.hide();
                                        }
                                    })),
                                )
                                .size_wh(140.0, 50.0);
                                i += 1;
                                if i % 2 == 0 {
                                    t.row();
                                }
                            }
                        });
                        add.add_close_button();
                        add.show();
                    }),
                )
                .width(170.0);
        }

        dialog.show();
    }
}

impl Default for CustomRulesDialog {
    fn default() -> Self {
        Self::new()
    }
}

#[allow(dead_code)]
fn _unused(_: &ScrollPane, _: &Cell<i32>) {}
