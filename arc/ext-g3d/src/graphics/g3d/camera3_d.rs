// port of: Arc-160.8/extensions/g3d/src/arc/graphics/g3d/Camera3D.java

//! A perspective (or orthographic) 3D camera.

use arc_core::core::Core;
use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;

use crate::math::geom::frustum::Frustum;
use crate::math::geom::mat3_d::Mat3D;
use crate::math::geom::ray::Ray;

#[derive(Clone, Debug)]
pub struct Camera3D {
    /// the field of view of the height, in degrees
    pub fov: f32,
    /// the near clipping plane distance, has to be positive
    pub near: f32,
    /// the far clipping plane distance, has to be positive
    pub far: f32,
    /// whether to use perspective or orthographic projection
    pub perspective: bool,
    /// the viewport width and height
    pub width: f32,
    pub height: f32,

    /// the position of the camera
    pub position: Vec3,
    /// the unit length direction vector of the camera
    pub direction: Vec3,
    /// the unit length up vector of the camera
    pub up: Vec3,

    /// the combined projection and view matrix
    pub combined: Mat3D,
    /// the projection matrix
    pub projection: Mat3D,
    /// the view matrix
    pub view: Mat3D,
    /// the inverse combined projection and view matrix
    pub inv_projection_view: Mat3D,
    /// the frustum, for culling
    pub frustum: Frustum,

    ray: Ray,
}

impl Default for Camera3D {
    fn default() -> Self {
        Camera3D {
            fov: 67.0,
            near: 1.0,
            far: 100.0,
            perspective: true,
            width: 0.0,
            height: 0.0,
            position: Vec3::default(),
            direction: Vec3::new(0.0, 0.0, -1.0),
            up: Vec3::new(0.0, 1.0, 0.0),
            combined: Mat3D::new(),
            projection: Mat3D::new(),
            view: Mat3D::new(),
            inv_projection_view: Mat3D::new(),
            frustum: Frustum::new(),
            ray: Ray::from(&Vec3::default(), &Vec3::default()),
        }
    }
}

impl Camera3D {
    pub fn new() -> Self {
        Self::default()
    }

    /// Recalculates the projection and view matrix of this camera and the `Frustum` planes. Use this after you've
    /// manipulated any of the attributes of the camera.
    pub fn update(&mut self) {
        if self.perspective {
            self.projection.set_to_projection(self.near.abs(), self.far.abs(), self.fov, self.width / self.height);
        } else {
            self.projection.set_to_ortho(-self.width / 2.0, self.width / 2.0, -self.height / 2.0, self.height / 2.0, self.near, self.far);
        }

        let mut tmp_vec = self.position;
        tmp_vec.add(&self.direction);
        self.view.set_to_look_at_target(&self.position, &tmp_vec, &self.up);
        self.combined.set_mat(&self.projection).mul(&self.view);
        self.inv_projection_view.set_mat(&self.combined).inv();
        self.frustum.update(&self.inv_projection_view);
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    /// Recalculates the direction of the camera to look at the point (x, y, z). This function assumes the up vector is
    /// normalized. (`lookAt(float x, float y, float z)`)
    /// @param x the x-coordinate of the point to look at
    /// @param y the y-coordinate of the point to look at
    /// @param z the z-coordinate of the point to look at
    pub fn look_at_xyz(&mut self, x: f32, y: f32, z: f32) {
        let mut tmp_vec = Vec3::new(x, y, z);
        tmp_vec.sub(&self.position).nor();
        if !tmp_vec.is_zero() {
            let dot = tmp_vec.dot(&self.up); // up and direction must ALWAYS be orthonormal vectors
            if (dot - 1.0).abs() < 0.000000001 {
                // Collinear
                self.up.set(&self.direction).scl(-1.0);
            } else if (dot + 1.0).abs() < 0.000000001 {
                // Collinear opposite
                self.up.set(&self.direction);
            }
            self.direction.set(&tmp_vec);
            self.normalize_up();
        }
    }

    /// Recalculates the direction of the camera to look at the point (x, y, z). (`lookAt(Vec3 target)`)
    /// @param target the point to look at
    pub fn look_at(&mut self, target: &Vec3) {
        self.look_at_xyz(target.x, target.y, target.z);
    }

    /// Normalizes the up vector by first calculating the right vector via a cross product between direction and up, and
    /// then recalculating the up vector via a cross product between right and direction.
    pub fn normalize_up(&mut self) {
        let mut tmp_vec = self.direction;
        tmp_vec.crs(&self.up);
        self.up.set(&tmp_vec).crs(&self.direction).nor();
    }

    /// Function to translate a point given in screen coordinates to world space. It's the same as GLU gluUnProject, but
    /// does not rely on OpenGL. The x- and y-coordinate of vec are assumed to be in screen coordinates (origin is the top
    /// left corner, y pointing down, x pointing to the right) as reported by the touch methods in `Input`. A z-coordinate
    /// of 0 will return a point on the near plane, a z-coordinate of 1 will return a point on the far plane. This method
    /// allows you to specify the viewport position and dimensions in the coordinate system expected by
    /// `GL20#glViewport(int, int, int, int)`, with the origin in the bottom left corner of the screen.
    /// (`unproject(Vec3 screenCoords, float viewportX, float viewportY, float viewportWidth, float viewportHeight)`)
    /// @param screenCoords the point in screen coordinates (origin top left)
    /// @param viewportX the coordinate of the bottom left corner of the viewport in glViewport coordinates.
    /// @param viewportY the coordinate of the bottom left corner of the viewport in glViewport coordinates.
    /// @param viewportWidth the width of the viewport in pixels
    /// @param viewportHeight the height of the viewport in pixels
    /// @return the mutated and unprojected screenCoords `Vec3`
    pub fn unproject_viewport<'a>(
        &self,
        screen_coords: &'a mut Vec3,
        viewport_x: f32,
        viewport_y: f32,
        viewport_width: f32,
        viewport_height: f32,
    ) -> &'a mut Vec3 {
        let mut x = screen_coords.x;
        let mut y = screen_coords.y;
        x -= viewport_x;
        y -= viewport_y;
        screen_coords.x = (2.0 * x) / viewport_width - 1.0;
        screen_coords.y = (2.0 * y) / viewport_height - 1.0;
        screen_coords.z = 2.0 * screen_coords.z - 1.0;
        Mat3D::prj(screen_coords, &self.inv_projection_view);
        screen_coords
    }

    /// Function to translate a point given in screen coordinates to world space. It's the same as GLU gluUnProject but
    /// does not rely on OpenGL. The viewport is assumed to span the whole screen and is fetched from `Graphics#getWidth()`
    /// and `Graphics#getHeight()`. The x- and y-coordinate of vec are assumed to be in screen coordinates (origin is the
    /// top left corner, y pointing down, x pointing to the right) as reported by the touch methods in `Input`. A
    /// z-coordinate of 0 will return a point on the near plane, a z-coordinate of 1 will return a point on the far plane.
    /// (`unproject(Vec3 screenCoords)`)
    /// @param screenCoords the point in screen coordinates
    /// @return the mutated and unprojected screenCoords `Vec3`
    pub fn unproject<'a>(&self, screen_coords: &'a mut Vec3) -> &'a mut Vec3 {
        let (w, h) = (Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);
        self.unproject_viewport(screen_coords, 0.0, 0.0, w, h);
        screen_coords
    }

    /// Projects the `Vec3` given in world space to screen coordinates. It's the same as GLU gluProject with one small
    /// deviation: The viewport is assumed to span the whole screen. The screen coordinate system has its origin in the
    /// bottom left, with the y-axis pointing upwards and the x-axis pointing to the right. This makes it easily useable in
    /// conjunction with `Batch` and similar classes. (`project(Vec3 worldCoords)`)
    /// @return the mutated and projected worldCoords `Vec3`
    pub fn project<'a>(&self, world_coords: &'a mut Vec3) -> &'a mut Vec3 {
        let (w, h) = (Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);
        self.project_viewport(world_coords, 0.0, 0.0, w, h);
        world_coords
    }

    /// Projects the `Vec3` given in world space to screen coordinates. It's the same as GLU gluProject with one small
    /// deviation: The viewport is assumed to span the whole screen. The screen coordinate system has its origin in the
    /// bottom left, with the y-axis pointing upwards and the x-axis pointing to the right. This makes it easily useable in
    /// conjunction with `Batch` and similar classes. This method allows you to specify the viewport position and
    /// dimensions in the coordinate system expected by `GL20#glViewport(int, int, int, int)`, with the origin in the
    /// bottom left corner of the screen.
    /// (`project(Vec3 worldCoords, float viewportX, float viewportY, float viewportWidth, float viewportHeight)`)
    /// @param viewportX the coordinate of the bottom left corner of the viewport in glViewport coordinates.
    /// @param viewportY the coordinate of the bottom left corner of the viewport in glViewport coordinates.
    /// @param viewportWidth the width of the viewport in pixels
    /// @param viewportHeight the height of the viewport in pixels
    /// @return the mutated and projected worldCoords `Vec3`
    pub fn project_viewport<'a>(
        &self,
        world_coords: &'a mut Vec3,
        viewport_x: f32,
        viewport_y: f32,
        viewport_width: f32,
        viewport_height: f32,
    ) -> &'a mut Vec3 {
        Mat3D::prj(world_coords, &self.combined);
        world_coords.x = viewport_width * (world_coords.x + 1.0) / 2.0 + viewport_x;
        world_coords.y = viewport_height * (world_coords.y + 1.0) / 2.0 + viewport_y;
        world_coords.z = (world_coords.z + 1.0) / 2.0;
        world_coords
    }

    /// @return a pick ray at the position of the mouse.
    pub fn get_mouse_ray(&mut self) -> &Ray {
        let (x, y) = (Core::input().mouse_x() as f32, Core::input().mouse_y() as f32);
        self.get_pick_ray(x, y)
    }

    /// Creates a picking `Ray` from the coordinates given in screen coordinates. It is assumed that the viewport spans
    /// the whole screen. The screen coordinates origin is assumed to be in the top left corner, its y-axis pointing down,
    /// the x-axis pointing to the right. The returned instance is not a new instance but an internal member only
    /// accessible via this function.
    /// (`getPickRay(float screenX, float screenY, float viewportX, float viewportY, float viewportWidth, float viewportHeight)`)
    /// @param viewportX the coordinate of the bottom left corner of the viewport in glViewport coordinates.
    /// @param viewportY the coordinate of the bottom left corner of the viewport in glViewport coordinates.
    /// @param viewportWidth the width of the viewport in pixels
    /// @param viewportHeight the height of the viewport in pixels
    /// @return the picking Ray.
    pub fn get_pick_ray_viewport(
        &mut self,
        screen_x: f32,
        screen_y: f32,
        viewport_x: f32,
        viewport_y: f32,
        viewport_width: f32,
        viewport_height: f32,
    ) -> &Ray {
        let mut origin = Vec3::new(screen_x, screen_y, 0.0);
        self.unproject_viewport(&mut origin, viewport_x, viewport_y, viewport_width, viewport_height);
        let mut direction = Vec3::new(screen_x, screen_y, 1.0);
        self.unproject_viewport(&mut direction, viewport_x, viewport_y, viewport_width, viewport_height);
        direction.sub(&origin).nor();
        self.ray.origin = origin;
        self.ray.direction = direction;
        &self.ray
    }

    /// Creates a picking `Ray` from the coordinates given in screen coordinates. It is assumed that the viewport spans
    /// the whole screen. The screen coordinates origin is assumed to be in the top left corner, its y-axis pointing down,
    /// the x-axis pointing to the right. The returned instance is not a new instance but an internal member only
    /// accessible via this function. (`getPickRay(float screenX, float screenY)`)
    /// @return the picking Ray.
    pub fn get_pick_ray(&mut self, screen_x: f32, screen_y: f32) -> &Ray {
        let (w, h) = (Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);
        self.get_pick_ray_viewport(screen_x, screen_y, 0.0, 0.0, w, h)
    }
}
