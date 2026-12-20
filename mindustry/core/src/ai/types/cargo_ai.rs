// port of: Mindustry-160.8/core/src/mindustry/ai/types/CargoAI.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::entities::units::ai_controller::{AIController, AIControllerT, AIControllerVt};
use crate::gen_::*;
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::blocks::units::unit_cargo_unload_point::UnitCargoUnloadPointBuild;
use crate::world::meta::block_flag::BlockFlag;

/// `CargoAI`
pub struct CargoAI {
    pub base: AIController,
    pub unload_target: RefCell<Option<Rc<dyn Buildingc>>>,
    pub item_target: Cell<Option<&'static Item>>,
    pub no_dest_timer: Cell<f32>,
    pub target_index: Cell<i32>,
}

crate::impl_ai_controller!(CargoAI, base, CargoAI::VT);

impl Default for CargoAI {
    fn default() -> Self {
        Self::new_part()
    }
}

impl CargoAI {
    pub const emptyWaitTime: f32 = 60.0 * 2.0;
    pub const dropSpacing: f32 = 60.0 * 1.5;
    pub const transferRange: f32 = 20.0;
    pub const moveRange: f32 = 6.0;
    pub const moveSmoothing: f32 = 20.0;

    pub const VT: AIControllerVt = AIControllerVt { update_movement: Self::update_movement, ..AIController::VT };

    pub fn new_part() -> Self {
        Self { base: AIController::new_part(), unload_target: RefCell::new(None), item_target: Cell::new(None), no_dest_timer: Cell::new(0.0), target_index: Cell::new(0) }
    }

    /// `new CargoAI()`
    pub fn new() -> Rc<Self> {
        Rc::new(Self::new_part())
    }

    fn point(b: &Rc<dyn Buildingc>) -> &UnitCargoUnloadPointBuild {
        b.find_class::<UnitCargoUnloadPointBuild>().expect("UnitCargoUnloadPointBuild")
    }

    /// `updateMovement()`
    pub fn update_movement(this: &dyn AIControllerT) {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();
        let Some(tether) = unit.as_building_tetherc() else { return };
        let Some(build) = tether.building() else { return };

        let Some(items) = build.items().clone() else { return };

        // empty, approach the loader, even if there's nothing to pick up (units hanging around doing nothing looks bad)
        if !unit.has_item() {
            AIController::move_to_smooth(this, build.as_posc().map(|p| p as &dyn arc_core::math::geom::position::Position), Self::moveRange, Self::moveSmoothing);

            // check if ready to pick up
            if items.any() && unit.within_pos(build.as_posc().unwrap(), Self::transferRange) && AIController::retarget(this) {
                s.find_any_target(&build);

                // target has been found, grab items and go
                if s.unload_target.borrow().is_some() {
                    if let Some(item) = s.item_target.get() {
                        crate::gen_::call::Call::take_items(Some(build.clone()), Some(item), std::cmp::min(unit.type_().item_capacity.get(), items.get(item)), Some(unit.rc_unitc().unwrap()));
                    }
                }
            }
        } else {
            // the unit has an item, deposit it somewhere.

            // there may be no current target, try to find one
            let target = s.unload_target.borrow().clone();
            match target {
                None => {
                    if AIController::retarget(this) {
                        s.find_drop_target(unit.item(), 0, None);

                        // if there is not even a single place to unload, dump items.
                        if s.unload_target.borrow().is_none() {
                            unit.clear_item();
                        }
                    }
                }
                Some(target) => {
                    // what if some prankster reconfigures or picks up the target while the unit is moving? we can't have that!
                    let p = Self::point(&target);
                    let same_item = match (p.item.get(), s.item_target.get()) {
                        (Some(a), Some(b)) => std::ptr::eq(a, b),
                        (None, None) => true,
                        _ => false,
                    };
                    if !same_item || target.is_payload() {
                        *s.unload_target.borrow_mut() = None;
                        return;
                    }

                    AIController::move_to_smooth(this, target.as_posc().map(|p| p as &dyn arc_core::math::geom::position::Position), Self::moveRange, Self::moveSmoothing);

                    // deposit in bursts, unloading can take a while
                    if unit.within_pos(target.as_posc().unwrap(), Self::transferRange) && s.base.timer.borrow_mut().get_id(AIController::timerTarget2, Self::dropSpacing) {
                        let stack_amount = unit.stack().amount;
                        let max = target.accept_stack(unit.item(), stack_amount, Some(&*unit as &dyn Teamc));

                        // deposit items when it's possible
                        if max > 0 {
                            crate::gen_::call::Call::transfer_item_to(Some(unit.rc_unitc().unwrap()), Some(unit.item()), max, unit.x(), unit.y(), Some(target.clone()));
                        }

                        // keep the target for at most emptyWaitTime, then we try change if other need.
                        s.no_dest_timer.set(s.no_dest_timer.get() + Self::dropSpacing);
                        if !unit.has_item() || s.no_dest_timer.get() >= Self::emptyWaitTime {
                            // oh no, it's out of space - wait for a while, and if nothing changes, try the next destination

                            // next targeting attempt will try the next destination point
                            let idx = s.find_drop_target(unit.item(), s.target_index.get(), Some(&target));
                            s.target_index.set(idx);
                            s.no_dest_timer.set(0.0);

                            // nothing found at all, clear item
                            if s.unload_target.borrow().is_none() {
                                unit.clear_item();
                            }
                        }
                    }
                }
            }
        }
    }

    /// find target for the unit's current item
    /// `findDropTarget(Item item, int offset, UnitCargoUnloadPointBuild ignore)`
    pub fn find_drop_target(&self, item: &'static Item, offset: i32, _ignore: Option<&Rc<dyn Buildingc>>) -> i32 {
        *self.unload_target.borrow_mut() = None;
        self.item_target.set(Some(item));

        let unit = self.base.unit();
        // autocast for convenience... I know all of these must be cargo unload points anyway
        let targets: Vec<Rc<dyn Buildingc>> = Vars::indexer().get_flagged(unit.team(), BlockFlag::unitCargoUnloadPoint).iter().filter(|u| Self::point(u).item.get().is_some_and(|i| std::ptr::eq(i, item))).cloned().collect();

        if targets.is_empty() {
            return 0;
        }

        // Search from offset + 1
        let n = targets.len() as i32;
        for i in 0..n {
            let index = (i + offset + 1) % n;
            let target = &targets[index as usize];

            if !Self::point(target).stale.get() {
                *self.unload_target.borrow_mut() = Some(target.clone());
                return index;
            }
        }

        // a stale target is better than nothing
        *self.unload_target.borrow_mut() = Some(targets[0].clone());
        0
    }

    /// `findAnyTarget(Building build)`
    pub fn find_any_target(&self, build: &Rc<dyn Buildingc>) {
        *self.unload_target.borrow_mut() = None;
        self.item_target.set(None);

        let unit = self.base.unit();
        // autocast for convenience... I know all of these must be cargo unload points anyway
        let base_targets = Vars::indexer().get_flagged(unit.team(), BlockFlag::unitCargoUnloadPoint);

        if base_targets.is_empty() {
            return;
        }

        let Some(items) = build.items().clone() else { return };
        let mut ordered_items: Vec<&'static Item> = Vec::new();
        for item in Vars::content().items().iter() {
            if items.get(item) > 0 {
                ordered_items.push(item);
            }
        }

        // sort by most items in descending order, and try each one.
        ordered_items.sort_by_key(|i| -items.get(i));

        let mut last_stale: Option<Rc<dyn Buildingc>> = None;

        'outer: for item in ordered_items {
            let targets: Vec<Rc<dyn Buildingc>> = base_targets.iter().filter(|u| Self::point(u).item.get().is_some_and(|i| std::ptr::eq(i, item))).cloned().collect();

            if !targets.is_empty() {
                self.item_target.set(Some(item));
            }

            let n = targets.len() as i32;
            for i in 0..n {
                let target = &targets[((i + self.target_index.get()) % n) as usize];

                last_stale = Some(target.clone());

                if !Self::point(target).stale.get() {
                    *self.unload_target.borrow_mut() = Some(target.clone());
                    break 'outer;
                }
            }
        }

        // if the only thing that was found was a "stale" target, at least try that...
        if self.unload_target.borrow().is_none() {
            if let Some(l) = last_stale {
                *self.unload_target.borrow_mut() = Some(l);
            }
        }
    }
}
