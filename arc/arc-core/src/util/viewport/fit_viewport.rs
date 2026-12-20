// port of: Arc-160.8/arc-core/src/arc/util/viewport/FitViewport.java

//! A ScalingViewport that uses `Scaling.fit` so it keeps the aspect ratio by scaling the world up to fit the screen, adding
//! black bars (letterboxing) for the remaining space.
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
pub struct FitViewport {
    base: ScalingViewport,
}

impl FitViewport {
    /// Creates a new viewport using a new `Camera`.
    pub fn new(world_width: f32, world_height: f32) -> Self {
        FitViewport { base: ScalingViewport::new(Scaling::fit, world_width, world_height) }
    }

    pub fn with_camera(world_width: f32, world_height: f32, camera: Rc<RefCell<Camera>>) -> Self {
        FitViewport { base: ScalingViewport::with_camera(Scaling::fit, world_width, world_height, camera) }
    }
}

impl ViewportImpl for FitViewport {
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

impl Deref for FitViewport {
    type Target = ScalingViewport;
    fn deref(&self) -> &ScalingViewport {
        &self.base
    }
}

impl DerefMut for FitViewport {
    fn deref_mut(&mut self) -> &mut ScalingViewport {
        &mut self.base
    }
}
