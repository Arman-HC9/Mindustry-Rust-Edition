// port of: Arc-160.8/arc-core/src/arc/scene/event/VisibilityEvent.java

//! Fired when an element is shown or hidden (dialogs).

use std::any::Any;

use super::scene_event::{SceneEvent, SceneEventBase};

#[derive(Default)]
pub struct VisibilityEvent {
    pub base: SceneEventBase,
    hide: bool,
}

impl VisibilityEvent {
    pub fn new() -> Self {
        Self::default()
    }

    /// `VisibilityEvent(boolean hide)`
    pub fn new_hide(hide: bool) -> Self {
        VisibilityEvent { base: SceneEventBase::new(), hide }
    }

    pub fn is_hide(&self) -> bool {
        self.hide
    }
}

impl SceneEvent for VisibilityEvent {
    fn base(&self) -> &SceneEventBase {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
