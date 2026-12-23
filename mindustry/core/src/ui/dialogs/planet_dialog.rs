// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/PlanetDialog.java

//! Port notes: `PlanetDialog extends BaseDialog implements PlanetInterfaceRenderer` is a `BaseDialog` subclass (table of class
//! with `draw`/`act` overrides) that also implements the planet renderer hooks. Its state lives in `State` (`Cell`/`RefCell`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::gl_class::Gl;
use arc_core::input::key_code::KeyCode;
use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::scene::element::{new_element, Element, ElementExt, ElementRef, ElementVt, FnElement};
use arc_core::scene::event::element_gesture_listener::{ElementGestureListener, ElementGestureListenerT};
use arc_core::scene::event::input_event::InputEvent;
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::dialog::{Dialog, DialogVt};
use arc_core::scene::ui::button_group::ButtonGroup;
use arc_core::scene::ui::label::Label;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::util::align::Align;
use arc_core::util::log::Log;
use arc_core::util::scaling::Scaling;
use arc_core::util::time::Time;

use crate::content::planets::Planets;
use crate::ctype::content_type::ContentType;
use crate::ctype::unlockable_content::UnlockableExt;
use crate::game::event_type::SectorLaunchLoadoutEvent;
use crate::game::team::Team;
use crate::gen_::{Icon, Iconc, Tex};
use crate::graphics::g3d::planet_params::PlanetParams;
use crate::graphics::g3d::planet_renderer::{border_color, hover_color, shadow_color, PlanetInterfaceRenderer, OUTLINE_RAD};
use crate::graphics::pal::Pal;
use crate::input::binding::Binding;
use crate::type_::planet::Planet;
use crate::type_::sector::Sector;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::dialogs::launch_loadout_dialog::LaunchLoadoutDialog;
use crate::ui::fonts::Fonts;
use crate::ui::styles::Styles;
use crate::vars::Vars;
use crate::world::blocks::storage::core_block::CoreBlock;

pub const SECTOR_SHOW_DURATION: f32 = 60.0 * 2.4;

thread_local! {
    /// `debugSelect`: if true, enables launching anywhere for testing
    static DEBUG_SELECT: Cell<bool> = const { Cell::new(false) };
    /// `debugShowNumbers`
    static DEBUG_SHOW_NUMBERS: Cell<bool> = const { Cell::new(false) };
    /// `debugSectorAttackEdit`
    static DEBUG_SECTOR_ATTACK_EDIT: Cell<bool> = const { Cell::new(false) };
}

/// `PlanetDialog.Mode`
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(non_camel_case_types)]
pub enum Mode {
    /// Look around for existing sectors. Can only deploy.
    look,
    /// Select a sector for some purpose.
    select,
    /// Launch between planets.
    planetLaunch,
}

/// `PlanetDialog`
pub struct PlanetDialog {
    pub base: BaseDialog,

    pub buffer: RefCell<Option<arc_core::graphics::gl::frame_buffer::FrameBuffer>>,
    pub loadouts: LaunchLoadoutDialog,

    pub state: RefCell<PlanetParams>,
    pub zoom: Cell<f32>,
    pub selected: RefCell<Option<Rc<Sector>>>,
    pub hovered: RefCell<Option<Rc<Sector>>>,
    pub launch_sector: RefCell<Option<Rc<Sector>>>,
    /// Must not be null in planet launch mode.
    pub launch_candidates: RefCell<Vec<&'static Planet>>,
    pub mode: Cell<Mode>,
    pub launching: Cell<bool>,
    pub listener: RefCell<Rc<dyn Fn(Rc<Sector>)>>,

    pub new_presets: RefCell<Vec<Rc<Sector>>>,
    pub preset_show: Cell<f32>,
    pub showed: Cell<bool>,
    pub sectors_shown: Cell<bool>,
    pub search_text: RefCell<String>,

    pub sector_top: Rc<Table>,
    pub notifs: RefCell<Rc<Table>>,
    pub expand_table: RefCell<Rc<Table>>,
    pub hover_label: Rc<Label>,

    planet_textures: RefCell<Vec<Rc<arc_core::graphics::texture::Texture>>>,
    main_view: RefCell<Option<ElementRef>>,
    me: RefCell<std::rc::Weak<PlanetDialog>>,
}

impl PlanetDialog {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.ui.dialogs.PlanetDialog", draw: Self::draw, act: Self::act, ..BaseDialog::VT };
    const DVT: DialogVt = DialogVt {
        show: |e: &dyn Element| {
            let d = e.find_class::<PlanetDialog>().and_then(|d| d.me.borrow().upgrade()).expect("PlanetDialog");
            d.show();
        },
        ..BaseDialog::DVT
    };

    /// `debugSelect`
    pub fn debug_select() -> bool {
        DEBUG_SELECT.with(|c| c.get())
    }

    /// `debugSelect = value`
    pub fn set_debug_select(v: bool) {
        DEBUG_SELECT.with(|c| c.set(v));
    }

    /// `debugShowNumbers = value`
    pub fn set_debug_show_numbers(v: bool) {
        DEBUG_SHOW_NUMBERS.with(|c| c.set(v));
    }

    /// `debugSectorAttackEdit`: a right click on a sector picks its preset (with shift: toggles its enemy base), `[` and `]` move the time,
    /// `r` rebuilds the planet, ctrl+s writes `planets/<name>.json`
    pub fn debug_sector_attack_edit() -> bool {
        DEBUG_SECTOR_ATTACK_EDIT.with(|c| c.get())
    }

    /// `debugSectorAttackEdit = value`
    pub fn set_debug_sector_attack_edit(v: bool) {
        DEBUG_SECTOR_ATTACK_EDIT.with(|c| c.set(v));
    }

    /// The keys of `debugSectorAttackEdit` (in `mainView.act`).
    fn update_debug_edit(&self) {
        let input = Core::input();
        let planet = self.state.borrow().planet;

        let time_shift = if input.key_down(KeyCode::rightBracket) { 1.0 } else if input.key_down(KeyCode::leftBracket) { -1.0 } else { 0.0 };
        if time_shift != 0.0 {
            let universe = Vars::universe();
            universe.set_seconds(universe.secondsf() + time_shift * Time::get().delta * 2.5);
        }

        if input.key_tap(KeyCode::r) {
            planet.reload_mesh_async();
        }

        if input.ctrl() && input.key_tap(KeyCode::s) {
            let result = arc_core::rt::throwable::try_catch(|| {
                let (mut presets, mut attack) = (Vec::new(), Vec::new());
                for sector in planet.sectors.borrow().iter() {
                    let required = sector.preset.get().filter(|p| p.require_unlock.get());
                    if required.is_none() && sector.generate_enemy_base.get() {
                        attack.push(sector.id.to_string());
                    }

                    if let Some(preset) = required {
                        presets.push(format!("{}:{}", preset.name, sector.id));
                    }
                }
                Log::info("Saving sectors for @: @ presets, @ procedural attack sectors", &[&planet.name, &presets.len(), &attack.len()]);
                Core::files().local(&format!("planets/{}.json", planet.name)).write_string(&format!("{{presets:{{{}}},attackSectors:[{}]}}", presets.join(","), attack.join(",")));

                Vars::ui().show_info_fade("@editor.saved");
            });
            if let Err(e) = result {
                Log::err_throwable(&e);
            }
        }
    }

    /// `new PlanetDialog()`
    pub fn new() -> Rc<PlanetDialog> {
        let style = Styles::full_dialog();
        let d = new_element(PlanetDialog {
            base: BaseDialog::new_part("", &style),
            buffer: RefCell::new(None),
            loadouts: LaunchLoadoutDialog::new(),
            state: RefCell::new(PlanetParams::new()),
            zoom: Cell::new(1.0),
            selected: RefCell::new(None),
            hovered: RefCell::new(None),
            launch_sector: RefCell::new(None),
            launch_candidates: RefCell::new(Vec::new()),
            mode: Cell::new(Mode::look),
            launching: Cell::new(false),
            listener: RefCell::new(Rc::new(|_| {})),
            new_presets: RefCell::new(Vec::new()),
            preset_show: Cell::new(0.0),
            showed: Cell::new(false),
            sectors_shown: Cell::new(false),
            search_text: RefCell::new(String::new()),
            sector_top: Table::create(),
            notifs: RefCell::new(Table::create()),
            expand_table: RefCell::new(Table::create()),
            hover_label: Label::new(""),
            planet_textures: RefCell::new(Vec::new()),
            main_view: RefCell::new(None),
            me: RefCell::new(std::rc::Weak::new()),
        });
        *d.me.borrow_mut() = Rc::downgrade(&d);
        BaseDialog::init(&*d, style);
        d.set_dialog_vt(&Self::DVT);

        {
            let mut st = d.state.borrow_mut();
            st.renderer = Some(d.clone() as Rc<dyn PlanetInterfaceRenderer>);
            st.draw_ui = true;
        }

        d.base.should_pause.set(true);
        {
            let name = Core::settings().get_string_or("lastplanet", Some("serpulo")).unwrap_or_default();
            let found = Vars::content().get_by_name(ContentType::planet, Some(&name)).and_then(|c| c.find_class::<Planet>());
            d.state.borrow_mut().planet = found.unwrap_or_else(Planets::serpulo);
        }

        d.clamp_zoom();

        {
            let dw = Rc::downgrade(&d);
            d.key_down(move |key: KeyCode| {
                let Some(d) = dw.upgrade() else { return };
                let target_is_self = true;
                if target_is_self && (key == KeyCode::escape || key == KeyCode::back || key == Binding::planet_map().value.get().key.unwrap_or(KeyCode::unknown)) {
                    if d.showing() && d.new_presets.borrow().len() > 1 {
                        // clear all except first, which is the last sector.
                        d.new_presets.borrow_mut().truncate(1);
                    } else if d.selected.borrow().is_some() {
                        d.select_sector(None);
                    } else {
                        let dw = Rc::downgrade(&d);
                        arc_core::rt::main_post::post(move || {
                            if let Some(d) = dw.upgrade() {
                                d.hide();
                            }
                        });
                    }
                }
            });
        }

        d.hover_label.set_style(Styles::outline_label());
        d.hover_label.set_alignment(Align::center);

        d.rebuild_buttons();

        {
            let dw = Rc::downgrade(&d);
            BaseDialog::on_resize(
                &(d.clone() as Rc<dyn Element>),
                Rc::new(move || {
                    if let Some(d) = dw.upgrade() {
                        d.rebuild_buttons();
                    }
                }),
            );
        }

        {
            let dw = Rc::downgrade(&d);
            d.dragged(move |cx, cy| {
                let Some(d) = dw.upgrade() else { return };
                // no multitouch drag
                if Core::input().get_touches() > 1 {
                    return;
                }

                if d.showing() && !d.new_presets.borrow().last().is_some_and(|s| d.state.borrow().planet.get_last_sector().is_some_and(|l| Rc::ptr_eq(&l, s))) {
                    return;
                }

                d.new_presets.borrow_mut().clear();

                let mut st = d.state.borrow_mut();
                let mut pos = st.cam_pos;

                let up_v = pos.angle(&Vec3::Y);
                let (xscale, yscale) = (9.0f32, 10.0f32);
                let margin = 1.0f32;

                // scale X speed depending on polar coordinate
                let speed = 1.0 - (up_v - 90.0).abs() / 90.0;

                pos.rotate(&st.cam_up, cx / xscale * speed);

                // prevent user from scrolling all the way up and glitching it out
                let mut amount = cy / yscale;
                amount = Mathf::clamp(up_v + amount, margin, 180.0 - margin) - up_v;

                let mut axis = st.cam_up;
                axis.rotate(&st.cam_dir, 90.0);
                pos.rotate(&axis, amount);
                st.cam_pos = pos;
            });
        }

        {
            let dw = Rc::downgrade(&d);
            d.scrolled(move |amount_y| {
                let Some(d) = dw.upgrade() else { return };
                let planet = d.state.borrow().planet;
                d.zoom.set(Mathf::clamp(d.zoom.get() + amount_y / 10.0, planet.min_zoom.get(), planet.max_zoom.get()));
            });
        }

        d.add_capture_listener(Rc::new_cyclic(|w: &std::rc::Weak<PlanetGestures>| PlanetGestures {
            gesture: ElementGestureListener::new(w.clone() as std::rc::Weak<dyn ElementGestureListenerT>),
            dialog: Rc::downgrade(&d),
            last_zoom: Cell::new(-1.0),
        }));

        {
            let dw = Rc::downgrade(&d);
            d.base.dialog.shown(Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    d.setup();
                }
            }));
        }

        // show selection of Erekir/Serpulo campaign if the user has no bases, and hasn't selected yet (essentially a "have they played campaign before" check)
        {
            let dw = Rc::downgrade(&d);
            d.base.dialog.shown(Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    d.campaign_select();
                }
            }));
        }

        {
            let names = ["sprites/planets/serpulo.png", "sprites/planets/erekir.png"];
            for name in names {
                let params = arc_core::assets::loaders::texture_loader::TextureParameter {
                    min_filter: arc_core::graphics::texture::TextureFilter::linear,
                    mag_filter: arc_core::graphics::texture::TextureFilter::linear,
                    ..Default::default()
                };
                let slot: Rc<RefCell<Option<Rc<arc_core::graphics::texture::Texture>>>> = Rc::new(RefCell::new(None));
                let desc = Core::assets().load_params(name, arc_core::assets::asset_descriptor::AssetType::of::<arc_core::graphics::texture::Texture>(), Some(Rc::new(params)));
                let slot2 = slot.clone();
                desc.borrow_mut().loaded = Rc::new(move |t| {
                    if let Ok(t) = t.clone().downcast::<arc_core::graphics::texture::Texture>() {
                        *slot2.borrow_mut() = Some(t);
                    }
                });
                Core::assets().finish_loading_asset(name);
                let t = slot.borrow().clone().unwrap_or_else(|| Core::assets().get_typed::<arc_core::graphics::texture::Texture>(name));
                d.planet_textures.borrow_mut().push(t);
            }
        }

        d
    }

    /// the "choose your campaign" dialog of the first visit
    fn campaign_select(self: &Rc<Self>) {
        if Core::settings().get_bool("campaignselect") || Vars::content().planets().iter().any(|p| p.sectors.borrow().iter().any(|s| s.has_base())) {
            if Vars::had_serpulo_remaps() && Core::settings().get_bool_once("serpulo-remaps-notice") {
                let diag = BaseDialog::new("@campaign.rework.title");
                diag.cont.add_str("@campaign.rework.serpulo").label_align(Align::center).grow_x().wrap().max_width(500.0);
                let dw = Rc::downgrade(&diag);
                diag.buttons.button_image("@ok", Icon::ok(), Rc::new(move || {
                    if let Some(d) = dw.upgrade() {
                        d.hide();
                    }
                })).size_wh(280.0, 64.0);
                arc_core::rt::main_post::post(move || diag.show());
            }
            return;
        }

        let diag = BaseDialog::new("@campaign.select");

        let selected: Rc<RefCell<Option<&'static Planet>>> = Rc::new(RefCell::new(None));
        let group = ButtonGroup::<arc_core::scene::ui::button::Button>::new();
        group.set_min_check_count(0);
        self.state.borrow_mut().planet = Planets::sun();
        let choices = [Planets::serpulo(), Planets::erekir()];
        for (i, planet) in choices.into_iter().enumerate() {
            let tex = arc_core::graphics::g2d::texture_region::TextureRegion::new_texture(&self.planet_textures.borrow()[i]);

            let sel = selected.clone();
            diag.cont
                .button_cons_style(
                    move |b| {
                        b.top();
                        b.add_str(&planet.localized_name.borrow()).color(&Pal::accent).style_label(&Styles::outline_label());
                        b.row();
                        b.image(Some(Rc::new(TextureRegionDrawable::new_region(&tex)))).grow().scaling(Scaling::fit);
                    },
                    Rc::new(Styles::togglet().button.clone()),
                    Rc::new(move || *sel.borrow_mut() = Some(planet)),
                )
                .size(if Vars::mobile() { 220.0 } else { 320.0 })
                .group(&group);
        }

        diag.cont.row();
        {
            let sel = selected.clone();
            diag.cont
                .label(Rc::new(move || match *sel.borrow() {
                    None => "@campaign.none".to_string(),
                    Some(p) => format!("@campaign.{}", p.name),
                }))
                .label_align(Align::center)
                .style_label(&Styles::outline_label())
                .width(440.0)
                .wrap()
                .colspan(2);
        }

        {
            let (sel, dw, me) = (selected.clone(), Rc::downgrade(&diag), Rc::downgrade(self));
            diag.buttons
                .button_image(
                    "@ok",
                    Icon::ok(),
                    Rc::new(move || {
                        let Some(me) = me.upgrade() else { return };
                        let p = sel.borrow().expect("selected");
                        me.state.borrow_mut().planet = p;
                        if let Some(start) = p.get_start_sector() {
                            me.look_at(&start);
                            me.select_sector(Some(start));
                        }
                        Core::settings().put("campaignselect", true);
                        if let Some(d) = dw.upgrade() {
                            d.hide();
                        }
                    }),
                )
                .size_wh(300.0, 64.0)
                .disabled_by({
                    let sel = selected.clone();
                    move |_| sel.borrow().is_none()
                });
        }

        arc_core::rt::main_post::post(move || diag.show());
    }

    /// show with no limitations, just as a map.
    /// `show()`
    pub fn show(self: &Rc<Self>) {
        if Vars::net().client() {
            Vars::ui().show_info("@map.multiplayer");
            return;
        }

        // view current planet by default
        if let Some(sec) = Vars::state().rules.sector.0.clone() {
            self.state.borrow_mut().planet = sec.planet;
            Core::settings().put("lastplanet", sec.planet.name.clone());
        }

        let planet = self.state.borrow().planet;
        if !self.selectable(planet) {
            self.state.borrow_mut().planet = Planets::serpulo();
        }

        self.rebuild_buttons();
        self.mode.set(Mode::look);
        self.state.borrow_mut().other_cam_pos = None;
        *self.selected.borrow_mut() = None;
        *self.hovered.borrow_mut() = None;
        *self.launch_sector.borrow_mut() = None;
        self.launching.set(false);

        self.zoom.set(1.0);
        {
            let mut st = self.state.borrow_mut();
            st.zoom = 1.0;
            st.ui_alpha = 0.0;
        }
        *self.launch_sector.borrow_mut() = if Vars::state().game_over { None } else { Vars::state().get_sector() };
        self.preset_show.set(0.0);
        self.showed.set(false);
        *self.listener.borrow_mut() = Rc::new(|_| {});

        self.new_presets.borrow_mut().clear();

        // announce new presets
        let planet = self.state.borrow().planet;
        for preset in Vars::content().sectors() {
            let psec = preset.sector();
            if UnlockableExt::unlocked(preset)
                && psec.preset.get().is_some_and(|p| std::ptr::eq(p, preset))
                && !preset.always_unlocked.get()
                && !psec.info.borrow().shown
                && preset.require_unlock.get()
                && !psec.has_base()
                && preset.planet.get().is_some_and(|p| std::ptr::eq(p, planet))
            {
                self.new_presets.borrow_mut().push(psec.clone());
                psec.info.borrow_mut().shown = true;
                psec.save_info();
            }
        }

        if !self.new_presets.borrow().is_empty() {
            if let Some(last) = planet.get_last_sector() {
                self.new_presets.borrow_mut().push(last);
            }
        }

        self.new_presets.borrow_mut().reverse();
        self.update_selected();

        if let Some(last) = planet.get_last_sector() {
            self.look_at(&last);
        }

        Dialog::show_base(&**self);
    }

    fn rebuild_buttons(self: &Rc<Self>) {
        let b = &self.base.dialog.buttons;
        b.clear_children();

        b.bottom();

        if Core::graphics().is_portrait() {
            b.add(self.sector_top.clone()).colspan(2).fill_x().row();
            self.add_back();
            self.add_tech();
        } else {
            self.add_back();
            b.add_empty().grow_x();
            b.add(self.sector_top.clone()).min_width(230.0);
            b.add_empty().grow_x();
            self.add_tech();
        }
    }

    fn add_back(self: &Rc<Self>) {
        let dw = Rc::downgrade(self);
        self.base.dialog.buttons.button_image("@back", Icon::left(), Rc::new(move || {
            if let Some(d) = dw.upgrade() {
                d.hide();
            }
        })).size_wh(200.0, 54.0).pad(2.0).bottom();
    }

    fn add_tech(self: &Rc<Self>) {
        let dw = Rc::downgrade(self);
        self.base.dialog.buttons
            .button_image("@techtree", Icon::tree(), Rc::new(move || {
                let _ = &dw;
                if let Some(r) = Vars::ui().research.borrow().as_ref() {
                    r.show();
                }
            }))
            .size_wh(200.0, 54.0)
            .visible_by({
                let dw = Rc::downgrade(self);
                Rc::new(move || dw.upgrade().is_some_and(|d| d.mode.get() == Mode::look))
            })
            .pad(2.0)
            .bottom();
    }

    /// `hide()`
    pub fn hide(&self) {
        self.base.dialog.hide();
    }

    /// `showPlanetLaunch(Sector sector, Seq<Planet> launchCandidates, Cons<Sector> listener)`
    pub fn show_planet_launch(self: &Rc<Self>, sector: Rc<Sector>, launch_candidates: Option<Vec<&'static Planet>>, listener: Rc<dyn Fn(Rc<Sector>)>) {
        *self.selected.borrow_mut() = None;
        *self.hovered.borrow_mut() = None;
        self.launching.set(false);
        *self.listener.borrow_mut() = listener;
        *self.launch_candidates.borrow_mut() = launch_candidates.unwrap_or_else(|| sector.planet.launch_candidates.borrow().clone());
        *self.launch_sector.borrow_mut() = Some(sector.clone());

        // automatically select next planets;
        let cands = self.launch_candidates.borrow().clone();
        if cands.len() == 1 {
            let mut st = self.state.borrow_mut();
            st.planet = cands[0];
            st.other_cam_pos = Some(sector.planet.position.get());
            st.other_cam_alpha = 0.0;

            // unlock and highlight sector
            let dest_sec = st.planet.sectors.borrow()[st.planet.start_sector.get() as usize].clone();
            if let Some(preset) = dest_sec.preset.get() {
                UnlockableExt::unlock(preset);
            }
            drop(st);
            *self.selected.borrow_mut() = Some(dest_sec);
        }

        // TODO pan over to correct planet

        // update view to sector
        self.zoom.set(1.0);
        {
            let mut st = self.state.borrow_mut();
            st.zoom = 1.0;
            st.ui_alpha = 0.0;
        }

        self.mode.set(Mode::planetLaunch);

        self.update_selected();
        self.rebuild_expand();

        {
            let mut c = self.sector_top.color();
            c.a = 0.0;
            self.sector_top.set_color(&c);
        }

        self.base.dialog.show();
    }

    /// `showSelect(Sector sector, Cons<Sector> listener)`
    pub fn show_select(self: &Rc<Self>, sector: Rc<Sector>, listener: Rc<dyn Fn(Rc<Sector>)>) {
        *self.selected.borrow_mut() = None;
        *self.hovered.borrow_mut() = None;
        self.launching.set(false);
        *self.listener.borrow_mut() = listener;

        // update view to sector
        self.look_at(&sector);
        self.zoom.set(1.0);
        {
            let mut st = self.state.borrow_mut();
            st.zoom = 1.0;
            st.ui_alpha = 0.0;
            st.other_cam_pos = None;
        }
        *self.launch_sector.borrow_mut() = Some(sector);

        self.mode.set(Mode::select);

        self.base.dialog.show();
    }

    /// `lookAt(Sector sector)`
    pub fn look_at(&self, sector: &Rc<Sector>) {
        if sector.tile.corners.is_empty() {
            return;
        }

        // TODO should this even set `state.planet`? the other lookAt() doesn't, so...
        let mut st = self.state.borrow_mut();
        st.planet = sector.planet;
        let mut out = st.cam_pos;
        sector.planet.look_at(sector, &mut out);
        st.cam_pos = out;
        drop(st);

        self.clamp_zoom();
    }

    /// `lookAt(Sector sector, float alpha)`
    pub fn look_at_alpha(&self, sector: &Rc<Sector>, alpha: f32) {
        let mut st = self.state.borrow_mut();
        let len = st.cam_pos.len();
        let mut target = Vec3::default();
        sector.planet.look_at(sector, &mut target);
        target.set_length(len);
        st.cam_pos.slerp(&target, alpha);
    }

    fn clamp_zoom(&self) {
        let planet = self.state.borrow().planet;
        self.zoom.set(Mathf::clamp(self.zoom.get(), planet.min_zoom.get(), planet.max_zoom.get()));
    }

    fn can_select(&self, sector: &Rc<Sector>) -> bool {
        let launch_sector = self.launch_sector.borrow().clone();
        if self.mode.get() == Mode::select {
            return sector.has_base() && launch_sector.is_some_and(|l| std::ptr::eq(sector.planet, l.planet));
        }

        // sectors with addStartingItems = true can't be landed on, as they override the core and items of the interplanetary accelerator
        // at the moment, this is only true of Ground Zero in vanilla
        if self.mode.get() == Mode::planetLaunch && (sector.has_base() || sector.preset.get().is_some_and(|p| p.add_starting_items.get())) {
            return false;
        }

        let Some(generator) = sector.planet.generator.get() else { return false };

        if sector.is_shielded() {
            return false;
        }

        if sector.has_base() || sector.id == sector.planet.start_sector.get() {
            return true;
        }

        // preset sectors can only be selected once unlocked
        if let Some(preset) = sector.preset.get().filter(|p| p.require_unlock.get()) {
            let node = preset.tech_node.get();
            return UnlockableExt::unlocked(preset)
                || node.is_none_or(|n| {
                    n.parent.get().is_none_or(|parent| {
                        UnlockableExt::unlocked(parent.content)
                            && parent.content.as_any().downcast_ref::<crate::type_::sector_preset::SectorPreset>().is_none_or(|pp| pp.sector().has_base())
                    })
                });
        }

        if self.mode.get() == Mode::planetLaunch { generator.allow_accelerator_landing(sector) } else { generator.allow_landing(sector) }
    }

    fn find_launcher(&self, to: &Rc<Sector>) -> Option<Rc<Sector>> {
        let launch_sector = self.launch_sector.borrow().clone();
        let Some(generator) = to.planet.generator.get() else { return launch_sector };
        if self.mode.get() == Mode::planetLaunch {
            return launch_sector;
        }

        let actual_launch_sector = launch_sector.filter(|l| std::ptr::eq(l.planet, to.planet));

        let candidate = generator.find_launch_candidate(to, actual_launch_sector.as_ref());
        match actual_launch_sector {
            Some(a) if candidate.is_none() && (self.mode.get() == Mode::planetLaunch || !a.is_attacked()) => Some(a),
            _ => candidate,
        }
    }

    fn showing(&self) -> bool {
        !self.new_presets.borrow().is_empty()
    }
}

/// the capture listener of the dialog (`ElementGestureListener`)
struct PlanetGestures {
    gesture: ElementGestureListener,
    dialog: std::rc::Weak<PlanetDialog>,
    last_zoom: Cell<f32>,
}

impl ElementGestureListenerT for PlanetGestures {
    fn gesture(&self) -> &ElementGestureListener {
        &self.gesture
    }

    fn zoom(&self, _event: &InputEvent, initial_distance: f32, distance: f32) {
        let Some(d) = self.dialog.upgrade() else { return };
        if self.last_zoom.get() < 0.0 {
            self.last_zoom.set(d.zoom.get());
        }

        let planet = d.state.borrow().planet;
        d.zoom.set(Mathf::clamp(initial_distance / distance * self.last_zoom.get(), planet.min_zoom.get(), planet.max_zoom.get()));
    }

    fn touch_up(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) {
        if let Some(d) = self.dialog.upgrade() {
            self.last_zoom.set(d.zoom.get());
        }
    }

    fn tap(&self, _event: &InputEvent, x: f32, y: f32, _count: i32, _button: KeyCode) {
        let Some(d) = self.dialog.upgrade() else { return };
        if let Some(hovered) = d.get_hover_planet(x, y) {
            let hit = Core::scene().hit(x, y, true);
            let main = d.main_view.borrow().clone();
            if let (Some(hit), Some(main)) = (hit, main) {
                if Rc::ptr_eq(&hit, &main) {
                    d.view_planet(hovered, false);
                }
            }
        }
    }
}

arc_core::element_gesture_listener_impl!(PlanetGestures);

/// the gestures of the background view (`mainView`)
struct MainViewGestures {
    gesture: ElementGestureListener,
    dialog: std::rc::Weak<PlanetDialog>,
}

impl ElementGestureListenerT for MainViewGestures {
    fn gesture(&self) -> &ElementGestureListener {
        &self.gesture
    }

    fn tap(&self, _event: &InputEvent, _x: f32, _y: f32, count: i32, button: KeyCode) {
        let Some(d) = self.dialog.upgrade() else { return };
        if d.showing() || button != KeyCode::mouseLeft {
            return;
        }

        let hovered = d.hovered.borrow().clone();
        let selected = d.selected.borrow().clone();
        if let Some(h) = &hovered {
            if selected.as_ref().is_some_and(|s| Rc::ptr_eq(s, h)) && count == 2 && d.can_play_sector(h) {
                d.play_selected();
            }
        }

        if let Some(h) = &hovered {
            if d.can_select(h) || PlanetDialog::debug_select() {
                *d.selected.borrow_mut() = Some(h.clone());
            }
        }

        if d.selected.borrow().is_some() {
            d.update_selected();
        }
    }

    fn touch_down(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, button: KeyCode) {
        let Some(d) = self.dialog.upgrade() else { return };
        let hovered = d.hovered.borrow().clone();

        if let Some(hovered) = hovered.filter(|_| PlanetDialog::debug_sector_attack_edit() && button == KeyCode::mouseRight) {
            if Core::input().shift() {
                hovered.generate_enemy_base.set(!hovered.generate_enemy_base.get());
            } else {
                let planet = d.state.borrow().planet;
                let select = Vars::ui().sector_select.borrow().clone();
                select.expect("sectorSelect").show(
                    planet,
                    Rc::new(move |result| {
                        for other in planet.sectors.borrow().iter() {
                            if other.preset.get().is_some_and(|p| std::ptr::eq(p, result)) {
                                other.preset.set(None);
                            }
                        }
                        hovered.preset.set(Some(result));
                    }),
                );
            }
        }
    }
}

arc_core::element_gesture_listener_impl!(MainViewGestures);

impl PlanetInterfaceRenderer for PlanetDialog {
    fn render_sectors(&self, planet: &'static Planet) {
        let planets = Vars::renderer().planets();
        let ui_alpha = self.state.borrow().ui_alpha;
        let selected = self.selected.borrow().clone();

        if ui_alpha > 0.01 {
            for sec in planet.sectors.borrow().iter() {
                if selected.as_ref().is_some_and(|s| Rc::ptr_eq(s, sec)) {
                    continue;
                }

                if self.can_select(sec) || sec.unlocked() || Self::debug_select() {
                    let preset = sec.preset.get();
                    let color: Option<Color> = if sec.has_base() {
                        let mut c = Team::sharded().color.get();
                        c.lerp(&Team::crux().color.get(), if sec.has_enemy_base() { 0.5 } else { 0.0 });
                        Some(c)
                    } else if preset.is_some_and(|p| p.require_unlock.get()) {
                        if UnlockableExt::unlocked(preset.unwrap()) {
                            let mut c = Team::derelict().color.get();
                            c.lerp(&Color::white, Mathf::absin(Time::get().time, 10.0, 1.0));
                            Some(c)
                        } else {
                            Some(Color::gray)
                        }
                    } else if sec.has_enemy_base() {
                        Some(Team::crux().color.get())
                    } else {
                        None
                    };

                    if let Some(color) = color {
                        let mut dest_color = color;
                        dest_color.mul_f(0.8);
                        dest_color.a = ui_alpha;
                        if !sec.is_captured() && preset.is_some_and(|p| p.show_hidden.get()) {
                            planets.draw_special_selection(sec, &dest_color, 0.026, -0.001);
                        } else {
                            planets.draw_selection(sec, &dest_color, 0.026, -0.001);
                        }
                    }
                } else {
                    let mut c = shadow_color();
                    c.mul_rgba(1.0, 1.0, 1.0, ui_alpha);
                    planets.fill(sec, &c, -0.001);
                }
            }
        }

        let vstate = Vars::state();
        let current = vstate.get_sector().filter(|s| s.is_being_played() && std::ptr::eq(s.planet, self.state.borrow().planet));

        if let Some(current) = current {
            let mut c = hover_color();
            c.mul_a(ui_alpha);
            planets.fill(&current, &c, -0.001);
        }

        // draw hover border
        if let Some(hovered) = self.hovered.borrow().as_ref() {
            let mut c = hover_color();
            c.mul_a(ui_alpha);
            planets.fill(hovered, &c, -0.003);
            planets.draw_borders(hovered, &border_color(), ui_alpha);
        }

        // draw selected borders
        if let Some(selected) = &selected {
            planets.draw_selection_alpha(selected, ui_alpha);
            planets.draw_borders(selected, &border_color(), ui_alpha);
        }

        planets.batch.borrow_mut().flush(Gl::triangles);
    }

    fn render_over_projections(&self, planet: &'static Planet) {
        let planets = Vars::renderer().planets();
        let ui_alpha = self.state.borrow().ui_alpha;
        let hovered = self.hovered.borrow().clone();
        let selected = self.selected.borrow().clone();

        let hover_or_select = hovered.clone().or_else(|| selected.clone());
        let launch_from = hover_or_select.as_ref().filter(|h| !h.has_base()).and_then(|h| self.find_launcher(h));

        if let (Some(hos), Some(lf)) = (&hover_or_select, &launch_from) {
            if !hos.has_base() && !Rc::ptr_eq(hos, lf) && self.can_select(hos) {
                planets.draw_arc_line(planet, &lf.tile.v, &hos.tile.v);
            }
        }

        let launch_sector = self.launch_sector.borrow().clone();
        if self.mode.get() == Mode::planetLaunch && hovered.is_none() {
            if let (Some(ls), Some(sel)) = (&launch_sector, &selected) {
                planets.draw_arc_line(planet, &ls.tile.v, &sel.tile.v);
            }
        }

        if ui_alpha > 0.001 {
            for sec in planet.sectors.borrow().iter() {
                // draw shield arc
                if let Some(st) = sec.shield_target.borrow().as_ref() {
                    if !sec.is_captured() && !st.is_captured() {
                        let g = planet.generator.get().expect("generator");
                        if g.allow_landing(sec) || g.allow_landing(st) {
                            let mut c2 = Team::crux().color.get();
                            c2.a = ui_alpha;
                            let mut c3 = c2;
                            c3.mul_a(0.5);
                            planets.draw_arc_line_full(planet, &sec.tile.v, &st.tile.v, &c2, &c3, 0.3, 110.0, 25, 0.006);
                        }
                    }
                }

                if sec.has_base() {
                    // draw vulnerable sector attack arc
                    if planet.campaign_rules.borrow().sector_invasion {
                        for enemy in sec.near().iter() {
                            if enemy.has_enemy_base() && enemy.preset.get().is_none_or(|p| !p.require_unlock.get()) {
                                let mut c2 = Team::crux().color.get();
                                c2.a = ui_alpha;
                                planets.draw_arc_line_full(planet, &enemy.tile.v, &sec.tile.v, &c2, &Color::clear, 0.24, 110.0, 25, 0.005);
                            }
                        }
                    }

                    if let Some(sel) = &selected {
                        if !Rc::ptr_eq(sel, sec) && sel.has_base() {
                            // imports
                            if sec.info.borrow().destination.as_ref().is_some_and(|d| Rc::ptr_eq(d, sel)) && sec.info.borrow().any_exports() {
                                let mut c2 = Color::gray;
                                c2.a = ui_alpha;
                                let mut c3 = Pal::accent;
                                c3.a = ui_alpha;
                                planets.draw_arc_full(planet, &sec.tile.v, &sel.tile.v, &c2, &c3, 0.4, 90.0, 25);
                            }
                            // exports
                            if sel.info.borrow().destination.as_ref().is_some_and(|d| Rc::ptr_eq(d, sec)) && sel.info.borrow().any_exports() {
                                let mut c2 = Pal::place;
                                c2.a = ui_alpha;
                                let mut c3 = Pal::accent;
                                c3.a = ui_alpha;
                                planets.draw_arc_full(planet, &sel.tile.v, &sec.tile.v, &c2, &c3, 0.4, 90.0, 25);
                            }
                        }
                    }
                }
            }
        }
    }

    fn render_projections(&self, planet: &'static Planet) {
        let planets = Vars::renderer().planets();
        let iw = 64.0f32 / 4.0;
        let ui_alpha = self.state.borrow().ui_alpha;
        let hovered = self.hovered.borrow().clone();
        let mode = self.mode.get();

        for sec in planet.sectors.borrow().iter() {
            if !hovered.as_ref().is_some_and(|h| Rc::ptr_eq(h, sec)) {
                let preficon = sec.icon();
                let preset = sec.preset.get();
                let icon = if sec.is_attacked() {
                    Some(Fonts::get_large_icon("warning"))
                } else if !sec.has_base()
                    && preset.is_some_and(|p| (p.require_unlock.get() && UnlockableExt::unlocked(p)) || (p.show_hidden.get() && mode == Mode::planetLaunch))
                    && preficon.is_none()
                {
                    match preset {
                        Some(p) if (p.require_unlock.get() && UnlockableExt::unlocked(p)) || p.show_hidden.get() => p.ui_icon.borrow().clone(),
                        _ => Some(Fonts::get_large_icon("terrain")),
                    }
                } else if preset.is_some_and(|p| {
                    p.require_unlock.get()
                        && UnlockableExt::locked(p)
                        && p.tech_node.get().is_some_and(|n| n.parent.get().is_none_or(|par| !UnlockableExt::locked(par.content)))
                }) {
                    Some(Fonts::get_large_icon("lock"))
                } else {
                    preficon.clone()
                };
                let color = if sec.is_attacked() { Team::sharded().color.get() } else { Color::white };

                if let Some(icon) = icon {
                    let same = preficon.as_ref().is_some_and(|p| p.texture.as_ref().zip(icon.texture.as_ref()).is_some_and(|(a, b)| Rc::ptr_eq(a, b)) && p.u == icon.u && p.v == icon.v);
                    let content_icon = sec.info.borrow().content_icon.is_some();
                    planets.draw_plane(sec, || {
                        // use white for content icons
                        Draw::color_ca(&if same && content_icon { Color::white } else { color }, ui_alpha);
                        Draw::rect_wh(&icon, 0.0, 0.0, iw, iw * icon.height as f32 / icon.width as f32);
                    });
                }
            }

            if DEBUG_SHOW_NUMBERS.with(|c| c.get()) && (sec.has_enemy_base() || sec.preset.get().is_some()) {
                planets.draw_plane(sec, || {
                    let font = Fonts::outline();
                    font.get_data().set_scale(0.5);
                    font.set_color(&if sec.preset.get().is_none() { Color::scarlet } else { Color::white });

                    font.draw_align(&sec.id.to_string(), 0.0, 0.0, Align::center);
                    font.set_color(&Color::white);
                    font.get_data().set_scale(1.0);
                });
            }
        }

        Draw::reset();

        if let Some(hovered) = hovered.filter(|_| ui_alpha > 0.01) {
            let this_can = self.can_select(&hovered);
            planets.draw_plane(&hovered, || {
                Draw::color_lerp(&if hovered.is_attacked() { Pal::remove } else { Color::white }, &Pal::accent, Mathf::absin_time(5.0, 1.0));
                Draw::alpha(ui_alpha);

                let icon = if hovered.locked() && !this_can && hovered.planet.generator.get().is_some() {
                    hovered.planet.generator.get().unwrap().get_locked_icon(&hovered)
                } else if hovered.is_attacked() {
                    Some(Fonts::get_large_icon("warning"))
                } else {
                    hovered.icon()
                };

                if let Some(icon) = icon {
                    Draw::rect_wh(&icon, 0.0, 0.0, iw, iw * icon.height as f32 / icon.width as f32);
                }

                Draw::reset();
            });
        }

        Draw::reset();
    }
}

impl PlanetDialog {
    fn selectable(&self, planet: &'static Planet) -> bool {
        if planet.removed.get() {
            return false;
        }
        let state_planet = self.state.borrow().planet;
        match self.mode.get() {
            Mode::select => std::ptr::eq(planet, state_planet),
            Mode::planetLaunch => {
                let ls = self.launch_sector.borrow().clone();
                ls.is_some_and(|ls| self.launch_candidates.borrow().iter().any(|p| std::ptr::eq(*p, planet)) || (std::ptr::eq(planet, ls.planet) && planet.allow_self_sector_launch.get()))
            }
            Mode::look => (planet.always_unlocked.get() && planet.is_landable()) || planet.sectors.borrow().iter().any(|s| s.has_base()) || Self::debug_select(),
        }
    }

    pub fn setup(self: &Rc<Self>) {
        self.search_text.borrow_mut().clear();
        self.zoom.set(1.0);
        {
            let mut st = self.state.borrow_mut();
            st.zoom = 1.0;
            st.ui_alpha = 1.0;
        }
        if let Some(m) = Vars::ui().minimapfrag.borrow().as_ref() {
            m.hide();
        }

        let dialog = &self.base.dialog;
        dialog.clear_children();

        dialog.margin(0.0);

        let dw = Rc::downgrade(self);
        let main_view = FnElement::new({
            let dw = dw.clone();
            move |_this| {
                if let Some(d) = dw.upgrade() {
                    d.draw_planets();
                }
            }
        });
        main_view.set_touchable(Touchable::enabled);
        // add listener to the background rect, so it doesn't get unnecessary touch input
        main_view.add_listener(Rc::new_cyclic(|w: &std::rc::Weak<MainViewGestures>| MainViewGestures { gesture: ElementGestureListener::new(w.clone() as std::rc::Weak<dyn ElementGestureListenerT>), dialog: dw.clone() }));
        {
            let dw = dw.clone();
            *main_view.on_act.borrow_mut() = Some(Box::new(move |_, _| {
                let Some(d) = dw.upgrade() else { return };
                let scene = Core::scene();
                let is_top = scene.get_dialog().is_some_and(|t| std::ptr::addr_eq(&*t as *const dyn Element, &*d as *const PlanetDialog as *const dyn Element));
                if is_top && scene.get_hover_element().is_none_or(|h| !h.is_descendant_of_by(|e: &dyn Element| e.find_class::<ScrollPane>().is_some())) {
                    scene.set_scroll_focus(Some(d.clone() as ElementRef));

                    if Self::debug_sector_attack_edit() {
                        d.update_debug_edit();
                    }
                }
            }));
        }
        *self.main_view.borrow_mut() = Some(main_view.clone());

        // info text
        let info_text = Table::create();
        info_text.set_touchable(Touchable::disabled);
        info_text.top();
        {
            let dw = dw.clone();
            info_text
                .label(Rc::new(move || match dw.upgrade().map(|d| d.mode.get()) {
                    Some(Mode::select) => "@sectors.select".to_string(),
                    Some(Mode::planetLaunch) => "@sectors.launchselect".to_string(),
                    _ => String::new(),
                }))
                .style_label(&Styles::outline_label())
                .color(&Pal::accent);
        }

        // planet selection
        let selection = Table::create();
        selection.top().left();
        {
            let pane = ScrollPane::new_style(None, Styles::small_pane());
            selection.add(pane.clone()).colspan(2).row();
            {
                let (dw, dw_vis) = (dw.clone(), dw.clone());
                selection
                    .button_image("@campaign.difficulty", Icon::bookSmall(), Rc::new(move || {
                        if let Some(d) = dw.upgrade() {
                            let planet = d.state.borrow().planet;
                            Vars::ui().campaign_rules.borrow().as_ref().expect("campaignRules").show(planet);
                        }
                    }))
                    .margin(12.0)
                    .size_wh(208.0, 40.0)
                    .pad_top(12.0)
                    .visible_by(Rc::new(move || dw_vis.upgrade().is_some_and(|d| d.state.borrow().planet.allow_campaign_rules.get() && d.mode.get() != Mode::planetLaunch)))
                    .row();
            }
            selection.add_empty().height(64.0); // padding for close button
            let stars_table = { let t = Table::create(); t.set_background(Some(Styles::black())); t };
            pane.set_widget(Some(stars_table.clone() as ElementRef));
            pane.set_scrolling_disabled(true, false);

            let mut star_count = 0;
            let planets = Vars::content().planets();
            for star in planets.iter() {
                let is_star = star.solar_system.get().is_some_and(|s| std::ptr::eq(s, *star));
                if !is_star || !planets.iter().any(|p| p.solar_system.get().is_some_and(|s| std::ptr::eq(s, *star)) && self.selectable(p)) {
                    continue;
                }

                star_count += 1;
                if star_count > 1 {
                    stars_table.add_str(&star.localized_name.borrow()).pad_left(10.0).pad_bottom(10.0).pad_top(10.0).left().width(190.0).row();
                }
                let planet_table = Table::create();
                planet_table.margin(4.0); // less padding
                stars_table.add(planet_table.clone()).left().row();
                for planet in planets.iter() {
                    if planet.solar_system.get().is_some_and(|s| std::ptr::eq(s, *star)) && self.selectable(planet) {
                        let icon_name = planet.icon.borrow().clone();
                        let icon = Icon::icons().get(&format!("{icon_name}Small")).cloned().or_else(|| Icon::icons().get(&icon_name).cloned()).unwrap_or_else(Icon::commandRallySmall);
                        let (dw2, dw3, p) = (dw.clone(), dw.clone(), *planet);
                        let planet_button = planet_table
                            .button_image_style(
                                &planet.localized_name.borrow(),
                                icon,
                                Styles::flat_togglet(),
                                Rc::new(move || {
                                    if let Some(d) = dw2.upgrade() {
                                        d.view_planet(p, false);
                                    }
                                }),
                            )
                            .width(200.0)
                            .height(40.0)
                            .update(move |bb| {
                                if let Some(d) = dw3.upgrade() {
                                    bb.set_checked(std::ptr::eq(d.state.borrow().planet, p));
                                }
                            })
                            .get();
                        planet_button.margin_left(10.0);
                        planet_button.get_children()[1].set_color(&planet.icon_color.get());
                        planet_button.set_color(&planet.icon_color.get());
                        planet_table.background(Some(Tex::pane()));
                        planet_table.row();
                    }
                }
            }
        }
        selection.visible_by({
            let dw = dw.clone();
            Rc::new(move || dw.upgrade().is_some_and(|d| d.mode.get() != Mode::select))
        });

        let expand = Table::create();
        *self.expand_table.borrow_mut() = expand.clone();

        dialog
            .stack(vec![main_view as ElementRef, info_text as ElementRef, dialog.buttons.clone() as ElementRef, selection as ElementRef, expand as ElementRef])
            .grow();
        self.rebuild_expand();
    }

    fn rebuild_expand(self: &Rc<Self>) {
        let c = self.expand_table.borrow().clone();
        c.clear();
        {
            let dw = Rc::downgrade(self);
            c.visible_by(Rc::new(move || dw.upgrade().is_some_and(|d| !(Core::graphics().is_portrait() && Vars::mobile()) && d.mode.get() != Mode::planetLaunch)));
        }
        let planet = self.state.borrow().planet;
        if planet.sectors.borrow().iter().any(|s| s.has_base()) {
            let attacked = planet.sectors.borrow().iter().filter(|s| s.is_attacked()).count();

            // sector notifications & search
            c.top().right();
            c.defaults().width(290.0);

            let dw = Rc::downgrade(self);
            let bundle = Core::bundle();
            let text = format!(
                "{}{}",
                bundle.get("sectorlist"),
                if attacked == 0 { String::new() } else { format!("\n[red]⚠[lightgray] {}", bundle.format("sectorlist.attacked", &[format!("[red]{attacked}[]").into()])) }
            );
            {
                let (dw1, dw2) = (dw.clone(), dw.clone());
                c.button_image_style(
                    &text,
                    Icon::downOpen(),
                    Styles::square_togglet(),
                    Rc::new(move || {
                        if let Some(d) = dw1.upgrade() {
                            d.sectors_shown.set(!d.sectors_shown.get());
                        }
                    }),
                )
                .height(60.0)
                .checked_by(move |b| {
                    let shown = dw2.upgrade().is_some_and(|d| d.sectors_shown.get());
                    // (the cells of a button with an image are reversed, not its children)
                    let image = b.get_cells().first().element();
                    if let Some(img) = image.as_ref().and_then(|e| e.find_class::<arc_core::scene::ui::image::Image>()) {
                        img.set_drawable(Some(if shown { Icon::upOpen() } else { Icon::downOpen() }));
                    }
                    shown
                })
                .with(|t| {
                    t.left().margin(7.0);
                    if let Some(label) = t.get_label_cell() {
                        label.grow().left();
                    }
                })
                .row();
            }

            let dw3 = dw.clone();
            let notifs = Table::create();
            notifs.set_background(Some(Styles::black8()));
            *self.notifs.borrow_mut() = notifs.clone();
            self.rebuild_list();
            c.collapser(notifs, Rc::new(move || dw3.upgrade().is_some_and(|d| d.sectors_shown.get()))).pad_bottom(64.0).row();
        }
    }

    fn rebuild_list(self: &Rc<Self>) {
        let notifs = self.notifs.borrow().clone();
        notifs.clear();

        let planet = self.state.borrow().planet;
        let mut all: Vec<Rc<Sector>> = planet.sectors.borrow().iter().filter(|s| s.has_base()).cloned().collect();
        // Structs.comps(Structs.comparingBool(s -> !s.isAttacked()), Structs.comparingInt(s -> s.save == null ? 0 : -(int)s.save.meta.timePlayed))
        all.sort_by_key(|s| {
            (
                !s.is_attacked(),
                match s.save.borrow().as_ref() {
                    None => 0,
                    Some(sv) => -(sv.meta.borrow().as_ref().map_or(0, |m| m.time_played) as i32),
                },
            )
        });
        let all = Rc::new(all);

        let dw = Rc::downgrade(self);
        notifs
            .pane_cons(move |p| {
                let readd: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));

                {
                    let (dw2, readd2) = (dw.clone(), readd.clone());
                    let text = dw.upgrade().map(|d| d.search_text.borrow().clone()).unwrap_or_default();
                    p.table_cons(move |s| {
                        s.image(Some(Icon::zoom())).pad_right(4.0);
                        s.field(
                            Some(&text),
                            Some(Rc::new(move |t: String| {
                                if let Some(d) = dw2.upgrade() {
                                    *d.search_text.borrow_mut() = t;
                                }
                                if let Some(r) = readd2.borrow().clone() {
                                    r();
                                }
                            })),
                        )
                        .grow_x()
                        .height(50.0);
                    })
                    .grow_x()
                    .row();
                }

                let con = p.table().grow_x().get();
                con.set_touchable(Touchable::enabled);

                let readd_fn: Rc<dyn Fn()> = {
                    let (dw, con, all) = (dw.clone(), con.clone(), all.clone());
                    Rc::new(move || {
                        let Some(d) = dw.upgrade() else { return };
                        con.clear_children();
                        let search = d.search_text.borrow().to_lowercase();
                        for sec in all.iter() {
                            if sec.has_base() && (search.is_empty() || sec.name().to_lowercase().contains(&search)) {
                                let (dw2, sec2, sec3) = (dw.clone(), sec.clone(), sec.clone());
                                let sec_for_ui = sec.clone();
                                let dw3 = dw.clone();
                                con.button_cons_style(
                                    move |t| {
                                        t.margin_right(10.0);
                                        t.left();
                                        t.defaults().grow_x();

                                        let sec = sec_for_ui.clone();
                                        t.table_cons(move |head| {
                                            head.left().defaults();

                                            if sec.is_attacked() {
                                                head.image(Some(Icon::warningSmall())).update(|i| {
                                                    let mut c = Pal::accent;
                                                    c.lerp(&Pal::remove, Mathf::absin(Time::get().global_time, 9.0, 1.0));
                                                    i.set_color(&c);
                                                }).pad_right(4.0);
                                            } else if let Some(p) = sec.preset.get().filter(|p| p.require_unlock.get()) {
                                                if let Some(ic) = p.ui_icon.borrow().clone() {
                                                    head.image(Some(Rc::new(TextureRegionDrawable::new_region(&ic)))).size(Vars::iconSmall).pad_right(4.0);
                                                }
                                            }

                                            let ic = sec.icon_char().map(|c| format!("{c} ")).unwrap_or_default();

                                            head.add_str(&format!("{}{}", ic, sec.name())).grow_x().wrap_fit(true);
                                        })
                                        .grow_x()
                                        .row();

                                        if sec_for_ui.is_attacked() {
                                            if let Some(d) = dw3.upgrade() {
                                                d.add_survived_info(&sec_for_ui, t, true);
                                            }
                                        }
                                    },
                                    Styles::underlineb(),
                                    Rc::new(move || {
                                        if let Some(d) = dw2.upgrade() {
                                            d.look_at(&sec2);
                                            *d.selected.borrow_mut() = Some(sec2.clone());
                                            d.update_selected();
                                        }
                                    }),
                                )
                                .margin(8.0)
                                .margin_left(13.0)
                                .margin_bottom(6.0)
                                .margin_top(6.0)
                                .pad_bottom(3.0)
                                .pad_top(3.0)
                                .grow_x()
                                .checked_by({
                                    let dw = dw.clone();
                                    move |_| dw.upgrade().is_some_and(|d| d.selected.borrow().as_ref().is_some_and(|s| Rc::ptr_eq(s, &sec3)))
                                })
                                .row();
                            }
                        }

                        if con.get_children().is_empty() {
                            con.add_str("@none.found").pad(10.0);
                        }
                    })
                };
                *readd.borrow_mut() = Some(readd_fn.clone());
                readd_fn();
            })
            .grow()
            .scroll_x(false);
    }

    /// `getHoverPlanet(float mouseX, float mouseY)`
    pub fn get_hover_planet(&self, mouse_x: f32, mouse_y: f32) -> Option<&'static Planet> {
        let planets = Vars::renderer().planets();
        let mut hover_planet = None;
        let mut nearest = f32::INFINITY;

        for planet in Vars::content().planets() {
            let r = *planets.cam.borrow_mut().get_pick_ray(mouse_x, mouse_y);

            // get planet we're hovering over
            let intersect = planet.intersect(&r, OUTLINE_RAD * planet.radius.get());

            if let Some(i) = intersect {
                if self.selectable(planet) && i.dst(&r.origin) < nearest {
                    nearest = i.dst(&r.origin);
                    hover_planet = Some(planet);
                }
            }
        }

        hover_planet
    }

    /// `viewPlanet(Planet planet, boolean pan)`
    pub fn view_planet(self: &Rc<Self>, planet: &'static Planet, pan: bool) {
        if !std::ptr::eq(self.state.borrow().planet, planet) {
            *self.selected.borrow_mut() = None;
            if pan {
                let mut st = self.state.borrow_mut();
                st.other_cam_pos = Some(st.planet.position.get());
                st.other_cam_alpha = 0.0;
            }
            self.new_presets.borrow_mut().clear();
            self.state.borrow_mut().planet = planet;

            self.clamp_zoom();

            *self.selected.borrow_mut() = None;
            self.update_selected();
            self.rebuild_expand();
            Core::settings().put("lastplanet", planet.name.clone());
        }
    }

    /// the body of `mainView.draw()`
    fn draw_planets(&self) {
        let mut params = self.state.borrow().clone();
        Vars::renderer().planets().render(&mut params);
        let mut st = self.state.borrow_mut();
        st.cam_pos = params.cam_pos;
        st.cam_up = params.cam_up;
        st.cam_dir = params.cam_dir;
    }

    fn draw(this: &dyn Element) {
        let d = this.find_class::<PlanetDialog>().expect("PlanetDialog");
        let color = this.color();
        let do_buffer = color.a < 0.99;

        if do_buffer {
            let mut b = d.buffer.borrow_mut();
            let fb = b.get_or_insert_with(|| arc_core::graphics::gl::frame_buffer::FrameBuffer::new_depth(2, 2, true));
            fb.resize(Core::graphics().get_width(), Core::graphics().get_height());
            fb.begin_clear(&Color::clear);
        }

        (BaseDialog::VT.draw)(this);

        if do_buffer {
            let mut b = d.buffer.borrow_mut();
            let fb = b.as_mut().expect("buffer");
            fb.end();

            Draw::color_c(&color);
            let (w, h) = (this.get_width(), this.get_height());
            Draw::rect_wh(&Draw::wrap(fb.get_texture()), w / 2.0, h / 2.0, w, -h);
            Draw::color();
        }
    }

    fn act(this: &dyn Element, delta: f32) {
        (BaseDialog::VT.act)(this, delta);
        let d = this.find_class::<PlanetDialog>().expect("PlanetDialog");
        d.act_dialog(this);
    }
}

impl PlanetDialog {
    /// the body of `act(float delta)` after `super.act(delta)`
    fn act_dialog(&self, this: &dyn Element) {
        // update lerp
        {
            let mut st = self.state.borrow_mut();
            if let Some(other) = st.other_cam_pos {
                st.other_cam_alpha = Mathf::lerp_delta(st.other_cam_alpha, 1.0, 0.05);
                st.cam_pos.set_xyz(0.0, crate::graphics::g3d::planet_renderer::CAM_LENGTH, 0.1);

                if Mathf::equal_tol(st.other_cam_alpha, 1.0, 0.01) {
                    // TODO change zoom too
                    let planet_pos = st.planet.position.get();
                    let mut v = other;
                    v.slerp(&planet_pos, st.other_cam_alpha).add(&st.cam_pos).sub(&planet_pos);
                    st.cam_pos = v;

                    st.other_cam_pos = None;
                    // announce new sector
                    let sectors = st.planet.sectors.borrow();
                    if !sectors.is_empty() {
                        self.new_presets.borrow_mut().push(sectors[st.planet.start_sector.get() as usize].clone());
                    }
                }
            }
        }

        // fade in sector dialog after panning
        if self.state.borrow().other_cam_pos.is_none() {
            let mut c = self.sector_top.color();
            c.a = Mathf::lerp_delta(c.a, 1.0, 0.1);
            self.sector_top.set_color(&c);
        }

        let planet = self.state.borrow().planet;
        let hovered = self.hovered.borrow().clone();
        let planets = Vars::renderer().planets();
        match hovered.filter(|_| planet.has_grid()) {
            Some(hovered) => {
                this.add_child(self.hover_label.clone() as ElementRef);
                self.hover_label.to_front();
                self.hover_label.set_touchable(Touchable::disabled);
                let mut lc = self.hover_label.color();
                lc.a = self.state.borrow().ui_alpha;
                self.hover_label.set_color(&lc);

                let mut pos = Vec3::default();
                hovered.planet.project(&hovered, &planets.cam.borrow(), &mut pos);
                let scene = Core::scene();
                self.hover_label.set_position_align(pos.x - scene.margin_left.get(), pos.y - scene.margin_bottom.get(), Align::center);

                let mut tx = String::new();
                if !self.can_select(&hovered) {
                    if !(hovered.preset.get().is_none() && !hovered.planet.allow_launch_to_numbered.get()) {
                        if self.mode.get() == Mode::planetLaunch {
                            tx.push_str("[gray]");
                            tx.push(char::from_u32(Iconc::cancel as u32).unwrap_or(' '));
                        } else if let Some(g) = hovered.planet.generator.get().filter(|_| self.mode.get() != Mode::select) {
                            g.get_locked_text(&hovered, &mut tx);
                        }
                    }
                } else {
                    tx.push_str(&format!("[accent][[ [white]{}[accent] ]", hovered.name()));
                }
                self.hover_label.set_text(&tx);
                self.hover_label.invalidate_hierarchy();
            }
            None => {
                self.hover_label.remove();
            }
        }

        let selected = self.selected.borrow().clone();
        if let (true, Some(selected)) = (self.launching.get(), selected) {
            self.look_at_alpha(&selected, 0.1);
        }

        if self.showing() {
            let to = self.new_presets.borrow().last().cloned().expect("preset");

            self.preset_show.set(self.preset_show.get() + Time::get().delta);

            self.look_at_alpha(&to, 0.11);
            self.zoom.set(0.75);

            if self.preset_show.get() >= 20.0 && !self.showed.get() && self.new_presets.borrow().len() > 1 {
                self.showed.set(true);
                Vars::ui().announce_duration(&format!("{} [accent]{}", char::from_u32(Iconc::lockOpen as u32).unwrap_or(' '), to.name()), 2.0);
            }

            if self.preset_show.get() > SECTOR_SHOW_DURATION {
                self.new_presets.borrow_mut().pop();
                self.showed.set(false);
                self.preset_show.set(0.0);
            }
        }

        let planet = self.state.borrow().planet;
        if planet.has_grid() {
            let is_top = Core::scene().get_dialog().is_some_and(|t| std::ptr::addr_eq(&*t as *const dyn Element, this as *const dyn Element));
            *self.hovered.borrow_mut() = if is_top {
                let ray = *planets.cam.borrow_mut().get_mouse_ray();
                planet.get_sector_ray_radius(&ray, OUTLINE_RAD * planet.radius.get())
            } else {
                None
            };
        } else if planet.is_landable() {
            let was_null = self.selected.borrow().is_none();
            // always have the first sector selected.
            // TODO better support for multiple sectors in gridless planets?
            let first = planet.sectors.borrow().first().cloned();
            *self.hovered.borrow_mut() = first.clone();
            *self.selected.borrow_mut() = first;

            // autoshow
            if was_null {
                // `updateSelected` needs the owning `Rc`
                if let Some(me) = self.me.borrow().upgrade() {
                    me.update_selected();
                }
            }
        } else {
            *self.hovered.borrow_mut() = None;
            *self.selected.borrow_mut() = None;
        }

        let mut st = self.state.borrow_mut();
        st.zoom = Mathf::lerp_delta(st.zoom, self.zoom.get(), 0.4);
        st.ui_alpha = Mathf::lerp_delta(st.ui_alpha, Mathf::num(st.zoom < 1.9) as f32, 0.1);
    }

    fn display_items(&self, c: &Rc<Table>, stats: &arc_core::struct_::object_map::ObjectMap<crate::game::sector_info::ItemKey, crate::game::sector_info::ExportStat>, name: &str, builder: Option<&dyn Fn(&Rc<Table>)>) {
        let t = Table::create();
        t.left();

        let mut i = 0;
        for item in Vars::content().items() {
            let Some(stat) = stats.get(&crate::game::sector_info::ItemKey(item)) else { continue };
            let total = (stat.mean * 60.0) as i32;
            if total > 1 {
                t.image(item.ui_icon.borrow().clone().map(|r| Rc::new(TextureRegionDrawable::new_region(&r)) as arc_core::scene::style::drawable::DrawableRef)).pad_right(3.0);
                t.add_str(&format!("{} {}", crate::core::ui::UI::format_amount(total as i64), Core::bundle().get("unit.perminute"))).color(&Color::lightGray).pad_right(3.0);
                i += 1;
                if i % 3 == 0 {
                    t.row();
                }
            }
        }

        if !t.get_children().is_empty() {
            c.defaults().left();
            c.add_str(name).row();
            if let Some(b) = builder {
                b(c);
            }
            c.add(t).pad_left(10.0).row();
        }
    }

    fn show_stats(self: &Rc<Self>, sector: &Rc<Sector>) {
        let dialog = BaseDialog::new(&sector.name());
        let sector = sector.clone();
        let dw = Rc::downgrade(self);

        {
            let (sector, dw, dialog2) = (sector.clone(), dw.clone(), Rc::downgrade(&dialog));
            dialog.cont.pane_cons(move |c| {
                let Some(d) = dw.upgrade() else { return };
                c.defaults().pad_bottom(5.0);
                let bundle = Core::bundle();

                if let Some(desc) = sector.preset.get().and_then(|p| p.description.borrow().clone().and(p.display_description())) {
                    c.add_str(&desc).width(420.0).wrap().left().row();
                }

                if let Some(save) = sector.save.borrow().as_ref() {
                    c.add_str(&format!("{} [accent]{}", bundle.get("sectors.time"), save.get_play_time())).left().row();
                }

                let info = sector.info.borrow();
                if info.attempts > 0 {
                    c.add_str(&format!("{} [accent]{}", bundle.get("sectors.attempts"), info.attempts)).left().row();
                }

                if info.waves && sector.has_base() {
                    c.add_str(&format!("{} [accent]{}", bundle.get("sectors.wave"), info.wave)).left().row();
                }

                if sector.is_attacked() || !sector.has_base() {
                    c.add_str(&format!("{} [accent]{}", bundle.get("sectors.threat"), sector.display_threat())).left().row();
                }

                if sector.save.borrow().is_some() && !info.resources.is_empty() {
                    c.add_str("@sectors.resources").left().row();
                    let resources = info.resources.clone();
                    c.table_cons(move |t| {
                        for uc in &resources {
                            if let Some(ic) = uc.ui_icon.borrow().clone() {
                                t.image(Some(Rc::new(TextureRegionDrawable::new_region(&ic)))).scaling(Scaling::fit).pad_right(3.0).size(Vars::iconSmall);
                            }
                        }
                    })
                    .pad_left(10.0)
                    .left()
                    .row();
                }

                let lockdown = sector.is_attacked() && !sector.is_being_played();

                if lockdown {
                    c.add_str(&crate::core::ui::UI::format_icons(&bundle.get("sector.lockdown"))).wrap().fill_x().pad_bottom(10.0).row();
                }

                // production
                d.display_items(c, &info.production, "@sectors.production", None);

                // export
                {
                    let dest = info.destination.clone();
                    d.display_items(
                        c,
                        &info.export,
                        "@sectors.export",
                        Some(&move |t: &Rc<Table>| {
                            if let Some(dest) = dest.as_ref().filter(|x| x.has_base()) {
                                let ic = dest.icon_char();
                                t.add_str(&format!("{} {}{}", char::from_u32(Iconc::rightOpen as u32).unwrap_or(' '), ic.filter(|s| !s.is_empty()).map(|s| format!("{s} ")).unwrap_or_default(), dest.name())).pad_left(10.0).row();
                            }
                        }),
                    );
                }

                // import
                if sector.has_base() {
                    let sec = sector.clone();
                    d.display_items(
                        c,
                        &info.imports,
                        "@sectors.import",
                        Some(&move |t: &Rc<Table>| {
                            Sector::each_import(&sec, sec.planet, |other| {
                                let ic = other.icon_char();
                                t.add_str(&format!("{} {}{}", char::from_u32(Iconc::rightOpen as u32).unwrap_or(' '), ic.filter(|s| !s.is_empty()).map(|s| format!("{s} ")).unwrap_or_default(), other.name())).pad_left(10.0).row();
                            });
                        }),
                    );
                }

                let items = sector.items();

                // stored resources
                if sector.has_base() && items.total > 0 {
                    c.add_str("@sectors.stored").left().row();
                    c.table_cons(move |t| {
                        t.left();

                        t.table_cons(|res| {
                            let mut i = 0;
                            for stack in items.iter() {
                                if let Some(ic) = stack.item.ui_icon.borrow().clone() {
                                    res.image(Some(Rc::new(TextureRegionDrawable::new_region(&ic)))).pad_right(3.0);
                                }
                                res.add_str(&crate::core::ui::UI::format_amount(stack.amount.max(0) as i64)).color(&Color::lightGray);
                                i += 1;
                                if i % 4 == 0 {
                                    res.row();
                                }
                            }
                        })
                        .pad_left(10.0);
                    })
                    .left()
                    .row();
                }
                let _ = &dialog2;
            });
        }

        dialog.add_close_button();

        if sector.has_base() {
            let (dw, sec, dlg) = (dw.clone(), sector.clone(), Rc::downgrade(&dialog));
            dialog.buttons.button_image("@sector.abandon", Icon::cancel(), Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    let dlg = dlg.clone();
                    d.abandon_sector_confirm(&sec, Some(Rc::new(move || {
                        if let Some(x) = dlg.upgrade() {
                            x.hide();
                        }
                    })));
                }
            }));
        }

        dialog.show();
    }

    /// `abandonSectorConfirm(Sector sector, Runnable listener)`
    pub fn abandon_sector_confirm(self: &Rc<Self>, sector: &Rc<Sector>, listener: Option<Rc<dyn Fn()>>) {
        let (dw, sector) = (Rc::downgrade(self), sector.clone());
        Vars::ui().show_confirm_text("@sector.abandon.confirm", Rc::new(move || {
            let Some(d) = dw.upgrade() else { return };
            if let Some(l) = &listener {
                l();
            }

            if sector.is_being_played() {
                d.hide();
                // after dialog is hidden
                Time::run_task(7.0, || {
                    // force game over in a more dramatic fashion
                    for core in Vars::player().team().cores() {
                        core.kill();
                    }
                });
            } else {
                {
                    let mut info = sector.info.borrow_mut();
                    info.items.clear();
                    info.has_core = false;
                    info.production.clear();
                }
                sector.save_info();
            }
            d.update_selected();
            d.rebuild_list();
        }));
    }

    fn add_survived_info(&self, _sector: &Rc<Sector>, table: &Table, wrap: bool) {
        if !wrap {
            table.add_str("@sectors.underattack").wrap_label(wrap).row();
        }
    }

    /// `selectSector(Sector sector)`
    pub fn select_sector(self: &Rc<Self>, sector: Option<Rc<Sector>>) {
        *self.selected.borrow_mut() = sector;
        self.update_selected();
    }

    fn has_no_candidate(&self, sector: &Rc<Sector>) -> bool {
        !sector.planet.get_start_sector().is_some_and(|s| Rc::ptr_eq(&s, sector)) && !sector.has_base() && self.find_launcher(sector).is_none()
    }

    fn is_locked(&self, sector: &Rc<Sector>) -> bool {
        sector.preset.get().is_some_and(|p| UnlockableExt::locked(p) && !sector.has_base() && p.tech_node.get().is_some())
    }

    fn can_play_sector(&self, sector: &Rc<Sector>) -> bool {
        !self.is_locked(sector) && !self.has_no_candidate(sector)
    }

    fn update_selected(self: &Rc<Self>) {
        let sector = self.selected.borrow().clone();
        let stable = self.sector_top.clone();

        let Some(sector) = sector else {
            stable.clear();
            stable.set_visible(false);
            return;
        };
        stable.set_visible(true);

        let (x, y) = (stable.get_x_align(Align::center), stable.get_y_align(Align::center));
        stable.clear();
        stable.set_background(Some(Styles::black6()));

        let dw = Rc::downgrade(self);
        let bundle = Core::bundle();

        {
            let (sector, dw) = (sector.clone(), dw.clone());
            stable
                .table_cons(move |title| {
                    let debug = Self::debug_select() && (sector.info.borrow().name.is_some() || sector.preset.get().is_some());
                    title.add_str(&format!("[accent]{}{}", sector.name(), if debug { format!(" [lightgray]({})", sector.id) } else { String::new() })).pad_left(3.0);
                    if sector.preset.get().is_none_or(|p| !p.require_unlock.get()) {
                        title.add_empty().grow_x();

                        let (sector, dw) = (sector.clone(), dw.clone());
                        title
                            .button_icon_style(Icon::pencilSmall(), Styles::clear_nonei(), Rc::new(move || {
                                let (sector, dw) = (sector.clone(), dw.clone());
                                Vars::ui().show_text_input_len("@sectors.rename", "@name", 32, &sector.name(), Rc::new(move |v: String| {
                                    sector.set_name(&v);
                                    if let Some(d) = dw.upgrade() {
                                        d.update_selected();
                                        d.rebuild_list();
                                    }
                                }));
                            }))
                            .size(40.0)
                            .pad_left(4.0);
                    }

                    let icon = {
                        let info = sector.info.borrow();
                        match info.content_icon {
                            Some(c) => c.ui_icon.borrow().clone().map(|r| Rc::new(TextureRegionDrawable::new_region(&r)) as arc_core::scene::style::drawable::DrawableRef),
                            None => Icon::icons().get(&format!("{}Small", info.icon.clone().unwrap_or_default())).cloned(),
                        }
                    };

                    let (sector2, dw2) = (sector.clone(), dw.clone());
                    title
                        .button_icon_style_size(Some(icon.unwrap_or_else(Icon::noneSmall)), Styles::clear_nonei(), Vars::iconSmall, Rc::new(move || {
                            // TODO use IconSelectDialog
                            Self::show_icon_select(&sector2, &dw2);
                        }))
                        .size(40.0)
                        .tooltip("@sector.changeicon");
                })
                .row();
        }

        stable.image_color(Some(Tex::whiteui()), Pal::accent).fill_x().height(3.0).pad(3.0).row();

        let locked = self.is_locked(&sector);

        if locked {
            let sector = sector.clone();
            stable
                .table_cons(move |r| {
                    r.add_str("@complete").colspan(2).left();
                    r.row();
                    if let Some(node) = sector.preset.get().and_then(|p| p.tech_node.get()) {
                        for o in node.objectives.borrow().iter() {
                            if o.complete() {
                                continue;
                            }

                            r.add_str(&format!("> {}", o.display())).color(&Color::lightGray).left();
                            r.image_color(Some(if o.complete() { Icon::ok() } else { Icon::cancel() }), if o.complete() { Color::lightGray } else { Color::scarlet }).pad_left(3.0);
                            r.row();
                        }
                    }
                })
                .row();
        } else if !sector.has_base() {
            stable.add_str(&format!("{} [accent]{}", bundle.get("sectors.threat"), sector.display_threat())).row();
        }

        if sector.is_attacked() {
            self.add_survived_info(&sector, &stable, false);
        } else if sector.has_base() && sector.planet.campaign_rules.borrow().sector_invasion && sector.near().iter().any(|s| s.has_enemy_base() && s.preset.get().is_none_or(|p| !p.require_unlock.get())) {
            stable.add_str("@sectors.vulnerable");
            stable.row();
        } else if !sector.has_base() && sector.has_enemy_base() {
            stable.add_str("@sectors.enemybase");
            stable.row();
        }

        if sector.save.borrow().is_some() && !sector.info.borrow().resources.is_empty() {
            let resources = sector.info.borrow().resources.clone();
            stable
                .table_cons(move |t| {
                    t.add_str("@sectors.resources").pad_right(4.0);
                    for c in &resources {
                        if let Some(ic) = c.ui_icon.borrow().clone() {
                            t.image(Some(Rc::new(TextureRegionDrawable::new_region(&ic)))).pad_right(3.0).scaling(Scaling::fit).size(Vars::iconSmall);
                        }
                    }
                })
                .pad_left(10.0)
                .fill_x()
                .row();
        }

        stable.row();

        if sector.has_base() {
            let (dw, sec) = (dw.clone(), sector.clone());
            stable
                .button_image_style("@stats", Icon::info(), Styles::cleart(), Rc::new(move || {
                    if let Some(d) = dw.upgrade() {
                        d.show_stats(&sec);
                    }
                }))
                .height(40.0)
                .fill_x()
                .row();
        }

        let mode = self.mode.get();
        if (sector.has_base() && mode == Mode::look) || self.can_select(&sector) || sector.preset.get().is_some_and(|p| p.always_unlocked.get()) || Self::debug_select() {
            if Vars::show_sector_submissions() {
                if let Some(link) = crate::maps::sector_submissions::SectorSubmissions::get_sector_thread(&sector) {
                    stable
                        .button_image("@sectors.viewsubmission", Icon::link(), Rc::new(move || {
                            Core::app().open_uri(&link);
                        }))
                        .grow_x()
                        .height(54.0)
                        .min_width(170.0)
                        .pad_top(2.0)
                        .row();
                }
            }

            let no_candidate = self.has_no_candidate(&sector);

            let text = if mode == Mode::select {
                "@sectors.select"
            } else if sector.is_being_played() {
                "@sectors.resume"
            } else if sector.has_base() {
                "@sectors.go"
            } else if locked {
                "@locked"
            } else if no_candidate {
                "@sectors.nolaunchcandidate"
            } else {
                "@sectors.launch"
            };
            let dw = dw.clone();
            stable
                .button_image(text, if locked { Icon::lock() } else { Icon::play() }, Rc::new(move || {
                    if let Some(d) = dw.upgrade() {
                        d.play_selected();
                    }
                }))
                .grow_x()
                .height(54.0)
                .min_width(170.0)
                .pad_top(4.0)
                .disabled(locked || no_candidate);
        }

        Table::pack(&*stable);
        stable.set_position_align(x, y, Align::center);

        stable.act(0.0);
    }

    fn show_icon_select(sector: &Rc<Sector>, dw: &std::rc::Weak<PlanetDialog>) {
        let dialog = arc_core::scene::ui::dialog::Dialog::new("");
        dialog.close_on_back();
        dialog.set_fill_parent(true);

        let (sector2, dw2, dlg) = (sector.clone(), dw.clone(), Rc::downgrade(&dialog));
        let refresh: Rc<dyn Fn()> = Rc::new(move || {
            sector2.save_info();
            if let Some(d) = dlg.upgrade() {
                d.hide();
            }
            if let Some(d) = dw2.upgrade() {
                d.update_selected();
                d.rebuild_list();
            }
        });

        {
            let (sector, refresh, dlg) = (sector.clone(), refresh.clone(), Rc::downgrade(&dialog));
            dialog.cont.pane_cons(move |t| {
                let (t2, sector, refresh) = (t.clone(), sector.clone(), refresh.clone());
                let _ = &dlg;
                dialog_resized(&dlg, Rc::new(move || {
                    let t = &t2;
                    t.clear_children();
                    t.margin_right(19.0);
                    t.defaults().size(48.0);

                    {
                        let (sector_c, refresh) = (sector.clone(), refresh.clone());
                        t.button_icon_style(Icon::none(), Styles::square_togglei(), Rc::new(move || {
                            {
                                let mut info = sector_c.info.borrow_mut();
                                info.icon = None;
                                info.content_icon = None;
                            }
                            refresh();
                        }))
                        .checked({
                            let info = sector.info.borrow();
                            info.icon.is_none() && info.content_icon.is_none()
                        });
                    }

                    let cols = ((Core::graphics().get_width() as f32 / Scl::scl(52.0)) as i32).min(20);

                    let mut i = 1;
                    for key in Vars::accessibleIcons {
                        let value = Icon::icons().get(&key.to_string()).cloned();
                        if let Some(value) = value {
                            let (sector2, refresh2, key2) = (sector.clone(), refresh.clone(), key.to_string());
                            t.button_icon_style(value, Styles::square_togglei(), Rc::new(move || {
                                {
                                    let mut info = sector2.info.borrow_mut();
                                    info.icon = Some(key2.clone());
                                    info.content_icon = None;
                                }
                                refresh2();
                            }))
                            .checked(sector.info.borrow().icon.as_deref() == Some(*key));
                        }

                        i += 1;
                        if i % cols == 0 {
                            t.row();
                        }
                    }

                    for ctype in Vars::defaultContentIcons {
                        t.row();
                        t.image_color(Some(Tex::whiteui()), Pal::accent).colspan(cols).grow_x().height(3.0);
                        t.row();

                        i = 0;
                        for u in Vars::content().get_by(*ctype).iter() {
                            let Some(u) = u.as_unlockable() else { continue };
                            if !u.is_hidden() && UnlockableExt::unlocked(u) {
                                let ic = u.ui_icon.borrow().clone();
                                if let Some(ic) = ic {
                                    let (sector2, refresh2) = (sector.clone(), refresh.clone());
                                    let u2: &'static dyn crate::ctype::unlockable_content::UnlockableT = unsafe { &*(u as *const dyn crate::ctype::unlockable_content::UnlockableT) };
                                    t.button_icon_style_size(Some(Rc::new(TextureRegionDrawable::new_region(&ic))), Styles::square_togglei(), Vars::iconMed, Rc::new(move || {
                                        {
                                            let mut info = sector2.info.borrow_mut();
                                            info.icon = None;
                                            info.content_icon = Some(u2);
                                        }
                                        refresh2();
                                    }))
                                    .checked(sector.info.borrow().content_icon.is_some_and(|c| std::ptr::addr_eq(c as *const _, u as *const _)));
                                }

                                i += 1;
                                if i % cols == 0 {
                                    t.row();
                                }
                            }
                        }
                    }
                }));
            });
        }
        {
            let dlg = Rc::downgrade(&dialog);
            dialog.buttons.button_image("@back", Icon::left(), Rc::new(move || {
                if let Some(d) = dlg.upgrade() {
                    d.hide();
                }
            })).size_wh(210.0, 64.0);
        }
        dialog.show();
    }

    fn play_selected(self: &Rc<Self>) {
        let Some(sector) = self.selected.borrow().clone() else { return };
        let mode = self.mode.get();

        if sector.is_being_played() {
            // already at this sector
            self.hide();
            return;
        }

        if sector.preset.get().is_some_and(|p| p.require_unlock.get() && UnlockableExt::locked(p) && p.tech_node.get().is_some()) && !sector.has_base() {
            return;
        }

        let mut should_hide = true;

        // save before launch.
        let control = Vars::control();
        if control.saves.get_current().is_some() && Vars::state().is_game() && mode != Mode::select {
            if let Err(e) = arc_core::rt::throwable::try_catch(|| control.saves.get_current().unwrap().save()) {
                arc_core::util::log::Log::err("@", &[&e.stack_trace_string()]);
                Vars::ui().show_exception(&format!("[accent]{}", Core::bundle().get("savefail")), e);
            }
        }

        if mode == Mode::look && !sector.has_base() {
            should_hide = false;
            let from = self.find_launcher(&sector);

            match from {
                None => {
                    // clear loadout information, so only the basic loadout gets used
                    Vars::universe().clear_loadout_info();
                    // free launch.
                    control.play_sector_only(sector.clone());
                }
                Some(from) => {
                    let block: &'static dyn crate::world::block::BlockT = if sector.allow_launch_schematics() {
                        from.info.borrow().best_core_type.unwrap_or_else(|| from.planet.default_core.get().expect("defaultCore"))
                    } else {
                        from.planet.default_core.get().expect("defaultCore")
                    };
                    let core = block.as_any().downcast_ref::<CoreBlock>().expect("CoreBlock");
                    let core: &'static CoreBlock = unsafe { &*(core as *const CoreBlock) };

                    let (dw, from2, sector2) = (Rc::downgrade(self), from.clone(), sector.clone());
                    self.loadouts.show(
                        core,
                        from.clone(),
                        sector.clone(),
                        Rc::new(move || {
                            let Some(d) = dw.upgrade() else { return };
                            let loadout = Vars::universe().get_last_loadout();
                            let _schem_core = loadout.find_core();
                            from2.remove_items(&loadout.requirements());
                            from2.remove_items(&Vars::universe().get_launch_resources());

                            Events::fire(&SectorLaunchLoadoutEvent { sector: sector2.clone(), from: from2.clone(), loadout: loadout.clone() });

                            let core = Vars::player().team().core();
                            let core = core.filter(|_| !Core::settings().get_bool("skipcoreanimation"));
                            if core.is_none() {
                                // just... go there
                                Vars::control().play_sector(Some(from2.clone()), sector2.clone());
                                // hide only after load screen is shown
                                let dw2 = Rc::downgrade(&d);
                                Time::run_task(8.0, move || {
                                    if let Some(d) = dw2.upgrade() {
                                        d.hide();
                                    }
                                });
                            } else if let Some(core) = core {
                                // hide immediately so launch sector is visible
                                d.hide();

                                // allow planet dialog to finish hiding before actually launching
                                let (from3, sector3) = (from2.clone(), sector2.clone());
                                Time::run_task(5.0, move || {
                                    let (core, from4, sector4) = (core.clone(), from3.clone(), sector3.clone());
                                    let do_launch: Rc<dyn Fn()> = Rc::new(move || {
                                        use crate::world::blocks::launch_animator::LaunchAnimator;
                                        let launch = crate::world::blocks::storage::core_block::CoreLaunch::new(core.clone());
                                        let dur = launch.launch_duration();
                                        Vars::renderer().show_launch(launch);
                                        // run with less delay, as the loading animation is delayed by several frames
                                        let (from5, sector5) = (from4.clone(), sector4.clone());
                                        Time::run_task(dur - 8.0, move || Vars::control().play_sector(Some(from5.clone()), sector5.clone()));
                                    });

                                    // load launchFrom sector right before launching so animation is correct
                                    if !from3.is_being_played() {
                                        // run *after* the loading animation is done
                                        let dl = do_launch.clone();
                                        Time::run_task(9.0, move || dl());
                                        Vars::control().play_sector_only(from3.clone());
                                    } else {
                                        do_launch();
                                    }
                                });
                            }
                        }),
                    );
                }
            }
        } else if mode == Mode::select || mode == Mode::planetLaunch {
            let l = self.listener.borrow().clone();
            l(sector.clone());
        } else {
            // sector should have base here
            control.play_sector_only(sector.clone());
        }

        if should_hide {
            self.hide();
        }
    }
}

impl std::ops::Deref for PlanetDialog {
    type Target = BaseDialog;

    fn deref(&self) -> &BaseDialog {
        &self.base
    }
}

arc_core::impl_element!(PlanetDialog, base, PlanetDialog::VT);

/// `Dialog.resized(true, run)`: runs now and on every resize of the (full screen) dialog.
fn dialog_resized(dialog: &std::rc::Weak<arc_core::scene::ui::dialog::Dialog>, run: Rc<dyn Fn()>) {
    if let Some(d) = dialog.upgrade() {
        d.resized_invoke(true, run);
    }
}
