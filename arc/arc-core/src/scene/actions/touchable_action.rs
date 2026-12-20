// port of: Arc-160.8/arc-core/src/arc/scene/actions/TouchableAction.java

//! Sets the element's `Element#setTouchable(Touchable) touchability`.
//! @author Nathan Sweet

use std::any::Any;
use std::cell::Cell;

use crate::scene::event::touchable::Touchable;
use crate::scene::action::{Action, ActionBase};

#[derive(Default)]
pub struct TouchableAction {
    pub base: ActionBase,
    touchable: Cell<Option<Touchable>>,
}

impl TouchableAction {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_touchable(&self) -> Option<Touchable> {
        self.touchable.get()
    }

    pub fn touchable(&self, touchable: Touchable) {
        self.touchable.set(Some(touchable));
    }
}

impl Action for TouchableAction {
    fn base(&self) -> &ActionBase {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn class_name(&self) -> &'static str {
        "arc.scene.actions.TouchableAction"
    }

    fn act(&self, _delta: f32) -> bool {
        let touchable = self.touchable.get().unwrap_or_else(|| panic!("NullPointerException: touchable is null"));
        self.base.target_ref().base().touchable.set(touchable);
        true
    }
}
