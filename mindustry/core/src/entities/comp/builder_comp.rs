// port of: Mindustry-160.8/core/src/mindustry/entities/comp/BuilderComp.java

//! Port notes: `plans` is a Java `Queue<BuildPlan>` of shared plans: a `VecDeque<Rc<BuildPlan>>` (same order).

use std::collections::VecDeque;
use std::rc::Rc;

/// the `plans` queue as an `Eachable` (Java passes the `Queue<BuildPlan>` itself)
struct PlanList(Vec<Rc<BuildPlan>>);

impl arc_core::util::eachable::Eachable<Rc<BuildPlan>> for PlanList {
    fn each(&self, cons: &mut dyn FnMut(&Rc<BuildPlan>)) {
        for p in &self.0 {
            cons(p);
        }
    }
}

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::math::angles::Angles;
use arc_core::math::mathf::{java_fmin, Mathf};
use crate::graphics::drawf::Drawf;
use crate::graphics::layer::Layer;
use crate::graphics::pal::Pal;
use arc_core::events::Events;
use arc_core::util::time::Time;
use crate::game::event_type::BuildSelectEvent;
use crate::world::blocks::construct_block::ConstructBuild;
use crate::world::build_::Build;
use mindustry_attrs::*;

use crate::content::blocks::Blocks;
use crate::entities::units::build_plan::BuildPlan;
use crate::game::team::Team;
use crate::gen_::*;
use crate::vars::Vars;
use crate::world::block::BlockT;

fn same(a: &'static dyn BlockT, b: &'static dyn BlockT) -> bool {
    std::ptr::addr_eq(a as *const dyn BlockT, b as *const dyn BlockT)
}

#[implements(Posc, Statusc, Teamc, Rotc)]
#[component]
pub struct BuilderComp {
    #[sync_local]
    #[init(VecDeque::with_capacity(1))]
    plans: VecDeque<Rc<BuildPlan>>,
    #[sync_local]
    #[init(true)]
    update_building: bool,

    #[transient]
    build_counter: f32,
    #[transient]
    last_active: Option<Rc<BuildPlan>>,
    #[transient]
    last_size: i32,

    #[transient]
    build_alpha: f32,
}

impl BuilderComp {
    /// `canBuild()`
    pub fn can_build<E: Unitc + ?Sized>(this: &E) -> bool {
        this.type_().build_speed.get() > 0.0 && this.build_speed_multiplier() > 0.0
    }

    /// `update()`
    pub fn update<E: Unitc + ?Sized>(this: &E) {
        this.update_build_logic();
    }

    /// `afterRead()`
    pub fn after_read<E: Builderc + ?Sized>(_this: &E) {
        // why would this happen? (`plans == null` cannot happen here: the queue is never null)
    }

    /// `validatePlans()`
    pub fn validate_plans<E: Builderc + ?Sized>(this: &E) {
        if this.plans().is_empty() {
            return;
        }
        let world = Vars::world();
        this.plans().retain(|plan| {
            let tile = world.tile(plan.x.get(), plan.y.get());
            let Some(tile) = tile else { return false };
            let pblock = plan.block.get();
            let build = tile.build();
            let is_same_derelict = build.as_ref().is_some_and(|b| {
                pblock.is_some_and(|pb| same(tile.block(), pb)) && b.tile_x() == plan.x.get() && b.tile_y() == plan.y.get() && std::ptr::eq(tile.team(), Team::derelict())
            });
            let remove = (plan.breaking.get() && same(tile.block(), Blocks::air()))
                || (!plan.breaking.get()
                    && ((build.as_ref().is_some_and(|b| b.rotation() == plan.rotation.get() && !is_same_derelict)) || !plan.block().rotate.get())
                    // the block must be the same, but not derelict and the same
                    && ((pblock.is_some_and(|pb| same(tile.block(), pb)) && !is_same_derelict)
                        // same floor or overlay
                        || pblock.is_some_and(|pb| {
                            (pb.is_overlay() && same(pb, tile.overlay())) || (pb.is_floor() && same(pb, tile.floor()))
                        })));
            !remove
        });
    }

    /// `updateBuildLogic()`
    pub fn update_build_logic<E: Unitc + ?Sized>(this: &E) {
        if this.type_().build_speed.get() <= 0.0 {
            return;
        }

        if !Vars::headless() {
            // visual activity update
            if this.last_active().is_some() && this.build_alpha() <= 0.01 {
                this.set_last_active(None);
            }

            this.set_build_alpha(Mathf::lerp_delta(this.build_alpha(), if this.actively_building() { 1.0 } else { 0.0 }, 0.15));
        }

        this.validate_plans();

        if !this.update_building() || !this.can_build() {
            return;
        }

        let state = Vars::state();
        let final_place_dst = if state.rules.infinite_resources { f32::MAX } else { this.type_().build_range.get() };
        let infinite = state.rules.infinite_resources || this.team().rules().infinite_resources;

        this.set_build_counter(this.build_counter() + Time::get().delta);
        if this.build_counter().is_nan() || this.build_counter().is_infinite() {
            this.set_build_counter(0.0);
        }
        this.set_build_counter(java_fmin(this.build_counter(), 10.0));

        let instant = state.rules.instant_build && state.rules.infinite_resources;

        // random attempt to fix a freeze that only occurs on Android
        let max_per_frame = if instant { this.plans().len() as i32 } else { 10 };
        let mut count = 0;

        let core = this.core();

        if core.is_none() && !infinite {
            return;
        }

        let me = this.rc_unitc().unwrap_or_else(|| panic!("ClassCastException: not a Unit"));
        let team = this.team();

        loop {
            let cond = (this.build_counter() >= 1.0 || instant) && count < max_per_frame && !this.plans().is_empty();
            count += 1;
            if !cond {
                break;
            }
            this.set_build_counter(this.build_counter() - 1.0);

            // find the next build plan
            if this.plans().len() > 1 {
                let mut total = 0;
                let size = this.plans().len();
                let mut best_dst = f32::MAX;
                let mut found_any = false;
                let mut best_index: i32 = -1;
                while total < size {
                    let plan = this.build_plan().expect("NullPointerException: plan");

                    let dst = arc_core::math::geom::position::Position::dst2_pos(&*plan, this.as_posc().expect("Posc"));
                    let within = dst <= final_place_dst * final_place_dst;
                    // if it's a valid plan within range, break out of the loop
                    if within && !Self::should_skip(this, &plan, core.as_ref()) {
                        found_any = true;
                        break;
                    } else if within && dst < best_dst {
                        // it's still bad, but at least it's within build radius
                        best_index = total as i32;
                        best_dst = dst;
                    }

                    let first = this.plans().pop_front().expect("plans");
                    this.plans().push_back(first);
                    total += 1;
                }

                // all the plans were useless, and the current one can't be reached. skip to the closest one, if applicable
                if !found_any && best_index > 0 && !this.within_pos(&*this.build_plan().expect("plan"), final_place_dst) {
                    // this is slow, but should be rare in practice
                    for _ in 0..best_index {
                        let first = this.plans().pop_front().expect("plans");
                        this.plans().push_back(first);
                    }
                }
            }

            let current = this.build_plan().expect("NullPointerException: plan");
            let tile = current.tile().expect("NullPointerException: tile");

            this.set_last_active(Some(current.clone()));
            this.set_build_alpha(1.0);
            if current.breaking.get() {
                this.set_last_size(tile.block().size.get());
            }

            if !this.within_pos(&*tile, final_place_dst) {
                continue;
            }

            if !Vars::headless() {
                Vars::control().sound.loop_pos(&crate::gen_::Sounds::loopBuild(), &*tile, 1.3);
            }

            let allow_build_current = current.block.get().is_some_and(|b| {
                state.is_editor()
                    || (state.rules.waves && std::ptr::eq(team, state.rules.wave_team) && b.is_visible())
                    || (crate::ctype::unlockable_content::UnlockableExt::unlocked_now_host(b) && b.environment_buildable() && b.is_placeable())
            });

            let construct = tile.build().and_then(|b| b.find_class::<ConstructBuild>().map(|_| b.clone()));
            match &construct {
                None => {
                    if !current.initialized.get() && !current.breaking.get() && Build::valid_place_ignore_units(current.block(), team, current.x.get(), current.y.get(), current.rotation.get(), true, true) && allow_build_current {
                        if Build::check_no_unit_overlap(current.block(), current.x.get(), current.y.get()) {
                            let block = current.block();
                            let has_all = infinite
                                || current.is_rotation(team)
                                // derelict repair
                                || (std::ptr::eq(tile.team(), Team::derelict()) && same(tile.block(), block) && tile.build().is_some() && tile.block().allow_derelict_repair.get() && state.rules.derelict_repair)
                                // make sure there's at least 1 item of each type first
                                || {
                                    let core = core.as_ref().expect("NullPointerException: core");
                                    let items = core.items();
                                    let items = items.as_ref().expect("NullPointerException: items");
                                    !block.requirements.borrow().iter().any(|i| !items.has_amount(i.item, Mathf::round(i.amount as f32 * state.rules.build_cost_multiplier).min(1)))
                                };

                            if has_all {
                                crate::gen_::Call::begin_place(Some(me.clone()), Some(block), Some(team), current.x.get(), current.y.get(), current.rotation.get(), if block.instant_build.get() { current.config.borrow().clone() } else { None });

                                if !Vars::net().client() && block.instant_build.get() {
                                    this.plans().pop_front();
                                    continue;
                                }
                            } else {
                                current.stuck.set(true);
                            }
                        } else {
                            // there's a unit blocking the plan, skip it
                            let first = this.plans().pop_front().expect("plans");
                            this.plans().push_back(first);
                            continue;
                        }
                    } else if !current.initialized.get() && current.breaking.get() && Build::valid_break(team, current.x.get(), current.y.get()) {
                        crate::gen_::Call::begin_break(Some(me.clone()), Some(team), current.x.get(), current.y.get());
                    } else {
                        this.plans().pop_front();
                        continue;
                    }
                }
                Some(cbuild) => {
                    let cb = cbuild.find_class::<ConstructBuild>().expect("ConstructBuild");
                    if (!std::ptr::eq(tile.team(), team) && !std::ptr::eq(tile.team(), Team::derelict()))
                        || (!current.breaking.get() && (!current.block.get().is_some_and(|b| same(cb.current.get(), b)) || !tile.build().is_some_and(|b| std::ptr::addr_eq(Rc::as_ptr(&b), Rc::as_ptr(cbuild)))))
                    {
                        this.plans().pop_front();
                        continue;
                    }
                }
            }

            let construct = tile.build().and_then(|b| b.find_class::<ConstructBuild>().map(|_| b.clone()));
            if construct.is_some() && !current.initialized.get() {
                Events::fire(&BuildSelectEvent { tile: tile.clone(), team, builder: me.clone(), breaking: current.breaking.get() });
                current.initialized.set(true);
            }

            // if there is no core to build with or no build entity, stop building!
            let Some(entity_rc) = construct else { continue };
            let entity = entity_rc.find_class::<ConstructBuild>().expect("ConstructBuild");

            let bs = 1.0 / entity.build_cost.get() * this.type_().build_speed.get() * this.build_speed_multiplier() * Vars::state().rules.build_speed(team);

            // otherwise, update it.
            if current.breaking.get() {
                ConstructBuild::deconstruct(&*entity_rc, &me, core.as_ref(), bs);
            } else if allow_build_current {
                // only allow building unlocked blocks
                ConstructBuild::construct(&*entity_rc, &me, core.as_ref(), bs, current.config.borrow().clone());
            }

            current.stuck.set(Mathf::equal(current.progress.get(), entity.progress.get()));
            current.progress.set(entity.progress.get());
        }
    }

    /// `shouldSkip(BuildPlan plan, Building core)`: whether this plan should be skipped, in favor of the next one.
    pub fn should_skip<E: Unitc + ?Sized>(this: &E, plan: &BuildPlan, core: Option<&Rc<dyn Buildingc>>) -> bool {
        let state = Vars::state();
        if state.rules.infinite_resources || this.team().rules().infinite_resources || plan.breaking.get() || core.is_none() || plan.is_rotation(this.team()) || plan.is_derelict_repair() {
            return false;
        }
        let core = core.expect("core");
        let items = core.items();
        let items = items.as_ref().expect("NullPointerException: items");
        let block = plan.block();

        (plan.stuck.get() && !items.has_stacks(&block.requirements.borrow()))
            || block.requirements.borrow().iter().any(|i| !items.has_amount(i.item, i.amount.min(15)) && Mathf::round(i.amount as f32 * state.rules.build_cost_multiplier) > 0)
    }

    /// `removeBuild(int x, int y, boolean breaking)`
    pub fn remove_build<E: Builderc + ?Sized>(this: &E, x: i32, y: i32, breaking: bool) {
        // remove matching plan
        let idx = this.plans().iter().position(|req| req.breaking.get() == breaking && req.x.get() == x && req.y.get() == y);
        if let Some(idx) = idx {
            this.plans().remove(idx);
        }
    }

    /// Return whether this builder's place queue contains items.
    /// `isBuilding()`
    pub fn is_building<E: Builderc + ?Sized>(this: &E) -> bool {
        !this.plans().is_empty()
    }

    /// Clears the placement queue.
    /// `clearBuilding()`
    pub fn clear_building<E: Builderc + ?Sized>(this: &E) {
        this.plans().clear();
    }

    /// Add another build plans to the tail of the queue, if it doesn't exist there yet.
    /// `addBuild(BuildPlan place)`
    pub fn add_build<E: Unitc + ?Sized>(this: &E, place: Rc<BuildPlan>) {
        this.add_build_tail(place, true);
    }

    /// Add another build plans to the queue, if it doesn't exist there yet.
    /// `addBuild(BuildPlan place, boolean tail)`
    pub fn add_build_tail<E: Unitc + ?Sized>(this: &E, place: Rc<BuildPlan>, tail: bool) {
        if !this.can_build() {
            return;
        }

        let replace = this.plans().iter().position(|plan| plan.x.get() == place.x.get() && plan.y.get() == place.y.get());
        if let Some(i) = replace {
            // `plans.remove(replace)`: identity
            this.plans().remove(i);
        }

        if let Some(tile) = Vars::world().tile(place.x.get(), place.y.get()) {
            if let Some(b) = tile.build() {
                if let Some(cons) = b.find_class::<crate::world::blocks::construct_block::ConstructBuild>() {
                    place.progress.set(cons.progress.get());
                }
            }
        }

        if tail {
            this.plans().push_back(place);
        } else {
            this.plans().push_front(place);
        }
    }

    /// `activelyBuilding()`
    pub fn actively_building<E: Unitc + ?Sized>(this: &E) -> bool {
        // not actively building when not near the build plan
        if this.is_building() {
            let plan = this.build_plan();
            let state = Vars::state();
            let range = if state.rules.infinite_resources { f32::MAX } else { this.type_().build_range.get() };
            if !state.is_editor() && plan.as_ref().is_some_and(|p| !this.within_pos(&**p, range)) {
                return false;
            }
        }
        this.is_building() && this.update_building()
    }

    /// @return the build plan currently active, or the one at the top of the queue.
    /// `drawPlan(BuildPlan plan, float alpha)`
    pub fn draw_plan<E: Unitc + Builderc + ?Sized>(this: &E, plan: &Rc<BuildPlan>, alpha: f32) {
        plan.anim_scale.set(1.0);
        let Some(input) = Vars::control().input.borrow().clone() else { return };
        if plan.breaking.get() {
            input.draw_breaking_plan(plan);
        } else {
            let b = plan.block();
            b.block().draw_plan_alpha(plan, &*input.all_plans, crate::world::build_::Build::valid_place(b, this.team(), plan.x.get(), plan.y.get(), plan.rotation.get()) || input.plan_matches(plan), alpha);
        }
    }

    /// `drawPlanTop(BuildPlan plan, float alpha)`
    pub fn draw_plan_top<E: Unitc + Builderc + ?Sized>(this: &E, plan: &Rc<BuildPlan>, alpha: f32) {
        if !plan.breaking.get() {
            Draw::reset();
            Draw::mixcol_a(&Color::white, 0.24 + Mathf::absin(Time::get().global_time, 6.0, 0.28));
            Draw::alpha(alpha);
            let plans: Vec<Rc<BuildPlan>> = this.plans().iter().cloned().collect();
            plan.block().block().draw_plan_config_top(plan, &PlanList(plans));
        }
    }

    /// `drawBuilding()`
    pub fn draw_building<E: Unitc + Builderc + ?Sized>(this: &E) {
        // TODO make this more generic so it works with builder "weapons"
        let active = this.actively_building();
        if !active && this.last_active().is_none() {
            return;
        }

        Draw::z(Layer::flyingUnit);

        let plan = if active { this.build_plan() } else { this.last_active() };
        let Some(plan) = plan else { return };
        let tile = plan.tile();
        let core = this.team().core();

        let ty = this.type_();
        let range = if Vars::state().rules.infinite_resources { f32::MAX } else { ty.build_range.get() };
        if tile.is_none() || !this.within_xy(plan.drawx(), plan.drawy(), range) {
            return;
        }
        let tile = tile.unwrap();

        // draw remote plans.
        if core.is_some() && active && !this.is_local() && (tile.block() as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::construct_block::ConstructBlock>().is_none() && !Vars::state().is_paused() {
            Draw::z(Layer::plans - 1.0);
            Self::draw_plan(this, &plan, 0.5);
            Self::draw_plan_top(this, &plan, 0.5);
            Draw::z(Layer::flyingUnit);
        }

        if ty.draw_build_beam.get() {
            let focus_len = ty.build_beam_offset.get() + Mathf::absin(Time::get().time, 3.0, 0.6);
            let px = this.x() + Angles::trnsx(this.rotation(), focus_len);
            let py = this.y() + Angles::trnsy(this.rotation(), focus_len);

            Self::draw_building_beam(this, px, py);
        }
    }

    /// `drawBuildingBeam(float px, float py)`
    pub fn draw_building_beam<E: Unitc + Builderc + ?Sized>(this: &E, px: f32, py: f32) {
        let active = this.actively_building();
        if !active && this.last_active().is_none() {
            return;
        }

        Draw::z(Layer::flyingUnit);

        let Some(plan) = (if active { this.build_plan() } else { this.last_active() }) else { return };
        let tile = Vars::world().tile(plan.x.get(), plan.y.get());
        let ty = this.type_();
        let range = if Vars::state().rules.infinite_resources { f32::MAX } else { ty.build_range.get() };

        let Some(tile) = tile else { return };
        if !this.within_xy(plan.drawx(), plan.drawy(), range) {
            return;
        }

        let size = if plan.breaking.get() {
            if active { tile.block().size.get() } else { this.last_size() }
        } else {
            plan.block().size.get()
        };
        let (tx, ty_) = (plan.drawx(), plan.drawy());

        Lines::stroke_color(1.0, &if plan.breaking.get() { Pal::remove } else { Pal::accent });
        Draw::z(Layer::buildBeam);

        Draw::alpha(this.build_alpha());

        let is_construct = tile.build().is_some_and(|b| b.find_class::<crate::world::blocks::construct_block::ConstructBuild>().is_some());
        if !active && !is_construct {
            Fill::square(plan.drawx(), plan.drawy(), (size * Vars::tilesize) as f32 / 2.0);
        }

        Drawf::build_beam(px, py, tx, ty_, (Vars::tilesize * size) as f32 / 2.0);

        Fill::square_rot(px, py, 1.8 + Mathf::absin(Time::get().time, 2.2, 1.1), this.rotation() + 45.0);

        Draw::reset();
        Draw::z(Layer::flyingUnit);
    }

    /// `buildPlan()`
    pub fn build_plan<E: Builderc + ?Sized>(this: &E) -> Option<Rc<BuildPlan>> {
        this.plans().front().cloned()
    }
}
