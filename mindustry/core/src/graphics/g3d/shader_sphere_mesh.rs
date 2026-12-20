// port of: Mindustry-160.8/core/src/mindustry/graphics/g3d/ShaderSphereMesh.java

use std::rc::Rc;

use arc_core::graphics::gl::shader::ShaderImpl;

use crate::graphics::g3d::mesh_builder::MeshBuilder;
use crate::graphics::g3d::planet_mesh::PlanetMesh;
use crate::type_::planet::Planet;

/// `ShaderSphereMesh`
pub struct ShaderSphereMesh;

#[allow(clippy::new_ret_no_self)]
impl ShaderSphereMesh {
    /// `ShaderSphereMesh(Planet planet, Shader shader, int divisions)`
    pub fn new(planet: &'static Planet, shader: Rc<dyn ShaderImpl>, divisions: i32) -> PlanetMesh {
        PlanetMesh::new(planet, MeshBuilder::build_icosphere(divisions, planet.radius.get()), shader)
    }
}
