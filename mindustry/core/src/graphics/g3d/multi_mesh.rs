// port of: Mindustry-160.8/core/src/mindustry/graphics/g3d/MultiMesh.java

use std::rc::Rc;

use arc_ext_g3d::math::geom::mat3_d::Mat3D;

use crate::graphics::g3d::generic_mesh::GenericMesh;
use crate::graphics::g3d::planet_params::PlanetParams;

/// `MultiMesh`
pub struct MultiMesh {
    pub meshes: Vec<Rc<dyn GenericMesh>>,
}

impl MultiMesh {
    /// `MultiMesh(GenericMesh... meshes)`
    pub fn new(meshes: Vec<Rc<dyn GenericMesh>>) -> MultiMesh {
        MultiMesh { meshes }
    }
}

impl GenericMesh for MultiMesh {
    fn render(&self, params: &PlanetParams, projection: &Mat3D, transform: &Mat3D) {
        for v in &self.meshes {
            v.render(params, projection, transform);
        }
    }

    fn dispose(&self) {
        for mesh in &self.meshes {
            mesh.dispose();
        }
    }
}
