// port of: Arc-160.8/arc-core/src/arc/graphics/Camera.java

//! A 2D orthographic camera: position, viewport size, view matrix and its inverse.
//!
//! Port notes: the Java static `tmpVector` returned by `unproject(float, float)`/`project(float, float)` is replaced by a
//! returned value.

use crate::core::Core;
use crate::math::geom::rect::Rect;
use crate::math::geom::vec2::Vec2;
use crate::math::mat::Mat;

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    /// the position of the camera
    pub position: Vec2,
    /// the view matrix
    pub mat: Mat,
    /// the inverse view matrix
    pub inv: Mat,
    /// the viewport width and height
    pub width: f32,
    pub height: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self::new()
    }
}

impl Camera {
    pub fn new() -> Self {
        Camera { position: Vec2::new(0.0, 0.0), mat: Mat::new(), inv: Mat::new(), width: 0.0, height: 0.0 }
    }

    /// Recalculates the projection and view matrix of this camera. Use this after you've manipulated
    /// any of the attributes of the camera.
    pub fn update(&mut self) {
        self.mat.set_ortho(self.position.x - self.width / 2.0, self.position.y - self.height / 2.0, self.width, self.height);
        let m = self.mat;
        self.inv.set(&m).inv();
    }

    pub fn resize(&mut self, viewport_width: f32, viewport_height: f32) {
        self.width = viewport_width;
        self.height = viewport_height;
        self.update();
    }

    /// `unproject(Vec2 screenCoords, float viewportX, float viewportY, float viewportWidth, float viewportHeight)`:
    /// translates a point given in screen coordinates to world space. It's the same as GLU gluUnProject, but does not
    /// rely on OpenGL. The viewport position and dimensions are in the coordinate system expected by glViewport, with the
    /// origin in the bottom left corner of the screen. Returns the mutated `screen_coords`.
    pub fn unproject_viewport<'a>(
        &self,
        screen_coords: &'a mut Vec2,
        viewport_x: f32,
        viewport_y: f32,
        viewport_width: f32,
        viewport_height: f32,
    ) -> &'a mut Vec2 {
        let x = screen_coords.x - viewport_x;
        let y = screen_coords.y - viewport_y;
        screen_coords.x = (2.0 * x) / viewport_width - 1.0;
        screen_coords.y = (2.0 * y) / viewport_height - 1.0;
        screen_coords.mul(&self.inv);
        screen_coords
    }

    /// `unproject(Vec2 screenCoords)`: the viewport is assumed to span the whole screen (`Core.graphics` size).
    pub fn unproject<'a>(&self, screen_coords: &'a mut Vec2) -> &'a mut Vec2 {
        let (w, h) = (Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);
        self.unproject_viewport(screen_coords, 0.0, 0.0, w, h);
        screen_coords
    }

    /// `unproject(float screenX, float screenY)`
    pub fn unproject_xy(&self, screen_x: f32, screen_y: f32) -> Vec2 {
        let mut v = Vec2::new(screen_x, screen_y);
        self.unproject(&mut v);
        v
    }

    /// `project(Vec2 worldCoords)`: projects a point given in world space to screen coordinates. The viewport is assumed to
    /// span the whole screen. The screen coordinate system has its origin in the bottom left, with the y-axis pointing upwards
    /// and the x-axis pointing to the right.
    pub fn project<'a>(&self, world_coords: &'a mut Vec2) -> &'a mut Vec2 {
        let (w, h) = (Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);
        self.project_viewport(world_coords, 0.0, 0.0, w, h);
        world_coords
    }

    /// `project(float screenX, float screenY)`
    pub fn project_xy(&self, screen_x: f32, screen_y: f32) -> Vec2 {
        let mut v = Vec2::new(screen_x, screen_y);
        self.project(&mut v);
        v
    }

    /// `project(Vec2 worldCoords, float viewportX, float viewportY, float viewportWidth, float viewportHeight)`
    pub fn project_viewport<'a>(
        &self,
        world_coords: &'a mut Vec2,
        viewport_x: f32,
        viewport_y: f32,
        viewport_width: f32,
        viewport_height: f32,
    ) -> &'a mut Vec2 {
        world_coords.mul(&self.mat);
        world_coords.x = viewport_width * (world_coords.x + 1.0) / 2.0 + viewport_x;
        world_coords.y = viewport_height * (world_coords.y + 1.0) / 2.0 + viewport_y;
        world_coords
    }

    /// Sets the specified rectangle to this camera's bounds.
    pub fn bounds<'a>(&self, out: &'a mut Rect) -> &'a mut Rect {
        out.set_size(self.width, self.height).set_center_v(&self.position)
    }
}
