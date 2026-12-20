// port of: Arc-160.8/arc-core/src/arc/util/viewport/ExtendViewport.java

//! A viewport that keeps the world aspect ratio by extending the world in one direction. The world is first scaled to fit within
//! the viewport, then the shorter dimension is lengthened to fill the viewport. A maximum size can be specified to limit how much
//! the world is extended and black bars (letterboxing) are used for any remaining space.
//! @author Nathan Sweet

use std::cell::RefCell;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

use super::viewport::{Viewport, ViewportImpl};
use crate::graphics::camera::Camera;
use crate::math::mathf::java_fmin;
use crate::rt::java::math_round_f;
use crate::util::scaling::Scaling;

#[derive(Clone, Debug)]
pub struct ExtendViewport {
    base: Viewport,
    min_world_width: f32,
    min_world_height: f32,
    max_world_width: f32,
    max_world_height: f32,
}

impl ExtendViewport {
    /// Creates a new viewport using a new `Camera` with no maximum world size.
    pub fn new(min_world_width: f32, min_world_height: f32) -> Self {
        Self::with_max_camera(min_world_width, min_world_height, 0.0, 0.0, Rc::new(RefCell::new(Camera::new())))
    }

    /// Creates a new viewport with no maximum world size.
    pub fn with_camera(min_world_width: f32, min_world_height: f32, camera: Rc<RefCell<Camera>>) -> Self {
        Self::with_max_camera(min_world_width, min_world_height, 0.0, 0.0, camera)
    }

    /// Creates a new viewport using a new `Camera` and a maximum world size.
    pub fn with_max(min_world_width: f32, min_world_height: f32, max_world_width: f32, max_world_height: f32) -> Self {
        Self::with_max_camera(min_world_width, min_world_height, max_world_width, max_world_height, Rc::new(RefCell::new(Camera::new())))
    }

    /// Creates a new viewport with a maximum world size.
    /// `max_world_width`: use 0 for no maximum width. `max_world_height`: use 0 for no maximum height.
    pub fn with_max_camera(
        min_world_width: f32,
        min_world_height: f32,
        max_world_width: f32,
        max_world_height: f32,
        camera: Rc<RefCell<Camera>>,
    ) -> Self {
        let mut v = ExtendViewport { base: Viewport::new(), min_world_width, min_world_height, max_world_width, max_world_height };
        v.base.set_camera(camera);
        v
    }

    pub fn get_min_world_width(&self) -> f32 {
        self.min_world_width
    }

    pub fn set_min_world_width(&mut self, min_world_width: f32) {
        self.min_world_width = min_world_width;
    }

    pub fn get_min_world_height(&self) -> f32 {
        self.min_world_height
    }

    pub fn set_min_world_height(&mut self, min_world_height: f32) {
        self.min_world_height = min_world_height;
    }

    pub fn get_max_world_width(&self) -> f32 {
        self.max_world_width
    }

    pub fn set_max_world_width(&mut self, max_world_width: f32) {
        self.max_world_width = max_world_width;
    }

    pub fn get_max_world_height(&self) -> f32 {
        self.max_world_height
    }

    pub fn set_max_world_height(&mut self, max_world_height: f32) {
        self.max_world_height = max_world_height;
    }
}

impl ViewportImpl for ExtendViewport {
    fn viewport(&self) -> &Viewport {
        &self.base
    }

    fn viewport_mut(&mut self) -> &mut Viewport {
        &mut self.base
    }

    fn update(&mut self, screen_width: i32, screen_height: i32, center_camera: bool) {
        // Fit min size to the screen.
        let mut world_width = self.min_world_width;
        let mut world_height = self.min_world_height;
        let scaled = Scaling::fit.apply(world_width, world_height, screen_width as f32, screen_height as f32);

        // Extend in the short direction.
        let mut viewport_width = math_round_f(scaled.x);
        let mut viewport_height = math_round_f(scaled.y);
        if viewport_width < screen_width {
            let to_viewport_space = viewport_height as f32 / world_height;
            let to_world_space = world_height / viewport_height as f32;
            let mut lengthen = (screen_width - viewport_width) as f32 * to_world_space;
            if self.max_world_width > 0.0 {
                lengthen = java_fmin(lengthen, self.max_world_width - self.min_world_width);
            }
            world_width += lengthen;
            viewport_width += math_round_f(lengthen * to_viewport_space);
        } else if viewport_height < screen_height {
            let to_viewport_space = viewport_width as f32 / world_width;
            let to_world_space = world_width / viewport_width as f32;
            let mut lengthen = (screen_height - viewport_height) as f32 * to_world_space;
            if self.max_world_height > 0.0 {
                lengthen = java_fmin(lengthen, self.max_world_height - self.min_world_height);
            }
            world_height += lengthen;
            viewport_height += math_round_f(lengthen * to_viewport_space);
        }

        self.base.set_world_size(world_width, world_height);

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

impl Deref for ExtendViewport {
    type Target = Viewport;
    fn deref(&self) -> &Viewport {
        &self.base
    }
}

impl DerefMut for ExtendViewport {
    fn deref_mut(&mut self) -> &mut Viewport {
        &mut self.base
    }
}
