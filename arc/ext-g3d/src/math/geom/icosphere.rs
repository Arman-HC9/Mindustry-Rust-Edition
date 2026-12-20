// port of: Arc-160.8/extensions/g3d/src/arc/math/geom/Icosphere.java

//! Generates a sphere by subdividing an icosahedron; vertices and triangle indices go into a `MeshResult`.

use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::float_seq::FloatSeq;
use arc_core::struct_::int_seq::IntSeq;

use crate::math::geom::mesh_result::MeshResult;

const BASE_FACE: [[i32; 3]; 20] = [
    [3, 7, 1], [4, 7, 3], [6, 7, 4], [8, 7, 6], [7, 8, 1], [9, 4, 3], [2, 9, 3], [2, 3, 1], [11, 2, 1], [10, 2, 11],
    [10, 9, 2], [9, 5, 4], [6, 4, 5], [0, 6, 5], [0, 11, 8], [11, 1, 8], [10, 0, 5], [10, 5, 9], [0, 8, 6], [0, 10, 11],
];

pub struct Icosphere;

impl Icosphere {
    /// `t = (Mathf.sqrt(5) - 1f) / 2f`
    fn t() -> f32 {
        (Mathf::sqrt(5.0) - 1.0) / 2.0
    }

    fn base_vert() -> [Vec3; 12] {
        let t = Self::t();
        [
            v(-1.0, -t, 0.0),
            v(0.0, 1.0, t),
            v(0.0, 1.0, -t),
            v(1.0, t, 0.0),
            v(1.0, -t, 0.0),
            v(0.0, -1.0, -t),
            v(0.0, -1.0, t),
            v(t, 0.0, 1.0),
            v(-t, 0.0, 1.0),
            v(t, 0.0, -1.0),
            v(-t, 0.0, -1.0),
            v(-1.0, t, 0.0),
        ]
    }

    pub fn create(level: i32) -> MeshResult {
        let mut data = MeshResult::new();

        for v in Self::base_vert() {
            data.vertices.add3(v.x, v.y, v.z);
        }

        for f in BASE_FACE {
            Self::subdivide(f[0], f[1], f[2], &mut data.vertices, &mut data.indices, level);
        }

        data
    }

    fn subdivide(v1: i32, v2: i32, v3: i32, vertices: &mut FloatSeq, faces: &mut IntSeq, level: i32) {
        if level == 0 {
            faces.add3(v1, v2, v3);
        } else {
            let a1 = vertices.get(3 * v1) + vertices.get(3 * v2);
            let a2 = vertices.get(3 * v1 + 1) + vertices.get(3 * v2 + 1);
            let a3 = vertices.get(3 * v1 + 2) + vertices.get(3 * v2 + 2);
            let mut length = Vec3::len_of(a1, a2, a3);
            let index_a = vertices.size / 3;
            vertices.add3(a1 / length, a2 / length, a3 / length);

            let b1 = vertices.get(3 * v3) + vertices.get(3 * v2);
            let b2 = vertices.get(3 * v3 + 1) + vertices.get(3 * v2 + 1);
            let b3 = vertices.get(3 * v3 + 2) + vertices.get(3 * v2 + 2);
            length = Vec3::len_of(b1, b2, b3);
            let index_b = vertices.size / 3;
            vertices.add3(b1 / length, b2 / length, b3 / length);

            let c1 = vertices.get(3 * v1) + vertices.get(3 * v3);
            let c2 = vertices.get(3 * v1 + 1) + vertices.get(3 * v3 + 1);
            let c3 = vertices.get(3 * v1 + 2) + vertices.get(3 * v3 + 2);
            length = Vec3::len_of(c1, c2, c3);
            let index_c = vertices.size / 3;
            vertices.add3(c1 / length, c2 / length, c3 / length);

            Self::subdivide(v1, index_a, index_c, vertices, faces, level - 1);
            Self::subdivide(index_a, v2, index_b, vertices, faces, level - 1);
            Self::subdivide(index_c, index_b, v3, vertices, faces, level - 1);
            Self::subdivide(index_a, index_b, index_c, vertices, faces, level - 1);
        }
    }
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    let mut v = Vec3::new(x, y, z);
    v.nor();
    v
}
