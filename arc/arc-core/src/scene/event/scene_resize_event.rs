// port of: Arc-160.8/arc-core/src/arc/scene/event/SceneResizeEvent.java

//! Fired on the scene root when the screen is resized.

use std::any::Any;

use super::scene_event::{SceneEvent, SceneEventBase};

#[derive(Default)]
pub struct SceneResizeEvent {
    pub base: SceneEventBase,
}

impl SceneResizeEvent {
    pub fn new() -> Self {
        Self::default()
    }
}

impl SceneEvent for SceneResizeEvent {
    fn base(&self) -> &SceneEventBase {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
