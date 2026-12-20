// port of: Arc-160.8/arc-core/src/arc/util/viewport/Viewport.java

//! Manages a `Camera` and determines how world coordinates are mapped to and from the screen.
//! @author Daniel Holderbaum
//! @author Nathan Sweet
//!
//! Port notes: the abstract Java class is the data struct [`Viewport`] plus the trait [`ViewportImpl`] whose `update` the
//! subclasses override; subclasses deref to their base. The camera is shared (`Rc<RefCell<Camera>>`), as Java references are.

use std::cell::RefCell;
use std::rc::Rc;

use crate::core::Core;
use crate::graphics::camera::Camera;
use crate::math::geom::vec2::Vec2;
use crate::math::mat::Mat;

#[derive(Clone, Debug)]
pub struct Viewport {
    camera: Rc<RefCell<Camera>>,
    world_width: f32,
    world_height: f32,
    screen_x: i32,
    screen_y: i32,
    screen_width: i32,
    screen_height: i32,
}

impl Default for Viewport {
    fn default() -> Self {
        Self::new()
    }
}

/// The overridable behaviour of a viewport (`update`).
pub trait ViewportImpl {
    fn viewport(&self) -> &Viewport;
    fn viewport_mut(&mut self) -> &mut Viewport;

    /// Configures this viewport's screen bounds using the specified screen size and calls `apply(boolean)`. Typically called
    /// from `ApplicationListener.resize(int, int)`.
    ///
    /// The default implementation only calls `apply(boolean)`.
    fn update(&mut self, _screen_width: i32, _screen_height: i32, center_camera: bool) {
        self.viewport_mut().apply_center(center_camera);
    }

    /// `update(int screenWidth, int screenHeight)`: calls `update(int, int, boolean)` with false.
    fn update_size(&mut self, screen_width: i32, screen_height: i32) {
        self.update(screen_width, screen_height, false);
    }
}

impl Viewport {
    /// The base of a viewport, with a new camera.
    pub fn new() -> Self {
        Viewport {
            camera: Rc::new(RefCell::new(Camera::new())),
            world_width: 0.0,
            world_height: 0.0,
            screen_x: 0,
            screen_y: 0,
            screen_width: 0,
            screen_height: 0,
        }
    }

    /// Calls `apply(boolean)` with false.
    pub fn apply(&mut self) {
        self.apply_center(false);
    }

    /// `apply(boolean centerCamera)`: applies the viewport to the camera and sets the glViewport.
    /// If `center_camera` is true, the camera position is set to the center of the world.
    pub fn apply_center(&mut self, center_camera: bool) {
        crate::graphics::gl::hdpi_utils::HdpiUtils::gl_viewport(self.screen_x, self.screen_y, self.screen_width, self.screen_height);
        let mut camera = self.camera.borrow_mut();
        camera.width = self.world_width;
        camera.height = self.world_height;
        if center_camera {
            camera.position.set_xy(self.world_width / 2.0, self.world_height / 2.0);
        }
        camera.update();
    }

    /// Transforms the specified screen coordinate to world coordinates.
    /// Returns the vector that was passed in, transformed to world coordinates.
    pub fn unproject<'a>(&self, screen_coords: &'a mut Vec2) -> &'a mut Vec2 {
        let mut tmp = Vec2::new(screen_coords.x, screen_coords.y);
        self.camera.borrow().unproject_viewport(
            &mut tmp,
            self.screen_x as f32,
            self.screen_y as f32,
            self.screen_width as f32,
            self.screen_height as f32,
        );
        screen_coords.set_xy(tmp.x, tmp.y);
        screen_coords
    }

    /// Transforms the specified world coordinate to screen coordinates.
    /// Returns the vector that was passed in, transformed to screen coordinates.
    pub fn project<'a>(&self, world_coords: &'a mut Vec2) -> &'a mut Vec2 {
        let mut tmp = Vec2::new(world_coords.x, world_coords.y);
        self.camera.borrow().project_viewport(
            &mut tmp,
            self.screen_x as f32,
            self.screen_y as f32,
            self.screen_width as f32,
            self.screen_height as f32,
        );
        world_coords.set_xy(tmp.x, tmp.y);
        world_coords
    }

    /// See `ScissorStack#calculateScissors(Camera, float, float, float, float, Mat, Rect, Rect)`
    pub fn calculate_scissors(&self, batch_transform: &Mat, area: &crate::math::geom::rect::Rect, scissor: &mut crate::math::geom::rect::Rect) {
        crate::graphics::g2d::scissor_stack::ScissorStack::calculate_scissors_viewport(
            &self.camera.borrow(),
            self.screen_x as f32,
            self.screen_y as f32,
            self.screen_width as f32,
            self.screen_height as f32,
            batch_transform,
            area,
            scissor,
        );
    }

    /// Transforms a point to real screen coordinates (as opposed to OpenGL ES window coordinates), where the origin is in the top
    /// left and the the y-axis is pointing downwards.
    pub fn to_screen_coordinates<'a>(&self, world_coords: &'a mut Vec2, transform_matrix: &Mat) -> &'a mut Vec2 {
        let mut tmp = Vec2::new(world_coords.x, world_coords.y);
        tmp.mul(transform_matrix);
        self.camera.borrow().project(&mut tmp);
        tmp.y = Core::graphics().get_height() as f32 - tmp.y;
        world_coords.x = tmp.x;
        world_coords.y = tmp.y;
        world_coords
    }

    pub fn get_camera(&self) -> Rc<RefCell<Camera>> {
        self.camera.clone()
    }

    pub fn set_camera(&mut self, camera: Rc<RefCell<Camera>>) {
        self.camera = camera;
    }

    pub fn get_world_width(&self) -> f32 {
        self.world_width
    }

    /// The virtual width of this viewport in world coordinates. This width is scaled to the viewport's screen width.
    pub fn set_world_width(&mut self, world_width: f32) {
        self.world_width = world_width;
    }

    pub fn get_world_height(&self) -> f32 {
        self.world_height
    }

    /// The virtual height of this viewport in world coordinates. This height is scaled to the viewport's screen height.
    pub fn set_world_height(&mut self, world_height: f32) {
        self.world_height = world_height;
    }

    pub fn set_world_size(&mut self, world_width: f32, world_height: f32) {
        self.world_width = world_width;
        self.world_height = world_height;
    }

    pub fn get_screen_x(&self) -> i32 {
        self.screen_x
    }

    /// Sets the viewport's offset from the left edge of the screen. This is typically set by `update(int, int, boolean)`.
    pub fn set_screen_x(&mut self, screen_x: i32) {
        self.screen_x = screen_x;
    }

    pub fn get_screen_y(&self) -> i32 {
        self.screen_y
    }

    /// Sets the viewport's offset from the bottom edge of the screen. This is typically set by `update(int, int, boolean)`.
    pub fn set_screen_y(&mut self, screen_y: i32) {
        self.screen_y = screen_y;
    }

    pub fn get_screen_width(&self) -> i32 {
        self.screen_width
    }

    /// Sets the viewport's width in screen coordinates. This is typically set by `update(int, int, boolean)`.
    pub fn set_screen_width(&mut self, screen_width: i32) {
        self.screen_width = screen_width;
    }

    pub fn get_screen_height(&self) -> i32 {
        self.screen_height
    }

    /// Sets the viewport's height in screen coordinates. This is typically set by `update(int, int, boolean)`.
    pub fn set_screen_height(&mut self, screen_height: i32) {
        self.screen_height = screen_height;
    }

    /// Sets the viewport's position in screen coordinates. This is typically set by `update(int, int, boolean)`.
    pub fn set_screen_position(&mut self, screen_x: i32, screen_y: i32) {
        self.screen_x = screen_x;
        self.screen_y = screen_y;
    }

    /// Sets the viewport's size in screen coordinates. This is typically set by `update(int, int, boolean)`.
    pub fn set_screen_size(&mut self, screen_width: i32, screen_height: i32) {
        self.screen_width = screen_width;
        self.screen_height = screen_height;
    }

    /// Sets the viewport's bounds in screen coordinates. This is typically set by `update(int, int, boolean)`.
    pub fn set_screen_bounds(&mut self, screen_x: i32, screen_y: i32, screen_width: i32, screen_height: i32) {
        self.screen_x = screen_x;
        self.screen_y = screen_y;
        self.screen_width = screen_width;
        self.screen_height = screen_height;
    }

    /// Returns the left gutter (black bar) width in screen coordinates.
    pub fn get_left_gutter_width(&self) -> i32 {
        self.screen_x
    }

    /// Returns the right gutter (black bar) x in screen coordinates.
    pub fn get_right_gutter_x(&self) -> i32 {
        self.screen_x.wrapping_add(self.screen_width)
    }

    /// Returns the right gutter (black bar) width in screen coordinates.
    pub fn get_right_gutter_width(&self) -> i32 {
        Core::graphics().get_width().wrapping_sub(self.screen_x.wrapping_add(self.screen_width))
    }

    /// Returns the bottom gutter (black bar) height in screen coordinates.
    pub fn get_bottom_gutter_height(&self) -> i32 {
        self.screen_y
    }

    /// Returns the top gutter (black bar) y in screen coordinates.
    pub fn get_top_gutter_y(&self) -> i32 {
        self.screen_y.wrapping_add(self.screen_height)
    }

    /// Returns the top gutter (black bar) height in screen coordinates.
    pub fn get_top_gutter_height(&self) -> i32 {
        Core::graphics().get_height().wrapping_sub(self.screen_y.wrapping_add(self.screen_height))
    }
}
