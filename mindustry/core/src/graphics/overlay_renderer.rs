// port of: Mindustry-160.8/core/src/mindustry/graphics/OverlayRenderer.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::math::angles::Angles;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;

use crate::game::event_type::{CoreChangeEvent, WorldLoadEvent};
use crate::game::team::Team;
use crate::gen_::{Buildingc, Groups, Unitc};
use crate::graphics::pal::Pal;
use crate::graphics::voronoi::Voronoi;
use crate::input::binding::Binding;
use crate::vars::Vars;

const INDICATOR_LENGTH: f32 = 14.0;
const SPAWNER_MARGIN: f32 = Vars::tilesize as f32 * 11.0;

#[derive(Clone)]
struct CoreEdge {
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    t1: &'static Team,
    t2: &'static Team,
}

impl CoreEdge {
    #[allow(clippy::if_same_then_else)]
    fn displayed(&self) -> Option<&'static Team> {
        let player_team = Vars::player().team();
        if std::ptr::eq(self.t1, self.t2) {
            None
        } else if std::ptr::eq(self.t1, player_team) {
            Some(self.t2)
        } else if std::ptr::eq(self.t2, player_team) {
            Some(self.t1)
        } else if self.t2.id == 0 {
            Some(self.t1)
        } else if self.t1.id < self.t2.id && self.t1.id != 0 {
            Some(self.t1)
        } else {
            Some(self.t2)
        }
    }
}

/// `Sized` (a unit or a building)
#[derive(Clone)]
enum Sel {
    Unit(Rc<dyn Unitc>),
    Build(Rc<dyn Buildingc>),
}

impl Sel {
    fn x(&self) -> f32 {
        match self {
            Sel::Unit(u) => u.x(),
            Sel::Build(b) => b.x(),
        }
    }
    fn y(&self) -> f32 {
        match self {
            Sel::Unit(u) => u.y(),
            Sel::Build(b) => b.y(),
        }
    }
    fn hit_size(&self) -> f32 {
        match self {
            Sel::Unit(u) => u.hit_size(),
            Sel::Build(b) => b.hit_size(),
        }
    }
}

struct State {
    build_fade: Cell<f32>,
    unit_fade: Cell<f32>,
    last_select: RefCell<Option<Sel>>,
    cedges: RefCell<Vec<CoreEdge>>,
    updated_cores: Cell<bool>,
}

/// `OverlayRenderer`
pub struct OverlayRenderer {
    s: Rc<State>,
}

impl Default for OverlayRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl OverlayRenderer {
    /// `new OverlayRenderer()`
    pub fn new() -> OverlayRenderer {
        let s = Rc::new(State { build_fade: Cell::new(0.0), unit_fade: Cell::new(0.0), last_select: RefCell::new(None), cedges: RefCell::new(Vec::new()), updated_cores: Cell::new(false) });

        let s1 = s.clone();
        std::mem::forget(Events::on(move |_: &WorldLoadEvent| s1.updated_cores.set(true)));
        let s2 = s.clone();
        std::mem::forget(Events::on(move |_: &CoreChangeEvent| s2.updated_cores.set(true)));

        OverlayRenderer { s }
    }

    fn update_core_edges(&self) {
        if !self.s.updated_cores.get() {
            return;
        }

        self.s.updated_cores.set(false);
        self.s.cedges.borrow_mut().clear();

        let mut pos: Vec<Vec2> = Vec::new();
        let mut teams: Vec<Rc<dyn Buildingc>> = Vec::new();
        for data in Vars::state().teams.active.borrow().iter() {
            if !data.team.rules().protect_cores {
                continue;
            }

            for b in data.cores.borrow().iter() {
                teams.push(b.clone());
                pos.push(Vec2::new(b.x(), b.y()));
            }
        }

        if pos.is_empty() {
            return;
        }

        // if this is laggy, it could be shoved in another thread.
        let world = Vars::world();
        let result = Voronoi::generate(&pos, 0.0, world.unit_width() as f32, 0.0, world.unit_height() as f32);
        for edge in result.iter() {
            self.s.cedges.borrow_mut().push(CoreEdge {
                x1: edge.x1,
                y1: edge.y1,
                x2: edge.x2,
                y2: edge.y2,
                t1: teams[edge.site1 as usize].team(),
                t2: teams[edge.site2 as usize].team(),
            });
        }
    }

    /// `drawBottom()`
    pub fn draw_bottom(&self) {
        let Some(input) = Vars::control().input_opt() else { return };

        if Vars::renderer().show_other_build_plans.get() {
            input.draw_other_build_plans();
        }

        let player = Vars::player();
        if player.dead() {
            return;
        }

        if player.is_builder() {
            input.draw_build_plans();
        }

        (input.vt.get().draw_bottom)(&input);
    }

    /// `drawTop()`
    pub fn draw_top(&self) {
        let player = Vars::player();
        let state = Vars::state();
        let camera = Core::camera();
        let mut rect = Rect::default();

        if !player.dead() && Vars::ui().hudfrag.borrow().as_ref().is_some_and(|h| h.shown()) {
            if Core::settings().get_bool("playerindicators") {
                for p in Groups::player().iter() {
                    if !Rc::ptr_eq(&(p.clone() as Rc<dyn crate::gen_::Playerc>), &player) && std::ptr::eq(player.team(), p.team()) {
                        rect.set_size(camera.width * 0.9, camera.height * 0.9).set_center(camera.position.x, camera.position.y);
                        if !Rect::contains_point_static(rect.x, rect.y, rect.width, rect.height, p.x(), p.y()) {
                            let mut v1 = Vec2::new(p.x(), p.y());
                            v1.sub_xy(player.x(), player.y()).set_length(INDICATOR_LENGTH);

                            Lines::stroke_color(2.0, &player.team().color.get());
                            Lines::line_angle(player.x() + v1.x, player.y() + v1.y, v1.angle(), 4.0);
                            Draw::reset();
                        }
                    }
                }
            }

            if Core::settings().get_bool("indicators") && !state.rules.fog {
                Groups::unit().each(|unit| {
                    rect.set_size(camera.width * 0.9, camera.height * 0.9).set_center(camera.position.x, camera.position.y);
                    if !unit.is_local() && !std::ptr::eq(unit.team(), player.team()) && !Rect::contains_point_static(rect.x, rect.y, rect.width, rect.height, unit.x(), unit.y()) {
                        let mut v1 = Vec2::new(unit.x(), unit.y());
                        v1.sub_xy(player.x(), player.y()).set_length(INDICATOR_LENGTH);

                        Lines::stroke_color(1.0, &unit.team().color.get());
                        Lines::line_angle(player.x() + v1.x, player.y() + v1.y, v1.angle(), 3.0);
                        Draw::reset();
                    }
                });
            }
        }

        let Some(input) = Vars::control().input_opt() else { return };

        let mut select: Option<Sel> = input.selected_unit().map(Sel::Unit);
        if select.is_none() {
            select = input.selected_control_build().map(Sel::Build);
        }
        if !Core::input().key_down_bind(&Binding::control()) || !state.rules.possession_allowed {
            select = None;
        }

        self.s.unit_fade.set(Mathf::lerp_delta(self.s.unit_fade.get(), if select.is_some() { 1.0 } else { 0.0 }, 0.1));

        if select.is_some() {
            *self.s.last_select.borrow_mut() = select.clone();
        }
        if select.is_none() {
            select = self.s.last_select.borrow().clone();
        }
        if let Some(select) = select {
            let ai_or_build = match &select {
                Sel::Unit(u) => u.is_ai(),
                Sel::Build(_) => true,
            };
            if ai_or_build {
                Draw::mixcol_a(&Pal::accent, 1.0);
                Draw::alpha(self.s.unit_fade.get());
                let block_unit = if let Sel::Unit(u) = &select { u.as_block_unitc().map(|b| b.tile()) } else { None };
                let build: Option<Rc<dyn Buildingc>> = match &select {
                    Sel::Build(b) => Some(b.clone()),
                    Sel::Unit(_) => block_unit.clone().flatten(),
                };
                let region = match &build {
                    Some(b) => crate::ctype::unlockable_content::UnlockableExt::unlockable_part(b.block()).full_icon.borrow().clone().unwrap_or_default(),
                    None => Core::atlas().white(),
                };

                if block_unit.is_some() {
                    Draw::rect_region(&region, select.x(), select.y());
                }

                for i in 0..4 {
                    let rot = i as f32 * 90.0 + 45.0 + (-Time::get().time) % 360.0;
                    let length = select.hit_size() * 1.5 + (self.s.unit_fade.get() * 2.5);
                    Draw::rect_name_rot_wh("select-arrow", select.x() + Angles::trnsx(rot, length), select.y() + Angles::trnsy(rot, length), length / 1.9, length / 1.9, rot - 135.0);
                }

                Draw::reset();
            }
        }

        // draw config selected block
        if input.config.is_shown() {
            if let Some(tile) = input.config.get_selected() {
                tile.draw_configure();
            }
        }

        if !player.dead() {
            (input.vt.get().draw_top)(&input);
        }
        input.draw_unit_selection();

        if player.dead() {
            return; // dead players don't draw
        }

        self.s.build_fade.set(Mathf::lerp_delta(self.s.build_fade.get(), if input.is_placing() || input.is_using_schematic() { 1.0 } else { 0.0 }, 0.06));

        Draw::reset();
        Lines::stroke(self.s.build_fade.get() * 2.0);

        if self.s.build_fade.get() > 0.005 {
            if state.rules.polygon_core_protection {
                self.update_core_edges();
                Draw::color_c(&Pal::accent);

                for i in 0..2 {
                    let offset = if i == 0 { -2.0 } else { 0.0 };
                    for edge in self.s.cedges.borrow().iter() {
                        if let Some(displayed) = edge.displayed() {
                            if i == 0 {
                                Draw::color_c(&Color::darkGray);
                            } else {
                                let mut c = displayed.color.get();
                                c.lerp(&Pal::accent, Mathf::absin(Time::get().time, 10.0, 0.2));
                                Draw::color_c(&c);
                            }
                            Lines::line(edge.x1, edge.y1 + offset, edge.x2, edge.y2 + offset);
                        }
                    }
                }

                Draw::color();
            } else {
                let mut r1 = Rect::default();
                let mut r2 = Rect::default();
                let state = Vars::state();
                let mut cores = Vec::new();
                state.teams.each_enemy_core(player.team(), |core| cores.push(core.clone()));
                for core in cores {
                    // it must be clear that there is a core here.
                    let br = Vars::state().rules.build_radius(core.team());
                    if /* core.wasVisible && */ br > 0.0 && Core::camera().bounds(&mut r1).overlaps(r2.set_centered(core.x(), core.y(), br * 2.0)) {
                        Draw::color_c(&Color::darkGray);
                        Lines::circle(core.x(), core.y() - 2.0, br);
                        let mut c = Pal::accent;
                        c.lerp(&core.team().color.get(), 0.5 + Mathf::absin(Time::get().time, 10.0, 0.5));
                        Draw::color_c(&c);
                        Lines::circle(core.x(), core.y(), br);
                    }
                }
            }
        }

        Lines::stroke(2.0);
        let mut c = Color::gray;
        c.lerp(&Color::lightGray, Mathf::absin(Time::get().time, 8.0, 1.0));
        Draw::color_c(&c);

        let state = Vars::state();
        if state.has_spawns() {
            for tile in Vars::spawner().get_spawns().iter() {
                if arc_core::math::geom::position::Position::within_xy(&**tile, player.x(), player.y(), state.rules.drop_zone_radius + SPAWNER_MARGIN) {
                    Draw::alpha(Mathf::clamp01(1.0 - (arc_core::math::geom::position::Position::dst_pos(&*player, &**tile) - state.rules.drop_zone_radius) / SPAWNER_MARGIN));
                    Lines::dash_circle(tile.worldx(), tile.worldy(), state.rules.drop_zone_radius);
                }
            }
        }

        Draw::reset();

        // draw selected block
        if crate::input::input_handler::InputHandler::block().is_none() && !Core::scene().has_mouse() {
            let vec = Core::input().mouse_world_xy((input.vt.get().get_mouse_x)(&input), (input.vt.get().get_mouse_y)(&input));
            if let Some(build) = Vars::world().build_world(vec.x, vec.y) {
                if std::ptr::eq(build.team(), player.team()) {
                    build.draw_select();
                    if !build.enabled() && build.block().draw_disabled.get() {
                        build.draw_disabled();
                    }

                    if Core::input().key_down_bind(&Binding::rotate_placed()) && build.block().rotate.get() && build.block().quick_rotate.get() && build.interactable(player.team()) {
                        Vars::control().input().draw_arrow(build.block(), build.tile_x(), build.tile_y(), build.rotation(), true);
                        Draw::color_ca(&Pal::accent, 0.3 + Mathf::absin_time(4.0, 0.2));
                        Fill::square(build.x(), build.y(), build.block().size.get() as f32 * Vars::tilesize as f32 / 2.0);
                        Draw::color();
                    }
                }
            }
        }

        (input.vt.get().draw_over_select)(&input);

        if let Some(crate::ui::fragments::placement_fragment::Hovered::Unit(unit)) = Vars::ui().hudfrag.borrow().as_ref().and_then(|h| h.blockfrag.hover()) {
            let ctrl = unit.controller();
            if let Some(ai) = (*ctrl).controller_any().downcast_ref::<crate::ai::types::logic_ai::LogicAI>() {
                let b = ai.controller.borrow().clone();
                if let Some(build) = b {
                    if build.is_valid() && (Vars::state().is_editor() || !build.block().privileged.get()) {
                        let ts = Vars::tilesize as f32;
                        crate::graphics::drawf::Drawf::square(build.x(), build.y(), build.block().size.get() as f32 * ts / 2.0 + 2.0);
                        if !unit.within_xy(build.x(), build.y(), unit.hit_size() * 2.0) {
                            crate::graphics::drawf::Drawf::arrow(unit.x(), unit.y(), build.x(), build.y(), unit.hit_size() * 2.0, 4.0);
                        }
                    }
                }
            }
        }

        // draw selection overlay when dropping item
        if input.is_dropping_item() {
            let v = Core::input().mouse_world_xy((input.vt.get().get_mouse_x)(&input), (input.vt.get().get_mouse_y)(&input));
            let size = 8.0;
            if let Some(unit) = player.unit() {
                {
                    let item = unit.item();
                    if let Some(icon) = crate::ctype::unlockable_content::UnlockableExt::unlockable_part(item).full_icon.borrow().clone() {
                        Draw::rect_wh(&icon, v.x, v.y, size, size);
                    }
                    Draw::color_c(&Pal::accent);
                    Lines::circle(v.x, v.y, 6.0 + Mathf::absin(Time::get().time, 5.0, 1.0));
                    Draw::reset();

                    if let Some(build) = Vars::world().build_world(v.x, v.y) {
                        let amount = unit.stack().amount;
                        if input.can_drop_item()
                            && build.interactable(player.team())
                            && build.accept_stack(item, amount, Some(&*unit as &dyn crate::gen_::Teamc)) > 0
                            && player.within_pos(&*build, Vars::itemTransferRange)
                            && input.can_deposit_item(&*build)
                        {
                            let invalid = !build.allow_deposit();
                            let ts = Vars::tilesize as f32;

                            Lines::stroke_color(3.0, &Pal::gray);
                            Lines::square(build.x(), build.y(), build.block().size.get() as f32 * ts / 2.0 + 3.0 + Mathf::absin(Time::get().time, 5.0, 1.0));
                            Lines::stroke_color(1.0, if invalid { &Pal::remove } else { &Pal::place });
                            Lines::square(build.x(), build.y(), build.block().size.get() as f32 * ts / 2.0 + 2.0 + Mathf::absin(Time::get().time, 5.0, 1.0));
                            Draw::reset();

                            if invalid {
                                build.block().draw_place_text(&Core::bundle().get("bar.onlycoredeposit"), build.tile_x(), build.tile_y(), false);
                            }
                        }
                    }
                }
            }
        }
            }

    /// `checkApplySelection(Unit u)`
    pub fn check_apply_selection(&self, u: &dyn Unitc) {
        let last = self.s.last_select.borrow();
        if self.s.unit_fade.get() > 0.001 && last.as_ref().is_some_and(|l| match l { Sel::Unit(lu) => std::ptr::addr_eq(Rc::as_ptr(lu), u as *const dyn Unitc), _ => false }) {
            let mut prev = Draw::get_mix_color();
            let target = if prev.a > 0.001 {
                prev.lerp(&Pal::accent, self.s.unit_fade.get());
                prev
            } else {
                Pal::accent
            };
            Draw::mixcol_a(&target, self.s.unit_fade.get().max(prev.a));
        }
    }
}
