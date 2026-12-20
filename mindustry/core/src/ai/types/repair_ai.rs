// port of: Mindustry-160.8/core/src/mindustry/ai/types/RepairAI.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::util::time::{self, Time};

use crate::ai::unit_stance::UnitStance;
use crate::entities::units::ai_controller::{AIController, AIControllerT, AIControllerVt};
use crate::entities::units_class::Units;
use crate::gen_::{Buildingc, Teamc};
use crate::world::blocks::construct_block::ConstructBlock;

/// `RepairAI`
pub struct RepairAI {
    pub base: AIController,
    pub avoid: RefCell<Option<Rc<dyn Teamc>>>,
    pub retreat_timer: Cell<f32>,
    pub damaged_target: RefCell<Option<Rc<dyn Buildingc>>>,
}

crate::impl_ai_controller!(RepairAI, base, RepairAI::VT);

impl Default for RepairAI {
    fn default() -> Self {
        Self::new_part()
    }
}

impl RepairAI {
    pub const retreatDst: f32 = 160.0;
    pub const fleeRange: f32 = 310.0;
    pub const retreatDelay: f32 = time::toSeconds * 3.0;

    pub const VT: AIControllerVt = AIControllerVt {
        update_movement: Self::update_movement,
        update_targeting: Self::update_targeting,
        ..AIController::VT
    };

    pub fn new_part() -> Self {
        Self {
            base: AIController::new_part(),
            avoid: RefCell::new(None),
            retreat_timer: Cell::new(0.0),
            damaged_target: RefCell::new(None),
        }
    }

    /// `new RepairAI()`
    pub fn new() -> Rc<Self> {
        Rc::new(Self::new_part())
    }

    /// `updateMovement()`
    pub fn update_movement(this: &dyn AIControllerT) {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();
        let target = s.base.target.borrow().clone();

        if let Some(t) = &target {
            if t.as_buildingc().is_some() {
                let mut shoot = false;
                if unit.within_pos(t.as_posc().unwrap(), unit.type_().range.get()) {
                    unit.aim_pos(t.as_posc().unwrap());
                    shoot = true;
                }
                unit.control_weapons(shoot);
            }
        } else {
            unit.control_weapons(false);
        }

        let hold = AIController::has_stance(this, Some(UnitStance::hold_position()));
        let mut is_friendly_building = false;
        if let Some(t) = &target {
            if let Some(b) = t.as_buildingc() {
                if std::ptr::eq(b.team(), unit.team()) {
                    is_friendly_building = true;
                    if !hold {
                        if unit.type_().circle_target.get() {
                            AIController::circle_attack(this, unit.type_().circle_target_radius.get());
                        } else if !t.within_pos(unit.as_posc().unwrap(), unit.type_().range.get() * 0.65) {
                            AIController::move_to(this, Some(t.as_posc().unwrap()), unit.type_().range.get() * 0.65);
                        }
                    }
                    if !unit.type_().circle_target.get() {
                        unit.look_at_pos(t.as_posc().unwrap());
                    }
                }
            }
        }

        // not repairing
        if !is_friendly_building && !hold {
            if s.base.timer.borrow_mut().get_id(AIController::timerTarget4, 40.0) {
                *s.avoid.borrow_mut() = (this.vt().target)(this, unit.x(), unit.y(), Self::fleeRange, true, true);
            }

            let next = s.retreat_timer.get() + Time::get().delta;
            s.retreat_timer.set(next);
            if next >= Self::retreatDelay && s.avoid.borrow().is_some() {
                if let Some(core) = unit.closest_core() {
                    if !unit.within_pos(core.as_posc().unwrap(), Self::retreatDst) {
                        AIController::move_to(this, Some(core.as_posc().unwrap()), Self::retreatDst);
                    }
                }
            }
        } else {
            s.retreat_timer.set(0.0);
        }
    }

    /// `updateTargeting()`
    pub fn update_targeting(this: &dyn AIControllerT) {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();
        if s.base.timer.borrow_mut().get_id(AIController::timerTarget, 15.0) {
            let mut target = Units::find_damaged_tile(unit.team(), unit.x(), unit.y());
            if let Some(ref b) = target {
                if (b.block() as &dyn crate::ctype::content::ContentT).find_class::<ConstructBlock>().is_some() {
                    target = None;
                }
            }
            *s.damaged_target.borrow_mut() = target;
        }

        let dmg = s.damaged_target.borrow().clone();
        match dmg {
            None => AIController::update_targeting(this),
            Some(b) => *s.base.target.borrow_mut() = Some(b as Rc<dyn Teamc>),
        }
    }
}
