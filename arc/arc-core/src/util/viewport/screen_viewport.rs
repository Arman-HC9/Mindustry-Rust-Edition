// port of: Arc-160.8/arc-core/src/arc/util/viewport/ScreenViewport.java

//! A viewport where the world size is based on the size of the screen. By default 1 world unit == 1 screen pixel, but this ratio
//! can be changed (`set_units_per_pixel`).
//! @author Daniel Holderbaum
//! @author Nathan Sweet

use std::cell::RefCell;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

use super::viewport::{Viewport, ViewportImpl};
use crate::graphics::camera::Camera;

#[derive(Clone, Debug)]
pub struct ScreenViewport {
    base: Viewport,
    units_per_pixel: f32,
}

impl Default for ScreenViewport {
    fn default() -> Self {
        Self::new()
    }
}

impl ScreenViewport {
    /// Creates a new viewport using a new `Camera`.
    pub fn new() -> Self {
        Self::with_camera(Rc::new(RefCell::new(Camera::new())))
    }

    pub fn with_camera(camera: Rc<RefCell<Camera>>) -> Self {
        let mut v = ScreenViewport { base: Viewport::new(), units_per_pixel: 1.0 };
        v.base.set_camera(camera);
        v
    }

    pub fn get_units_per_pixel(&self) -> f32 {
        self.units_per_pixel
    }

    /// Sets the number of pixels for each world unit. Eg, a scale of 2.5 means there are 2.5 world units for every 1 screen pixel.
    /// Default is 1.
    pub fn set_units_per_pixel(&mut self, units_per_pixel: f32) {
        self.units_per_pixel = units_per_pixel;
    }
}

impl ViewportImpl for ScreenViewport {
    fn viewport(&self) -> &Viewport {
        &self.base
    }

    fn viewport_mut(&mut self) -> &mut Viewport {
        &mut self.base
    }

    fn update(&mut self, screen_width: i32, screen_height: i32, center_camera: bool) {
        self.base.set_screen_bounds(0, 0, screen_width, screen_height);
        self.base.set_world_size(screen_width as f32 * self.units_per_pixel, screen_height as f32 * self.units_per_pixel);
        self.base.apply_center(center_camera);
    }
}

impl Deref for ScreenViewport {
    type Target = Viewport;
    fn deref(&self) -> &Viewport {
        &self.base
    }
}

impl DerefMut for ScreenViewport {
    fn deref_mut(&mut self) -> &mut Viewport {
        &mut self.base
    }
}
