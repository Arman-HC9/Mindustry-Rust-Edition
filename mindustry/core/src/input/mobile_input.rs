// port of: Mindustry-160.8/core/src/mindustry/input/MobileInput.java

//! Port notes: `MobileInput extends InputHandler implements GestureListener`: the state of the subclass is [`MobileInput`] kept in
//! `InputHandler.sub`, the overridden methods are the entries of [`MobileInput::VT`]; the `GestureListener` methods are in
//! [`MobileGestures`] and the `touchDown`/`touchUp` of the `InputProcessor` in [`MobileProcessor`] (`InputHandler.processor`).

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::input::gesture_detector::{GestureDetector, GestureListener};
use arc_core::input::input_processor::InputProcessor;
use arc_core::input::key_code::KeyCode;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::scene::element::ElementExt;
use arc_core::math::interp::{swingIn, Interp};
use arc_core::math::mathf::Mathf;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::util::time::Time;

use crate::content::fx::Fx;
use crate::entities::units::build_plan::BuildPlan;
use crate::entities::units_class::Units;
use crate::game::event_type::{LineConfirmEvent, UnitDestroyEvent};
use crate::gen_::{Buildingc, Call, Teamc, Unitc};
use crate::graphics::drawf::Drawf;
use crate::graphics::pal::Pal;
use crate::input::binding::Binding;
use crate::input::input_handler::{InputHandler, InputHandlerVt};
use crate::input::place_mode::PlaceMode;
use crate::vars::Vars;
use crate::world::tile::Tile;

/// Maximum speed the player can pan.
const MAX_PAN_SPEED: f32 = 1.3;

/// `payloadTarget`: a position (for dropping), or a unit/block.
#[derive(Clone)]
pub enum PayloadTarget {
    Pos(Vec2),
    Unit(Rc<dyn Unitc>),
    Building(Rc<dyn Buildingc>),
}

impl PayloadTarget {
    fn pos(&self) -> Vec2 {
        match self {
            PayloadTarget::Pos(v) => *v,
            PayloadTarget::Unit(u) => Vec2::new(u.x(), u.y()),
            PayloadTarget::Building(b) => Vec2::new(b.x(), b.y()),
        }
    }
}

/// The state of `MobileInput` (the fields of the subclass).
pub struct MobileInput {
    /// Distance to edge of screen to start panning.
    pub edge_pan: f32,

    // gesture data
    pub vector: RefCell<Vec2>,
    pub movement: RefCell<Vec2>,
    pub target_pos: RefCell<Vec2>,
    pub last_zoom: Cell<f32>,

    /// Position where the player started dragging a line.
    pub line_start_x: Cell<i32>,
    pub line_start_y: Cell<i32>,
    pub last_line_x: Cell<i32>,
    pub last_line_y: Cell<i32>,

    /// Animation scale for line.
    pub line_scale: Cell<f32>,
    /// Animation data for crosshair.
    pub crosshair_scale: Cell<f32>,
    pub last_target: RefCell<Option<Rc<dyn Teamc>>>,
    /// Used for shifting build plans.
    pub shift_delta_x: Cell<f32>,
    pub shift_delta_y: Cell<f32>,

    /// Place plans to be removed.
    pub removals: RefCell<Vec<Rc<BuildPlan>>>,
    /// Whether the player is currently shifting all placed tiles.
    pub selecting: Cell<bool>,
    /// Various modes that aren't enums for some reason. This should be cleaned up.
    pub line_mode: Cell<bool>,
    pub schematic_mode: Cell<bool>,
    pub rebuild_mode: Cell<bool>,
    pub queue_command_mode: Cell<bool>,
    /// Current place mode.
    pub mode: Cell<PlaceMode>,
    /// Whether no recipe was available when switching to break mode.
    pub last_block: Cell<Option<&'static dyn crate::world::block::BlockT>>,
    /// Last placed plan. Used for drawing block overlay.
    pub last_placed: RefCell<Option<Rc<BuildPlan>>>,
    /// Down tracking for panning.
    pub down: Cell<bool>,
    /// Whether manual shooting (point with finger) is enabled.
    pub manual_shooting: Cell<bool>,

    /// Current thing being shot at.
    pub target: RefCell<Option<Rc<dyn Teamc>>>,
    /// Payload target being moved to. Can be a position (for dropping), or a unit/block.
    pub payload_target: RefCell<Option<PayloadTarget>>,
    /// Unit last tapped, or null if last tap was not on a unit.
    pub unit_tapped: RefCell<Option<Rc<dyn Unitc>>>,
    /// Control building last tapped.
    pub building_tapped: RefCell<Option<Rc<dyn Buildingc>>>,
}

/// Sets the `imageUp` of an image button (Java mutates the shared style: the port gives the button its own copy).
fn set_image_up(button: &arc_core::scene::ui::image_button::ImageButton, icon: arc_core::scene::style::drawable::DrawableRef) {
    let style = button.get_style();
    if style.image_up.as_ref().is_some_and(|d| Rc::ptr_eq(d, &icon)) {
        return;
    }
    button.change_style(|s| s.image_up = Some(icon));
}

/// The `GestureListener` part of `MobileInput`.
pub struct MobileGestures {
    input: Weak<InputHandler>,
}

/// The `InputProcessor` part of `MobileInput` (`touchDown`, `touchUp`).
pub struct MobileProcessor {
    input: Weak<InputHandler>,
}

fn same_block(a: Option<&'static dyn crate::world::block::BlockT>, b: Option<&'static dyn crate::world::block::BlockT>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => std::ptr::addr_eq(a as *const dyn crate::world::block::BlockT, b as *const dyn crate::world::block::BlockT),
        _ => false,
    }
}

impl MobileInput {
    pub const VT: InputHandlerVt = InputHandlerVt {
        update: Self::update,
        update_state: Self::update_state,
        reset: Self::reset,
        multi_unit_select: |_| false,
        is_breaking: |i| Self::of_ref(i).mode.get() == PlaceMode::breaking,
        on_configurable: |_| false,
        schem_origin_x: Self::schem_origin_x,
        schem_origin_y: Self::schem_origin_y,
        get_mouse_x: |_| Core::input().mouse_x() as f32,
        get_mouse_y: |_| Core::input().mouse_y() as f32,
        draw_bottom: Self::draw_bottom,
        draw_top: Self::draw_top,
        draw_over_select: Self::draw_over_select,
        use_schematic: Self::use_schematic,
        selected_block: |i| i.is_placing(),
        pan_camera: |s, position| {
            if !s.locked() {
                Core::camera().position.set_xy(position.x, position.y);
            }
        },
        build_ui: Self::build_ui,
        build_placement_ui: Self::build_placement_ui,
        is_placing: |i| i.is_placing_base() && Self::of_ref(i).mode.get() == PlaceMode::placing,
        is_rebuild_selecting: |i| Self::of_ref(i).rebuild_mode.get(),
        get_synced_plans: Self::get_synced_plans,
        draw_plan: Self::draw_plan,
    };

    /// `new MobileInput()` (installed as the input handler: the processors are added by [`MobileInput::add`])
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> Rc<InputHandler> {
        let input = InputHandler::new();
        input.vt.set(&Self::VT);
        *input.sub.borrow_mut() = Some(Rc::new(MobileInput {
            edge_pan: Scl::scl(60.0),
            vector: RefCell::new(Vec2::new(0.0, 0.0)),
            movement: RefCell::new(Vec2::new(0.0, 0.0)),
            target_pos: RefCell::new(Vec2::new(0.0, 0.0)),
            last_zoom: Cell::new(-1.0),
            line_start_x: Cell::new(0),
            line_start_y: Cell::new(0),
            last_line_x: Cell::new(0),
            last_line_y: Cell::new(0),
            line_scale: Cell::new(0.0),
            crosshair_scale: Cell::new(0.0),
            last_target: RefCell::new(None),
            shift_delta_x: Cell::new(0.0),
            shift_delta_y: Cell::new(0.0),
            removals: RefCell::new(Vec::new()),
            selecting: Cell::new(false),
            line_mode: Cell::new(false),
            schematic_mode: Cell::new(false),
            rebuild_mode: Cell::new(false),
            queue_command_mode: Cell::new(false),
            mode: Cell::new(PlaceMode::none),
            last_block: Cell::new(None),
            last_placed: RefCell::new(None),
            down: Cell::new(false),
            manual_shooting: Cell::new(false),
            target: RefCell::new(None),
            payload_target: RefCell::new(None),
            unit_tapped: RefCell::new(None),
            building_tapped: RefCell::new(None),
        }));
        let input = InputHandler::install(Rc::new(input));

        // instance initializer
        let weak = Rc::downgrade(&input);
        std::mem::forget(Events::on(move |e: &UnitDestroyEvent| {
            let Some(input) = weak.upgrade() else { return };
            let m = MobileInput::of(&input);
            let unit = &e.unit;
            if unit.is_player() && Vars::player_opt().is_some_and(|p| p.unit().is_some_and(|u| Rc::ptr_eq(&u, unit))) && unit.type_().weapons.borrow().iter().any(|w| w.weapon().bullet.get().is_some_and(|b| crate::entities::bullet::bullet_type::BulletType::of(b).kill_shooter.get())) {
                m.manual_shooting.set(false);
            }
        }));
        input
    }

    /// The `MobileInput` state of an input handler.
    pub fn of(input: &InputHandler) -> Rc<MobileInput> {
        input.sub.borrow().clone().and_then(|s| s.downcast::<MobileInput>().ok()).expect("ClassCastException: not a MobileInput")
    }

    fn of_ref(input: &InputHandler) -> Rc<MobileInput> {
        Self::of(input)
    }

    /// `InputHandler.add()`: the gesture detector, the processor and the UI.
    pub fn add(input: &Rc<InputHandler>) {
        let gestures: Rc<RefCell<dyn GestureListener>> = Rc::new(RefCell::new(MobileGestures { input: Rc::downgrade(input) }));
        let detector = Rc::new(RefCell::new(GestureDetector::new_square(20.0, 0.5, 0.3, 0.15, gestures)));
        *input.detector.borrow_mut() = Some(detector.clone());
        Core::input().add_processor(detector);
        let processor: Rc<RefCell<dyn InputProcessor>> = Rc::new(RefCell::new(MobileProcessor { input: Rc::downgrade(input) }));
        *input.processor.borrow_mut() = Some(processor.clone());
        Core::input().add_processor(processor);
        InputHandler::add_base(input);
    }

    // region utility methods

    /// Check and assign targets for a specific position.
    fn check_targets(this: &InputHandler, x: f32, y: f32) {
        let m = Self::of(this);
        let player = Vars::player();
        if player.dead() {
            return;
        }
        let Some(punit) = player.unit() else { return };

        let unit = Units::closest_enemy(player.team(), x, y, 20.0, |u| !u.dead());

        if let (Some(unit), true) = (unit, punit.type_().can_attack.get()) {
            punit.set_mine_tile(None);
            *m.target.borrow_mut() = unit.rc_teamc();
        } else {
            let tile = Vars::world().build_world(x, y);

            if let Some(tile) = tile {
                let state = Vars::state();
                let attack = !std::ptr::eq(player.team(), tile.team()) && (!std::ptr::eq(tile.team(), crate::game::team::Team::derelict()) || state.rules.core_capture) && punit.type_().can_attack.get();
                let heal = punit.type_().can_heal.get() && std::ptr::eq(tile.team(), player.team()) && tile.damaged();
                if attack || heal {
                    punit.set_mine_tile(None);
                    *m.target.borrow_mut() = tile.rc_teamc();
                }
            }
        }
    }

    /// Returns whether this tile is in the list of plans, or at least colliding with one.
    fn has_plan(this: &InputHandler, tile: &Rc<Tile>) -> bool {
        Self::get_plan_tile(this, tile).is_some()
    }

    /// Returns whether this block overlaps any selection plans.
    fn check_overlap_placement(this: &InputHandler, x: i32, y: i32, block: &'static dyn crate::world::block::BlockT) -> bool {
        let ts = Vars::tilesize as f32;
        let mut r2 = Rect::new(0.0, 0.0, 0.0, 0.0);
        let mut r1 = Rect::new(0.0, 0.0, 0.0, 0.0);
        r2.set_size_xy(block.block().size.get() as f32 * ts);
        r2.set_center(x as f32 * ts + block.block().offset.get(), y as f32 * ts + block.block().offset.get());

        for plan in this.select_plans.borrow().iter() {
            let Some(other) = plan.tile() else { continue };
            if plan.breaking.get() {
                continue;
            }

            r1.set_size_xy(plan.block().block().size.get() as f32 * ts);
            r1.set_center(other.worldx() + plan.block().block().offset.get(), other.worldy() + plan.block().block().offset.get());

            if r2.overlaps(&r1) {
                return true;
            }
        }

        let player = Vars::player();
        if !player.dead() {
            if let Some(unit) = player.unit() {
                for plan in unit.plans().iter() {
                    let Some(other) = Vars::world().tile(plan.x.get(), plan.y.get()) else { continue };
                    if plan.breaking.get() {
                        continue;
                    }

                    r1.set_size_xy(plan.block().block().size.get() as f32 * ts);
                    r1.set_center(other.worldx() + plan.block().block().offset.get(), other.worldy() + plan.block().block().offset.get());

                    if r2.overlaps(&r1) {
                        return true;
                    }
                }
            }
        }

        false
    }

    /// Returns the selection plan that overlaps this tile, or null.
    fn get_plan_tile(this: &InputHandler, tile: &Rc<Tile>) -> Option<Rc<BuildPlan>> {
        let ts = Vars::tilesize as f32;
        let mut r2 = Rect::new(0.0, 0.0, 0.0, 0.0);
        let mut r1 = Rect::new(0.0, 0.0, 0.0, 0.0);
        r2.set_size_xy(ts);
        r2.set_center(tile.worldx(), tile.worldy());

        for plan in this.select_plans.borrow().iter() {
            let Some(other) = plan.tile() else { continue };

            if !plan.breaking.get() {
                r1.set_size_xy(plan.block().block().size.get() as f32 * ts);
                r1.set_center(other.worldx() + plan.block().block().offset.get(), other.worldy() + plan.block().block().offset.get());
            } else {
                r1.set_size_xy(other.block().block().size.get() as f32 * ts);
                r1.set_center(other.worldx() + other.block().block().offset.get(), other.worldy() + other.block().block().offset.get());
            }

            if r2.overlaps(&r1) {
                return Some(plan.clone());
            }
        }
        None
    }

    fn remove_plan(this: &InputHandler, plan: &Rc<BuildPlan>) {
        let m = Self::of(this);
        this.select_plans.borrow_mut().retain(|p| !Rc::ptr_eq(p, plan));
        if !plan.breaking.get() {
            m.removals.borrow_mut().push(plan.clone());
        }
    }

    // endregion
    // region UI and drawing

    /// `buildPlacementUI(Table table)`
    fn build_placement_ui(this: &Rc<InputHandler>, table: &arc_core::scene::ui::layout::table::Table) {
        use crate::gen_::Icon;
        use crate::ui::styles::Styles;
        table.left().margin(0.0).defaults().size(48.0);

        let (w1, w2) = (Rc::downgrade(this), Rc::downgrade(this));
        table
            .button_icon_style(
                Icon::hammer(),
                Styles::clear_none_togglei(),
                Rc::new(move || {
                    let Some(this) = w1.upgrade() else { return };
                    let m = MobileInput::of(&this);
                    let block = InputHandler::block();
                    m.mode.set(if m.mode.get() == PlaceMode::breaking {
                        if block.is_none() { PlaceMode::none } else { PlaceMode::placing }
                    } else {
                        PlaceMode::breaking
                    });
                    m.last_block.set(block);
                }),
            )
            .update(move |l| {
                if let Some(this) = w2.upgrade() {
                    l.set_checked(MobileInput::of(&this).mode.get() == PlaceMode::breaking);
                }
            })
            .name("breakmode");

        // diagonal swap button
        table
            .button_icon_style(
                Icon::diagonal(),
                Styles::clear_none_togglei(),
                Rc::new(|| {
                    Core::settings().put("swapdiagonal", !Core::settings().get_bool("swapdiagonal"));
                }),
            )
            .update(|l| l.set_checked(Core::settings().get_bool("swapdiagonal")));

        // rotate button
        let (w1, w2) = (Rc::downgrade(this), Rc::downgrade(this));
        table
            .button_icon_style(
                Icon::right(),
                Styles::clear_none_togglei(),
                Rc::new(move || {
                    let Some(this) = w1.upgrade() else { return };
                    let m = MobileInput::of(&this);
                    match InputHandler::block() {
                        Some(b) if b.block().rotate.get() => {
                            this.rotation.set(Mathf::mod_int(this.rotation.get() + 1, 4));
                        }
                        _ => {
                            m.schematic_mode.set(!m.schematic_mode.get());
                            if m.schematic_mode.get() {
                                InputHandler::set_block(None);
                                m.mode.set(PlaceMode::none);
                            } else {
                                m.rebuild_mode.set(false);
                            }
                        }
                    }
                }),
            )
            .update(move |i| {
                let Some(this) = w2.upgrade() else { return };
                let m = MobileInput::of(&this);
                let arrow = InputHandler::block().is_some_and(|b| b.block().rotate.get());

                arc_core::scene::element::ElementExt::set_rotation_origin(&*i.get_image(), if !arrow { 0.0 } else { this.rotation.get() as f32 * 90.0 }, arc_core::util::align::Align::center);
                set_image_up(i, if arrow { Icon::right() } else { Icon::copy() });
                i.set_checked(!arrow && m.schematic_mode.get());
            });

        // confirm button
        let (w1, w2, w3) = (Rc::downgrade(this), Rc::downgrade(this), Rc::downgrade(this));
        table
            .button_icon_style(
                Icon::ok(),
                Styles::clear_none_togglei(),
                Rc::new(move || {
                    let Some(this) = w1.upgrade() else { return };
                    let m = MobileInput::of(&this);
                    let player = Vars::player();
                    if m.schematic_mode.get() {
                        m.rebuild_mode.set(!m.rebuild_mode.get());
                    } else if !player.dead() {
                        let plans: Vec<Rc<BuildPlan>> = this.select_plans.borrow().clone();
                        for plan in plans.iter() {
                            let Some(tile) = plan.tile() else { continue };
                            // actually place/break all selected blocks
                            if !plan.breaking.get() {
                                if this.valid_place_units(plan.x.get(), plan.y.get(), plan.block(), plan.rotation.get(), None, true) {
                                    let other = this.get_plan(plan.x.get(), plan.y.get(), plan.block().block().size.get(), None);
                                    let copy = Rc::new(plan.copy());
                                    plan.block().block().on_new_plan(&copy);

                                    let unit = player.unit().expect("unit");
                                    match other {
                                        None => unit.add_build(copy),
                                        Some(other) => {
                                            if !other.breaking.get() && other.x.get() == plan.x.get() && other.y.get() == plan.y.get() && other.block().block().size.get() == plan.block().block().size.get() {
                                                unit.plans().retain(|p| !Rc::ptr_eq(p, &other));
                                                unit.add_build(copy);
                                            }
                                        }
                                    }
                                }

                                this.rotation.set(plan.rotation.get());
                            } else {
                                this.try_break_block(tile.x.get() as i32, tile.y.get() as i32);
                            }
                        }

                        // move all current plans to removal array so they fade out
                        m.removals.borrow_mut().extend(plans.iter().filter(|r| !r.breaking.get()).cloned());
                        this.select_plans.borrow_mut().clear();
                        m.selecting.set(false);
                    }
                }),
            )
            .visible_by(Rc::new(move || {
                w2.upgrade().is_some_and(|this| {
                    let m = MobileInput::of(&this);
                    !this.select_plans.borrow().is_empty() || m.schematic_mode.get() || m.rebuild_mode.get()
                })
            }))
            .update(move |i| {
                let Some(this) = w3.upgrade() else { return };
                let m = MobileInput::of(&this);
                set_image_up(i, if m.schematic_mode.get() || m.rebuild_mode.get() { Icon::wrench() } else { Icon::ok() });
                i.set_checked(m.rebuild_mode.get());
                i.set_disabled_by(Some(Rc::new(|| Vars::player().dead())));
            })
            .name("confirmplace");
    }

    /// `input instanceof MobileInput`
    pub fn is(this: &InputHandler) -> bool {
        this.sub.borrow().as_ref().is_some_and(|s| s.is::<MobileInput>())
    }

    /// `showCancel()`
    pub fn show_cancel(this: &InputHandler) -> bool {
        let m = Self::of(this);
        let player = Vars::player();
        !player.dead()
            && (player.unit().is_some_and(|u| u.is_building()) || InputHandler::block().is_some() || m.mode.get() == PlaceMode::breaking || !this.select_plans.borrow().is_empty())
            && !Self::has_schematic(this)
            && !Vars::ui().console_shown()
    }

    /// `hasSchematic()`
    pub fn has_schematic(this: &InputHandler) -> bool {
        this.last_schematic.borrow().is_some() && !this.select_plans.borrow().is_empty()
    }

    /// `buildUI(Group group)`
    fn build_ui(this: &Rc<InputHandler>, group: &dyn arc_core::scene::element::Element) {
        use crate::gen_::Icon;
        use crate::ui::styles::Styles;
        use arc_core::scene::ui::layout::table::Table;

        let w = Rc::downgrade(this);
        Table::fill_group_table(group, None, move |t| {
            let wv = w.clone();
            t.visible_by(Rc::new(move || wv.upgrade().is_some_and(|i| Self::show_cancel(&i))));
            t.bottom().left();
            let w1 = w.clone();
            t.button_icon_style(
                Icon::cancel(),
                Styles::cleari(),
                Rc::new(move || {
                    let Some(this) = w1.upgrade() else { return };
                    let m = MobileInput::of(&this);
                    let player = Vars::player();
                    if !player.dead() {
                        player.unit().expect("unit").clear_building();
                    }
                    this.select_plans.borrow_mut().clear();
                    m.mode.set(PlaceMode::none);
                    InputHandler::set_block(None);
                }),
            )
            .width(155.0 / 2.0)
            .height(50.0)
            .margin(12.0);

            let (w2, w3) = (w.clone(), w.clone());
            t.button_icon_style(
                Icon::pause(),
                Styles::clear_togglei(),
                Rc::new(move || {
                    if let Some(this) = w2.upgrade() {
                        this.is_building.set(!this.is_building.get());
                    }
                }),
            )
            .width(155.0 / 2.0)
            .checked_by(move |b| {
                let Some(this) = w3.upgrade() else { return false };
                let paused = !this.is_building.get();
                set_image_up(b, if !paused { Icon::pause() } else { Icon::play() });
                paused
            })
            .height(50.0)
            .margin(12.0);
        });

        let w = Rc::downgrade(this);
        Table::fill_group_table(group, None, move |t| {
            let wv = w.clone();
            t.visible_by(Rc::new(move || {
                wv.upgrade().is_some_and(|i| !Self::has_schematic(&i) && !Vars::ui().console_shown() && !(Vars::state().is_editor() && Core::settings().get_bool("editor-blocks-shown")))
            }));
            t.bottom().left();

            let (w1, w2, w3) = (w.clone(), w.clone(), w.clone());
            t.button_image_style(
                "@command.queue",
                Icon::rightOpen(),
                Styles::clear_togglet(),
                Rc::new(move || {
                    if let Some(this) = w1.upgrade() {
                        let m = MobileInput::of(&this);
                        m.queue_command_mode.set(!m.queue_command_mode.get());
                    }
                }),
            )
            .width(155.0)
            .height(48.0)
            .margin(12.0)
            .checked_by(move |_| w2.upgrade().is_some_and(|i| MobileInput::of(&i).queue_command_mode.get()))
            .visible_by(Rc::new(move || w3.upgrade().is_some_and(|i| i.command_mode.get())))
            .row();

            let (w1, w2) = (w.clone(), w.clone());
            t.button_image_style(
                "@command",
                Icon::units(),
                Styles::clear_togglet(),
                Rc::new(move || {
                    let Some(this) = w1.upgrade() else { return };
                    let m = MobileInput::of(&this);
                    this.command_mode.set(!this.command_mode.get());
                    if this.command_mode.get() {
                        InputHandler::set_block(None);
                        m.rebuild_mode.set(false);
                        m.mode.set(PlaceMode::none);
                    }
                }),
            )
            .width(155.0)
            .height(48.0)
            .margin(12.0)
            .checked_by({
                let w = w.clone();
                move |_| w.upgrade().is_some_and(|i| i.command_mode.get())
            })
            .visible_by(Rc::new(move || w2.upgrade().is_none() || !Vars::control().input().logic_hide_hud.get()))
            .row();

            let w4 = w.clone();
            t.spacer_y(Rc::new(move || if w4.upgrade().is_some_and(|i| Self::show_cancel(&i)) { 50.0 } else { 0.0 })).row();

            // for better looking insets
            t.rect(Rc::new(|x, _y, w, h| {
                let _ = (x, w);
                if Core::scene().margin_bottom.get() > 0.0 {
                    crate::ui::styles::Styles::black6().draw(x, 0.0, w, h);
                }
            }))
            .fill_x()
            .row();
        });

        let w = Rc::downgrade(this);
        Table::fill_group_table(group, None, move |t| {
            let wv = w.clone();
            t.visible_by(Rc::new(move || wv.upgrade().is_some_and(|i| Self::has_schematic(&i) && !Vars::ui().console_shown())));
            t.bottom().left();
            let w = w.clone();
            t.table_background_cons(Some(crate::gen_::Tex::pane()), move |b| {
                b.defaults().size(50.0);

                let style = Styles::clear_nonei();

                let (w1, w2) = (w.clone(), w.clone());
                b.button_icon_style(
                    Icon::save(),
                    style.clone(),
                    Rc::new(move || {
                        if let Some(i) = w1.upgrade() {
                            i.show_schematic_save();
                        }
                    }),
                )
                .disabled_by(move |_| w2.upgrade().is_none_or(|i| i.last_schematic.borrow().as_ref().is_none_or(|s| s.file.is_some())));
                let w1 = w.clone();
                b.button_icon_style(
                    Icon::cancel(),
                    style.clone(),
                    Rc::new(move || {
                        if let Some(i) = w1.upgrade() {
                            i.select_plans.borrow_mut().clear();
                            *i.last_schematic.borrow_mut() = None;
                        }
                    }),
                );
                b.row();
                let w1 = w.clone();
                b.button_icon_style(
                    Icon::flipX(),
                    style.clone(),
                    Rc::new(move || {
                        if let Some(i) = w1.upgrade() {
                            let plans = i.select_plans.borrow().clone();
                            i.flip_plans(&plans, true);
                        }
                    }),
                );
                let w1 = w.clone();
                b.button_icon_style(
                    Icon::flipY(),
                    style.clone(),
                    Rc::new(move || {
                        if let Some(i) = w1.upgrade() {
                            let plans = i.select_plans.borrow().clone();
                            i.flip_plans(&plans, false);
                        }
                    }),
                );
                b.row();
                let w1 = w.clone();
                b.button_icon_style(
                    Icon::rotate(),
                    style,
                    Rc::new(move || {
                        if let Some(i) = w1.upgrade() {
                            let plans = i.select_plans.borrow().clone();
                            i.rotate_plans(&plans, 1);
                        }
                    }),
                )
                .update(|i| {
                    if let Some(img) = i.get_cells().first().element() {
                        img.set_scale(-1.0, 1.0);
                        // why the heck doesn't setOrigin work for scaling
                        img.set_translation(img.get_width(), 0.0);
                    }
                });
            })
            .margin(4.0);
        });
    }

    /// `drawBottom()`
    fn draw_bottom(this: &InputHandler) {
        let m = Self::of(this);
        Lines::stroke(1.0);

        // draw plans about to be removed
        let removals = m.removals.borrow().clone();
        for plan in removals.iter() {
            let Some(tile) = plan.tile() else { continue };

            plan.anim_scale.set(Mathf::lerp_delta(plan.anim_scale.get(), 0.0, 0.2));

            if plan.breaking.get() {
                this.draw_selected(tile.x.get() as i32, tile.y.get() as i32, tile.block(), Pal::remove);
            } else {
                plan.block().block().draw_plan(plan, &*this.all_plans, true);
            }
        }

        Draw::mixcol();
        Draw::color_c(&Pal::accent);

        // Draw lines
        if m.line_mode.get() {
            let tile_x = this.tile_x(Core::input().mouse_x() as f32);
            let tile_y = this.tile_y(Core::input().mouse_y() as f32);

            if let (PlaceMode::placing, Some(block)) = (m.mode.get(), InputHandler::block()) {
                // draw placing
                let line_plans = this.line_plans.borrow().clone();
                for (i, plan) in line_plans.iter().enumerate() {
                    if i == line_plans.len() - 1 && plan.block().block().rotate.get() && plan.block().block().draw_arrow.get() {
                        this.draw_arrow_default(block, plan.x.get(), plan.y.get(), plan.rotation.get());
                    }
                    let valid = this.valid_place(plan.x.get(), plan.y.get(), plan.block(), plan.rotation.get()) && this.get_plan(plan.x.get(), plan.y.get(), plan.block().block().size.get(), None).is_none();
                    plan.block().block().draw_plan(plan, &*this.all_plans, valid);
                    this.draw_selected(plan.x.get(), plan.y.get(), plan.block(), Pal::accent);
                }
                for plan in line_plans.iter() {
                    this.draw_over_plan(plan);
                }
            } else if m.mode.get() == PlaceMode::breaking {
                this.draw_break_selection(m.line_start_x.get(), m.line_start_y.get(), tile_x, tile_y);
            }
        }

        Draw::reset();
    }

    /// `drawTop()`
    fn draw_top(this: &InputHandler) {
        let m = Self::of(this);
        if m.mode.get() == PlaceMode::schematicSelect {
            this.draw_selection(m.line_start_x.get(), m.line_start_y.get(), m.last_line_x.get(), m.last_line_y.get(), Vars::max_schematic_size());
        } else if m.mode.get() == PlaceMode::rebuildSelect {
            this.draw_rebuild_selection(m.line_start_x.get(), m.line_start_y.get(), m.last_line_x.get(), m.last_line_y.get());
        }
    }

    /// `drawOverSelect()`
    fn draw_over_select(this: &InputHandler) {
        let m = Self::of(this);
        // draw list of plans
        let plans = this.select_plans.borrow().clone();
        for plan in plans.iter() {
            let Some(tile) = plan.tile() else { continue };
            let (tx, ty) = (tile.x.get() as i32, tile.y.get() as i32);

            if (!plan.breaking.get() && this.valid_place(tx, ty, plan.block(), plan.rotation.get())) || (plan.breaking.get() && this.valid_break(tx, ty)) {
                plan.anim_scale.set(Mathf::lerp_delta(plan.anim_scale.get(), 1.0, 0.2));
            } else {
                plan.anim_scale.set(Mathf::lerp_delta(plan.anim_scale.get(), 0.6, 0.1));
            }

            let is_last = m.last_placed.borrow().as_ref().is_some_and(|l| Rc::ptr_eq(l, plan));
            if !plan.breaking.get() && is_last {
                Draw::mixcol();
                if plan.block().block().rotate.get() && plan.block().block().draw_arrow.get() {
                    this.draw_arrow_default(plan.block(), tx, ty, plan.rotation.get());
                }
            }

            Draw::reset();
            this.draw_plan(plan);
            if !plan.breaking.get() {
                this.draw_over_plan(plan);
            }

            // draw last placed plan
            if !plan.breaking.get() && is_last {
                let rot = plan.block().block().plan_rotation(plan.rotation.get());
                let valid = this.valid_place(tx, ty, plan.block(), rot);
                Draw::mixcol();
                plan.block().block().draw_place(tx, ty, rot, valid);

                this.draw_overlap_check(plan.block(), tx, ty, valid);
            }
        }

        // draw targeting crosshair
        let target = m.target.borrow().clone();
        if let Some(target) = target {
            if !Vars::state().is_editor() && !m.manual_shooting.get() {
                let same = m.last_target.borrow().as_ref().is_some_and(|l| Rc::ptr_eq(l, &target));
                if !same {
                    m.crosshair_scale.set(0.0);
                    *m.last_target.borrow_mut() = Some(target.clone());
                }

                m.crosshair_scale.set(Mathf::lerp_delta(m.crosshair_scale.get(), 1.0, 0.2));

                Drawf::target(target.get_x(), target.get_y(), 7.0 * swingIn.apply(m.crosshair_scale.get()), Pal::remove);
            }
        }

        Draw::reset();
    }

    /// `drawPlan(BuildPlan plan)` (protected)
    fn draw_plan(this: &InputHandler, plan: &Rc<BuildPlan>) {
        let Some(tile) = plan.tile() else { return };
        let v = Mathf::lerp_delta(plan.anim_scale.get(), 1.0, 0.1);
        plan.anim_scale.set(v);
        this.bplan.anim_scale.set(v);

        if plan.breaking.get() {
            this.draw_selected(plan.x.get(), plan.y.get(), tile.block(), Pal::remove);
        } else {
            let valid = this.valid_place(plan.x.get(), plan.y.get(), plan.block(), plan.rotation.get());
            plan.block().block().draw_plan(plan, &*this.all_plans, valid);
            this.draw_selected(plan.x.get(), plan.y.get(), plan.block(), Pal::accent);
        }
    }

    // endregion
    // region input events, overrides

    fn schem_origin_x(this: &InputHandler) -> i32 {
        let plans = this.select_plans.borrow();
        let mut v = Vec2::new(0.0, 0.0);
        for r in plans.iter() {
            v.x += r.drawx();
            v.y += r.drawy();
        }
        crate::core::world::World::to_tile(v.x / plans.len() as f32)
    }

    fn schem_origin_y(this: &InputHandler) -> i32 {
        let plans = this.select_plans.borrow();
        let mut v = Vec2::new(0.0, 0.0);
        for r in plans.iter() {
            v.x += r.drawx();
            v.y += r.drawy();
        }
        crate::core::world::World::to_tile(v.y / plans.len() as f32)
    }

    /// `useSchematic(Schematic schem, boolean checkHidden)`
    fn use_schematic(this: &InputHandler, schem: &Rc<crate::game::schematic::Schematic>, check_hidden: bool) {
        this.select_plans.borrow_mut().clear();
        let plans = Vars::schematics().to_plans_check_hidden(schem, crate::core::world::World::to_tile(Core::camera().position.x), crate::core::world::World::to_tile(Core::camera().position.y), check_hidden);
        this.select_plans.borrow_mut().extend(plans);
        *this.last_schematic.borrow_mut() = Some(schem.clone());
    }

    /// `touchDown(int screenX, int screenY, int pointer, KeyCode button)`
    fn touch_down(this: &InputHandler, screen_x: i32, screen_y: i32, pointer: i32, _button: KeyCode) -> bool {
        let m = Self::of(this);
        let state = Vars::state();
        if state.is_menu() || this.locked() {
            return false;
        }

        m.down.set(true);

        let player = Vars::player();
        if player.dead() {
            return false;
        }

        // get tile on cursor
        let cursor = this.tile_at(screen_x as f32, screen_y as f32);

        let mw = Core::input().mouse_world_xy(screen_x as f32, screen_y as f32);
        let (worldx, worldy) = (mw.x, mw.y);

        // ignore off-screen taps
        let Some(cursor) = cursor else { return false };
        if Core::scene().has_mouse_at(screen_x as f32, screen_y as f32) {
            return false;
        }

        // only begin selecting if the tapped block is a plan
        m.selecting.set(Self::has_plan(this, &cursor) && !this.command_mode.get());

        // call tap events
        if pointer == 0 && !m.selecting.get() {
            if m.schematic_mode.get() && InputHandler::block().is_none() {
                m.mode.set(if m.rebuild_mode.get() { PlaceMode::rebuildSelect } else { PlaceMode::schematicSelect });

                // engage schematic selection mode
                let tile_x = this.tile_x(screen_x as f32);
                let tile_y = this.tile_y(screen_y as f32);
                m.line_start_x.set(tile_x);
                m.line_start_y.set(tile_y);
                m.last_line_x.set(tile_x);
                m.last_line_y.set(tile_y);
            } else if !this.try_tap_player(worldx, worldy) && Core::settings().get_bool("keyboard") {
                // shoot on touch down when in keyboard mode
                player.set_shooting(!state.is_editor());
            }
        }

        false
    }

    /// `touchUp(int screenX, int screenY, int pointer, KeyCode button)`
    fn touch_up(this: &InputHandler, screen_x: i32, screen_y: i32, _pointer: i32, _button: KeyCode) -> bool {
        let m = Self::of(this);
        m.last_zoom.set(Vars::renderer().get_scale());

        if !Core::input().is_touched() {
            m.down.set(false);
        }

        m.manual_shooting.set(false);
        m.selecting.set(false);

        // place down a line if in line mode
        if m.line_mode.get() {
            let tile_x = this.tile_x(screen_x as f32);
            let tile_y = this.tile_y(screen_y as f32);

            if m.mode.get() == PlaceMode::placing && this.is_placing() {
                let plans = this.line_plans.borrow().clone();
                this.flush_select_plans(&plans);
                Events::fire(&LineConfirmEvent);
            } else if m.mode.get() == PlaceMode::breaking {
                this.remove_selection_flush_default(m.line_start_x.get(), m.line_start_y.get(), tile_x, tile_y, true);
            }

            m.line_mode.set(false);
        } else if m.mode.get() == PlaceMode::schematicSelect {
            this.select_plans.borrow_mut().clear();
            let schem = Rc::new(Vars::schematics().create(m.line_start_x.get(), m.line_start_y.get(), m.last_line_x.get(), m.last_line_y.get()));
            *this.last_schematic.borrow_mut() = Some(schem.clone());
            (this.vt.get().use_schematic)(this, &schem, true);
            if this.select_plans.borrow().is_empty() {
                *this.last_schematic.borrow_mut() = None;
            }
            m.schematic_mode.set(false);
            m.mode.set(PlaceMode::none);
        } else if m.mode.get() == PlaceMode::rebuildSelect {
            this.rebuild_area(m.line_start_x.get(), m.line_start_y.get(), m.last_line_x.get(), m.last_line_y.get());
            m.mode.set(PlaceMode::none);
        } else if !Vars::player().dead() {
            let tile = this.tile_at(screen_x as f32, screen_y as f32);
            let mw = Core::input().mouse_world_xy(screen_x as f32, screen_y as f32);
            this.try_drop_items(tile.and_then(|t| t.build()), mw.x, mw.y);
        }

        // select some units
        this.select_units_rect();

        false
    }

    /// `longPress(float x, float y)`
    fn long_press(this: &InputHandler, x: f32, y: f32) -> bool {
        let m = Self::of(this);
        let state = Vars::state();
        let player = Vars::player();
        if state.is_menu() || player.dead() || this.locked() {
            return false;
        }

        // get tile on cursor
        let cursor = this.tile_at(x, y);

        if Core::scene().has_mouse_at(x, y) || m.schematic_mode.get() {
            return false;
        }

        // handle long tap when player isn't building
        if m.mode.get() == PlaceMode::none {
            let pos = Core::input().mouse_world_xy(x, y);

            if this.command_mode.get() {
                // long press begins rect selection.
                this.command_rect.set(true);
                this.command_rect_x.set(Core::input().mouse_world_x());
                this.command_rect_y.set(Core::input().mouse_world_y());
            } else if let Some(pay_unit) = player.unit().filter(|u| u.as_payloadc().is_some()) {
                let pay = pay_unit.as_payloadc().expect("payloadc");
                let target = Units::closest(player.team(), pos.x, pos.y, 8.0, |u| u.is_ai() && u.is_grounded() && pay.can_pickup_unit(u) && u.within_xy(pos.x, pos.y, u.hit_size() + 8.0));
                if let Some(target) = target {
                    *m.payload_target.borrow_mut() = Some(PayloadTarget::Unit(target));
                } else {
                    let build = Vars::world().build_world(pos.x, pos.y);

                    if let Some(build) = build.filter(|b| std::ptr::eq(b.team(), player.team()) && (pay.can_pickup_build(b) || b.get_payload().is_some_and(|p| pay.can_pickup_payload(&p)))) {
                        *m.payload_target.borrow_mut() = Some(PayloadTarget::Building(build));
                    } else if pay.has_payload() {
                        // drop off at position
                        *m.payload_target.borrow_mut() = Some(PayloadTarget::Pos(pos));
                    } else {
                        m.manual_shooting.set(true);
                        *m.target.borrow_mut() = None;
                    }
                }
            } else {
                m.manual_shooting.set(true);
                *m.target.borrow_mut() = None;
            }

            if !state.is_paused() {
                Fx::select().at(pos.x, pos.y);
            }
        } else {
            // ignore off-screen taps
            let Some(cursor) = cursor else { return false };
            let (cx, cy) = (cursor.x.get() as i32, cursor.y.get() as i32);

            // remove plan if it's there
            // long pressing enables line mode otherwise
            m.line_start_x.set(cx);
            m.line_start_y.set(cy);
            m.last_line_x.set(cx);
            m.last_line_y.set(cy);
            m.line_mode.set(true);

            if m.mode.get() == PlaceMode::breaking {
                if !state.is_paused() {
                    Fx::tap_block().at_rot(cursor.worldx(), cursor.worldy(), 1.0);
                }
            } else if let Some(block) = InputHandler::block() {
                this.update_line_to(cx, cy, cx, cy);
                if !state.is_paused() {
                    Fx::tap_block().at_rot(cursor.worldx() + block.block().offset.get(), cursor.worldy() + block.block().offset.get(), block.block().size.get() as f32);
                }
            }
        }

        false
    }

    /// `tap(float x, float y, int count, KeyCode button)`
    fn tap(this: &InputHandler, x: f32, y: f32, count: i32, _button: KeyCode) -> bool {
        let m = Self::of(this);
        let state = Vars::state();
        if state.is_menu() || m.line_mode.get() || this.locked() {
            return false;
        }

        let mw = Core::input().mouse_world_xy(x, y);
        let (worldx, worldy) = (mw.x, mw.y);

        // get tile on cursor
        let cursor = this.tile_at(x, y);

        // ignore off-screen taps
        let Some(cursor) = cursor else { return false };
        if Core::scene().has_mouse_at(x, y) {
            return false;
        }

        let player = Vars::player();
        Call::tile_tap(Some(player.clone()), Some(cursor.clone()));

        let linked = match cursor.build() {
            None => cursor.clone(),
            Some(b) => b.tile(),
        };

        if !player.dead() {
            Self::check_targets(this, worldx, worldy);
        }

        let (cx, cy) = (cursor.x.get() as i32, cursor.y.get() as i32);
        let block = InputHandler::block();

        // remove if plan present
        if Self::has_plan(this, &cursor) && !this.command_mode.get() {
            if let Some(p) = Self::get_plan_tile(this, &cursor) {
                Self::remove_plan(this, &p);
            }
        } else if m.mode.get() == PlaceMode::placing
            && this.is_placing()
            && block.is_some_and(|b| this.valid_place(cx, cy, b, this.rotation.get()) && !Self::check_overlap_placement(this, cx, cy, b))
        {
            // add to selection queue if it's a valid place position
            let block = block.expect("block");
            let plan = Rc::new(BuildPlan::new_config(cx, cy, this.rotation.get(), Some(block), block.block().next_config()));
            *m.last_placed.borrow_mut() = Some(plan.clone());
            this.select_plans.borrow_mut().push(plan);
        } else if m.mode.get() == PlaceMode::breaking && this.valid_break(linked.x.get() as i32, linked.y.get() as i32) && !Self::has_plan(this, &linked) {
            // add to selection queue if it's a valid BREAK position
            this.select_plans.borrow_mut().push(Rc::new(BuildPlan::new_remove(linked.x.get() as i32, linked.y.get() as i32)));
        } else if (this.command_mode.get() && !this.selected_units.borrow().is_empty()) || !this.command_buildings.borrow().is_empty() {
            // handle selecting units with command mode
            this.command_tap_queue(x, y, m.queue_command_mode.get());
        } else if this.command_mode.get() {
            this.tap_command_unit();
        } else if count == 3 && Vars::net().active() {
            Call::ping_location(Some(player.clone()), worldx, worldy, None);
        } else {
            // control units
            if count == 2 {
                // reset payload target
                *m.payload_target.borrow_mut() = None;

                // control a unit/block detected on first tap of double-tap
                let unit_tapped = m.unit_tapped.borrow().clone();
                let building_tapped = m.building_tapped.borrow().clone();
                if let Some(ut) = unit_tapped.filter(|u| state.rules.possession_allowed && u.is_ai() && std::ptr::eq(u.team(), player.team()) && !u.dead() && u.player_controllable()) {
                    Call::unit_control(Some(player.clone()), Some(ut));
                    this.recent_respawn_timer.set(1.0);
                } else if let (Some(bt), true) = (building_tapped, state.rules.possession_allowed) {
                    Call::building_control_select(Some(player.clone()), Some(bt));
                    this.recent_respawn_timer.set(1.0);
                } else if !this.check_config_tap() && !this.try_begin_mine(&cursor) {
                    this.tile_tapped(linked.build());
                }
                return false;
            }

            *m.unit_tapped.borrow_mut() = this.selected_unit();
            *m.building_tapped.borrow_mut() = this.selected_control_build();

            // prevent mining if placing/breaking blocks
            if !this.try_repair_derelict(&cursor)
                && !this.try_stop_mine()
                && !this.can_tap_player(worldx, worldy)
                && !this.check_config_tap()
                && !this.tile_tapped(linked.build())
                && m.mode.get() == PlaceMode::none
                && !Core::settings().get_bool("doubletapmine")
            {
                this.try_begin_mine(&cursor);
            }
        }

        false
    }

    /// `updateState()`
    fn update_state(this: &Rc<InputHandler>) {
        InputHandler::update_state_base(this);
        let m = Self::of(this);

        if Vars::state().is_menu() {
            this.select_plans.borrow_mut().clear();
            m.removals.borrow_mut().clear();
            m.mode.set(PlaceMode::none);
            m.manual_shooting.set(false);
            *m.payload_target.borrow_mut() = None;
        }
    }

    /// `reset()`
    fn reset(this: &Rc<InputHandler>) {
        InputHandler::reset_base(this);
        let m = Self::of(this);
        m.manual_shooting.set(false);
        m.down.set(false);
    }

    /// `getSyncedPlans(Seq<BuildPlan> out)`
    fn get_synced_plans(this: &InputHandler, out: &mut Vec<Rc<BuildPlan>>) {
        this.get_synced_plans_base(out);
        for plan in this.select_plans.borrow().iter() {
            if !plan.breaking.get() {
                out.push(plan.clone());
            }
        }
    }

    /// `update()`
    fn update(this: &Rc<InputHandler>) {
        InputHandler::update_base(this);
        let m = Self::of(this);
        let state = Vars::state();
        let player = Vars::player();
        let scene = Core::scene();
        let input = Core::input();

        let locked = this.locked();

        if !this.command_mode.get() {
            m.queue_command_mode.set(false);
        } else {
            m.mode.set(PlaceMode::none);
            m.schematic_mode.set(false);
        }

        // cannot rebuild and place at the same time
        let block = InputHandler::block();
        if block.is_some() {
            m.rebuild_mode.set(false);
        }

        if player.dead() {
            m.mode.set(PlaceMode::none);
            m.manual_shooting.set(false);
            *m.payload_target.borrow_mut() = None;
        }

        if locked || block.is_some() || scene.has_field() || Self::has_schematic(this) {
            this.command_mode.set(false);
        }

        // validate commanding units
        this.selected_units.borrow_mut().retain(|u| !(!u.allow_command() || !u.is_valid() || !std::ptr::eq(u.team(), player.team())));

        if !this.command_mode.get() {
            this.command_buildings.borrow_mut().clear();
            this.selected_units.borrow_mut().clear();
        }

        // zoom camera
        if !locked
            && !scene.has_keyboard()
            && !scene.has_scroll()
            && input.axis_tap(&Binding::zoom()).abs() > 0.0
            && !input.key_down_bind(&Binding::rotate_placed())
            && (input.key_down_bind(&Binding::diagonal_placement()) || ((!player.is_builder() || !this.is_placing() || !block.is_some_and(|b| b.block().rotate.get())) && this.select_plans.borrow().is_empty()))
        {
            Vars::renderer().scale_camera(input.axis_tap(&Binding::zoom()));
        }

        if !Core::settings().get_bool("keyboard") && !locked && !scene.has_keyboard() {
            // move camera around
            let cam_speed = 6.0;
            let mut delta = Vec2::new(input.axis_bind(&Binding::move_x()), input.axis_bind(&Binding::move_y()));
            delta.nor().scl(Time::get().delta * cam_speed);
            Core::camera().position.add(&delta);
            if !(delta.x == 0.0 && delta.y == 0.0) {
                *this.spectating.borrow_mut() = None;
            }
        }

        if Core::settings().get_bool("keyboard") {
            if input.key_release_bind(&Binding::select()) {
                player.set_shooting(false);
            }

            if player.shooting() && !this.can_shoot() {
                player.set_shooting(false);
            }
        }

        if !player.dead() && !state.is_paused() && !locked {
            Self::update_movement(this, &player.unit().expect("unit"));
        }

        // reset state when not placing
        if m.mode.get() == PlaceMode::none {
            m.line_mode.set(false);
        }

        if m.line_mode.get() && m.mode.get() == PlaceMode::placing && block.is_none() {
            m.line_mode.set(false);
        }

        // if there is no mode and there's a recipe, switch to placing
        if block.is_some() && m.mode.get() == PlaceMode::none {
            m.mode.set(PlaceMode::placing);
        }

        if block.is_none() && m.mode.get() == PlaceMode::placing {
            m.mode.set(PlaceMode::none);
        }

        // stop schematic when in block mode
        if block.is_some() {
            m.schematic_mode.set(false);
        }

        // stop select when not in schematic mode
        if !m.schematic_mode.get() && (m.mode.get() == PlaceMode::schematicSelect || m.mode.get() == PlaceMode::rebuildSelect) {
            m.mode.set(PlaceMode::none);
        }

        if !m.rebuild_mode.get() && m.mode.get() == PlaceMode::rebuildSelect {
            m.mode.set(PlaceMode::none);
        }

        if m.mode.get() == PlaceMode::schematicSelect || m.mode.get() == PlaceMode::rebuildSelect {
            m.last_line_x.set(this.raw_tile_x());
            m.last_line_y.set(this.raw_tile_y());
            Self::auto_pan(this);
        }

        // automatically switch to placing after a new recipe is selected
        if !same_block(m.last_block.get(), block) && m.mode.get() == PlaceMode::breaking && block.is_some() {
            m.mode.set(PlaceMode::placing);
            m.last_block.set(block);
        }

        if m.line_mode.get() {
            m.line_scale.set(Mathf::lerp_delta(m.line_scale.get(), 1.0, 0.1));

            // When in line mode, pan when near screen edges automatically
            if input.is_touched_pointer(0) {
                Self::auto_pan(this);
            }

            let (lx, ly) = (this.tile_x(input.mouse_x() as f32), this.tile_y(input.mouse_y() as f32));

            if (m.last_line_x.get() != lx || m.last_line_y.get() != ly) && this.is_placing() {
                m.last_line_x.set(lx);
                m.last_line_y.set(ly);
                this.update_line_to(m.line_start_x.get(), m.line_start_y.get(), lx, ly);
            }
        } else {
            this.line_plans.borrow_mut().clear();
            m.line_scale.set(0.0);
        }

        // remove place plans that have disappeared
        // (the one before a removed plan waits for the next frame, like in the original)
        let mut removals = m.removals.borrow_mut();
        let mut i = removals.len() as i32 - 1;
        while i >= 0 {
            if removals[i as usize].anim_scale.get() <= 0.0001 {
                removals.remove(i as usize);
                i -= 1;
            }
            i -= 1;
        }
        drop(removals);

        if player.shooting() && !player.dead() && player.unit().is_some_and(|u| u.actively_building() || u.mining()) {
            player.set_shooting(false);
        }
    }

    fn auto_pan(this: &InputHandler) {
        let m = Self::of(this);
        let input = Core::input();
        let (screen_x, screen_y) = (input.mouse_x() as f32, input.mouse_y() as f32);
        let graphics = Core::graphics();

        let (mut pan_x, mut pan_y) = (0.0, 0.0);

        if screen_x <= m.edge_pan {
            pan_x = -(m.edge_pan - screen_x);
        }

        if screen_x >= graphics.get_width() as f32 - m.edge_pan {
            pan_x = (screen_x - graphics.get_width() as f32) + m.edge_pan;
        }

        if screen_y <= m.edge_pan {
            pan_y = -(m.edge_pan - screen_y);
        }

        if screen_y >= graphics.get_height() as f32 - m.edge_pan {
            pan_y = (screen_y - graphics.get_height() as f32) + m.edge_pan;
        }

        let mut vector = Vec2::new(pan_x, pan_y);
        vector.scl(Core::camera().width / graphics.get_width() as f32);
        vector.limit(MAX_PAN_SPEED);
        *m.vector.borrow_mut() = vector;

        // pan view
        let cam = Core::camera();
        cam.position.x += vector.x;
        cam.position.y += vector.y;
    }

    /// `pan(float x, float y, float deltaX, float deltaY)`
    fn pan(this: &InputHandler, _x: f32, _y: f32, mut delta_x: f32, mut delta_y: f32) -> bool {
        let m = Self::of(this);
        let scene = Core::scene();
        if scene.has_dialog() || Core::settings().get_bool("keyboard") || this.locked() || this.command_rect.get() {
            return false;
        }

        let graphics = Core::graphics();
        let scale = Core::camera().width / graphics.get_width() as f32;
        delta_x *= scale;
        delta_y *= scale;

        // can't pan in line mode with one finger or while dropping items!
        if (m.line_mode.get() && !Core::input().is_touched_pointer(1)) || this.dropping_item.get() || m.schematic_mode.get() {
            return false;
        }

        // do not pan with manual shooting enabled
        if !m.down.get() || m.manual_shooting.get() {
            return false;
        }

        let ts = Vars::tilesize as f32;
        if m.selecting.get() {
            // pan all plans
            m.shift_delta_x.set(m.shift_delta_x.get() + delta_x);
            m.shift_delta_y.set(m.shift_delta_y.get() + delta_y);

            let shifted_x = (m.shift_delta_x.get() / ts) as i32;
            let shifted_y = (m.shift_delta_y.get() / ts) as i32;

            if shifted_x.abs() > 0 || shifted_y.abs() > 0 {
                for plan in this.select_plans.borrow().iter() {
                    if plan.breaking.get() {
                        continue; // don't shift removal plans
                    }
                    plan.x.set(plan.x.get() + shifted_x);
                    plan.y.set(plan.y.get() + shifted_y);
                }

                m.shift_delta_x.set(m.shift_delta_x.get() % ts);
                m.shift_delta_y.set(m.shift_delta_y.get() % ts);
            }
        } else {
            // pan player
            let cam = Core::camera();
            cam.position.x -= delta_x;
            cam.position.y -= delta_y;
            *this.spectating.borrow_mut() = None;
        }

        let cam = Core::camera();
        let (w, h) = (cam.width, cam.height);
        cam.position.clamp_rect(-w / 4.0, -h / 4.0, Vars::world().unit_width() as f32 + w / 4.0, Vars::world().unit_height() as f32 + h / 4.0);

        false
    }

    /// `panStop(float x, float y, int pointer, KeyCode button)`
    fn pan_stop(this: &InputHandler) -> bool {
        let m = Self::of(this);
        m.shift_delta_x.set(0.0);
        m.shift_delta_y.set(0.0);
        false
    }

    /// `zoom(float initialDistance, float distance)`
    fn zoom(this: &InputHandler, initial_distance: f32, distance: f32) -> bool {
        let m = Self::of(this);
        if Core::settings().get_bool("keyboard") {
            return false;
        }
        if m.last_zoom.get() < 0.0 {
            m.last_zoom.set(Vars::renderer().get_scale());
        }

        Vars::renderer().set_scale(distance / initial_distance * m.last_zoom.get());
        true
    }

    // endregion
    // region movement

    fn update_movement(this: &Rc<InputHandler>, unit: &Rc<dyn Unitc>) {
        let m = Self::of(this);
        let state = Vars::state();
        let player = Vars::player();

        let ty = unit.type_();

        let omni = ty.omni_movement.get();
        let allow_healing = ty.can_heal.get();
        let target = m.target.borrow().clone();
        let valid_heal_target = allow_healing
            && target.as_ref().is_some_and(|t| t.as_buildingc().is_some_and(|b| b.is_valid() && b.damaged() && std::ptr::eq(t.team(), unit.team()) && t.within_pos(&**unit, ty.range.get())));
        let boosted = unit.as_mechc().is_some() && unit.is_flying();
        // reset target if:
        //  - in the editor, or...
        //  - it's both an invalid standard target and an invalid heal target
        if (Units::invalidate_target_unit(target.as_deref(), &**unit, ty.range.get()) && !valid_heal_target) || state.is_editor() {
            *m.target.borrow_mut() = None;
        }

        *m.target_pos.borrow_mut() = Core::camera().position;

        let mut attract_dst = 15.0;
        let speed = unit.speed();
        let range = if unit.has_weapons() { unit.range() } else { 0.0 };
        let mouse_angle = unit.angle_to_xy(unit.aim_x(), unit.aim_y());
        let aim_cursor = omni && player.shooting() && ty.has_weapons() && !boosted && ty.face_target.get();

        if aim_cursor {
            unit.look_at(mouse_angle);
        } else {
            unit.look_at(unit.pref_rotation());
        }

        // validate payload, if it's a destroyed unit/building, remove it
        let invalid = match m.payload_target.borrow().as_ref() {
            Some(PayloadTarget::Unit(u)) => !u.is_valid(),
            Some(PayloadTarget::Building(b)) => !b.is_valid(),
            _ => false,
        };
        if invalid {
            *m.payload_target.borrow_mut() = None;
        }

        let payload_target = m.payload_target.borrow().clone();
        match (payload_target, unit.as_payloadc()) {
            (Some(pt), Some(pay)) => {
                *m.target_pos.borrow_mut() = pt.pos();
                attract_dst = 0.0;

                if unit.within_xy(pt.pos().x, pt.pos().y, 3.0 * Time::get().delta) {
                    let drop = pay.has_payload()
                        && match &pt {
                            PayloadTarget::Pos(_) => true,
                            PayloadTarget::Building(b) => std::ptr::eq(b.team(), player.team()) && pay.payloads().last().is_some_and(|p| b.accept_payload(b, p)),
                            PayloadTarget::Unit(_) => false,
                        };
                    if drop {
                        // vec -> dropping something
                        this.try_drop_payload();
                    } else if let PayloadTarget::Building(build) = &pt {
                        if std::ptr::eq(build.team(), unit.team()) {
                            // building -> picking building up
                            Call::request_build_payload(Some(player.clone()), Some(build.clone()));
                        }
                    } else if let PayloadTarget::Unit(other) = &pt {
                        if pay.can_pickup_unit(other) {
                            // unit -> picking unit up
                            Call::request_unit_payload(Some(player.clone()), Some(other.clone()));
                        }
                    }

                    *m.payload_target.borrow_mut() = None;
                }
            }
            _ => {
                *m.payload_target.borrow_mut() = None;
            }
        }

        let target_pos = *m.target_pos.borrow();
        let mut movement = Vec2::new(target_pos.x - player.x(), target_pos.y - player.y());
        movement.limit(speed);
        let vel = *unit.vel();
        let angle = Mathf::slerp(movement.angle(), vel.angle(), 0.05);
        movement.set_angle(angle);

        if player.within_xy(target_pos.x, target_pos.y, attract_dst) {
            movement.set_zero();
            let alpha = unit.speed() * ty.accel.get() / 2.0;
            unit.vel().approach_delta(&Vec2::ZERO, alpha);
        }

        let mut rect = Rect::new(0.0, 0.0, 0.0, 0.0);
        unit.hitbox(&mut rect);
        rect.grow(4.0);

        player.set_boosting(Vars::collisions().overlaps_tile(&rect, Some(&crate::entities::entity_collisions::EntityCollisions::solid)) || !unit.within_xy(target_pos.x, target_pos.y, 85.0));

        unit.move_pref(movement);
        *m.movement.borrow_mut() = movement;

        // update shooting if not building + not mining
        if !unit.actively_building() && unit.mine_tile().is_none() && !state.is_editor() {
            let input = Core::input();
            // autofire targeting
            if m.manual_shooting.get() {
                player.set_shooting(!boosted);
                player.set_mouse_x(input.mouse_world_x());
                player.set_mouse_y(input.mouse_world_y());
                unit.aim_clear(player.mouse_x(), player.mouse_y(), true);
            } else if m.target.borrow().is_none() {
                player.set_shooting(false);
                let blocked = unit.as_block_unitc().is_some_and(|u| u.tile().is_some_and(|t| t.as_control_block().is_some_and(|c| !c.should_auto_target())));
                if Core::settings().get_bool("autotarget") && !blocked {
                    if ty.can_attack.get() {
                        let (air, ground, mobile) = (ty.target_air.get(), ty.target_ground.get(), ty.target_buildings_mobile.get());
                        let t = Units::closest_target(unit.team(), unit.x(), unit.y(), range, |u| u.check_target(air, ground), |_| ground && mobile);
                        *m.target.borrow_mut() = t;
                    }

                    if allow_healing && m.target.borrow().is_none() {
                        let damaged = Vars::indexer().get_damaged(player.team());
                        let mut best: Option<Rc<dyn Buildingc>> = None;
                        let mut bd = f32::MAX;
                        for b in damaged.iter() {
                            let d = b.dst2_xy(unit.x(), unit.y());
                            if best.is_none() || d < bd {
                                bd = d;
                                best = Some(b.clone());
                            }
                        }
                        let t = best.and_then(|b| b.rc_teamc());
                        if t.as_ref().is_some_and(|t| !t.within_pos(&**unit, range)) {
                            *m.target.borrow_mut() = None;
                        } else {
                            *m.target.borrow_mut() = t;
                        }
                    }
                }

                // when not shooting, aim at mouse cursor
                // this may be a bad idea, aiming for a point far in front could work better, test it out
                unit.aim_clear(input.mouse_world_x(), input.mouse_world_y(), true);
            } else {
                let target = m.target.borrow().clone().expect("target");
                let predict = ty.weapons.borrow().iter().any(|w| w.predict_target.get());
                let intercept = if predict {
                    let bullet = ty.weapons.borrow().first().and_then(|w| w.weapon().bullet.get());
                    match (bullet, target.as_posc()) {
                        (Some(b), Some(tp)) => crate::entities::predict::Predict::intercept_bullet(&**unit, tp, crate::entities::bullet::bullet_type::BulletType::of(b)),
                        _ => Vec2::new(target.get_x(), target.get_y()),
                    }
                } else {
                    Vec2::new(target.get_x(), target.get_y())
                };

                player.set_mouse_x(intercept.x);
                player.set_mouse_y(intercept.y);
                player.set_shooting(!boosted);

                unit.aim_clear(player.mouse_x(), player.mouse_y(), true);
            }
        }

        unit.control_weapons(player.shooting() && !boosted);
    }

    // endregion
}

impl GestureListener for MobileGestures {
    fn tap(&mut self, x: f32, y: f32, count: i32, button: KeyCode) -> bool {
        self.input.upgrade().is_some_and(|i| MobileInput::tap(&i, x, y, count, button))
    }

    fn long_press(&mut self, x: f32, y: f32) -> bool {
        self.input.upgrade().is_some_and(|i| MobileInput::long_press(&i, x, y))
    }

    fn pan(&mut self, x: f32, y: f32, delta_x: f32, delta_y: f32) -> bool {
        self.input.upgrade().is_some_and(|i| MobileInput::pan(&i, x, y, delta_x, delta_y))
    }

    fn pan_stop(&mut self, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) -> bool {
        self.input.upgrade().is_some_and(|i| MobileInput::pan_stop(&i))
    }

    fn zoom(&mut self, initial_distance: f32, distance: f32) -> bool {
        self.input.upgrade().is_some_and(|i| MobileInput::zoom(&i, initial_distance, distance))
    }
}

impl InputProcessor for MobileProcessor {
    fn touch_down(&mut self, screen_x: i32, screen_y: i32, pointer: i32, button: KeyCode) -> bool {
        self.input.upgrade().is_some_and(|i| MobileInput::touch_down(&i, screen_x, screen_y, pointer, button))
    }

    fn touch_up(&mut self, screen_x: i32, screen_y: i32, pointer: i32, button: KeyCode) -> bool {
        self.input.upgrade().is_some_and(|i| MobileInput::touch_up(&i, screen_x, screen_y, pointer, button))
    }
}
