// port of: Mindustry-160.8/core/src/mindustry/graphics/g3d/MatMesh.java

use std::rc::Rc;

use arc_ext_g3d::math::geom::mat3_d::Mat3D;

use crate::graphics::g3d::generic_mesh::GenericMesh;
use crate::graphics::g3d::planet_params::PlanetParams;

/// A GenericMesh that wraps and applies an additional transform to a generic mesh.
pub struct MatMesh {
    mesh: Rc<dyn GenericMesh>,
    mat: Mat3D,
}

impl MatMesh {
    /// `MatMesh(GenericMesh mesh, Mat3D mat)`
    pub fn new(mesh: Rc<dyn GenericMesh>, mat: Mat3D) -> MatMesh {
        MatMesh { mesh, mat }
    }
}

impl GenericMesh for MatMesh {
    fn render(&self, params: &PlanetParams, projection: &Mat3D, transform: &Mat3D) {
        let mut tmp = *transform;
        tmp.mul(&self.mat);
        self.mesh.render(params, projection, &tmp);
    }

    fn dispose(&self) {
        self.mesh.dispose();
    }
}
