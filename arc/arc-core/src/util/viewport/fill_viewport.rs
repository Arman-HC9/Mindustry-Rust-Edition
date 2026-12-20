// port of: Arc-160.8/arc-core/src/arc/util/viewport/FillViewport.java

//! A ScalingViewport that uses `Scaling.fill` so it keeps the aspect ratio by scaling the world up to take the whole screen
//! (some of the world may be off screen).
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
pub struct FillViewport {
    base: ScalingViewport,
}

impl FillViewport {
    /// Creates a new viewport using a new `Camera`.
    pub fn new(world_width: f32, world_height: f32) -> Self {
        FillViewport { base: ScalingViewport::new(Scaling::fill, world_width, world_height) }
    }

    pub fn with_camera(world_width: f32, world_height: f32, camera: Rc<RefCell<Camera>>) -> Self {
        FillViewport { base: ScalingViewport::with_camera(Scaling::fill, world_width, world_height, camera) }
    }
}

impl ViewportImpl for FillViewport {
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

impl Deref for FillViewport {
    type Target = ScalingViewport;
    fn deref(&self) -> &ScalingViewport {
        &self.base
    }
}

impl DerefMut for FillViewport {
    fn deref_mut(&mut self) -> &mut ScalingViewport {
        &mut self.base
    }
}
