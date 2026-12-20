// port of: Mindustry-160.8/core/src/mindustry/ai/types/AssemblerAI.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::math::angles::Angles;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;

use crate::entities::units::ai_controller::{AIController, AIControllerT, AIControllerVt};

/// `AssemblerAI`
pub struct AssemblerAI {
    pub base: AIController,
    pub target_pos: RefCell<Vec2>,
    pub target_angle: Cell<f32>,
}

crate::impl_ai_controller!(AssemblerAI, base, AssemblerAI::VT);

impl Default for AssemblerAI {
    fn default() -> Self {
        Self::new_part()
    }
}

impl AssemblerAI {
    pub const VT: AIControllerVt = AIControllerVt {
        update_movement: Self::update_movement,
        ..AIController::VT
    };

    pub fn new_part() -> Self {
        Self {
            base: AIController::new_part(),
            target_pos: RefCell::new(Vec2::new(0.0, 0.0)),
            target_angle: Cell::new(0.0),
        }
    }

    /// `new AssemblerAI()`
    pub fn new() -> Rc<Self> {
        Rc::new(Self::new_part())
    }

    /// `updateMovement()`
    pub fn update_movement(this: &dyn AIControllerT) {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();
        let pos = *s.target_pos.borrow();
        if !pos.is_zero() {
            AIController::move_to_smooth(this, Some(&pos), 1.0, 3.0);
        }
        if unit.within_pos(&pos, 5.0) {
            unit.look_at(s.target_angle.get());
        }
    }

    /// `inPosition()`
    pub fn in_position(&self) -> bool {
        let unit = self.base.unit();
        let pos = *self.target_pos.borrow();
        unit.within_pos(&pos, 10.0) && Angles::within(unit.rotation(), self.target_angle.get(), 15.0)
    }
}
