// port of: Mindustry-160.8/core/src/mindustry/ai/types/NoAI.java

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use crate::entities::units::unit_controller::UnitController;
use crate::gen_::Unitc;

/// `NoAI`
pub struct NoAI {
    unit: RefCell<Option<Weak<dyn Unitc>>>,
}

impl Default for NoAI {
    fn default() -> Self {
        Self::new_part()
    }
}

impl NoAI {
    pub fn new_part() -> Self {
        Self { unit: RefCell::new(None) }
    }

    /// `new NoAI()`
    pub fn new() -> Rc<Self> {
        Rc::new(Self::new_part())
    }
}

impl UnitController for NoAI {
    fn set_unit(&self, unit: Option<Rc<dyn Unitc>>) {
        *self.unit.borrow_mut() = unit.as_ref().map(Rc::downgrade);
    }

    fn unit(&self) -> Option<Rc<dyn Unitc>> {
        self.unit.borrow().as_ref().and_then(|w| w.upgrade())
    }

    fn is_valid_controller(&self) -> bool {
        true
    }

    fn update_unit(&self) {}

    fn removed(&self, _unit: &dyn Unitc) {}
}
