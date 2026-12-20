// port of: Arc-160.8/extensions/g3d/src/arc/math/geom/Frustum.java

//! A truncated rectangular pyramid. Used to define the viewable region and its projection onto the screen.
//! @see Camera#frustum

use arc_core::math::geom::bounding_box::BoundingBox;
use arc_core::math::geom::vec3::Vec3;

use crate::math::geom::mat3_d::Mat3D;
use crate::math::geom::plane::{Plane, PlaneSide};

/// `clipSpacePlanePoints`
pub const CLIP_SPACE_PLANE_POINTS: [[f32; 3]; 8] = [
    [-1.0, -1.0, -1.0],
    [1.0, -1.0, -1.0],
    [1.0, 1.0, -1.0],
    [-1.0, 1.0, -1.0], // near clip
    [-1.0, -1.0, 1.0],
    [1.0, -1.0, 1.0],
    [1.0, 1.0, 1.0],
    [-1.0, 1.0, 1.0], // far clip
];

/// `clipSpacePlanePointsArray`
fn clip_space_plane_points_array() -> [f32; 24] {
    let mut a = [0.0; 24];
    let mut j = 0;
    for v in CLIP_SPACE_PLANE_POINTS {
        a[j] = v[0];
        a[j + 1] = v[1];
        a[j + 2] = v[2];
        j += 3;
    }
    a
}

#[derive(Clone, Debug, Default)]
pub struct Frustum {
    /// the six clipping planes, near, far, left, right, top, bottom
    pub planes: [Plane; 6],
    /// eight points making up the near and far clipping "rectangles". order is counter clockwise, starting at bottom left
    pub plane_points: [Vec3; 8],
    pub(crate) plane_points_array: [f32; 24],
}

impl Frustum {
    pub fn new() -> Self {
        Self::default()
    }

    /// Updates the clipping plane's based on the given inverse combined projection and view matrix, e.g. from an
    /// `OrthographicCamera` or `PerspectiveCamera`.
    /// @param inverseProjectionView the combined projection and view matrices.
    pub fn update(&mut self, inverse_projection_view: &Mat3D) {
        self.plane_points_array = clip_space_plane_points_array();
        Mat3D::prj_values_stride(&inverse_projection_view.val, &mut self.plane_points_array, 0, 8, 3);
        let mut j = 0;
        for v in self.plane_points.iter_mut() {
            v.x = self.plane_points_array[j];
            v.y = self.plane_points_array[j + 1];
            v.z = self.plane_points_array[j + 2];
            j += 3;
        }

        let p = &self.plane_points;
        self.planes[0].set_points(&p[1], &p[0], &p[2]);
        self.planes[1].set_points(&p[4], &p[5], &p[7]);
        self.planes[2].set_points(&p[0], &p[4], &p[3]);
        self.planes[3].set_points(&p[5], &p[1], &p[6]);
        self.planes[4].set_points(&p[2], &p[3], &p[6]);
        self.planes[5].set_points(&p[4], &p[0], &p[1]);
    }

    /// Returns whether the point is in the frustum. (`containsPoint(Vec3 point)`)
    pub fn contains_point(&self, point: &Vec3) -> bool {
        self.planes.iter().all(|plane| plane.test_point(point) != PlaneSide::back)
    }

    /// Returns whether the point is in the frustum. (`containsPoint(float x, float y, float z)`)
    pub fn contains_point_xyz(&self, x: f32, y: f32, z: f32) -> bool {
        self.planes.iter().all(|plane| plane.test_point_xyz(x, y, z) != PlaneSide::back)
    }

    /// Returns whether the given sphere is in the frustum. (`containsSphere(Vec3 center, float radius)`)
    pub fn contains_sphere(&self, center: &Vec3, radius: f32) -> bool {
        self.contains_sphere_xyz(center.x, center.y, center.z, radius)
    }

    /// Returns whether the given sphere is in the frustum. (`containsSphere(float x, float y, float z, float radius)`)
    pub fn contains_sphere_xyz(&self, x: f32, y: f32, z: f32, radius: f32) -> bool {
        for p in &self.planes {
            if (p.normal.x * x + p.normal.y * y + p.normal.z * z) < (-radius - p.d) {
                return false;
            }
        }
        true
    }

    /// Returns whether the given sphere is in the frustum not checking whether it is behind the near and far clipping
    /// plane. (`containsSphereWithoutNearFar(Vec3 center, float radius)`)
    pub fn contains_sphere_without_near_far(&self, center: &Vec3, radius: f32) -> bool {
        self.contains_sphere_without_near_far_xyz(center.x, center.y, center.z, radius)
    }

    /// Returns whether the given sphere is in the frustum not checking whether it is behind the near and far clipping
    /// plane. (`containsSphereWithoutNearFar(float x, float y, float z, float radius)`)
    pub fn contains_sphere_without_near_far_xyz(&self, x: f32, y: f32, z: f32, radius: f32) -> bool {
        for p in &self.planes[2..6] {
            if (p.normal.x * x + p.normal.y * y + p.normal.z * z) < (-radius - p.d) {
                return false;
            }
        }
        true
    }

    /// Returns whether the given `BoundingBox` is in the frustum. (`containsBounds(BoundingBox bounds)`)
    /// @param bounds The bounding box
    /// @return Whether the bounding box is in the frustum
    pub fn contains_bounds(&self, bounds: &BoundingBox) -> bool {
        let mut tmp_v = Vec3::default();
        for plane in &self.planes {
            let corners: [fn(&BoundingBox, &mut Vec3) -> (); 8] = [
                |b, v| {
                    b.get_corner000(v);
                },
                |b, v| {
                    b.get_corner001(v);
                },
                |b, v| {
                    b.get_corner010(v);
                },
                |b, v| {
                    b.get_corner011(v);
                },
                |b, v| {
                    b.get_corner100(v);
                },
                |b, v| {
                    b.get_corner101(v);
                },
                |b, v| {
                    b.get_corner110(v);
                },
                |b, v| {
                    b.get_corner111(v);
                },
            ];
            let mut outside = true;
            for corner in corners {
                corner(bounds, &mut tmp_v);
                if plane.test_point(&tmp_v) != PlaneSide::back {
                    outside = false;
                    break;
                }
            }
            if outside {
                return false;
            }
        }

        true
    }

    /// Returns whether the given bounding box is in the frustum. (`containsBounds(Vec3 center, Vec3 dimensions)`)
    pub fn contains_bounds_center(&self, center: &Vec3, dimensions: &Vec3) -> bool {
        self.contains_bounds_xyz(center.x, center.y, center.z, dimensions.x / 2.0, dimensions.y / 2.0, dimensions.z / 2.0)
    }

    /// Returns whether the given bounding box is in the frustum.
    /// (`containsBounds(float x, float y, float z, float halfWidth, float halfHeight, float halfDepth)`)
    pub fn contains_bounds_xyz(&self, x: f32, y: f32, z: f32, half_width: f32, half_height: f32, half_depth: f32) -> bool {
        for plane in &self.planes {
            let corners = [
                (x + half_width, y + half_height, z + half_depth),
                (x + half_width, y + half_height, z - half_depth),
                (x + half_width, y - half_height, z + half_depth),
                (x + half_width, y - half_height, z - half_depth),
                (x - half_width, y + half_height, z + half_depth),
                (x - half_width, y + half_height, z - half_depth),
                (x - half_width, y - half_height, z + half_depth),
                (x - half_width, y - half_height, z - half_depth),
            ];
            if corners.iter().all(|&(cx, cy, cz)| plane.test_point_xyz(cx, cy, cz) == PlaneSide::back) {
                return false;
            }
        }

        true
    }
}
