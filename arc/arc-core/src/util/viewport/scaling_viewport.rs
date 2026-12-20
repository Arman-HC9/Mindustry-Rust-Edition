// port of: Arc-160.8/arc-core/src/arc/util/viewport/ScalingViewport.java

//! A viewport that scales the world using `Scaling`.
//!
//! `Scaling.fit` keeps the aspect ratio by scaling the world up to fit the screen, adding black bars (letterboxing) for the
//! remaining space.
//!
//! `Scaling.fill` keeps the aspect ratio by scaling the world up to take the whole screen (some of the world may be off
//! screen).
//!
//! `Scaling.stretch` does not keep the aspect ratio, the world is scaled to take the whole screen.
//!
//! `Scaling.none` keeps the aspect ratio by using a fixed size world (the world may not fill the screen or some of the world
//! may be off screen).
//! @author Daniel Holderbaum
//! @author Nathan Sweet

use std::cell::RefCell;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

use super::viewport::{Viewport, ViewportImpl};
use crate::graphics::camera::Camera;
use crate::rt::java::math_round_f;
use crate::util::scaling::Scaling;

#[derive(Clone, Debug)]
pub struct ScalingViewport {
    base: Viewport,
    scaling: Scaling,
}

impl ScalingViewport {
    /// `ScalingViewport(Scaling scaling, float worldWidth, float worldHeight)`: creates a new viewport using a new `Camera`.
    pub fn new(scaling: Scaling, world_width: f32, world_height: f32) -> Self {
        Self::with_camera(scaling, world_width, world_height, Rc::new(RefCell::new(Camera::new())))
    }

    pub fn with_camera(scaling: Scaling, world_width: f32, world_height: f32, camera: Rc<RefCell<Camera>>) -> Self {
        let mut v = ScalingViewport { base: Viewport::new(), scaling };
        v.base.set_world_size(world_width, world_height);
        v.base.set_camera(camera);
        v
    }

    pub fn get_scaling(&self) -> Scaling {
        self.scaling
    }

    pub fn set_scaling(&mut self, scaling: Scaling) {
        self.scaling = scaling;
    }
}

impl ViewportImpl for ScalingViewport {
    fn viewport(&self) -> &Viewport {
        &self.base
    }

    fn viewport_mut(&mut self) -> &mut Viewport {
        &mut self.base
    }

    fn update(&mut self, screen_width: i32, screen_height: i32, center_camera: bool) {
        let scaled =
            self.scaling.apply(self.base.get_world_width(), self.base.get_world_height(), screen_width as f32, screen_height as f32);
        let viewport_width = math_round_f(scaled.x);
        let viewport_height = math_round_f(scaled.y);

        // Center.
        self.base.set_screen_bounds(
            (screen_width - viewport_width) / 2,
            (screen_height - viewport_height) / 2,
            viewport_width,
            viewport_height,
        );

        self.base.apply_center(center_camera);
    }
}

impl Deref for ScalingViewport {
    type Target = Viewport;
    fn deref(&self) -> &Viewport {
        &self.base
    }
}

impl DerefMut for ScalingViewport {
    fn deref_mut(&mut self) -> &mut Viewport {
        &mut self.base
    }
}
