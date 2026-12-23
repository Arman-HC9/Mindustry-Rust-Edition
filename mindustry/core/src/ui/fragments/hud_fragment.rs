// port of: Mindustry-160.8/core/src/mindustry/ui/fragments/HudFragment.java

//! Port notes: `HudFragment` is a struct holding its state in an `Rc<HudState>` (the closures of the scene hold it); the `Cons`/`Prov`
//! pairs of Java are closures.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::input::key_code::KeyCode;
use arc_core::math::interp;
use arc_core::math::mathf::Mathf;
use arc_core::rt::reflect::{self, FromValue, ToValue};
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::element::{BaseElement, Element, ElementExt, ElementRef, ElementVt, FnElement, new_element};
use arc_core::scene::event::click_listener::ClickListener;
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::style::drawable::DrawableRef;
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::image_button::{ImageButton, ImageButtonStyle};
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::stack::Stack;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::scene::ui::tooltip::Tooltip;
use arc_core::struct_::object_set::ObjectSet;
use arc_core::struct_::sort::Sort;
use arc_core::util::align::Align;
use arc_core::util::scaling::Scaling;
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::content::blocks::Blocks;
use crate::core::game_state::State as GState;
use crate::ctype::content::{same, ContentT};
use crate::game::event_type::{ResetEvent, Trigger, WaveEvent};
use crate::game::map_objectives::with_objective;
use crate::game::team::Team;
use crate::gen_::{Icon, Playerc, Sounds, Tex};
use crate::graphics::drawf::Drawf;
use crate::graphics::pal::Pal;
use crate::input::binding::Binding;
use crate::input::mobile_input::MobileInput;
use crate::input::input_handler::InputHandler;
use crate::net::packets::AdminAction;
use crate::ctype::unlockable_content::UnlockableExt;
use crate::ui::bar::Bar;
use crate::ui::core_items_display::CoreItemsDisplay;
use crate::ui::fragments::placement_fragment::PlacementFragment;
use crate::ui::int_format::IntFormat;
use crate::ui::minimap::Minimap;
use crate::ui::styles::Styles;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::overlay_floor::OverlayFloor;
use crate::world::blocks::environment::remove_ore::RemoveOre;
use crate::world::blocks::environment::remove_wall::RemoveWall;
use crate::world::meta::build_visibility::BuildVisibility;

const DSIZE: f32 = 65.0;
const PAUSE_HEIGHT: f32 = 36.0;

thread_local! {
    static FAVORITE_BLOCKS: RefCell<ObjectSet<String>> = RefCell::new(ObjectSet::new());
    static LAST_FAVORITED: RefCell<Option<String>> = const { RefCell::new(None) };
}

struct HudState {
    shown: Cell<bool>,
    hud_text: RefCell<String>,
    show_hud_text: Cell<bool>,
    last_unlock_table: RefCell<Option<Rc<Table>>>,
    last_unlock_layout: RefCell<Option<Rc<Table>>>,
    last_toast: Cell<i64>,
    pause_disable_dur: Cell<f32>,
    hud_label: RefCell<Option<Rc<Table>>>,
    core_attack_time: Cell<f32>,
}

/// this may seem insane, but adding an empty element of a specific height to the stack of the waves fixes layout issues
struct Spacer {
    element: BaseElement,
}

arc_core::impl_element!(Spacer, element, Spacer::VT);

impl Spacer {
    const VT: ElementVt = ElementVt { class_name: "mindustry.ui.fragments.HudFragment$2", get_pref_height: |_| Scl::scl(123.0), ..BaseElement::VT };
}

/// `HudFragment`
pub struct HudFragment {
    pub blockfrag: Rc<PlacementFragment>,
    pub core_items: Rc<CoreItemsDisplay>,
    s: Rc<HudState>,
}

impl Default for HudFragment {
    fn default() -> Self {
        Self::new()
    }
}

impl HudFragment {
    /// `new HudFragment()`
    pub fn new() -> HudFragment {
        HudFragment {
            blockfrag: Rc::new(PlacementFragment::new()),
            core_items: Rc::new(CoreItemsDisplay::new()),
            s: Rc::new(HudState {
                shown: Cell::new(true),
                hud_text: RefCell::new(String::new()),
                show_hud_text: Cell::new(false),
                last_unlock_table: RefCell::new(None),
                last_unlock_layout: RefCell::new(None),
                last_toast: Cell::new(0),
                pause_disable_dur: Cell::new(0.0),
                hud_label: RefCell::new(None),
                core_attack_time: Cell::new(0.0),
            }),
        }
    }

    /// `shown()`
    pub fn shown(&self) -> bool {
        Self::shown_of(&self.s)
    }

    fn shown_of(s: &HudState) -> bool {
        s.shown.get() && !Vars::control().input().logic_hide_hud.get()
    }

    /// `shown` (the field: true even while a cutscene hides the interface)
    pub fn shown_field(&self) -> bool {
        self.s.shown.get()
    }

    /// `shown` (the field)
    pub fn set_shown(&self, shown: bool) {
        self.s.shown.set(shown);
    }

    /// `build(Group parent)`
    pub fn build(&self, parent: &dyn Element) {
        let s = self.s.clone();
        Self::load_favorites();

        // warn about guardian/boss waves
        {
            let s2 = s.clone();
            std::mem::forget(Events::on(move |_: &WaveEvent| {
                let state = Vars::state();
                let max = 10;
                let win_wave = if state.rules.win_wave > 0 { state.rules.win_wave } else { i32::MAX };
                'outer: for i in (state.wave - 1)..=(state.wave + max).min(win_wave - 2) {
                    for group in state.rules.spawns.iter_mut() {
                        if group.effect.is_some_and(|e| std::ptr::eq(e as *const _ as *const (), crate::content::status_effects::StatusEffects::boss() as *const _ as *const ())) && group.get_spawned(i) > 0 {
                            let diff = (i + 2) - state.wave;

                            // increments at which to warn about incoming guardian
                            if diff == 1 || diff == 2 || diff == 5 || diff == 10 {
                                Self::show_toast_of(
                                    &s2,
                                    Icon::warning(),
                                    -1.0,
                                    &format!("{} {}", group.type_.map(|t| t.emoji()).unwrap_or_default(), Core::bundle().format(&format!("wave.guardianwarn{}", if diff == 1 { ".one" } else { "" }), &[arc_core::rt::message_format::FmtArg::Long(diff as i64)])),
                                );
                            }

                            break 'outer;
                        }
                    }
                }
            }));
        }
        {
            let s2 = s.clone();
            std::mem::forget(Events::on(move |e: &crate::game::event_type::SectorCaptureEvent| {
                if e.sector.is_being_played() {
                    Vars::ui().announce_duration("@sector.capture.current", 5.0);
                } else {
                    Self::show_toast_of(&s2, Icon::ok(), -1.0, &Core::bundle().format("sector.capture", &[e.sector.name().into()]));
                }
            }));
            let s2 = s.clone();
            std::mem::forget(Events::on(move |e: &crate::game::event_type::SectorLoseEvent| {
                Self::show_toast_of(&s2, Icon::warning(), -1.0, &Core::bundle().format("sector.lost", &[e.sector.name().into()]));
            }));
            let s2 = s.clone();
            std::mem::forget(Events::on(move |e: &crate::game::event_type::SectorInvasionEvent| {
                Self::show_toast_of(&s2, Icon::warning(), -1.0, &Core::bundle().format("sector.attacked", &[e.sector.name().into()]));
            }));
        }

        {
            let (s2, ci) = (s.clone(), self.core_items.clone());
            std::mem::forget(Events::on(move |_: &ResetEvent| {
                ci.reset_used();
                ci.clear();
                if let Some(l) = s2.hud_label.borrow().as_ref() {
                    let mut c = l.base().color.get();
                    c.a = 0.0;
                    l.base().color.set(c);
                }
                s2.show_hud_text.set(false);
            }));
        }

        // paused table
        {
            let s2 = s.clone();
            Table::fill_group_table(parent, None, move |t| {
                let side_pad = DSIZE * 5.0 + 4.0;
                *t.base().name.borrow_mut() = Some("paused".to_string());
                let s3 = s2.clone();
                t.top().visible_by(Rc::new(move || Vars::state().is_paused() && Self::shown_of(&s3) && !Vars::net_server().is_waiting_for_players() && !(Vars::mobile() && Core::graphics().is_portrait())));
                t.set_touchable(Touchable::disabled);
                t.table_background_cons(Some(Styles::black6()), move |top| {
                    top.label(Rc::new(|| {
                        let st = Vars::state();
                        if st.game_over && st.is_campaign() { "@sector.curlost" } else { "@paused" }.to_string()
                    }))
                    .style_label(&Styles::outline_label())
                    .pad(8.0);
                    top.spacer_x(Rc::new(move || side_pad + Core::scene().margin_left.get() - Core::scene().margin_right.get()));
                })
                .height(PAUSE_HEIGHT)
                .grow_x()
                .pad_left(side_pad);
            });
        }

        // pause disabled table
        {
            let s2 = s.clone();
            Table::fill_group_table(parent, None, move |t| {
                *t.base().name.borrow_mut() = Some("pause-disabled".to_string());
                let s3 = s2.clone();
                t.top().visible_by(Rc::new(move || {
                    let st = Vars::state();
                    s3.pause_disable_dur.get() > 0.0 && Self::shown_of(&s3) && !Vars::mobile() && !Vars::net_server().is_waiting_for_players() && !st.is_paused() && !(st.game_over && st.is_campaign())
                }));
                t.set_touchable(Touchable::disabled);
                let (s3, tw) = (s2.clone(), Rc::downgrade(t));
                t.update(Rc::new(move || {
                    let Some(t) = tw.upgrade() else { return };
                    let mut c = t.base().color.get();
                    c.a = if c.a > 0.0 && s3.pause_disable_dur.get() > 0.0 { c.a - Time::get().delta / s3.pause_disable_dur.get() } else { 1.0 };
                    t.base().color.set(c);
                    if c.a <= 0.0 {
                        s3.pause_disable_dur.set(0.0);
                    }
                }));
                t.table_background_cons(Some(Styles::black6()), |top| {
                    top.label(Rc::new(|| "@pause.disabled".to_string())).style_label(&Styles::outline_label()).pad(8.0);
                })
                .height(PAUSE_HEIGHT)
                .grow_x();
            });
        }

        // left/right gutter areas
        Table::fill_group(
            parent,
            Rc::new(|_x, _y, _w, _h| {
                let (x, y) = (0.0, 0.0);
                let (w, h) = (Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);
                Draw::color();
                let scene = Core::scene();
                if scene.margin_left.get() > 0.0 {
                    Tex::paneRight().draw(x, y, scene.margin_left.get(), h);
                }

                if scene.margin_right.get() > 0.0 {
                    Tex::paneLeft().draw(x + w - scene.margin_right.get(), y, scene.margin_right.get(), h);
                }
            }),
        );

        // "waiting for players"
        {
            let s2 = s.clone();
            Table::fill_group_table(parent, None, move |t| {
                *t.base().name.borrow_mut() = Some("waiting".to_string());
                let s3 = s2.clone();
                t.visible_by(Rc::new(move || Vars::net_server().is_waiting_for_players() && Vars::state().is_paused() && Self::shown_of(&s3)));
                t.set_touchable(Touchable::disabled);
                t.table_background_cons(Some(Styles::black6()), |top| {
                    top.add_str("@waiting.players").style_label(&Styles::outline_label()).pad(18.0);
                });
            });
        }

        // minimap + position
        {
            let s2 = s.clone();
            Table::fill_group_table(parent, None, move |t| {
                *t.base().name.borrow_mut() = Some("minimap/position".to_string());
                let s3 = s2.clone();
                t.visible_by(Rc::new(move || Core::settings().get_bool("minimap") && Self::shown_of(&s3)));
                // minimap
                t.add(Minimap::new().table).name("minimap");
                t.row();
                // position
                t.label(Rc::new(|| {
                    let player = Vars::player();
                    let settings = Core::settings();
                    let mut out = String::new();
                    if settings.get_bool("position") {
                        out.push_str(&format!("{},{}\n", player.tile_x(), player.tile_y()));
                    }
                    if settings.get_bool("mouseposition") {
                        out.push_str(&format!("[lightgray]{},{}", crate::core::world::World::to_tile(Core::input().mouse_world_x()), crate::core::world::World::to_tile(Core::input().mouse_world_y())));
                    }
                    out
                }))
                .visible_by(Rc::new(|| Core::settings().get_bool("position") || Core::settings().get_bool("mouseposition")))
                .touchable(Touchable::disabled)
                .style_label(&Styles::outline_label())
                .name("position");
                t.top().right();
            });
        }

        if let Some(h) = Vars::ui().hints.borrow().as_ref() {
            h.build(parent);
        }

        // menu at top left
        {
            let s2 = s.clone();
            Table::fill_group_table(parent, None, move |cont| {
                *cont.base().name.borrow_mut() = Some("overlaymarker".to_string());
                cont.top().left();

                if Vars::mobile() {
                    // for better inset visuals
                    cont.rect(Rc::new(|x, y, w, _h| {
                        if Core::scene().margin_top.get() > 0.0 {
                            Draw::color();
                            Tex::paneRight().draw(x, y, w, Core::scene().margin_top.get());
                        }
                    }))
                    .fill_x()
                    .row();

                    // paused in portrait mode
                    let s3 = s2.clone();
                    cont.label(Rc::new(|| {
                        let st = Vars::state();
                        if st.game_over && st.is_campaign() { "@sector.curlost" } else { "@paused" }.to_string()
                    }))
                    .style_label(&Styles::outline_label())
                    .label_align(Align::center)
                    .visible_by(Rc::new(move || Vars::state().is_paused() && s3.shown.get() && !Vars::net_server().is_waiting_for_players() && Core::graphics().is_portrait()))
                    .touchable(Touchable::disabled)
                    .height(20.0)
                    .pad_top(-40.0)
                    .fill_x();

                    cont.row();

                    let s3 = s2.clone();
                    cont.table_cons(move |select| {
                        *select.base().name.borrow_mut() = Some("mobile buttons".to_string());
                        select.left();
                        select.defaults().size(DSIZE).left();
                        select.background(Some(Styles::black6()));

                        let style = Styles::clear_nonei();

                        select.button_icon_style(Icon::menu(), style.clone(), Rc::new(|| Vars::ui().paused.borrow().as_ref().unwrap().show())).name("menu");
                        let s4 = s3.clone();
                        let flip = select
                            .button_icon_style(
                                Icon::upOpen(),
                                style.clone(),
                                Rc::new(move || {
                                    if Core::settings().get_bool("console") {
                                        if let Some(c) = Vars::ui().consolefrag.borrow().as_ref() {
                                            c.toggle_mobile();
                                        }
                                    } else {
                                        s4.shown.set(!s4.shown.get());
                                    }
                                }),
                            )
                            .update({
                                let s4 = s3.clone();
                                move |i| {
                                    i.change_style(|st| {
                                        if Core::settings().get_bool("console") {
                                            st.image_up = Some(Icon::terminal());
                                            s4.shown.set(true); // force shown when console is enabled, because there is no other way to show/hide
                                        } else {
                                            st.image_up = Some(if s4.shown.get() { Icon::downOpen() } else { Icon::upOpen() });
                                        }
                                    });
                                }
                            })
                            .get();
                        *flip.base().name.borrow_mut() = Some("flip".to_string());

                        select
                            .button_icon_style(
                                Icon::paste(),
                                style.clone(),
                                Rc::new(|| Vars::ui().schematics.borrow().as_ref().unwrap().show()),
                            )
                            .name("schematics");

                        select
                            .button_icon_style(
                                Icon::pause(),
                                style.clone(),
                                Rc::new(|| {
                                    let st = Vars::state();
                                    if Vars::net().active() {
                                        Vars::ui().listfrag.borrow().as_ref().unwrap().toggle();
                                    } else if !st.rules.pause_disabled {
                                        Vars::state().set(if st.is_paused() { GState::playing } else { GState::paused });
                                    }
                                }),
                            )
                            .name("pause")
                            .update(|i| {
                                let st = Vars::state();
                                i.change_style(|style| {
                                    if Vars::net().active() {
                                        i.set_disabled(false);
                                        style.image_up = Some(Icon::players());
                                    } else {
                                        i.set_disabled(st.rules.pause_disabled || (st.is_campaign() && st.after_game_over));
                                        style.image_up = Some(if st.is_paused() { Icon::play() } else { Icon::pause() });
                                    }
                                });
                            });

                        select
                            .button_icon_style(
                                Icon::book(),
                                style.clone(),
                                Rc::new(|| {
                                    if Vars::net().active() && Vars::mobile() {
                                        if let Some(c) = Vars::ui().chatfrag.borrow().as_ref() {
                                            if c.shown() {
                                                c.hide();
                                            } else {
                                                c.toggle();
                                            }
                                        }
                                    } else if Vars::state().is_campaign() {
                                        if let Some(r) = Vars::ui().research.borrow().as_ref() {
                                            r.show();
                                        }
                                    } else if let Some(d) = Vars::ui().database.borrow().as_ref() {
                                        d.show();
                                    }
                                }),
                            )
                            .name("chat")
                            .update(|i| {
                                i.change_style(|style| {
                                    style.image_up = Some(if Vars::net().active() && Vars::mobile() {
                                        Icon::chat()
                                    } else if Vars::state().is_campaign() {
                                        Icon::tree()
                                    } else {
                                        Icon::book()
                                    });
                                });
                            });

                        select.image_empty().color(&Pal::gray).width(4.0).fill_y();
                        // there is no back button on iOS, so the menu has to be shown at all times.
                    })
                    .visible_by(Rc::new(|| arc_core::util::os::OS::get().is_ios || !Vars::control().input().logic_hide_hud.get()));

                    cont.row();
                    cont.image_empty().height(4.0).color(&Pal::gray).fill_x();
                    cont.row();
                }

                let s3 = s2.clone();
                cont.update(Rc::new(move || {
                    let input = Core::input();
                    if input.key_tap_bind(&Binding::toggle_menus()) && !Vars::ui().chatfrag.borrow().as_ref().is_some_and(|c| c.shown()) && !Core::scene().has_dialog() && !Core::scene().has_field() {
                        if Core::settings().get_bool_once("ui-hidden") {
                            Vars::ui().announce(&Core::bundle().format("showui", &[arc_core::rt::message_format::FmtArg::Str(Binding::toggle_menus().value.get().key.map(|code| code.get_name()).unwrap_or_default()), arc_core::rt::message_format::FmtArg::Long(11)]));
                        }
                        s3.shown.set(!s3.shown.get());
                    }

                    if input.key_tap_bind(&Binding::skip_wave()) && Self::can_skip_wave() && !Core::scene().has_dialog() && !Core::scene().has_field() {
                        Self::skip_wave();
                    }
                }));

                let waves_main = Table::create();
                let editor_main = Table::create();
                let spacer = new_element(Spacer { element: BaseElement::new() });
                spacer.base().visible.set(false);
                spacer.set_touchable(Touchable::disabled);
                cont.stack(vec![waves_main.clone() as ElementRef, editor_main.clone() as ElementRef, spacer as ElementRef]).name("waves/editor");

                let s3 = s2.clone();
                waves_main.visible_by(Rc::new(move || Self::shown_of(&s3) && !Vars::state().is_editor()));
                waves_main.top().left();
                *waves_main.base().name.borrow_mut() = Some("waves".to_string());

                waves_main
                    .table_cons(|st| {
                        // wave info button with text
                        st.add(Self::make_status_table()).grow().name("status");

                        let right_style = ImageButtonStyle {
                            button: arc_core::scene::ui::button::ButtonStyle { over: Some(Tex::buttonRightOver()), down: Some(Tex::buttonRightDown()), up: Some(Tex::buttonRight()), disabled: Some(Tex::buttonRightDisabled()), ..Default::default() },
                            image_disabled_color: Some(Color::clear),
                            image_up_color: Some(Color::white),
                            ..Default::default()
                        };

                        // table with button to skip wave
                        let b = st
                            .button_icon_style_size(Some(Icon::play()), Rc::new(right_style), 30.0, Rc::new(Self::skip_wave))
                            .grow_y()
                            .fill_x()
                            .right()
                            .width(40.0)
                            .disabled_by(|_| !Self::can_skip_wave())
                            .name("skip")
                            .get();
                        b.to_back();
                    })
                    .width(DSIZE * 5.0 + 4.0)
                    .name("statustable");

                waves_main.row();

                Self::add_info_table(&waves_main.table().width(DSIZE * 5.0 + 4.0).left().get());

                *editor_main.base().name.borrow_mut() = Some("editor".to_string());
                editor_main
                    .table_background_cons(Some(Tex::buttonEdge4()), |t| {
                        *t.base().name.borrow_mut() = Some("teams".to_string());

                        t.top()
                            .table_cons(|teams| {
                                teams.left();
                                for team in Team::base_teams().iter().flatten().copied() {
                                    let button = teams
                                        .button_icon_style_size(
                                            Some(Tex::whiteui()),
                                            Styles::clear_none_togglei(),
                                            33.0,
                                            Rc::new(move || crate::gen_::Call::set_player_team_editor(Some(Vars::player()), Some(team))),
                                        )
                                        .size(45.0)
                                        .margin(6.0)
                                        .get();
                                    button.get_image_cell().grow();
                                    button.change_style(|style| style.image_up_color = Some(team.color.get()));
                                    let bw = Rc::downgrade(&button);
                                    button.update(Rc::new(move || {
                                        if let Some(b) = bw.upgrade() {
                                            b.set_checked(std::ptr::eq(Vars::player().team(), team));
                                        }
                                    }));
                                }

                                teams
                                    .button_icon_style(
                                        Icon::downOpen(),
                                        Styles::emptyi(),
                                        Rc::new(|| {
                                            let shown = Core::settings().get_bool("editor-blocks-shown");
                                            Core::settings().put("editor-blocks-shown", !shown);
                                        }),
                                    )
                                    .size(45.0)
                                    .update(|m| {
                                        m.change_style(|style| style.image_up = Some(if Core::settings().get_bool("editor-blocks-shown") { Icon::upOpen() } else { Icon::downOpen() }));
                                    });
                            })
                            .top()
                            .left()
                            .row();

                        t.collapser_cons(Self::add_block_selection, Rc::new(|| Core::settings().get_bool("editor-blocks-shown")));
                    })
                    .width(DSIZE * 5.0 + 4.0)
                    .top();
                if Vars::mobile() {
                    editor_main.row().spacer_y(Rc::new(|| {
                        let input = Vars::control().input();
                        if MobileInput::is(&input) && Core::settings().get_bool("editor-blocks-shown") {
                            if Core::graphics().is_portrait() {
                                return Core::graphics().get_height() as f32 / 2.0 / Scl::scl(1.0);
                            }
                            if MobileInput::has_schematic(&input) {
                                return 156.0;
                            }
                            if MobileInput::show_cancel(&input) {
                                return 50.0;
                            }
                        }
                        0.0
                    }));
                }

                editor_main.row().add_empty().grow_y();
                let s3 = s2.clone();
                editor_main.visible_by(Rc::new(move || Self::shown_of(&s3) && Vars::state().is_editor()));

                // fps display
                let s3 = s2.clone();
                cont.table_cons(move |info| {
                    *info.base().name.borrow_mut() = Some("fps/ping".to_string());
                    info.set_touchable(Touchable::disabled);
                    let s4 = s3.clone();
                    info.top().left().margin(4.0).visible_by(Rc::new(move || Core::settings().get_bool("fps") && Self::shown_of(&s4)));
                    let fps = IntFormat::new("fps");
                    let ping = IntFormat::new("ping");
                    let tps = IntFormat::new("tps");
                    let mem = IntFormat::new("memory");
                    let memnative = IntFormat::new("memory2");

                    info.label(Rc::new(move || fps.get(Core::graphics().get_frames_per_second()))).left().style_label(&Styles::outline_label()).name("fps");
                    info.row();

                    if Vars::android() {
                        info.label(Rc::new(move || memnative.get2((Core::app().get_java_heap() / 1024 / 1024) as i32, (Core::app().get_native_heap() / 1024 / 1024) as i32)))
                            .left()
                            .style_label(&Styles::outline_label())
                            .name("memory2");
                    } else {
                        info.label(Rc::new(move || mem.get((Core::app().get_java_heap() / 1024 / 1024) as i32))).left().style_label(&Styles::outline_label()).name("memory");
                    }
                    info.row();

                    info.label(Rc::new(move || ping.get(Vars::net_client().get_ping()))).visible_by(Rc::new(|| Vars::net().client())).left().style_label(&Styles::outline_label()).name("ping").row();
                    info.label(Rc::new(move || tps.get(if Vars::state().server_tps == -1 { 60 } else { Vars::state().server_tps }))).visible_by(Rc::new(|| Vars::net().client())).left().style_label(&Styles::outline_label()).name("tps").row();
                })
                .top()
                .left();
            });
        }

        // core info
        {
            let (s2, ci) = (s.clone(), self.core_items.clone());
            Table::fill_group_table(parent, None, move |t| {
                t.top();

                if Core::settings().get_bool("macnotch") {
                    t.margin(Vars::mac_notch_height());
                }

                let s3 = s2.clone();
                t.visible_by(Rc::new(move || Self::shown_of(&s3)));

                *t.base().name.borrow_mut() = Some("coreinfo".to_string());

                let s3 = s2.clone();
                t.collapser_cons(|v| { v.add_empty().height(PAUSE_HEIGHT); }, Rc::new(move || !Vars::net_server().is_waiting_for_players() && (Vars::state().is_paused() || s3.pause_disable_dur.get() > 0.0))).row();

                let (s3, ci2) = (s2.clone(), ci.clone());
                t.table_cons(move |c| {
                    // core items
                    let s4 = s3.clone();
                    c.top().collapser(ci2.table.clone(), Rc::new(move || Core::settings().get_bool("coreitems") && !Vars::mobile() && Self::shown_of(&s4))).fill_x().row();

                    let notif_duration = 240.0;

                    let s4 = s3.clone();
                    std::mem::forget(Events::run(Trigger::teamCoreDamage, move || s4.core_attack_time.set(notif_duration)));
                    let s4 = s3.clone();
                    std::mem::forget(Events::on(move |_: &ResetEvent| s4.core_attack_time.set(0.0)));

                    // 'core is under attack' table
                    let s4 = s3.clone();
                    c.collapser_animate(
                        Table::create_cons(|top| {
                            top.background(Some(Styles::black6()));
                            let co = top.add_str("@coreattack").pad(8.0).get();
                            co.tapped(Rc::new(|| {
                                if let Some(core) = Vars::control().last_damaged_core.borrow().clone() {
                                    Vars::control().input().pan_camera(&arc_core::math::geom::vec2::Vec2::new(crate::gen_::Posc::x(&*core), crate::gen_::Posc::y(&*core)));
                                }
                            }));
                            co.add_listener(Rc::new(arc_core::scene::event::hand_cursor_listener::HandCursorListener::new()));
                            let cw = Rc::downgrade(&co);
                            co.update(Rc::new(move || {
                                if let Some(l) = cw.upgrade() {
                                    let mut col = Color::orange;
                                    col.lerp(&Color::scarlet, Mathf::absin_time(2.0, 1.0));
                                    l.set_color(&col);
                                }
                            }));
                        }),
                        true,
                        Rc::new(move || {
                            let st = Vars::state();
                            if st.is_menu() || !Vars::player().team().data().has_core() {
                                s4.core_attack_time.set(0.0);
                                return false;
                            }
                            if !Self::shown_of(&s4) || st.is_paused() {
                                return false;
                            }
                            s4.core_attack_time.set(s4.core_attack_time.get() - Time::get().delta);
                            s4.core_attack_time.get() > 0.0
                        }),
                    )
                    .touchable(Touchable::disabled)
                    .fill_x()
                    .row();
                })
                .row();

                let boss_text = Core::bundle().get("guardian");
                let max_bosses = 6;

                t.table_cons(move |v| {
                    let boss_text = boss_text.clone();
                    let bar = Bar::new_prov(
                        Rc::new(move || {
                            let st = Vars::state();
                            let bosses = st.teams.bosses.borrow();
                            let mut out = String::new();
                            for b in bosses.iter().take(max_bosses) {
                                out.push_str(&b.type_().emoji());
                            }
                            if bosses.len() > max_bosses {
                                out.push_str("[accent]+[]");
                            }
                            out.push(' ');
                            out.push_str(&boss_text);
                            out
                        }),
                        Rc::new(|| Pal::health),
                        Rc::new(|| {
                            let st = Vars::state();
                            if st.boss().is_none() {
                                return 0.0;
                            }
                            let (mut max, mut val) = (0.0, 0.0);
                            for boss in st.teams.bosses.borrow().iter() {
                                max += boss.max_health();
                                val += boss.health();
                            }
                            if max == 0.0 { 0.0 } else { val / max }
                        }),
                    );
                    bar.blink(&Color::white).outline(&Color::rgbaf(0.0, 0.0, 0.0, 0.6), 7.0);
                    v.margin(10.0).add(bar).grow();
                })
                .fill_x()
                .width(320.0)
                .height(60.0)
                .name("boss")
                .visible_by(Rc::new(|| Vars::state().rules.waves && Vars::state().boss().is_some() && !(Vars::mobile() && Core::graphics().is_portrait())))
                .pad_top(7.0)
                .row();

                let (s3, s4) = (s2.clone(), s2.clone());
                let hud_label = t
                    .table_background_cons(Some(Styles::black3()), move |p| {
                        let s5 = s3.clone();
                        p.margin(4.0).label(Rc::new(move || s5.hud_text.borrow().clone())).style_label(&Styles::outline_label());
                    })
                    .touchable(Touchable::disabled)
                    .get();
                *s4.hud_label.borrow_mut() = Some(hud_label.clone());
                let (s5, hw) = (s4.clone(), Rc::downgrade(&hud_label));
                hud_label.visible_by(Rc::new(move || {
                    let Some(p) = hw.upgrade() else { return false };
                    let mut c = p.base().color.get();
                    c.a = Mathf::lerp_delta(c.a, Mathf::num(s5.show_hud_text.get()) as f32, 0.2);
                    p.base().color.set(c);
                    c.a >= 0.001
                }));
            });
        }

        // spawner warning
        Table::fill_group_table(parent, None, |t| {
            *t.base().name.borrow_mut() = Some("nearpoint".to_string());
            t.set_touchable(Touchable::disabled);
            let tw = Rc::new(RefCell::new(None::<Rc<Table>>));
            let cell = t
                .table_background_cons(Some(Styles::black6()), |c| {
                    let l = c.add_str("@nearpoint").label_align2(Align::center, Align::center).get();
                    let lw = Rc::downgrade(&l);
                    l.update(Rc::new(move || {
                        if let Some(l) = lw.upgrade() {
                            let mut col = Color::white;
                            col.lerp(&Color::scarlet, Mathf::absin_time(10.0, 1.0));
                            l.set_color(&col);
                        }
                    }));
                })
                .margin(6.0);
            let table = cell.get();
            *tw.borrow_mut() = Some(table.clone());
            let w = Rc::downgrade(&table);
            table.update(Rc::new(move || {
                if let Some(u) = w.upgrade() {
                    let mut c = u.base().color.get();
                    c.a = Mathf::lerp_delta(c.a, Mathf::num(Vars::spawner().player_near()) as f32, 0.1);
                    u.base().color.set(c);
                }
            }));
            let mut c = table.base().color.get();
            c.a = 0.0;
            table.base().color.set(c);
        });

        // 'saving' indicator
        Table::fill_group_table(parent, None, |t| {
            *t.base().name.borrow_mut() = Some("saving".to_string());
            t.bottom().visible_by(Rc::new(|| Vars::control().saves.is_saving()));
            t.add_str("@saving").style_label(&Styles::outline_label());
        });

        self.blockfrag.build(parent);
    }

    /// `setPlayerTeamEditor(Player player, Team team)`
    #[remote(targets = both, forward, called = both, packet = "SetPlayerTeamEditorCallPacket")]
    pub fn set_player_team_editor(player: Option<Rc<dyn Playerc>>, team: Option<&'static Team>) {
        if Vars::state().is_editor() {
            if let (Some(p), Some(t)) = (player, team) {
                p.set_player_team(t);
            }
        }
    }

    /// `setHudText(String text)`
    pub fn set_hud_text(&self, text: &str) {
        self.s.show_hud_text.set(true);
        *self.s.hud_text.borrow_mut() = text.to_string();
    }

    /// `toggleHudText(boolean shown)`
    pub fn toggle_hud_text(&self, shown: bool) {
        self.s.show_hud_text.set(shown);
    }

    fn schedule_toast(s: &Rc<HudState>, run: impl Fn() + 'static) {
        let duration = (3.5 * 1000.0) as i64;
        let since = Time::time_since_millis(s.last_toast.get());
        if since > duration {
            s.last_toast.set(Time::millis());
            run();
        } else {
            Time::run_task((duration - since) as f32 / 1000.0 * 60.0, run);
            s.last_toast.set(s.last_toast.get() + duration);
        }
    }

    /// `hasToast()`
    pub fn has_toast(&self) -> bool {
        Time::time_since_millis(self.s.last_toast.get()) < (3.5f32 * 1000.0) as i64
    }

    /// `showToast(String text)`
    pub fn show_toast(&self, text: &str) {
        Self::show_toast_of(&self.s, Icon::ok(), -1.0, text);
    }

    /// `showToast(Drawable icon, String text)`
    pub fn show_toast_icon(&self, icon: DrawableRef, text: &str) {
        Self::show_toast_of(&self.s, icon, -1.0, text);
    }

    /// `showToast(Drawable icon, float size, String text)`
    pub fn show_toast_size(&self, icon: DrawableRef, size: f32, text: &str) {
        Self::show_toast_of(&self.s, icon, size, text);
    }

    fn show_toast_of(s: &Rc<HudState>, icon: DrawableRef, size: f32, text: &str) {
        if Vars::state().is_menu() {
            return;
        }

        let text = text.to_string();
        Self::schedule_toast(s, move || {
            Sounds::uiNotify().play();

            let table = Table::create_background(Some(Tex::button()));
            let tw = Rc::downgrade(&table);
            table.update(Rc::new(move || {
                if let Some(t) = tw.upgrade() {
                    if Vars::state().is_menu() || !Vars::ui().hudfrag.borrow().as_ref().is_some_and(|h| h.shown()) {
                        t.remove();
                    }
                }
            }));
            table.margin(12.0);
            let cell = table.image(Some(icon.clone())).pad(3.0);
            if size > 0.0 {
                cell.size(size);
            }
            table.add_str(&text).wrap().width(280.0).get().set_alignment2(Align::center, Align::center);
            table.pack();

            // create container table which will align and move
            let container = Core::scene().table();
            container.top().add(table.clone());
            let h = table.get_pref_height();
            container.set_translation(0.0, h);
            let (c2, t2) = (container.clone(), table.clone());
            container.actions(vec![
                Actions::translate_by_interp(0.0, -h, 1.0, Some(&interp::fade)) as _,
                Actions::delay(2.5) as _,
                // nesting actions() calls is necessary so the right prefHeight() is used
                Actions::run(Rc::new(move || {
                    c2.actions(vec![Actions::translate_by_interp(0.0, t2.get_pref_height(), 1.0, Some(&interp::fade)) as _, Actions::remove() as _]);
                })) as _,
            ]);
        });
    }

    /// `showPauseDisabled()`
    pub fn show_pause_disabled(&self) {
        self.s.pause_disable_dur.set(60.0);
    }

    /// Show unlock notification for a new recipe.
    /// `showUnlock(UnlockableContent content)`
    pub fn show_unlock(&self, content: &'static dyn crate::ctype::content::ContentT) {
        let s = &self.s;
        // some content may not have icons... yet
        // also don't play in the tutorial to prevent confusion
        if Vars::state().is_menu() {
            return;
        }

        Sounds::uiNotify().play();
        let icon = content.find_class::<crate::ctype::unlockable_content::UnlockableContent>().and_then(|u| u.ui_icon.borrow().clone());

        // if there's currently no unlock notification...
        if s.last_unlock_table.borrow().is_none() {
            let s2 = s.clone();
            Self::schedule_toast(s, move || {
                let table = Table::create_background(Some(Tex::button()));
                let (tw, s3) = (Rc::downgrade(&table), s2.clone());
                table.update(Rc::new(move || {
                    if Vars::state().is_menu() {
                        if let Some(t) = tw.upgrade() {
                            t.remove();
                        }
                        *s3.last_unlock_layout.borrow_mut() = None;
                        *s3.last_unlock_table.borrow_mut() = None;
                    }
                }));
                table.margin(12.0);

                let in_ = Table::create();

                // create texture stack for displaying
                if let Some(icon) = &icon {
                    let image = Image::new_region(icon);
                    image.set_scaling(Scaling::fit);
                    in_.add(image).size(8.0 * 6.0).pad(2.0);
                }

                // add to table
                table.add(in_.clone()).pad_right(8.0);
                table.add_str("@unlocked");
                table.pack();

                // create container table which will align and move
                let container = Core::scene().table();
                container.top().add(table.clone());
                let h = table.get_pref_height();
                container.set_translation(0.0, h);
                let (c2, t2, s3) = (container.clone(), table.clone(), s2.clone());
                container.actions(vec![
                    Actions::translate_by_interp(0.0, -h, 1.0, Some(&interp::fade)) as _,
                    Actions::delay(2.5) as _,
                    // nesting actions() calls is necessary so the right prefHeight() is used
                    Actions::run(Rc::new(move || {
                        let s4 = s3.clone();
                        c2.actions(vec![
                            Actions::translate_by_interp(0.0, t2.get_pref_height(), 1.0, Some(&interp::fade)) as _,
                            Actions::run(Rc::new(move || {
                                *s4.last_unlock_table.borrow_mut() = None;
                                *s4.last_unlock_layout.borrow_mut() = None;
                            })) as _,
                            Actions::remove() as _,
                        ]);
                    })) as _,
                ]);

                *s2.last_unlock_table.borrow_mut() = Some(container);
                *s2.last_unlock_layout.borrow_mut() = Some(in_);
            });
        } else {
            // max column size
            let col = 3;
            // max amount of elements minus extra 'plus'
            let cap = col * col - 1;

            let layout = s.last_unlock_layout.borrow().clone().unwrap();
            // get old elements
            let elements: Vec<ElementRef> = layout.get_children().to_vec();
            let esize = elements.len() as i32;

            // ...if it's already reached the cap, ignore everything
            if esize > cap {
                return;
            }

            // get size of each element
            let size = 48.0 / ((elements.len() as i32 + 1).min(col)) as f32;

            layout.clear_children();
            layout.defaults().size(size).pad(2.0);

            for (i, e) in elements.iter().enumerate() {
                layout.add_ref(e.clone());

                if i as i32 % col == col - 1 {
                    layout.row();
                }
            }

            // if there's space, add it
            if esize < cap {
                if let Some(icon) = &icon {
                    let image = Image::new_region(icon);
                    image.set_scaling(Scaling::fit);
                    layout.add(image);
                }
            } else {
                // else, add a specific icon to denote no more space
                layout.image(Some(Icon::add()));
            }

            layout.pack();
        }
    }

    /// `makeStatusTable()`
    fn make_status_table() -> Rc<Table> {
        let table = Table::create_background(Some(Tex::wavepane()));

        let ibuild = Rc::new(RefCell::new(String::new()));

        let wavef = IntFormat::new("wave");
        let wavefc = IntFormat::new("wave.cap");
        let enemyf = IntFormat::new("wave.enemy");
        let enemiesf = IntFormat::new("wave.enemies");
        let enemycf = IntFormat::new("wave.enemycore");
        let enemycsf = IntFormat::new("wave.enemycores");

        let ib = ibuild.clone();
        let waitingf = IntFormat::new_converter(
            "wave.waiting",
            Rc::new(move |i| {
                let mut b = ib.borrow_mut();
                b.clear();
                let (m, s) = (i / 60, i % 60);
                if m > 0 {
                    b.push_str(&m.to_string());
                    b.push(':');
                    if s < 10 {
                        b.push('0');
                    }
                }
                b.push_str(&s.to_string());
                b.clone()
            }),
        );

        table.set_touchable(Touchable::enabled);

        *table.base().name.borrow_mut() = Some("waves".to_string());

        table.margin_top(0.0).margin_bottom(4.0).margin_left(4.0);

        table.stack(vec![
            {
                let e = FnElement::new(|this| {
                    let b = this.base();
                    let (x, y, w, h) = (b.x.get(), b.y.get(), this.get_width(), this.get_height());
                    Draw::color_ca(&Pal::darkerGray, this.parent_alpha());
                    Fill::poly(x + w / 2.0, y + h / 2.0, 6, h / arc_core::math::mathf::sqrt3);
                    Draw::reset();
                    Drawf::shadow_alpha(x + w / 2.0, y + h / 2.0, h * 1.13, this.parent_alpha());
                });
                e as ElementRef
            },
            Table::create_cons(|t| {
                let bw = 40.0;
                let pad = -20.0;
                t.margin(0.0);
                t.clicked(Rc::new(|| {
                    let player = Vars::player();
                    if !player.dead() && Vars::mobile() {
                        crate::gen_::Call::unit_clear(Some(player));
                        let input = Vars::control().input();
                        input.recent_respawn_timer.set(1.0);
                        input.controlled_type.set(None);
                        input.dropping_item.set(false);
                    }
                }));

                let shield_frac = Rc::new(Cell::new(0.0f32));
                let player_has_payloads: Rc<dyn Fn() -> bool> = Rc::new(|| Vars::player().unit().is_some_and(|u| u.as_payloadc().is_some_and(|p| !p.payloads().is_empty())));
                let phpl = player_has_payloads.clone();
                let player_payload_capacity_used: Rc<dyn Fn() -> f32> = Rc::new(|| Vars::player().unit().and_then(|u| u.as_payloadc().map(|p| p.payload_used() / u.type_().payload_capacity.get())).unwrap_or(0.0));

                let health = SideBar::new(Rc::new(|| if Vars::player().dead() { 0.0 } else { Vars::player().unit().map(|u| u.healthf()).unwrap_or(0.0) }), Rc::new(|| true), true, true, Pal::health);
                let sf = shield_frac.clone();
                let shield = SideBar::new(Rc::new(move || if Vars::player().dead() { 0.0 } else { sf.get() }), Rc::new(|| true), true, false, Pal::accent);
                {
                    let (sf, ph, shw) = (shield_frac.clone(), player_has_payloads.clone(), shield.draw_back.clone());
                    shield.element.visible_by(Rc::new(move || {
                        let player = Vars::player();
                        if player.dead() {
                            return false;
                        }
                        shw.set(!ph());

                        let unit = player.unit().unwrap();
                        use crate::entities::abilities::force_field_ability::ForceFieldAbility;
                        use crate::entities::abilities::shield_arc_ability::ShieldArcAbility;
                        let abilities = unit.abilities();
                        let ab = abilities.iter().find(|a| a.as_any().is::<ForceFieldAbility>() || a.as_any().is::<ShieldArcAbility>()).cloned();
                        if let Some(ff) = ab.as_ref().and_then(|a| a.as_any().downcast_ref::<ForceFieldAbility>()) {
                            sf.set(unit.shield() / ff.max.get());
                            return ff.max.get() > 0.0;
                        } else if let Some(sa) = ab.as_ref().and_then(|a| a.as_any().downcast_ref::<ShieldArcAbility>()) {
                            sf.set(sa.ability.data.get() / sa.max.get());
                            return sa.max.get() > 0.0;
                        }
                        false
                    }));
                }
                t.stack(vec![health.element.clone() as ElementRef, shield.element.clone() as ElementRef]).width(bw).grow_y().pad_right(pad);

                t.image_prov(Rc::new(|| Vars::player().icon().unwrap_or_else(|| Core::atlas().find("error")))).scaling(Scaling::bounded).grow().max_width(54.0);

                let pc = player_payload_capacity_used.clone();
                let ammo = SideBar::new(
                    Rc::new(move || {
                        let player = Vars::player();
                        if player.dead() {
                            0.0
                        } else if player.display_ammo() {
                            player.unit().map(|u| u.ammof()).unwrap_or(0.0)
                        } else if phpl() {
                            pc()
                        } else {
                            player.unit().map(|u| u.healthf()).unwrap_or(0.0)
                        }
                    }),
                    {
                        let ph = player_has_payloads.clone();
                        Rc::new(move || !(Vars::player().display_ammo() || ph()))
                    },
                    false,
                    true,
                    Pal::health,
                );
                {
                    let (ph, ew) = (player_has_payloads.clone(), Rc::downgrade(&ammo.element));
                    ammo.element.update(Rc::new(move || {
                        if let Some(b) = ew.upgrade() {
                            let player = Vars::player();
                            b.set_color(&if player.display_ammo() { Pal::ammo } else if ph() { Pal::items } else { Pal::health });
                        }
                    }));
                }
                t.add(ammo.element.clone()).width(bw).grow_y().pad_left(pad);

                if let Some(c) = t.get_children().get(1).cloned() {
                    c.to_front();
                }
            }) as ElementRef,
        ])
        .size_wh(120.0, 80.0)
        .pad_right(4.0);

        let can_skip_prev = Rc::new(Cell::new(true));
        let lcell: Rc<RefCell<Option<arc_core::scene::ui::layout::cell::Cell<arc_core::scene::ui::label::Label>>>> = Rc::new(RefCell::new(None));
        let (cs, lc, tw) = (can_skip_prev, lcell.clone(), Rc::downgrade(&table));
        let builder = Rc::new(RefCell::new(String::new()));
        let cell = table.label_wrap_prov(Rc::new(move || {
            // update padding depend on whether the button to the right is there
            let can = Self::can_skip_wave();
            if can != cs.get() {
                // the constructor of the label asks for its text before `lcell` is set: a `NullPointerException` that the label ignores
                let cell = lc.borrow();
                let Some(cell) = cell.as_ref() else { return String::new() };
                cell.pad_right(if can { 8.0 } else { -42.0 });
                if let Some(t) = tw.upgrade() {
                    t.invalidate_hierarchy();
                }
                cs.set(can);
            }

            let mut b = builder.borrow_mut();
            b.clear();
            let state = Vars::state();
            let player = Vars::player();

            // mission overrides everything
            if state.rules.mission.as_ref().is_some_and(|m| !m.is_empty()) {
                b.push_str(state.rules.mission.as_ref().unwrap());
                return b.clone();
            }

            // objectives override mission?
            if state.rules.objectives.any() {
                let mut first = true;
                for obj in &state.rules.objectives.all {
                    let text = with_objective(obj, |o| if !o.qualified() || o.hidden() { None } else { o.text() }).flatten();

                    if let Some(text) = text.filter(|t| !t.is_empty()) {
                        if !first {
                            b.push_str("\n\n[white]");
                        }
                        b.push_str(&crate::core::ui::UI::format_icons(&text));

                        first = false;
                    }
                }

                // TODO: display standard status when empty objective?
                if !b.is_empty() {
                    return b.clone();
                }
            }

            if !player.team().activate_unit_factories() {
                let left = (state.rules.unit_activation_delay(player.team()) as f64 - state.tick).max(0.0) as f32;
                b.push_str("[lightgray]");
                b.push_str(&Core::bundle().format("rules.unitfactoryactivation.objective", &[format!("[accent]{}", crate::core::ui::UI::format_time(left)).into()]));
                b.push_str("[white]\n");
            }

            if !state.rules.waves && state.rules.attack_mode {
                let sum = state.teams.present.borrow().iter().map(|t| if !std::ptr::eq(t.team, player.team()) { t.cores.borrow().len() as i32 } else { 0 }).sum::<i32>().max(1);
                b.push_str(&if sum > 1 { enemycsf.get(sum) } else { enemycf.get(sum) });
                return b.clone();
            }

            // do not show status after game over
            if state.after_game_over && state.is_campaign() {
                return b.clone();
            }

            if !state.rules.waves && state.is_campaign() {
                b.push_str("[lightgray]");
                b.push_str(&Core::bundle().get("sector.curcapture"));
            }

            if !state.rules.waves {
                return b.clone();
            }

            if state.rules.win_wave > 1 && state.rules.win_wave >= state.wave {
                b.push_str(&wavefc.get2(state.wave, state.rules.win_wave));
            } else {
                b.push_str(&wavef.get(state.wave));
            }
            b.push('\n');

            if state.enemies > 0 {
                if state.enemies == 1 {
                    b.push_str(&enemyf.get(state.enemies));
                } else {
                    b.push_str(&enemiesf.get(state.enemies));
                }
                b.push('\n');
            }

            if state.rules.wave_timer {
                b.push_str(&if Vars::logic().is_waiting_wave() { Core::bundle().get("wave.waveInProgress") } else { waitingf.get((state.wavetime / 60.0) as i32) });
            } else if state.enemies == 0 {
                b.push_str(&Core::bundle().get("waiting"));
            }

            b.clone()
        }));
        cell.grow_x().pad(8.0);
        *lcell.borrow_mut() = Some(cell);

        table.row();

        table
    }

    /// `addInfoTable(Table table)`
    fn add_info_table(table: &Rc<Table>) {
        *table.base().name.borrow_mut() = Some("infotable".to_string());
        table.left();

        let count = Rc::new(Cell::new(-1.0f32));
        {
            let (c1, c2) = (count.clone(), count.clone());
            table
                .table()
                .update(move |t| {
                    let player = Vars::player();
                    match player.unit().as_ref().and_then(|u| u.as_payloadc().map(|p| (u.clone(), p.payload_used()))) {
                        Some((unit, used)) => {
                            if c1.get() != used {
                                t.clear();
                                if let Some(p) = unit.as_payloadc() {
                                    crate::entities::comp::payload_comp::PayloadComp::content_info(p, t, 8.0 * 2.0, 275.0);
                                }
                                c1.set(used);
                            }
                        }
                        None => {
                            c1.set(-1.0);
                            t.clear();
                        }
                    }
                })
                .grow_x()
                .visible_by(Rc::new(move || {
                    let result = Vars::player().unit().is_some_and(|u| u.as_payloadc().is_some_and(|p| p.payload_used() > 0.0));
                    if !result {
                        c2.set(-1.0);
                    }
                    result
                }))
                .colspan(2);
        }
        table.row();

        let statuses: Rc<RefCell<Option<arc_core::struct_::bits::Bits>>> = Rc::new(RefCell::new(None));
        table
            .table()
            .update(move |t| {
                t.left();
                let player = Vars::player();
                let applied = if player.dead() { None } else { player.unit().map(|u| u.status_bits()) };
                if *statuses.borrow() != applied {
                    t.clear();

                    if let Some(applied) = &applied {
                        for effect in Vars::content().status_effects() {
                            if applied.get(effect.id.get() as i32) && effect.ui_icon.borrow().as_ref().is_some_and(|i| Core::atlas().is_found(i)) {
                                let icon = effect.ui_icon.borrow().clone().unwrap();
                                t.image_region(&icon).scaling(Scaling::fit).size(Vars::iconMed).get().add_listener(Tooltip::new(move |l| {
                                    l.label(Rc::new(move || {
                                        let player = Vars::player();
                                        let Some(unit) = player.unit().filter(|_| !player.dead()) else { return String::new() };
                                        let duration = crate::entities::comp::status_comp::StatusComp::get_duration(&*unit, effect);
                                        format!(
                                            "{} [lightgray]{}",
                                            effect.localized_name.borrow(),
                                            if duration >= f32::MAX { "∞".to_string() } else { crate::core::ui::UI::format_time(duration) }
                                        )
                                    }))
                                    .style_label(&Styles::outline_label());
                                }));
                            }
                        }

                        *statuses.borrow_mut() = Some(applied.clone());
                    } else {
                        *statuses.borrow_mut() = None;
                    }
                }
            })
            .left();
    }

    /// `addBlockSelection(Table cont)`
    fn add_block_selection(cont: &Rc<Table>) {
        let block_selection = Table::create();
        let pane = ScrollPane::new_style(Some(block_selection.clone()), Styles::small_pane());
        pane.set_fade_scroll_bars(false);
        {
            let last = Cell::new(Vars::state().rules.planet);
            let (pw, bs) = (Rc::downgrade(&pane), block_selection.clone());
            pane.update(Rc::new(move || {
                let Some(pane) = pw.upgrade() else { return };
                if pane.has_scroll() {
                    let result = Core::scene().get_hover_element();
                    if result.is_none_or(|r| !r.is_descendant_of(&*pane)) {
                        Core::scene().set_scroll_focus(None);
                    }
                }

                let planet = Vars::state().rules.planet;
                if planet.map(std::ptr::from_ref) != last.get().map(std::ptr::from_ref) {
                    last.set(planet);
                    Self::rebuild_block_selection(&bs, "");
                }
            }));
        }

        let config_table: Rc<RefCell<Option<Rc<Table>>>> = Rc::new(RefCell::new(None));
        let last_block: Cell<Option<&'static dyn BlockT>> = Cell::new(None);

        let bs = block_selection.clone();
        cont.table_cons(move |search| {
            search.image(Some(Icon::zoom())).pad_right(8.0);
            search
                .field(Some(""), Some(Rc::new(move |text: String| Self::rebuild_block_selection(&bs, &text))))
                .grow_x()
                .name("editor/search")
                .max_text_length(Vars::maxNameLength)
                .get()
                .set_message_text(Some("@players.search"));
        })
        .grow_x()
        .pad(-2.0)
        .pad_left(6.0);
        cont.row();
        let (ct, ct2) = (config_table.clone(), config_table);
        let col = cont.collapser_cons(move |t| *ct.borrow_mut() = Some(t.clone()), Rc::new(|| InputHandler::block().is_some_and(|b| b.editor_configurable.get())));
        col.get().set_enforce_min_size(true);
        col.update(move |col| {
            let block = InputHandler::block();
            if last_block.get().map(|b| b.id.get()) != block.map(|b| b.id.get()) {
                let Some(table) = ct2.borrow().clone() else { return };
                table.clear();
                if let Some(block) = block {
                    block.build_editor_config(&table);
                    col.invalidate_hierarchy();
                }
                last_block.set(block);
            }
        })
        .grow_x()
        .row();
        cont.add(pane).expand_y().top().left();

        Self::rebuild_block_selection(&block_selection, "");
    }

    /// `loadFavorites()`
    fn load_favorites() {
        let value = Core::settings().get_json_typed("editor-block-favorites", Some(&reflect::OBJECT_SET), Some(&reflect::STRING), || ObjectSet::<String>::new().to_value());
        FAVORITE_BLOCKS.with(|f| *f.borrow_mut() = ObjectSet::from_value(&value));
    }

    /// `saveFavorites()`
    fn save_favorites() {
        let value = FAVORITE_BLOCKS.with(|f| f.borrow().to_value());
        Core::settings().put_json_typed("editor-block-favorites", Some(&reflect::STRING), &value);
    }

    /// `isFavorite(Block block)`
    fn is_favorite(block: &dyn BlockT) -> bool {
        FAVORITE_BLOCKS.with(|f| f.borrow().contains(&block.name))
    }

    /// `toggleFavorite(Block block)`
    fn toggle_favorite(block: &dyn BlockT) {
        if Self::is_favorite(block) {
            FAVORITE_BLOCKS.with(|f| f.borrow_mut().remove(&block.name));
            Sounds::uiFavorite().play_pan(0.35, 0.67, 0.0);
        } else {
            FAVORITE_BLOCKS.with(|f| f.borrow_mut().add(block.name.clone()));
            LAST_FAVORITED.with(|l| *l.borrow_mut() = Some(block.name.clone()));
            Sounds::uiFavorite().play_pan(0.6, 2.0, 0.0);
        }
        Self::save_favorites();
    }

    /// `rebuildBlockSelection(Table blockSelection, String searchText)`
    fn rebuild_block_selection(block_selection: &Rc<Table>, search_text: &str) {
        block_selection.clear();

        // These two block should stay at the top
        let is_top = |b: &dyn BlockT| same(b, Blocks::remove_ore()) || same(b, Blocks::remove_wall());
        let is_ore = |b: &dyn BlockT| (b as &dyn ContentT).is::<OverlayFloor>() && !same(b, Blocks::remove_ore());

        // Favorites first
        let (mut blocks_out, others): (Vec<_>, Vec<_>) = Vars::content().blocks().into_iter().partition(|b| Self::is_favorite(*b));
        blocks_out.extend(others);
        Sort::instance(|sort| {
            sort.sort_by(&mut blocks_out, |b1, b2| {
                // (this order depends on the algorithm: the two blocks at the top are before each other)
                if is_top(*b1) {
                    return -1;
                }
                if is_top(*b2) {
                    return 1;
                }
                let key = |b: &dyn BlockT| (!Self::is_favorite(b), b.synthetic(), is_ore(b), b.id.get());
                key(*b1).cmp(&key(*b2)) as i32
            })
        });

        let mut i = 0;
        let search = search_text.trim().split(' ').filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ").to_lowercase();
        let planet = Vars::state().rules.planet;

        for block in blocks_out {
            let Some(region) = block.ui_icon.borrow().clone() else { continue };
            let content = block as &dyn ContentT;

            if !Core::atlas().is_found(&region)
                || (!block.in_editor.get() && !content.is::<RemoveWall>() && !content.is::<RemoveOre>())
                || !block.is_on_planet(planet)
                || std::ptr::eq(block.build_visibility.get(), BuildVisibility::debugOnly())
                || (!search_text.is_empty() && !is_top(block) && !block.localized_name.borrow().to_lowercase().contains(&search))
            {
                continue;
            }

            let button = ImageButton::new_icon_style(Some(Tex::whiteui()), Styles::clear_none_togglei());
            button.change_style(|style| style.image_up = Some(Rc::new(TextureRegionDrawable::new_region(&region))));
            button.clicked(Rc::new(move || InputHandler::set_block(Some(block))));
            // Pc input for favorites
            {
                let (bs, text) = (Rc::downgrade(block_selection), search_text.to_string());
                button.clicked_button(
                    KeyCode::mouseRight,
                    Rc::new(move || {
                        if is_top(block) {
                            return;
                        }
                        Self::toggle_favorite(block);
                        if let Some(bs) = bs.upgrade() {
                            Self::rebuild_block_selection(&bs, &text);
                        }
                        InputHandler::set_block(Some(block));
                    }),
                );
            }
            // Mobile double-click for favorites
            {
                let (bs, text) = (Rc::downgrade(block_selection), search_text.to_string());
                button.add_listener(Rc::new(DoubleTap {
                    click: ClickListener::new(),
                    run: Box::new(move || {
                        if is_top(block) {
                            return;
                        }
                        Self::toggle_favorite(block);
                        if let Some(bs) = bs.upgrade() {
                            Self::rebuild_block_selection(&bs, &text);
                        }
                        InputHandler::set_block(Some(block));
                    }),
                }));
            }
            button.resize_image(8.0 * 4.0);
            {
                let bw = Rc::downgrade(&button);
                button.update(Rc::new(move || {
                    if let Some(b) = bw.upgrade() {
                        b.set_checked(InputHandler::block().is_some_and(|c| same(c, block)));
                    }
                }));
            }

            let stack = Stack::new(vec![]);
            stack.add(button);
            if Self::is_favorite(block) {
                let fav_icon = Image::new_drawable(Some(Icon::star()));
                fav_icon.set_color(&Color::gold);
                fav_icon.set_origin_align(Align::center);

                if LAST_FAVORITED.with(|l| l.borrow().as_deref() == Some(block.name.as_str())) {
                    let mut color = Color::gold;
                    color.a = 0.0;
                    fav_icon.set_color(&color);
                    fav_icon.set_scale1(0.0);
                    fav_icon.add_action(Actions::parallel(vec![
                        Actions::scale_to_duration(0.7, 0.7, 0.2),
                        Actions::alpha_duration(1.0, 0.2),
                        Actions::run(Rc::new(|| LAST_FAVORITED.with(|l| *l.borrow_mut() = None))),
                    ]));
                } else {
                    fav_icon.set_scale1(0.7);
                }

                let overlay = Table::create();
                overlay.align(Align::topRight);
                overlay.set_touchable(Touchable::disabled);
                overlay.add(fav_icon).size(2.0).pad(12.0);

                stack.add(overlay);
            }
            block_selection.add(stack).size(48.0).tooltip(&block.localized_name.borrow());

            i += 1;
            if i % 6 == 0 {
                block_selection.row();
            }
        }

        if i == 0 {
            block_selection.add_str("@none.found").pad_left(54.0).pad_top(10.0);
        }
    }

    /// `canSkipWave()`
    fn can_skip_wave() -> bool {
        let state = Vars::state();
        state.rules.waves && state.rules.wave_sending && ((Vars::net().server() || Vars::player().admin()) || !Vars::net().active()) && state.enemies == 0 && !Vars::spawner().is_spawning()
    }

    fn skip_wave() {
        if Vars::net().client() && Vars::player().admin() {
            crate::gen_::Call::admin_request(Some(Vars::player()), AdminAction::wave, None);
        } else {
            Vars::logic().skip_wave();
        }
    }
}

/// `new ClickListener(){ clicked(...) }`: two taps on a block of the editor (mobile)
struct DoubleTap {
    click: ClickListener,
    run: Box<dyn Fn()>,
}

impl arc_core::scene::event::input_listener::InputListener for DoubleTap {
    arc_core::click_listener_input!(all);
}

impl arc_core::scene::event::click_listener::ClickListenerT for DoubleTap {
    fn click(&self) -> &ClickListener {
        &self.click
    }

    fn clicked(&self, _event: &arc_core::scene::event::input_event::InputEvent, _x: f32, _y: f32) {
        if Vars::mobile() && self.click.get_tap_count() == 2 {
            (self.run)();
        }
    }
}

/// `SideBar` (the local class of `makeStatusTable`): the health / shield / ammo bars at the sides of the unit icon.
struct SideBar {
    element: Rc<FnElement>,
    draw_back: Rc<Cell<bool>>,
}

impl SideBar {
    fn new(amount: Rc<dyn Fn() -> f32>, flash: Rc<dyn Fn() -> bool>, flip: bool, draw_back: bool, color: Color) -> SideBar {
        let draw_back_cell = Rc::new(Cell::new(draw_back));
        let (last, blink, value) = (Cell::new(0.0f32), Cell::new(0.0f32), Cell::new(0.0f32));
        let db = draw_back_cell.clone();
        let element = FnElement::new(move |this| {
            let mut next = amount();

            if next.is_nan() || next.is_infinite() {
                next = 1.0;
            }

            if next < last.get() && flash() {
                blink.set(1.0);
            }

            blink.set(Mathf::lerp_delta(blink.get(), 0.0, 0.2));
            value.set(Mathf::lerp_delta(value.get(), next, 0.15));
            last.set(next);

            if value.get().is_nan() || value.get().is_infinite() {
                value.set(1.0);
            }

            let color = this.base().color.get();
            if db.get() {
                Self::draw_inner(this, flip, &Pal::darkishGray, 1.0);
            }
            let mut c = color;
            c.lerp(&Color::white, blink.get());
            Self::draw_inner(this, flip, &c, value.get());
        });
        element.set_color(&color);
        SideBar { element, draw_back: draw_back_cell }
    }

    fn draw_inner(this: &dyn Element, flip: bool, color: &Color, fract: f32) {
        if fract < 0.0 {
            return;
        }

        let fract = Mathf::clamp(fract, 0.0, 1.0);
        let b = this.base();
        let (mut x, y, mut width, height) = (b.x.get(), b.y.get(), this.get_width(), this.get_height());
        if flip {
            x += width;
            width = -width;
        }

        let stroke = width * 0.35;
        let bh = height / 2.0;
        Draw::color_ca(color, this.parent_alpha());

        let f1 = (fract * 2.0).min(1.0);
        let f2 = (fract - 0.5) * 2.0;

        let bo = -(1.0 - f1) * (width - stroke);

        Fill::quad(x, y, x + stroke, y, x + width + bo, y + bh * f1, x + width - stroke + bo, y + bh * f1);

        if f2 > 0.0 {
            let bx = x + (width - stroke) * (1.0 - f2);
            Fill::quad(x + width, y + bh, x + width - stroke, y + bh, bx, y + height * fract, bx + stroke, y + height * fract);
        }

        Draw::reset();
    }
}

