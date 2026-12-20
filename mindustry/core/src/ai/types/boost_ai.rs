// port of: Mindustry-160.8/core/src/mindustry/ai/types/BoostAI.java

use std::rc::Rc;

use crate::ai::types::command_ai::CommandAI;
use crate::ai::unit_command::UnitCommand;
use crate::entities::units::ai_controller::{AIController, AIControllerT, AIControllerVt};

/// not meant to be used outside RTS-AI-controlled units
/// `BoostAI`
pub struct BoostAI {
    pub base: AIController,
}

crate::impl_ai_controller!(BoostAI, base, BoostAI::VT);

impl Default for BoostAI {
    fn default() -> Self {
        Self::new_part()
    }
}

impl BoostAI {
    pub const VT: AIControllerVt = AIControllerVt {
        update_unit: Self::update_unit,
        ..AIController::VT
    };

    pub fn new_part() -> Self {
        Self { base: AIController::new_part() }
    }

    /// `new BoostAI()`
    pub fn new() -> Rc<Self> {
        Rc::new(Self::new_part())
    }

    /// `updateUnit()`
    pub fn update_unit(this: &dyn AIControllerT) {
        let unit = this.ai().unit();
        if let Some(ctrl) = unit.controller_opt() {
            if let Some(ai) = (*ctrl).controller_any().downcast_ref::<CommandAI>() {
                ai.default_behavior();
                unit.update_boosting_event(true, true);

                // auto land when near target
                let __tmp = ai.attack_target.borrow().clone();
                if let Some(at) = __tmp {
                    if unit.within_pos(at.as_posc().unwrap(), unit.range()) {
                        unit.command().set_command(UnitCommand::move_command());
                    }
                }
                return;
            }
        }
        unit.update_boosting_event(true, true);
    }
}
