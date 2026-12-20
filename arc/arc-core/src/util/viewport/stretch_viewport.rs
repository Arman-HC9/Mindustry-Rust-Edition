// port of: Arc-160.8/arc-core/src/arc/util/viewport/StretchViewport.java

//! A ScalingViewport that uses `Scaling.stretch` so it does not keep the aspect ratio, the world is scaled to take the whole
//! screen.
//! @author Daniel Holderbaum
//! @author Nathan Sweet

use std::cell::RefCell;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

use super::scaling_viewport::ScalingViewport;
use super::viewport::{Viewport, ViewportImpl};
use crate::graphics::camera::Camera;
use crate::util::scaling::Scaling;

#[derive(Clone, Debug)]
pub struct StretchViewport {
    base: ScalingViewport,
}

impl StretchViewport {
    /// Creates a new viewport using a new `Camera`.
    pub fn new(world_width: f32, world_height: f32) -> Self {
        StretchViewport { base: ScalingViewport::new(Scaling::stretch, world_width, world_height) }
    }

    pub fn with_camera(world_width: f32, world_height: f32, camera: Rc<RefCell<Camera>>) -> Self {
        StretchViewport { base: ScalingViewport::with_camera(Scaling::stretch, world_width, world_height, camera) }
    }
}

impl ViewportImpl for StretchViewport {
    fn viewport(&self) -> &Viewport {
        self.base.viewport()
    }

    fn viewport_mut(&mut self) -> &mut Viewport {
        self.base.viewport_mut()
    }

    fn update(&mut self, screen_width: i32, screen_height: i32, center_camera: bool) {
        self.base.update(screen_width, screen_height, center_camera);
    }
}

impl Deref for StretchViewport {
    type Target = ScalingViewport;
    fn deref(&self) -> &ScalingViewport {
        &self.base
    }
}

impl DerefMut for StretchViewport {
    fn deref_mut(&mut self) -> &mut ScalingViewport {
        &mut self.base
    }
}
