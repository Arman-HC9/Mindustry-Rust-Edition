// port of: Mindustry-160.8/core/src/mindustry/entities/units/UnitController.java

//! Port notes: controllers are shared (`Rc<dyn UnitController>`, methods on `&self`). The player entity is a
//! controller; AI controllers keep their unit weakly so that a unit and its AI do not form an `Rc` cycle (the AI is
//! only reachable through its unit). `controller_any` stands for `instanceof` of the controller classes.

use std::any::Any;
use std::rc::Rc;

use crate::gen_::{Bulletc, Unitc};

/// `instanceof` of a controller: implemented for every type. Call it on the controller itself (`(*rc).controller_any()`):
/// on an `Rc` it would describe the `Rc`.
pub trait ControllerAny {
    fn controller_any(&self) -> &dyn Any;
}

impl<T: Any> ControllerAny for T {
    fn controller_any(&self) -> &dyn Any {
        self
    }
}

/// `UnitController`
pub trait UnitController: ControllerAny {
    /// Returns the `AIControllerT` view if this controller is an `AIController`.
    fn as_ai(&self) -> Option<&dyn super::ai_controller::AIControllerT> {
        None
    }

    /// `unit(Unit unit)` (the player accepts null)
    fn set_unit(&self, unit: Option<Rc<dyn Unitc>>);
    /// `unit()`
    fn unit(&self) -> Option<Rc<dyn Unitc>>;

    /// `hit(Bullet bullet)`
    fn hit(&self, _bullet: &dyn Bulletc) {}

    /// `isValidController()`
    fn is_valid_controller(&self) -> bool {
        true
    }

    /// @return whether logic AI can take over
    /// `isLogicControllable()`
    fn is_logic_controllable(&self) -> bool {
        false
    }

    /// `updateUnit()`
    fn update_unit(&self) {}

    /// `removed(Unit unit)`
    fn removed(&self, _unit: &dyn Unitc) {}

    /// `afterRead(Unit unit)`
    fn after_read(&self, _unit: &dyn Unitc) {}
}
