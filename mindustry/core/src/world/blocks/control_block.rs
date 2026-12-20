// port of: Mindustry-160.8/core/src/mindustry/world/blocks/ControlBlock.java

use std::rc::Rc;

use crate::gen_::Unitc;

/// `ControlBlock`
pub trait ControlBlock {
    /// `unit()`
    fn unit(&self) -> Rc<dyn Unitc>;

    /// @return whether this block is being controlled by a player.
    /// `isControlled()`
    fn is_controlled(&self) -> bool {
        self.unit().is_player()
    }

    /// @return whether this block can be controlled at all.
    /// `canControl()`
    fn can_control(&self) -> bool {
        true
    }

    /// @return whether targets should automatically be selected (on mobile)
    /// `shouldAutoTarget()`
    fn should_auto_target(&self) -> bool {
        true
    }
}
