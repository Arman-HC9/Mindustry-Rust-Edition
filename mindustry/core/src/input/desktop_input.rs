// port of: Mindustry-160.8/core/src/mindustry/input/DesktopInput.java


//! Port notes: `DesktopInput extends InputHandler`: the state of the subclass is [`DesktopInput`] kept in `InputHandler.sub`, the overridden
//! methods are the entries of [`DesktopInput::VT`]; `tap`/`touchDown` (the `GestureListener` overrides) are in [`DesktopGestures`].

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics_class::{CursorValue, SystemCursor};
use arc_core::input::gesture_detector::{GestureDetector, GestureListener};
use arc_core::input::key_code::KeyCode;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;

use crate::entities::units::build_plan::BuildPlan;
use crate::game::event_type::LineConfirmEvent;
use crate::gen_::{Buildingc, Call, Playerc, Posc, Unitc};
use crate::graphics::pal::Pal;
use crate::input::binding::Binding;
use crate::input::input_handler::{InputHandler, InputHandlerVt};
use crate::input::place_mode::PlaceMode;
use crate::vars::Vars;
use crate::world::tile::Tile;

/// The state of `DesktopInput` (the fields of the subclass).
pub struct DesktopInput {
    pub movement: RefCell<Vec2>,
    /// Current cursor type.
    pub cursor_type: RefCell<CursorValue>,
    /// Position where the player started dragging a line.
    pub select_x: Cell<i32>,
    pub select_y: Cell<i32>,
    pub schem_x: Cell<i32>,
    pub schem_y: Cell<i32>,
    /// Last known line positions.
    pub last_line_x: Cell<i32>,
    pub last_line_y: Cell<i32>,
    pub schematic_x: Cell<i32>,
    pub schematic_y: Cell<i32>,
    /// Whether selecting mode is active.
    pub mode: Cell<PlaceMode>,
    /// Animation scale for line.
    pub select_scale: Cell<f32>,
    /// Selected build plan for movement.
    pub splan: RefCell<Option<Rc<BuildPlan>>>,
    /// Whether player is currently deleting removal plans.
    pub deleting: Cell<bool>,
    pub should_shoot: Cell<bool>,
    pub panning: Cell<bool>,
    pub moved_plan: Cell<bool>,
    /// Mouse pan speed.
    pub pan_scale: Cell<f32>,
    pub pan_speed: Cell<f32>,
    pub pan_boost_speed: Cell<f32>,
    /// Delta time between consecutive clicks.
    pub select_millis: Cell<i64>,
    /// Previously selected tile.
    pub prev_selected: RefCell<Option<Rc<Tile>>>,
    /// Most recently selected control group by index
    pub last_ctrl_group: Cell<i32>,
    /// Time of most recent control group selection
    pub last_ctrl_group_select_millis: Cell<i64>,
    /// Time of most recent payload pickup/drop key press
    pub last_payload_key_tap_millis: Cell<i64>,
    /// Time of most recent payload pickup/drop key hold
    pub last_payload_key_hold_millis: Cell<i64>,
    build_plan_mouse_offset_x: Cell<f32>,
    build_plan_mouse_offset_y: Cell<f32>,
    changed_cursor: Cell<bool>,
    _pressed_command_rect: Cell<bool>,
}

/// The `GestureListener` part of `DesktopInput` (`tap`, `touchDown`).
pub struct DesktopGestures {
    input: std::rc::Weak<InputHandler>,
}

impl GestureListener for DesktopGestures {
    fn tap(&mut self, x: f32, y: f32, count: i32, button: KeyCode) -> bool {
        let Some(input) = self.input.upgrade() else { return false };
        let d = DesktopInput::of(&input);
        if Core::scene().has_mouse() || !input.command_mode.get() {
            return false;
        }

        input.tapped_one.set(true);

        // click: select a single unit
        if button == KeyCode::mouseLeft {
            if count >= 2 {
                input.select_typed_units();
            } else {
                input.tap_command_unit();
            }
        }
        let _ = (d, x, y);

        // `super.tap(...)`: the base class does not handle gestures
        false
    }

    fn touch_down(&mut self, x: f32, y: f32, _pointer: i32, button: KeyCode) -> bool {
        let Some(input) = self.input.upgrade() else { return false };
        if Core::scene().has_mouse() || !input.command_mode.get() {
            return false;
        }

        if button == KeyCode::mouseRight {
            input.command_tap(x, y);
        }

        if Binding::command_queue().value.get().key == Some(button) {
            input.command_tap_queue(x, y, true);
        }

        false
    }
}

impl DesktopInput {
    pub const VT: InputHandlerVt = InputHandlerVt {
        update: Self::update,
        update_state: Self::update_state,
        reset: Self::reset,
        multi_unit_select: |_| false,
        is_breaking: |i| Self::of_ref(i).mode.get() == PlaceMode::breaking,
        on_configurable: |_| false,
        schem_origin_x: |s| s.raw_tile_x(),
        schem_origin_y: |s| s.raw_tile_y(),
        get_mouse_x: |_| Core::input().mouse_x() as f32,
        get_mouse_y: |_| Core::input().mouse_y() as f32,
        draw_bottom: Self::draw_bottom,
        draw_top: Self::draw_top,
        draw_over_select: |_| {},
        use_schematic: Self::use_schematic,
        selected_block: |i| i.is_placing() && Self::of_ref(i).mode.get() != PlaceMode::breaking,
        pan_camera: Self::pan_camera,
        build_ui: Self::build_ui,
        build_placement_ui: Self::build_placement_ui,
        is_placing: InputHandler::is_placing_base,
        is_rebuild_selecting: InputHandler::is_rebuild_selecting_base,
        get_synced_plans: InputHandler::get_synced_plans_base,
        draw_plan: InputHandler::draw_plan_base,
    };

    /// `new DesktopInput()` (installed as the input handler: the processors are added by [`DesktopInput::add`])
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> Rc<InputHandler> {
        let input = InputHandler::new();
        input.vt.set(&Self::VT);
        *input.sub.borrow_mut() = Some(Rc::new(DesktopInput {
            movement: RefCell::new(Vec2::new(0.0, 0.0)),
            cursor_type: RefCell::new(CursorValue::System(SystemCursor::arrow)),
            select_x: Cell::new(-1),
            select_y: Cell::new(-1),
            schem_x: Cell::new(-1),
            schem_y: Cell::new(-1),
            last_line_x: Cell::new(0),
            last_line_y: Cell::new(0),
            schematic_x: Cell::new(0),
            schematic_y: Cell::new(0),
            mode: Cell::new(PlaceMode::none),
            select_scale: Cell::new(0.0),
            splan: RefCell::new(None),
            deleting: Cell::new(false),
            should_shoot: Cell::new(false),
            panning: Cell::new(false),
            moved_plan: Cell::new(false),
            pan_scale: Cell::new(0.005),
            pan_speed: Cell::new(4.5),
            pan_boost_speed: Cell::new(15.0),
            select_millis: Cell::new(0),
            prev_selected: RefCell::new(None),
            last_ctrl_group: Cell::new(0),
            last_ctrl_group_select_millis: Cell::new(0),
            last_payload_key_tap_millis: Cell::new(0),
            last_payload_key_hold_millis: Cell::new(0),
            build_plan_mouse_offset_x: Cell::new(0.0),
            build_plan_mouse_offset_y: Cell::new(0.0),
            changed_cursor: Cell::new(false),
            _pressed_command_rect: Cell::new(false),
        }));
        InputHandler::install(Rc::new(input))
    }

    /// The `DesktopInput` state of an input handler.
    pub fn of(input: &InputHandler) -> Rc<DesktopInput> {
        input.sub.borrow().clone().and_then(|s| s.downcast::<DesktopInput>().ok()).expect("ClassCastException: not a DesktopInput")
    }

    fn of_ref(input: &InputHandler) -> Rc<DesktopInput> {
        Self::of(input)
    }

    /// `InputHandler.add()`: the gesture detector, the processor and the UI.
    pub fn add(input: &Rc<InputHandler>) {
        let gestures: Rc<RefCell<dyn GestureListener>> = Rc::new(RefCell::new(DesktopGestures { input: Rc::downgrade(input) }));
        let detector = Rc::new(RefCell::new(GestureDetector::new_square(20.0, 0.5, 0.3, 0.15, gestures)));
        *input.detector.borrow_mut() = Some(detector.clone());
        Core::input().add_processor(detector);
        InputHandler::add_base(input);
    }

    fn show_hint(input: &InputHandler) -> bool {
        let player = Vars::player();
        Vars::ui().hudfrag.borrow().as_ref().is_some_and(|h| h.shown())
            && Core::settings().get_bool("hints")
            && input.select_plans.borrow().is_empty()
            && !player.dead()
            && (!input.is_building.get() && !Core::settings().get_bool("buildautopause") || player.unit().is_some_and(|u| u.is_building()) || !player.dead() && player.unit().is_some_and(|u| !u.spawned_by_core()))
    }

    /// `reset()`
    fn reset(this: &Rc<InputHandler>) {
        InputHandler::reset_base(this);
        let d = Self::of(this);
        d.should_shoot.set(false);
        d.deleting.set(false);
    }

    /// `buildUI(Group group)`
    fn build_ui(this: &Rc<InputHandler>, group: &dyn arc_core::scene::element::Element) {
        use arc_core::scene::element::{Element, ElementExt};
        use arc_core::scene::ui::layout::table::Table;
        // building and respawn hints
        let iw = Rc::downgrade(this);
        Table::fill_group_table(group, None, move |t| {
            let mut c = t.base().color.get();
            c.a = 0.0;
            t.base().color.set(c);
            let (tw, iw2) = (Rc::downgrade(t), iw.clone());
            t.visible_by(Rc::new(move || {
                let (Some(t), Some(i)) = (tw.upgrade(), iw2.upgrade()) else { return false };
                let mut c = t.base().color.get();
                c.a = Mathf::lerp_delta(c.a, Mathf::num(Self::show_hint(&i)) as f32, 0.15);
                t.base().color.set(c);
                c.a > 0.001
            }));
            t.bottom();
            let iw3 = iw.clone();
            t.table_background_cons(Some(crate::ui::styles::Styles::black6()), move |b| {
                b.defaults().left();
                let iw4 = iw3.clone();
                // (the text stays while the table fades out)
                let last = RefCell::new(String::new());
                b.label(Rc::new(move || {
                    let Some(i) = iw4.upgrade() else { return String::new() };
                    if !Self::show_hint(&i) {
                        return last.borrow().clone();
                    }
                    let player = Vars::player();
                    let key = |k: &Rc<arc_core::input::key_bind::KeyBind>| k.value.get().key.map(|code| code.get_name()).unwrap_or_default();
                    let fmt = |name: &str, k: String| Core::bundle().format(name, &[arc_core::rt::message_format::FmtArg::Str(k)]);
                    let mut s = String::new();
                    let building = player.unit().is_some_and(|u| u.is_building());
                    if !i.is_building.get() && !Core::settings().get_bool("buildautopause") && !building {
                        s.push_str(&fmt("enablebuilding", key(&Binding::pause_building())));
                    } else if building {
                        s.push_str(&fmt(if i.is_building.get() { "pausebuilding" } else { "resumebuilding" }, key(&Binding::pause_building())));
                        s.push('\n');
                        s.push_str(&fmt("cancelbuilding", key(&Binding::clear_building())));
                        s.push('\n');
                        s.push_str(&fmt("selectschematic", key(&Binding::schematic_select())));
                    }
                    if !player.dead() && player.unit().is_some_and(|u| !u.spawned_by_core()) {
                        if !s.is_empty() {
                            s.push('\n');
                        }
                        s.push_str(&fmt("respawn", key(&Binding::respawn())));
                    }
                    last.borrow_mut().clone_from(&s);
                    s
                }))
                .style_label(&crate::ui::styles::Styles::outline_label());
            })
            .margin(10.0);
        });

        // schematic controls
        let iw = Rc::downgrade(this);
        Table::fill_group_table(group, None, move |t| {
            let iw2 = iw.clone();
            t.visible_by(Rc::new(move || {
                iw2.upgrade().is_some_and(|i| Vars::ui().hudfrag.borrow().as_ref().is_some_and(|h| h.shown()) && i.last_schematic.borrow().is_some() && !i.select_plans.borrow().is_empty())
            }));
            t.bottom();
            let iw3 = iw.clone();
            t.table_background_cons(Some(crate::ui::styles::Styles::black6()), move |b| {
                b.defaults().left();
                let key = |k: &Rc<arc_core::input::key_bind::KeyBind>| k.value.get().key.map(|code| code.get_name()).unwrap_or_default();
                b.label(Rc::new(move || {
                    Core::bundle().format("schematic.flip", &[arc_core::rt::message_format::FmtArg::Str(key(&Binding::schematic_flip_x())), arc_core::rt::message_format::FmtArg::Str(key(&Binding::schematic_flip_y()))])
                }))
                .style_label(&crate::ui::styles::Styles::outline_label())
                .visible_by(Rc::new(|| Core::settings().get_bool("hints")));
                b.row();
                let iw4 = iw3.clone();
                b.table_cons(move |a| {
                    let (iw5, iw6) = (iw4.clone(), iw4.clone());
                    a.button_image("@schematic.add", crate::gen_::Icon::save(), Rc::new(move || {
                        if let Some(i) = iw5.upgrade() {
                            i.show_schematic_save();
                        }
                    }))
                    .colspan(2)
                    .size_wh(250.0, 50.0)
                    .disabled_by(move |_| iw6.upgrade().is_none_or(|i| i.last_schematic.borrow().as_ref().is_none_or(|s| s.file.is_some())));
                });
            })
            .margin(6.0);
        });
    }

    /// `buildPlacementUI(Table table)`
    fn build_placement_ui(_this: &Rc<InputHandler>, table: &arc_core::scene::ui::layout::table::Table) {
        table.left().margin(0.0).defaults().size(48.0).left();

        table
            .button_icon_style(
                crate::gen_::Icon::paste(),
                crate::ui::styles::Styles::clear_nonei(),
                Rc::new(|| Vars::ui().schematics.borrow().as_ref().unwrap().show()),
            )
            .tooltip("@schematics");
        table
            .button_icon_style(
                crate::gen_::Icon::book(),
                crate::ui::styles::Styles::clear_nonei(),
                Rc::new(|| {
                    if let Some(d) = Vars::ui().database.borrow().as_ref() {
                        d.show();
                    }
                }),
            )
            .tooltip("@database");

        table
            .button_icon_style(
                crate::gen_::Icon::tree(),
                crate::ui::styles::Styles::clear_nonei(),
                Rc::new(|| {
                    if let Some(d) = Vars::ui().research.borrow().as_ref() {
                        d.show();
                    }
                }),
            )
            .visible_by(Rc::new(|| Vars::state().is_campaign()))
            .tooltip("@research");

        table
            .button_icon_style(
                crate::gen_::Icon::map(),
                crate::ui::styles::Styles::clear_nonei(),
                Rc::new(|| {
                    let d = Vars::ui().planet.borrow().clone();
                    if let Some(d) = d {
                        d.show();
                    }
                }),
            )
            .visible_by(Rc::new(|| Vars::state().is_campaign()))
            .tooltip("@planetmap");
    }

    /// `drawTop()`
    fn draw_top(this: &InputHandler) {
        let d = Self::of(this);
        if *d.cursor_type.borrow() != CursorValue::System(SystemCursor::arrow) && Core::scene().has_mouse() {
            *d.cursor_type.borrow_mut() = CursorValue::System(SystemCursor::arrow);
            Core::graphics().cursor(CursorValue::System(SystemCursor::arrow));
        }

        Lines::stroke(1.0);
        let cursor_x = this.tile_x(Core::input().mouse_x() as f32);
        let cursor_y = this.tile_y(Core::input().mouse_y() as f32);

        // draw break selection
        if d.mode.get() == PlaceMode::breaking {
            let schem = Core::input().key_down_bind(&Binding::schematic_select()) && d.schem_x.get() != -1 && d.schem_y.get() != -1;
            this.draw_break_selection_length(d.select_x.get(), d.select_y.get(), cursor_x, cursor_y, if !schem { InputHandler::maxLength } else { Vars::max_schematic_size() });
        }

        if !Core::scene().has_keyboard() && d.mode.get() != PlaceMode::breaking {
            if Core::input().key_down_bind(&Binding::schematic_select()) && d.schem_x.get() != -1 && d.schem_y.get() != -1 {
                this.draw_selection(d.schem_x.get(), d.schem_y.get(), cursor_x, cursor_y, Vars::max_schematic_size());
            } else if Core::input().key_down_bind(&Binding::rebuild_select()) {
                this.draw_rebuild_selection(d.schem_x.get(), d.schem_y.get(), cursor_x, cursor_y);
            }
        }

        Draw::reset();
    }

    /// `drawBottom()`
    fn draw_bottom(this: &InputHandler) {
        let d = Self::of(this);
        let cursor_x = this.tile_x(Core::input().mouse_x() as f32);
        let cursor_y = this.tile_y(Core::input().mouse_y() as f32);

        // draw plan being moved
        let splan = d.splan.borrow().clone();
        if let Some(splan) = splan {
            let block = splan.block.get().expect("block");
            let valid = this.valid_place_ignore(splan.x.get(), splan.y.get(), block, splan.rotation.get(), Some(&splan));
            if block.rotate.get() && block.draw_arrow.get() {
                this.draw_arrow(block, splan.x.get(), splan.y.get(), splan.rotation.get(), valid);
            }

            block.draw_plan(&splan, &*this.all_plans, valid);

            let overlaps = this.get_plan(splan.x.get(), splan.y.get(), block.size.get(), Some(&splan)).is_some();
            this.draw_selected(splan.x.get(), splan.y.get(), block, if overlaps { Pal::remove } else { Pal::accent });
        }

        // draw hover plans
        if d.mode.get() == PlaceMode::none && !this.is_placing() {
            if let Some(plan) = this.get_plan_at(cursor_x, cursor_y) {
                let block = if plan.breaking.get() { Vars::world().tile(plan.x.get(), plan.y.get()).map(|t| t.block()) } else { plan.block.get() };
                if let Some(b) = block {
                    this.draw_selected(plan.x.get(), plan.y.get(), b, Pal::accent);
                }
            }
        }

        let items: Vec<Rc<BuildPlan>> = this.select_plans.borrow().clone();

        // draw schematic plans
        for plan in &items {
            plan.anim_scale.set(1.0);
            this.draw_plan(plan);
        }

        // draw schematic plans - over version, cached results
        for plan in &items {
            // use cached value from previous invocation
            this.draw_over_plan_valid(plan, plan.cached_valid.get());
        }

        if Vars::player().is_builder() {
            // draw things that may be placed soon
            let block = InputHandler::block();
            if let (PlaceMode::placing, Some(block)) = (d.mode.get(), block) {
                let line_plans: Vec<Rc<BuildPlan>> = this.line_plans.borrow().clone();
                for (i, plan) in line_plans.iter().enumerate() {
                    if i == line_plans.len() - 1 && plan.block.get().is_some_and(|b| b.rotate.get() && b.draw_arrow.get()) {
                        this.draw_arrow_default(block, plan.x.get(), plan.y.get(), plan.rotation.get());
                    }
                    this.draw_plan(plan);
                }
                for plan in &line_plans {
                    this.draw_over_plan(plan);
                }
            } else if this.is_placing() {
                let block = block.expect("block");
                let rot = block.plan_rotation(this.rotation.get());
                if block.rotate.get() && block.draw_arrow.get() {
                    this.draw_arrow_default(block, cursor_x, cursor_y, rot);
                }
                Draw::color();
                let valid = this.valid_place(cursor_x, cursor_y, block, rot);
                this.draw_plan_at(cursor_x, cursor_y, block, rot);
                block.draw_place(cursor_x, cursor_y, rot, valid);

                if block.save_config.get() {
                    Draw::mixcol_a(&if !valid { Pal::breakInvalid } else { Color::white }, (if !valid { 0.4 } else { 0.24 }) + Mathf::absin(Time::get().global_time, 6.0, 0.28));
                    this.bplan.set(cursor_x, cursor_y, rot, Some(block));
                    *this.bplan.config.borrow_mut() = block.last_config.borrow().clone();
                    block.draw_plan_config(&this.bplan, &*this.all_plans);
                    *this.bplan.config.borrow_mut() = None;
                    Draw::reset();
                }

                this.draw_overlap_check(block, cursor_x, cursor_y, valid);
            }
        }

        Draw::reset();
    }

    /// `update()`
    fn update(this: &Rc<InputHandler>) {
        InputHandler::update_base(this);
        let d = Self::of(this);
        let input = Core::input();
        let scene = Core::scene();
        let state = Vars::state();
        let player = Vars::player();
        let settings = Core::settings();

        if Vars::net().active() && input.key_tap_bind(&Binding::player_list()) {
            let ui = Vars::ui();
            use arc_core::scene::element::ElementExt as _;
            let focus = scene.get_keyboard_focus();
            let ok = match focus {
                None => true,
                Some(f) => {
                    ui.listfrag.borrow().as_ref().is_some_and(|l| f.is_descendant_of(&**l.content()))
                        || ui.minimapfrag.borrow().as_ref().and_then(|m| m.elem()).is_some_and(|e| f.is_descendant_of(&*e))
                }
            };
            if ok {
                ui.listfrag.borrow().as_ref().unwrap().toggle();
            }
        }

        let locked = this.locked();
        let mut pan_cam = false;
        let cam_speed = (if !input.key_down_bind(&Binding::boost()) { d.pan_speed.get() } else { d.pan_boost_speed.get() }) * Time::get().delta;
        let mut detached = settings.get_bool_or("detach-camera", false);

        if !scene.has_field() && !scene.has_dialog() {
            if input.key_tap_bind(&Binding::debug_hitboxes()) {
                settings.toggle("drawhitboxes");
            }

            if input.key_tap_bind(&Binding::teleport_cursor()) && (state.rules.editor || state.rules.infinite_resources) && !Vars::net().client() {
                if player.dead() {
                    let w = input.mouse_world();
                    Core::camera().position.set_xy(w.x, w.y);
                } else if let Some(u) = player.unit() {
                    let w = input.mouse_world();
                    u.set_x(w.x);
                    u.set_y(w.y);
                }
            }

            if input.key_tap_bind(&Binding::detach_camera()) {
                detached = !detached;
                settings.put("detach-camera", detached);
                if !detached {
                    d.panning.set(false);
                }
                *this.spectating.borrow_mut() = None;
            }

            if input.key_down_bind(&Binding::pan()) {
                pan_cam = true;
                d.panning.set(true);
                *this.spectating.borrow_mut() = None;
            }

            if input.axis_bind(&Binding::move_x()).abs() > 0.0 || input.axis_bind(&Binding::move_y()).abs() > 0.0 || input.key_down_bind(&Binding::mouse_move()) {
                d.panning.set(false);
                *this.spectating.borrow_mut() = None;
            }
        }

        d.panning.set(d.panning.get() | detached);

        if !locked {
            if (player.dead() || state.is_paused() || detached) && !Vars::ui().chatfrag.borrow().as_ref().is_some_and(|c| c.shown()) && !scene.has_field() && !scene.has_dialog() {
                if input.key_down_bind(&Binding::mouse_move()) {
                    pan_cam = true;
                }

                let mut v = Vec2::new(input.axis_bind(&Binding::move_x()), input.axis_bind(&Binding::move_y()));
                v.nor().scl(cam_speed);
                let p = Core::camera().position;
                Core::camera().position.set_xy(p.x + v.x, p.y + v.y);
            } else if (!player.dead() || this.spectating.borrow().is_some()) && !d.panning.get() {
                // TODO do not pan
                let core_pan_team = if state.won { state.rules.wave_team } else { player.team() };
                let core_target: Option<Rc<dyn Buildingc>> = if state.game_over && !state.rules.pvp { core_pan_team.data().last_core.borrow().clone() } else { None };
                let (tx, ty) = match (&core_target, &*this.spectating.borrow()) {
                    (Some(c), _) => (c.x(), c.y()),
                    (None, Some(s)) => (s.x(), s.y()),
                    (None, None) => (player.x(), player.y()),
                };

                let alpha = if settings.get_bool("smoothcamera") { 0.08 } else { 1.0 };
                Core::camera().position.lerp_delta_xy(tx, ty, alpha);
            }

            if pan_cam {
                let p = Core::camera().position;
                let x = p.x + Mathf::clamp((input.mouse_x() as f32 - Core::graphics().get_width() as f32 / 2.0) * d.pan_scale.get(), -1.0, 1.0) * cam_speed;
                let y = p.y + Mathf::clamp((input.mouse_y() as f32 - Core::graphics().get_height() as f32 / 2.0) * d.pan_scale.get(), -1.0, 1.0) * cam_speed;
                Core::camera().position.set_xy(x, y);
            }
        }

        d.should_shoot.set(!scene.has_mouse() && !locked && !state.is_editor());

        if !locked
            && InputHandler::block().is_none()
            && !scene.has_field()
            && !scene.has_dialog()
            // disable command mode when player unit can boost and command mode binding is the same
            && !(!player.dead() && player.unit().is_some_and(|u| u.type_().can_boost.get()) && Binding::command_mode().value.get().key == Binding::boost().value.get().key)
        {
            if settings.get_bool("commandmodehold") {
                this.command_mode.set(input.key_down_bind(&Binding::command_mode()));
            } else if input.key_tap_bind(&Binding::command_mode()) {
                this.command_mode.set(!this.command_mode.get());
            }
        } else {
            this.command_mode.set(false);
        }

        // validate commanding units
        {
            let team = player.team();
            this.selected_units.borrow_mut().retain(|u| u.allow_command() && u.is_valid() && std::ptr::eq(u.team(), team));
        }

        if this.command_mode.get() && !scene.has_field() && !scene.has_dialog() {
            Self::command_mode_input(this, &d);
        }

        if !scene.has_mouse() && !locked && state.rules.possession_allowed && input.key_down_bind(&Binding::control()) && input.key_tap_bind(&Binding::select()) {
            let on = this.selected_unit();
            let build = this.selected_control_build();
            if let Some(on) = on {
                Call::unit_control(Some(player.clone()), Some(on));
                d.should_shoot.set(false);
                this.recent_respawn_timer.set(1.0);
            } else if let Some(build) = build {
                Call::building_control_select(Some(player.clone()), Some(build));
                this.recent_respawn_timer.set(1.0);
            }
        }

        if !player.dead() && !state.is_paused() && !scene.has_field() && !locked {
            if let Some(u) = player.unit() {
                Self::update_movement(this, &d, &u);
            }

            if input.key_tap_bind(&Binding::respawn()) {
                this.controlled_type.set(None);
                this.recent_respawn_timer.set(1.0);
                this.dropping_item.set(false);
                Call::unit_clear(Some(player.clone()));
            }
        }

        if state.is_game() && !scene.has_dialog() && !scene.has_field() {
            if input.key_tap_bind(&Binding::minimap()) {
                if let Some(m) = Vars::ui().minimapfrag.borrow().as_ref() {
                    m.toggle();
                }
            }
            if input.key_tap_bind(&Binding::planet_map()) && state.is_campaign() {
                let d = Vars::ui().planet.borrow().clone();
                if let Some(d) = d {
                    d.toggle();
                }
            }
            if input.key_tap_bind(&Binding::research()) && state.is_campaign() {
                let d = Vars::ui().research.borrow().clone();
                if let Some(d) = d {
                    d.dialog.toggle();
                }
            }

            if input.key_tap_bind(&Binding::schematic_menu()) {
                let d = Vars::ui().schematics.borrow().clone();
                if let Some(d) = d {
                    d.toggle();
                }
            }

            if input.key_tap_bind(&Binding::toggle_block_status()) {
                settings.put("blockstatus", !settings.get_bool("blockstatus"));
            }

            if input.key_tap_bind(&Binding::toggle_power_lines()) {
                if settings.get_int("lasersopacity") == 0 {
                    settings.put("lasersopacity", settings.get_int_or("preferredlaseropacity", 100));
                } else {
                    settings.put("preferredlaseropacity", settings.get_int("lasersopacity"));
                    settings.put("lasersopacity", 0);
                }
            }
        }

        if state.is_menu() || scene.has_dialog() {
            if !input.key_down_bind(&Binding::select()) {
                player.set_shooting(false);
            }
            if d.mode.get() == PlaceMode::breaking && !input.key_down_bind(&Binding::break_block()) {
                d.mode.set(PlaceMode::none);
            }
            if d.mode.get() == PlaceMode::placing && !input.key_down_bind(&Binding::select()) {
                d.mode.set(PlaceMode::none);
            }

            return;
        }

        // zoom camera
        let block = InputHandler::block();
        if (!scene.has_scroll() || input.key_down_bind(&Binding::diagonal_placement()))
            && !Vars::ui().chatfrag.borrow().as_ref().is_some_and(|c| c.shown())
            && !Vars::ui().console_shown()
            && input.axis_tap(&Binding::zoom()).abs() > 0.0
            && !input.key_down_bind(&Binding::rotate_placed())
            && (input.key_down_bind(&Binding::diagonal_placement())
                || Binding::zoom().value.get() != Binding::rotate().value.get()
                || ((!player.is_builder() || !this.is_placing() || !block.is_some_and(|b| b.rotate.get())) && this.select_plans.borrow().is_empty()))
        {
            Vars::renderer().scale_camera(input.axis_tap(&Binding::zoom()));
        }

        if input.key_tap_bind(&Binding::select()) && !scene.has_mouse() {
            let selected = Vars::world().tile_world(input.mouse_world_x(), input.mouse_world_y());
            if let Some(selected) = selected {
                Call::tile_tap(Some(player.clone()), Some(selected));
            }
        }

        if input.key_tap_bind(&Binding::ping()) && !scene.has_mouse() && !scene.has_keyboard() {
            if input.ctrl() {
                Vars::ui().show_text_input_len(
                    "",
                    "@ping.text",
                    Vars::maxPingTextLength,
                    "",
                    Rc::new(|result: String| {
                        let i = Core::input();
                        Call::ping_location(Some(Vars::player()), i.mouse_world_x(), i.mouse_world_y(), Some(crate::core::ui::UI::format_icons(&result)));
                    }),
                );
            } else {
                Call::ping_location(Some(player.clone()), input.mouse_world_x(), input.mouse_world_y(), None);
            }
        }

        if input.key_release_bind(&Binding::select()) && this.command_rect.get() {
            this.select_units_rect();
        }

        if player.dead() || locked {
            *d.cursor_type.borrow_mut() = CursorValue::System(SystemCursor::arrow);
            if !locked {
                Self::poll_input_no_player(this);
            }
        } else {
            Self::poll_input_player(this, &d);
        }

        if input.key_release_bind(&Binding::select()) {
            player.set_shooting(false);
        }

        if !scene.has_mouse() && !Vars::ui().minimapfrag.borrow().as_ref().is_some_and(|m| m.shown()) {
            let c = d.cursor_type.borrow().clone();
            Core::graphics().cursor(c.clone());
            d.changed_cursor.set(c != CursorValue::System(SystemCursor::arrow));
        } else {
            *d.cursor_type.borrow_mut() = CursorValue::System(SystemCursor::arrow);
            if d.changed_cursor.get() {
                Core::graphics().cursor(CursorValue::System(SystemCursor::arrow));
                d.changed_cursor.set(false);
            }
        }
    }

    /// The command mode (RTS) part of `update()`
    fn command_mode_input(this: &Rc<InputHandler>, d: &Rc<DesktopInput>) {
        let input = Core::input();
        let player = Vars::player();

        if input.key_tap_bind(&Binding::select_all_units()) {
            this.selected_units.borrow_mut().clear();
            this.command_buildings.borrow_mut().clear();
            if input.key_down_bind(&Binding::select_across_screen()) {
                let mut r = arc_core::math::geom::rect::Rect::new(0.0, 0.0, 0.0, 0.0);
                Core::camera().bounds(&mut r);
                let mut units = this.selected_command_units(r.x, r.y, r.width, r.height);
                arc_core::rt::java::remove_all_unordered(&mut units, |u| !u.type_().control_select_global.get());
                *this.selected_units.borrow_mut() = units;
            } else {
                for unit in player.team().data().units.borrow().clone() {
                    if unit.is_commandable() && unit.type_().control_select_global.get() {
                        this.selected_units.borrow_mut().push(unit);
                    }
                }
            }
        }

        if input.key_tap_bind(&Binding::select_all_unit_transport()) {
            this.selected_units.borrow_mut().clear();
            this.command_buildings.borrow_mut().clear();
            if input.key_down_bind(&Binding::select_across_screen()) {
                let mut r = arc_core::math::geom::rect::Rect::new(0.0, 0.0, 0.0, 0.0);
                Core::camera().bounds(&mut r);
                let units = this.selected_command_units_pred(r.x, r.y, r.width, r.height, &|u| u.as_payloadc().is_some());
                *this.selected_units.borrow_mut() = units;
            } else {
                for unit in player.team().data().units.borrow().clone() {
                    if unit.is_commandable() && unit.as_payloadc().is_some() {
                        this.selected_units.borrow_mut().push(unit);
                    }
                }
            }
        }

        if input.key_tap_bind(&Binding::select_all_unit_factories()) {
            this.selected_units.borrow_mut().clear();
            this.command_buildings.borrow_mut().clear();
            for build in player.team().data().buildings.borrow().clone() {
                if build.is_commandable() {
                    this.command_buildings.borrow_mut().push(build);
                }
            }
            if input.key_down_bind(&Binding::select_across_screen()) {
                let mut r = arc_core::math::geom::rect::Rect::new(0.0, 0.0, 0.0, 0.0);
                Core::camera().bounds(&mut r);
                arc_core::rt::java::remove_all_unordered(&mut this.command_buildings.borrow_mut(), |b| !r.overlaps_xywh(b.x() - (b.hit_size() / 2.0), b.y() - (b.hit_size() / 2.0), b.hit_size(), b.hit_size()));
            }
        }

        let bindings = InputHandler::control_group_bindings();
        for (i, binding) in bindings.iter().enumerate() {
            if input.key_tap_bind(binding) {
                // create control group if it doesn't exist yet
                if this.control_groups.borrow()[i].is_none() {
                    this.control_groups.borrow_mut()[i] = Some(arc_core::struct_::int_seq::IntSeq::new());
                }

                let creating = input.key_down_bind(&Binding::create_control_group());

                // clear existing if making a new control group
                // if any of the control group edit buttons are pressed take the current selection
                if creating {
                    let selected_ids: Vec<i32> = this.selected_units.borrow().iter().map(|u| u.id()).collect();
                    let mut groups = this.control_groups.borrow_mut();
                    groups[i].as_mut().unwrap().clear();

                    if Core::settings().get_bool_or("distinctcontrolgroups", true) {
                        for cg in groups.iter_mut().flatten() {
                            for id in &selected_ids {
                                cg.remove_value(*id);
                            }
                        }
                    }
                    for id in selected_ids {
                        groups[i].as_mut().unwrap().add(id);
                    }
                }

                // remove invalid units
                {
                    let mut groups = this.control_groups.borrow_mut();
                    let group = groups[i].as_mut().unwrap();
                    let mut j = 0;
                    while j < group.size {
                        let u = crate::gen_::Groups::unit().get_by_id(group.get(j));
                        if u.is_none() || !u.as_ref().unwrap().is_commandable() || !u.as_ref().unwrap().is_valid() {
                            group.remove_index(j);
                            continue;
                        }
                        j += 1;
                    }
                }

                // replace the selected units with the current control group
                let ids: Vec<i32> = {
                    let groups = this.control_groups.borrow();
                    let group = groups[i].as_ref().unwrap();
                    (0..group.size).map(|k| group.get(k)).collect()
                };
                if !ids.is_empty() && !creating {
                    this.selected_units.borrow_mut().clear();
                    this.command_buildings.borrow_mut().clear();

                    for id in ids {
                        if let Some(unit) = crate::gen_::Groups::unit().get_by_id(id) {
                            this.selected_units.borrow_mut().push(unit);
                        }
                    }

                    // double tap to center camera
                    if d.last_ctrl_group.get() == i as i32 && Time::time_since_millis(d.last_ctrl_group_select_millis.get()) < 400 {
                        let (mut total_x, mut total_y) = (0.0, 0.0);
                        let n = this.selected_units.borrow().len() as f32;
                        for unit in this.selected_units.borrow().iter() {
                            total_x += unit.x();
                            total_y += unit.y();
                        }
                        d.panning.set(true);
                        Core::camera().position.set_xy(total_x / n, total_y / n);
                    }
                    d.last_ctrl_group.set(i as i32);
                    d.last_ctrl_group_select_millis.set(Time::millis());
                }
            }
        }
    }

    /// `useSchematic(Schematic schem, boolean checkHidden)`
    fn use_schematic(this: &InputHandler, schem: &Rc<crate::game::schematic::Schematic>, check_hidden: bool) {
        let d = Self::of(this);
        InputHandler::set_block(None);
        d.schematic_x.set(this.tile_x(Core::input().mouse_x() as f32));
        d.schematic_y.set(this.tile_y(Core::input().mouse_y() as f32));

        this.select_plans.borrow_mut().clear();
        let plans = Vars::schematics().to_plans_check_hidden(schem, d.schematic_x.get(), d.schematic_y.get(), check_hidden);
        this.select_plans.borrow_mut().extend(plans);
        d.mode.set(PlaceMode::none);
    }

    /// `pollInputNoPlayer()`
    fn poll_input_no_player(this: &Rc<InputHandler>) {
        let input = Core::input();
        if input.key_tap_bind(&Binding::select()) && !Core::scene().has_mouse() {
            this.tapped_one.set(false);

            let selected = this.tile_at(input.mouse_x() as f32, input.mouse_y() as f32);

            if this.command_mode.get() {
                this.command_rect.set(true);
                this.command_rect_x.set(input.mouse_world_x());
                this.command_rect_y.set(input.mouse_world_y());
            } else if let Some(selected) = selected {
                this.tile_tapped(selected.build());
            }
        }
    }

    /// player input: for controlling the player unit (will crash if the unit is not present)
    /// `pollInputPlayer()`
    fn poll_input_player(this: &Rc<InputHandler>, d: &Rc<DesktopInput>) {
        let input = Core::input();
        let scene = Core::scene();
        let player = Vars::player();
        let settings = Core::settings();
        if scene.has_field() {
            return;
        }
        let Some(unit) = player.unit() else { return };

        let selected = this.tile_at(input.mouse_x() as f32, input.mouse_y() as f32);
        let cursor_x = this.tile_x(input.mouse_x() as f32);
        let cursor_y = this.tile_y(input.mouse_y() as f32);
        let ts = Vars::tilesize as f32;
        let raw_cursor_x = crate::core::world::World::to_tile(input.mouse_world().x);
        let raw_cursor_y = crate::core::world::World::to_tile(input.mouse_world().y);

        // automatically pause building if the current build queue is empty
        if settings.get_bool("buildautopause") && this.is_building.get() && !unit.is_building() {
            this.is_building.set(false);
            this.build_was_auto_paused.set(true);
        }

        if !this.select_plans.borrow().is_empty() {
            let shift_x = raw_cursor_x - d.schematic_x.get();
            let shift_y = raw_cursor_y - d.schematic_y.get();

            for s in this.select_plans.borrow().iter() {
                s.x.set(s.x.get() + shift_x);
                s.y.set(s.y.get() + shift_y);
            }

            d.schematic_x.set(d.schematic_x.get() + shift_x);
            d.schematic_y.set(d.schematic_y.get() + shift_y);
        }

        if input.key_tap_bind(&Binding::deselect()) && !Vars::ui().minimapfrag.borrow().as_ref().is_some_and(|m| m.shown()) && !this.is_placing() && unit.plans().is_empty() && !this.command_mode.get() {
            unit.set_mine_tile(None);
        }

        if input.key_tap_bind(&Binding::clear_building()) && !player.dead() {
            unit.clear_building();
        }

        if (input.key_tap_bind(&Binding::schematic_select()) || input.key_tap_bind(&Binding::rebuild_select())) && !scene.has_keyboard() && d.mode.get() != PlaceMode::breaking {
            d.schem_x.set(raw_cursor_x);
            d.schem_y.set(raw_cursor_y);
        }

        if input.key_tap_bind(&Binding::clear_building()) || this.is_placing() {
            *this.last_schematic.borrow_mut() = None;
            this.select_plans.borrow_mut().clear();
        }

        if !scene.has_keyboard() && d.select_x.get() == -1 && d.select_y.get() == -1 && d.schem_x.get() != -1 && d.schem_y.get() != -1 {
            if input.key_release_bind(&Binding::schematic_select()) {
                let sch = Rc::new(Vars::schematics().create(d.schem_x.get(), d.schem_y.get(), raw_cursor_x, raw_cursor_y));
                *this.last_schematic.borrow_mut() = Some(sch.clone());
                (this.vt.get().use_schematic)(this, &sch, true);
                if this.select_plans.borrow().is_empty() {
                    *this.last_schematic.borrow_mut() = None;
                }
                if !input.key_down_bind(&Binding::rebuild_select()) {
                    d.schem_x.set(-1);
                    d.schem_y.set(-1);
                }
            } else if input.key_release_bind(&Binding::rebuild_select()) {
                this.rebuild_area(d.schem_x.get(), d.schem_y.get(), raw_cursor_x, raw_cursor_y);
                if !input.key_down_bind(&Binding::schematic_select()) {
                    d.schem_x.set(-1);
                    d.schem_y.set(-1);
                }
            }
        }

        if !this.select_plans.borrow().is_empty() {
            let plans: Vec<Rc<BuildPlan>> = this.select_plans.borrow().clone();
            if input.key_tap_bind(&Binding::schematic_flip_x()) {
                this.flip_plans(&plans, true);
            }

            if input.key_tap_bind(&Binding::schematic_flip_y()) {
                this.flip_plans(&plans, false);
            }
        }

        let splan = d.splan.borrow().clone();
        if let Some(splan) = &splan {
            let x = Mathf::round((input.mouse_world().x + d.build_plan_mouse_offset_x.get()) / ts);
            let y = Mathf::round((input.mouse_world().y + d.build_plan_mouse_offset_y.get()) / ts);
            if splan.x.get() != x || splan.y.get() != y {
                splan.x.set(x);
                splan.y.set(y);
                d.moved_plan.set(true);
            }
        }

        if InputHandler::block().is_none() || d.mode.get() != PlaceMode::placing {
            this.line_plans.borrow_mut().clear();
        }

        if input.key_tap_bind(&Binding::pause_building()) {
            this.is_building.set(!this.is_building.get());
            this.build_was_auto_paused.set(false);

            if this.is_building.get() {
                player.set_shooting(false);
            }
        }

        if this.is_placing()
            && d.mode.get() == PlaceMode::placing
            && (cursor_x != d.last_line_x.get() || cursor_y != d.last_line_y.get() || input.key_tap_bind(&Binding::diagonal_placement()) || input.key_release_bind(&Binding::diagonal_placement()))
        {
            this.update_line(d.select_x.get(), d.select_y.get());
            d.last_line_x.set(cursor_x);
            d.last_line_y.set(cursor_y);
        }

        if input.key_release_bind(&Binding::select()) && !scene.has_mouse() {
            let plan = this.get_plan_at(cursor_x, cursor_y);

            if let Some(plan) = plan {
                if !d.moved_plan.get() {
                    // move selected to front
                    let index = unit.plans().iter().position(|p| Rc::ptr_eq(p, &plan));
                    if let Some(index) = index {
                        let mut plans = unit.plans();
                        plans.remove(index);
                        plans.push_front(plan);
                    }
                }
            }
        }

        if input.key_tap_bind(&Binding::select()) && !scene.has_mouse() {
            this.tapped_one.set(false);
            let plan = this.get_plan_at(cursor_x, cursor_y);

            if input.key_down_bind(&Binding::break_block()) {
                d.mode.set(PlaceMode::none);
            } else if !this.select_plans.borrow().is_empty() {
                let plans: Vec<Rc<BuildPlan>> = this.select_plans.borrow().clone();
                this.flush_plans(&plans);
                d.moved_plan.set(true);
            } else if this.is_placing() {
                d.select_x.set(cursor_x);
                d.select_y.set(cursor_y);
                d.last_line_x.set(cursor_x);
                d.last_line_y.set(cursor_y);
                d.mode.set(PlaceMode::placing);
                this.update_line(d.select_x.get(), d.select_y.get());
            } else if plan.as_ref().is_some_and(|p| !p.breaking.get() && d.mode.get() == PlaceMode::none && !p.initialized.get() && p.progress.get() <= 0.0) {
                let plan = plan.unwrap();
                d.build_plan_mouse_offset_x.set(plan.x.get() as f32 * ts - input.mouse_world().x);
                d.build_plan_mouse_offset_y.set(plan.y.get() as f32 * ts - input.mouse_world().y);
                *d.splan.borrow_mut() = Some(plan);
                d.moved_plan.set(false);
            } else if plan.as_ref().is_some_and(|p| p.breaking.get()) {
                d.deleting.set(true);
            } else if this.command_mode.get() {
                this.command_rect.set(true);
                this.command_rect_x.set(input.mouse_world_x());
                this.command_rect_y.set(input.mouse_world_y());
            } else if !this.check_config_tap() && selected.is_some() && !this.try_repair_derelict(selected.as_ref().unwrap()) {
                let selected = selected.clone().unwrap();
                // only begin shooting if there's no cursor event
                let mw = input.mouse_world();
                let prev_same = d.prev_selected.borrow().as_ref().is_some_and(|p| Rc::ptr_eq(p, &selected));
                if std::env::var_os("MINDUSTRY_TRACE_INPUT").is_some() {
                    eprintln!("[input] select tile=({},{}) floor={} ov={} tapplayer={} tapped={} building={} dropping={} kb={} can_mine={}", selected.x.get(), selected.y.get(), selected.floor().mappable.name, selected.overlay().mappable.name, this.try_tap_player(mw.x, mw.y), this.tile_tapped(selected.build()), unit.actively_building(), this.dropping_item.get(), scene.has_keyboard(), this.can_mine(&selected));
                }
                if !this.try_tap_player(mw.x, mw.y)
                    && !this.tile_tapped(selected.build())
                    && !unit.actively_building()
                    && !this.dropping_item.get()
                    && !(this.try_stop_mine_tile(&selected) || (!settings.get_bool("doubletapmine") || prev_same && Time::time_since_millis(d.select_millis.get()) < 500) && this.try_begin_mine(&selected))
                    && !scene.has_keyboard()
                {
                    player.set_shooting(d.should_shoot.get());
                }
            } else if !scene.has_keyboard() {
                // if it's out of bounds, shooting is just fine
                player.set_shooting(d.should_shoot.get());
            }
            d.select_millis.set(Time::millis());
            *d.prev_selected.borrow_mut() = selected.clone();
        } else if input.key_tap_bind(&Binding::deselect()) && this.is_placing() {
            InputHandler::set_block(None);
            d.mode.set(PlaceMode::none);
        } else if input.key_tap_bind(&Binding::deselect()) && !this.select_plans.borrow().is_empty() {
            this.select_plans.borrow_mut().clear();
            *this.last_schematic.borrow_mut() = None;
        } else if input.key_tap_bind(&Binding::break_block()) && !scene.has_mouse() && player.is_builder() && !this.command_mode.get() {
            // is recalculated because setting the mode to breaking removes potential multiblock cursor offset
            d.deleting.set(false);
            d.mode.set(PlaceMode::breaking);
            d.select_x.set(this.tile_x(input.mouse_x() as f32));
            d.select_y.set(this.tile_y(input.mouse_y() as f32));
            d.schem_x.set(raw_cursor_x);
            d.schem_y.set(raw_cursor_y);
        }

        if input.key_down_bind(&Binding::select()) && d.mode.get() == PlaceMode::none && !this.is_placing() && d.deleting.get() {
            if let Some(plan) = this.get_plan_at(cursor_x, cursor_y) {
                if plan.breaking.get() {
                    let mut plans = unit.plans();
                    if let Some(i) = plans.iter().position(|p| Rc::ptr_eq(p, &plan)) {
                        plans.remove(i);
                    }
                }
            }
        } else {
            d.deleting.set(false);
        }

        if d.mode.get() == PlaceMode::placing && InputHandler::block().is_some() {
            if !this.override_line_rotation.get()
                && !input.key_down_bind(&Binding::diagonal_placement())
                && (d.select_x.get() != cursor_x || d.select_y.get() != cursor_y)
                && (input.axis_tap(&Binding::rotate()) as i32) != 0
            {
                this.rotation.set(((arc_core::math::angles::Angles::angle(d.select_x.get() as f32, d.select_y.get() as f32, cursor_x as f32, cursor_y as f32) + 45.0) / 90.0) as i32 % 4);
                this.override_line_rotation.set(true);
            }
        } else {
            this.override_line_rotation.set(false);
        }

        if input.key_release_bind(&Binding::break_block()) && input.key_down_bind(&Binding::schematic_select()) && d.mode.get() == PlaceMode::breaking {
            *this.last_schematic.borrow_mut() = Some(Rc::new(Vars::schematics().create(d.schem_x.get(), d.schem_y.get(), raw_cursor_x, raw_cursor_y)));
            d.schem_x.set(-1);
            d.schem_y.set(-1);
        }

        if input.key_release_bind(&Binding::break_block()) || input.key_release_bind(&Binding::select()) {
            if d.mode.get() == PlaceMode::placing && InputHandler::block().is_some() {
                // touch up while placing, place everything in selection
                let plans: Vec<Rc<BuildPlan>> = this.line_plans.borrow().clone();
                if input.key_down_bind(&Binding::boost()) {
                    this.flush_plans_reverse(&plans);
                } else {
                    this.flush_plans(&plans);
                }

                this.line_plans.borrow_mut().clear();
                Events::fire(&LineConfirmEvent);
            } else if d.mode.get() == PlaceMode::breaking {
                // touch up while breaking, break everything in selection
                this.remove_selection_length(d.select_x.get(), d.select_y.get(), cursor_x, cursor_y, if !input.key_down_bind(&Binding::schematic_select()) { InputHandler::maxLength } else { Vars::max_schematic_size() });
                let last = this.last_schematic.borrow().clone();
                if let Some(last) = last {
                    (this.vt.get().use_schematic)(this, &last, true);
                    *this.last_schematic.borrow_mut() = None;
                }
            }
            d.select_x.set(-1);
            d.select_y.set(-1);

            let mw = input.mouse_world();
            this.try_drop_items(selected.as_ref().and_then(|s| s.build()), mw.x, mw.y);

            let splan = d.splan.borrow().clone();
            if let Some(splan) = splan {
                let sblock = splan.block.get().expect("block");
                if this.get_plan(splan.x.get(), splan.y.get(), sblock.size.get(), Some(&splan)).is_some() {
                    let mut plans = unit.plans();
                    if let Some(i) = plans.iter().position(|p| Rc::ptr_eq(p, &splan)) {
                        plans.remove(i);
                    }
                }

                if input.ctrl() {
                    this.inv.hide();
                    this.config.hide_config();
                    crate::ui::fragments::plan_config_fragment::PlanConfigFragment::show_config(&this.plan_config, splan.clone(), this.select_plans.clone());
                } else {
                    this.plan_config.hide();
                }

                *d.splan.borrow_mut() = None;
            }

            d.mode.set(PlaceMode::none);
        }

        // deselect if not placing
        if !this.is_placing() && d.mode.get() == PlaceMode::placing {
            d.mode.set(PlaceMode::none);
        }

        if player.shooting() && !this.can_shoot() {
            player.set_shooting(false);
        }

        if this.is_placing() && player.is_builder() {
            *d.cursor_type.borrow_mut() = CursorValue::System(SystemCursor::hand);
            d.select_scale.set(Mathf::lerp_delta(d.select_scale.get(), 1.0, 0.2));
        } else {
            d.select_scale.set(0.0);
        }

        if !input.key_down_bind(&Binding::diagonal_placement()) && (input.axis_tap(&Binding::rotate()) as i32).abs() > 0 {
            let axis = input.axis_tap(&Binding::rotate()) as i32;
            this.rotation.set(Mathf::mod_int(this.rotation.get() + axis, 4));

            if let Some(splan) = d.splan.borrow().as_ref() {
                splan.rotation.set(Mathf::mod_int(splan.rotation.get() + axis, 4));
            }

            if this.is_placing() && d.mode.get() == PlaceMode::placing {
                this.update_line(d.select_x.get(), d.select_y.get());
            } else if !this.select_plans.borrow().is_empty() && !Vars::ui().chatfrag.borrow().as_ref().is_some_and(|c| c.shown()) {
                let plans: Vec<Rc<BuildPlan>> = this.select_plans.borrow().clone();
                this.rotate_plans(&plans, Mathf::sign(axis as f32));
            }
        }

        let cursor = this.tile_at(input.mouse_x() as f32, input.mouse_y() as f32);

        *d.cursor_type.borrow_mut() = CursorValue::System(SystemCursor::arrow);

        if let Some(cursor) = cursor {
            let build = cursor.build();
            if let Some(b) = &build {
                if b.interactable(player.team()) {
                    // `Building.getCursor()`
                    *d.cursor_type.borrow_mut() = CursorValue::System(b.get_cursor());
                }
            }

            if this.can_repair_derelict(Some(&cursor)) && !player.dead() && unit.can_build() {
                if let Some(c) = Vars::ui().repair_cursor.borrow().clone() {
                    *d.cursor_type.borrow_mut() = CursorValue::Custom(c);
                }
            }

            if (this.is_placing() && player.is_builder()) || !this.select_plans.borrow().is_empty() {
                *d.cursor_type.borrow_mut() = CursorValue::System(SystemCursor::hand);
            }

            if !this.is_placing() && this.can_mine(&cursor) {
                if let Some(c) = Vars::ui().drill_cursor.borrow().clone() {
                    *d.cursor_type.borrow_mut() = CursorValue::Custom(c);
                }
            }

            if this.command_mode.get() && !this.selected_units.borrow().is_empty() {
                let mut can_attack = build.as_ref().is_some_and(|b| !b.in_fog_to(player.team()) && !std::ptr::eq(b.team(), player.team()));

                if !can_attack {
                    if let Some(unit) = this.selected_enemy_unit(input.mouse_world_x(), input.mouse_world_y()) {
                        can_attack = this.selected_units.borrow().iter().any(|u| u.can_target(Some(&*unit)));
                    }
                }

                if can_attack {
                    if let Some(c) = Vars::ui().target_cursor.borrow().clone() {
                        *d.cursor_type.borrow_mut() = CursorValue::Custom(c);
                    }
                }

                if input.key_tap_bind(&Binding::command_queue()) && Binding::command_queue().value.get().key.is_some_and(|code| code.type_() != arc_core::input::key_code::KeyType::mouse) {
                    this.command_tap_queue(input.mouse_x() as f32, input.mouse_y() as f32, true);
                }
            }

            if this.get_plan_at(cursor.x.get() as i32, cursor.y.get() as i32).is_some() && d.mode.get() == PlaceMode::none {
                *d.cursor_type.borrow_mut() = CursorValue::System(SystemCursor::hand);
            }

            let mw = input.mouse_world();
            if this.can_tap_player(mw.x, mw.y) {
                if let Some(c) = Vars::ui().unload_cursor.borrow().clone() {
                    *d.cursor_type.borrow_mut() = CursorValue::Custom(c);
                }
            }

            if build.is_some()
                && cursor.interactable(player.team())
                && !this.is_placing()
                && input.axis_tap(&Binding::rotate()).abs() > 0.0
                && input.key_down_bind(&Binding::rotate_placed())
                && cursor.block().rotate.get()
                && cursor.block().quick_rotate.get()
            {
                Call::rotate_block(Some(player.clone()), build, input.axis_tap(&Binding::rotate()) > 0.0);
            }
        }
    }

    /// `updateState()`
    fn update_state(this: &Rc<InputHandler>) {
        InputHandler::update_state_base(this);
        let d = Self::of(this);

        if Vars::state().is_menu() {
            *this.last_schematic.borrow_mut() = None;
            this.dropping_item.set(false);
            d.mode.set(PlaceMode::none);
            InputHandler::set_block(None);
            *d.splan.borrow_mut() = None;
            this.select_plans.borrow_mut().clear();
        }
    }

    /// `panCamera(Vec2 position)`
    fn pan_camera(this: &InputHandler, position: &Vec2) {
        if !this.locked() {
            Self::of(this).panning.set(true);
            Core::camera().position.set_xy(position.x, position.y);
        }
    }

    /// `updateMovement(Unit unit)`
    fn update_movement(this: &Rc<InputHandler>, d: &Rc<DesktopInput>, unit: &Rc<dyn Unitc>) {
        
        let input = Core::input();
        let player = Vars::player();
        let omni = unit.type_().omni_movement.get();

        let speed = unit.speed();
        let xa = input.axis_bind(&Binding::move_x());
        let ya = input.axis_bind(&Binding::move_y());
        let boosted = unit.as_mechc().is_some() && unit.is_flying();

        let mut movement = Vec2::new(0.0, 0.0);
        if Core::settings().get_bool("detach-camera") {
            let target = Core::camera().position;

            movement.set_xy(target.x, target.y).sub_xy(player.x(), player.y()).limit(speed);

            if player.within_xy(target.x, target.y, 15.0) {
                movement.set_zero();
                unit.vel().approach_delta(&Vec2::ZERO, unit.speed() * unit.type_().accel.get() / 2.0);
            }
        } else {
            movement.set_xy(xa, ya).nor().scl(speed);
            if input.key_down_bind(&Binding::mouse_move()) {
                let mw = input.mouse_world();
                let mut delta = Vec2::new(mw.x - player.x(), mw.y - player.y());
                delta.scl(1.0 / 25.0 * speed);
                movement.add(&delta).limit(speed);
            }
        }
        *d.movement.borrow_mut() = movement;

        let mouse_angle = arc_core::math::angles::Angles::mouse_angle(unit.x(), unit.y());
        let aim_cursor = omni && player.shooting() && unit.type_().has_weapons() && unit.type_().face_target.get() && !boosted;

        if aim_cursor {
            unit.look_at(mouse_angle);
        } else {
            unit.look_at(unit.pref_rotation());
        }

        unit.move_pref(movement);

        unit.aim_clear(input.mouse_world_x(), input.mouse_world_y(), true);
        unit.control_weapons_shoot(true, player.shooting() && !boosted);

        player.set_boosting(input.key_down_bind(&Binding::boost()));
        player.set_mouse_x(unit.aim_x());
        player.set_mouse_y(unit.aim_y());

        // update payload input
        if unit.as_payloadc().is_some() {
            if input.key_tap_bind(&Binding::pickup_cargo()) {
                this.try_pickup_payload();
                d.last_payload_key_tap_millis.set(Time::millis());
            }

            if input.key_down_bind(&Binding::pickup_cargo()) && Time::time_since_millis(d.last_payload_key_hold_millis.get()) > 20 && Time::time_since_millis(d.last_payload_key_tap_millis.get()) > 200 {
                this.try_pickup_payload();
                d.last_payload_key_hold_millis.set(Time::millis());
            }

            if input.key_tap_bind(&Binding::drop_cargo()) {
                this.try_drop_payload();
                d.last_payload_key_tap_millis.set(Time::millis());
            }

            if input.key_down_bind(&Binding::drop_cargo()) && Time::time_since_millis(d.last_payload_key_hold_millis.get()) > 20 && Time::time_since_millis(d.last_payload_key_tap_millis.get()) > 200 {
                this.try_drop_payload();
                d.last_payload_key_hold_millis.set(Time::millis());
            }
        }
    }
}

#[allow(dead_code)]
fn _unused(_: &dyn Posc, _: &dyn Playerc) {}
