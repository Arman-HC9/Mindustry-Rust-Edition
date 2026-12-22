// port of: Mindustry-160.8/core/src/mindustry/graphics/g3d/HexMesh.java

use std::rc::Rc;

use arc_core::graphics::gl::shader::ShaderImpl;
use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;

use crate::graphics::g3d::hex_mesher::{GeneratorMesher, HexMesher};
use crate::graphics::g3d::mesh_builder::MeshBuilder;
use crate::graphics::g3d::planet_mesh::PlanetMesh;
use crate::graphics::g3d::planet_params::PlanetParams;
use crate::graphics::shaders::Shaders;
use crate::type_::planet::Planet;

/// `HexMesh.preRender(PlanetParams params)`
pub fn hex_pre_render(this: &PlanetMesh, _params: &PlanetParams) {
    let planet = this.planet;
    let shader = Shaders::planet();
    shader.planet.set(Some(planet));
    shader.emissive.set(planet.generator.get().is_some_and(|g| g.is_emissive()));
    let sys = planet.solar_system.get().expect("solar system");
    let mut ld = sys.position.get();
    ld.sub(&planet.position.get());
    ld.rotate(&Vec3::Y, planet.get_rotation());
    ld.nor();
    shader.light_dir.set(ld);
    shader.ambient_color.set(sys.light_color.get());
}

/// `HexMesh`
pub struct HexMesh;

#[allow(clippy::new_ret_no_self)]
impl HexMesh {
    /// `HexMesh(Planet planet, int divisions)`
    pub fn new(planet: &'static Planet, divisions: i32) -> PlanetMesh {
        let generator = planet.generator.get().expect("planet generator");
        let mesh = MeshBuilder::build_hex_deferrable(Rc::new(GeneratorMesher(generator)), divisions, planet.radius.get(), 0.2);
        Self::finish(PlanetMesh::new_shared(planet, mesh, Shaders::planet() as Rc<dyn ShaderImpl>))
    }

    /// `HexMesh(Planet planet, HexMesher mesher, int divisions, Shader shader)`
    pub fn with_mesher(planet: &'static Planet, mesher: &dyn HexMesher, divisions: i32, shader: Rc<dyn ShaderImpl>) -> PlanetMesh {
        let mesh = MeshBuilder::build_hex(mesher, divisions, planet.radius.get(), 0.2);
        Self::finish(PlanetMesh::new(planet, mesh, shader))
    }

    /// sets the `HexMesh.preRender` of the mesh (used by `HexMesh` and its subclasses)
    pub fn finish(mut mesh: PlanetMesh) -> PlanetMesh {
        mesh.pre_render = Some(Rc::new(hex_pre_render));
        mesh
    }
}
