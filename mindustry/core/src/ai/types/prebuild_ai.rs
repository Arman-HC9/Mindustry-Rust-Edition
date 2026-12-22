// port of: Mindustry-160.8/core/src/mindustry/ai/types/PrebuildAI.java

//! Port note: the Java source says "don't use this yet, it's not functional!". It is ported as it is.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use arc_core::math::mathf::Mathf;

use crate::entities::units::ai_controller::{AIController, AIControllerT, AIControllerVt};
use crate::entities::units::build_plan::BuildPlan;
use crate::game::teams::BlockPlan;
use crate::type_::category::Category;
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::construct_block::ConstructBuild;
use crate::world::build_::Build;
use crate::world::tile::Tile;
use crate::gen_::{Buildingc, Unitc};

/// `priorities[Category.ordinal()]`
fn priority(category: Category) -> f32 {
    match category {
        Category::production => 11.0,
        Category::distribution => 10.0,
        Category::liquid => 9.0,
        Category::crafting => 8.0,
        _ => 0.0,
    }
}

/// `PrebuildAI`
pub struct PrebuildAI {
    pub base: AIController,
    last_plan: RefCell<Option<BlockPlan>>,
    collect_block: Cell<Option<&'static dyn BlockT>>,
    collecting_items: Cell<bool>,
    mining: Cell<bool>,
    last_target_item: Cell<Option<&'static Item>>,
    ore: RefCell<Option<Rc<Tile>>>,
}

crate::impl_ai_controller!(PrebuildAI, base, PrebuildAI::VT);

impl Default for PrebuildAI {
    fn default() -> Self {
        Self::new_part()
    }
}

impl PrebuildAI {
    pub const VT: AIControllerVt = AIControllerVt { update_movement: Self::update_movement, ..AIController::VT };

    pub fn new_part() -> Self {
        Self {
            base: AIController::new_part(),
            last_plan: RefCell::new(None),
            collect_block: Cell::new(None),
            collecting_items: Cell::new(false),
            mining: Cell::new(false),
            last_target_item: Cell::new(None),
            ore: RefCell::new(None),
        }
    }

    /// `new PrebuildAI()`
    pub fn new() -> Rc<Self> {
        Rc::new(Self::new_part())
    }

    /// `sortPlans(Queue<BlockPlan> plans)`: sorted by category priority then build time, then re-added at the front
    /// one by one (so the queue ends up in reverse order).
    pub fn sort_plans(plans: &mut VecDeque<BlockPlan>) {
        let mut copy: Vec<BlockPlan> = plans.drain(..).collect();

        // `Structs.comps(comparingFloat(priority), comparingFloat(buildTime))` (stable, `Float.compare`)
        copy.sort_by(|a, b| {
            arc_core::rt::java::float_compare(priority(a.block.block().category.get()), priority(b.block.block().category.get()))
                .cmp(&0)
                .then_with(|| arc_core::rt::java::float_compare(a.block.block().build_time.get(), b.block.block().build_time.get()).cmp(&0))
        });

        for plan in copy {
            plans.push_front(plan);
        }
    }

    fn has_requirements(core: &Rc<dyn Buildingc>, block: &'static dyn BlockT) -> bool {
        core.items().as_ref().is_some_and(|i| i.has_stacks_mult(&block.block().requirements.borrow(), Vars::state().rules.build_cost_multiplier))
    }

    fn can_build(unit: &Rc<dyn Unitc>, core: &Rc<dyn Buildingc>, block: &'static dyn BlockT) -> bool {
        Vars::state().rules.infinite_resources || unit.team().rules().infinite_resources || Self::has_requirements(core, block)
    }

    fn find_next_plan(unit: &Rc<dyn Unitc>) -> Option<BlockPlan> {
        let data = unit.team().data();
        let core = unit.core();
        let tree = data.building_tree.borrow();
        let (Some(tree), Some(core)) = (tree.as_ref(), core) else { return None };
        let plans = data.plans.borrow();
        let ts = Vars::tilesize as f32;

        // TODO (as in Java): super slow
        let mut min: Option<&BlockPlan> = None;
        let mut min_value = f32::MAX;
        for plan in plans.iter() {
            let block = plan.block.block();
            let reachable = Self::can_build(unit, &core, plan.block)
                || !block.requirements.borrow().iter().any(|it| !Vars::indexer().has_ore(it.item));
            let side = block.size.get() as f32 * ts + 1.0;
            let ok = reachable
                && (block.category.get() == Category::production
                    || tree.any(
                        plan.x as f32 * ts + block.offset.get() - (block.size.get() as f32 * ts + 1.0) / 2.0,
                        plan.y as f32 * ts + block.offset.get() - (block.size.get() as f32 * ts + 1.0) / 2.0,
                        side,
                        side,
                    ));
            if !ok {
                continue;
            }
            let value = Mathf::dst(unit.x(), unit.y(), plan.x as f32 * ts, plan.y as f32 * ts) - priority(block.category.get()) * 200.0;
            // (`Seq.min(Boolf, Floatf)`: the last of the smallest ones)
            if value <= min_value {
                min = Some(plan);
                min_value = value;
            }
        }

        min.or_else(|| plans.front()).cloned()
    }

    /// `updateMovement()`
    pub fn update_movement(this: &dyn AIControllerT) {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();
        let ty = unit.type_();

        let target = s.base.target.borrow().clone();
        match target {
            Some(t) if AIController::should_shoot(this) => unit.look_at_pos(t.as_posc().unwrap()),
            _ if !ty.flying.get() => unit.look_at(unit.pref_rotation()),
            _ => {}
        }

        unit.set_update_building(!s.collecting_items.get());

        let mut moving = false;

        if s.collecting_items.get() {
            Self::do_mining(this);
        } else if let Some(req) = unit.build_plan() {
            // approach plan if building
            let removed = s.last_plan.borrow().as_ref().is_some_and(|p| p.removed.get());
            let valid = !removed
                && (req.tile().and_then(|t| t.build()).is_some_and(|b| {
                    b.find_class::<ConstructBuild>().is_some_and(|cons| {
                        req.block.get().is_some_and(|rb| std::ptr::addr_eq(cons.current.get() as *const dyn BlockT, rb as *const dyn BlockT))
                    })
                }) || if req.breaking.get() {
                    Build::valid_break(unit.team(), req.x.get(), req.y.get())
                } else {
                    Build::valid_place(req.block.get().expect("NullPointerException: BuildPlan.block"), unit.team(), req.x.get(), req.y.get(), req.rotation.get())
                });

            if valid {
                let range = (ty.build_range.get() - 20.0).min(100.0);
                // move toward the plan
                if let Some(tile) = req.tile() {
                    AIController::move_to_smooth(this, Some(&*tile), range - 10.0, 20.0);
                    moving = !unit.within_pos(&*tile, range);
                }
            } else {
                // discard invalid plan
                unit.plans().pop_front();
                *s.last_plan.borrow_mut() = None;
            }
        } else {
            // find new plan
            if !unit.team().data().plans.borrow().is_empty() && s.base.timer.borrow_mut().get_id(AIController::timerTarget3, 2.0) {
                let plan = Self::find_next_plan(&unit);

                // it's valid
                if let Some(plan) = plan.filter(|p| Build::valid_place(p.block, unit.team(), p.x as i32, p.y as i32, p.rotation as i32)) {
                    if !unit.core().is_some_and(|core| Self::can_build(&unit, &core, plan.block)) {
                        s.collecting_items.set(true);
                        s.collect_block.set(Some(plan.block));
                        s.last_target_item.set(None);
                        *s.ore.borrow_mut() = None;
                        s.base.timer.borrow_mut().reset(AIController::timerTarget, 0.0);
                    }
                    unit.add_build(Rc::new(BuildPlan::new_config(plan.x as i32, plan.y as i32, plan.rotation as i32, Some(plan.block), plan.config.clone())));
                    *s.last_plan.borrow_mut() = Some(plan);
                }
            }
        }

        if !ty.flying.get() {
            let floor = unit.floor_on();
            unit.update_boosting(ty.boost_when_building.get() || moving || floor.is_duct.get() || floor.damage_taken.get() > 0.0 || floor.is_deep());
        }
    }

    fn do_mining(this: &dyn AIControllerT) {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();
        let core = unit.closest_core();
        let (Some(core), Some(collect_block)) = (core, s.collect_block.get()) else { return };
        if !unit.can_mine() {
            return;
        }
        let ty = unit.type_();

        let mine_tile = unit.mine_tile();
        if !unit.valid_mine(mine_tile.as_ref()) {
            unit.set_mine_tile(None);
        }

        if s.mining.get() {
            let multiplier = Vars::state().rules.build_cost_multiplier;
            let missing = collect_block
                .block()
                .requirements
                .borrow()
                .iter()
                .find(|i| !core.items().as_ref().is_some_and(|m| m.has_amount(i.item, Mathf::ceil(multiplier * i.amount as f32))))
                .map(|i| i.item);

            let target_item = match missing {
                Some(item) => {
                    s.last_target_item.set(Some(item));
                    Some(item)
                }
                None => {
                    // hacky way to check if the unit just deposited something
                    if !unit.has_item() && Self::can_build(&unit, &core, collect_block) {
                        s.collecting_items.set(false);
                        return;
                    }
                    s.last_target_item.get()
                }
            };

            // core full of the target item, do nothing
            if let Some(item) = target_item {
                if core.accept_stack(item, 1, Some(&*unit)) == 0 {
                    unit.clear_item();
                    unit.set_mine_tile(None);
                    return;
                }
            }

            // if inventory is full, drop it off.
            let amount = unit.stack().amount;
            let full = target_item.is_none_or(|item| amount >= ty.item_capacity.get() || !unit.accepts_item(item));
            if full {
                s.mining.set(false);
            } else if let Some(item) = target_item {
                if s.base.timer.borrow_mut().get_id(AIController::timerTarget3, 60.0) {
                    let idx = Vars::indexer();
                    let mut found = None;
                    if ty.mine_floor.get() {
                        found = idx.find_closest_ore_unit(&*unit, item);
                    }
                    if found.is_none() && ty.mine_walls.get() {
                        found = idx.find_closest_wall_ore_unit(&*unit, item);
                    }
                    *s.ore.borrow_mut() = found;
                }

                let ore = s.ore.borrow().clone();
                if let Some(ore) = ore {
                    AIController::move_to_smooth(this, Some(&*ore), ty.mine_range.get() / 2.0, 20.0);
                    if unit.within_pos(&*ore, ty.mine_range.get()) && unit.valid_mine(Some(&ore)) {
                        unit.set_mine_tile(Some(ore));
                    }
                }
            }
        } else {
            unit.set_mine_tile(None);

            if unit.stack().amount == 0 {
                s.mining.set(true);
                if Self::can_build(&unit, &core, collect_block) {
                    s.collecting_items.set(false);
                }
                return;
            }

            if unit.within_pos(core.as_posc().unwrap(), ty.range.get()) {
                let (item, amount) = (unit.item(), unit.stack().amount);
                if core.accept_stack(item, amount, Some(&*unit)) > 0 {
                    crate::gen_::call::Call::transfer_item_to(Some(unit.clone()), Some(item), amount, unit.x(), unit.y(), Some(core.clone()));
                }

                unit.clear_item();
                s.mining.set(true);

                if Self::can_build(&unit, &core, collect_block) {
                    s.collecting_items.set(false);
                }
            }

            AIController::circle(this, Some(core.as_posc().unwrap()), ty.range.get() / 1.8);
        }
    }
}
