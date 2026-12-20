// port of: Arc-160.8/arc-core/src/arc/scene/actions/OriginAction.java

//! Sets the origin of the actor to its center.

use crate::scene::element::ElementExt;
use std::any::Any;

use crate::util::align::Align;
use crate::scene::action::{Action, ActionBase};

#[derive(Default)]
pub struct OriginAction {
    pub base: ActionBase,
}

impl OriginAction {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Action for OriginAction {
    fn base(&self) -> &ActionBase {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn class_name(&self) -> &'static str {
        "arc.scene.actions.OriginAction"
    }

    fn act(&self, _delta: f32) -> bool {
        let actor = self.base.actor().unwrap_or_else(|| panic!("NullPointerException: actor is null"));
        actor.set_origin_align(Align::center);
        true
    }
}
