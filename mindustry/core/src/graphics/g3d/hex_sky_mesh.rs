// port of: Mindustry-160.8/core/src/mindustry/graphics/g3d/HexSkyMesh.java

use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::graphics::gl_class::Gl;
use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::util::noise::simplex::Simplex;
use arc_core::util::time::Time;
use arc_ext_g3d::math::geom::mat3_d::Mat3D;

use crate::graphics::g3d::generic_mesh::GenericMesh;
use crate::graphics::g3d::hex_mesher::HexMesher;
use crate::graphics::g3d::mesh_builder::MeshBuilder;
use crate::graphics::g3d::planet_mesh::PlanetMesh;
use crate::graphics::g3d::planet_params::PlanetParams;
use crate::graphics::shaders::Shaders;
use crate::type_::planet::Planet;

struct SkyMesher {
    seed: i32,
    octaves: f64,
    persistence: f64,
    scl: f64,
    thresh: f32,
    color: Color,
}

impl HexMesher for SkyMesher {
    fn get_height(&self, _position: &Vec3) -> f32 {
        1.0
    }

    fn get_color(&self, _position: &Vec3, out: &mut Color) {
        out.set_color(&self.color);
    }

    fn skip(&self, position: &Vec3) -> bool {
        Simplex::noise3d(7 + self.seed, self.octaves, self.persistence, self.scl, position.x as f64, (position.y * 3.0) as f64, position.z as f64) >= self.thresh
    }
}

/// `HexSkyMesh`: the clouds of a planet
pub struct HexSkyMesh {
    pub base: PlanetMesh,
    pub speed: f32,
}

impl HexSkyMesh {
    /// `HexSkyMesh(Planet planet, int seed, float speed, float radius, int divisions, Color color, int octaves, float persistence, float scl, float thresh)`
    #[allow(clippy::too_many_arguments)]
    pub fn new(planet: &'static Planet, seed: i32, speed: f32, radius: f32, divisions: i32, color: Color, octaves: i32, persistence: f32, scl: f32, thresh: f32) -> HexSkyMesh {
        let mesher = SkyMesher { seed, octaves: octaves as f64, persistence: persistence as f64, scl: scl as f64, thresh, color };
        let mesh = MeshBuilder::build_hex(&mesher, divisions, planet.radius.get(), radius);
        let mut base = PlanetMesh::new(planet, mesh, Shaders::clouds());
        base.pre_render = Some(Rc::new(move |this: &PlanetMesh, params: &PlanetParams| Self::pre_render_of(this, params, speed)));
        HexSkyMesh { base, speed }
    }

    /// `relRot()`
    pub fn rel_rot(&self) -> f32 {
        Self::rel_rot_of(self.speed)
    }

    fn rel_rot_of(speed: f32) -> f32 {
        Time::get().global_time * speed / 40.0
    }

    fn pre_render_of(this: &PlanetMesh, params: &PlanetParams, speed: f32) {
        let planet = this.planet;
        let shader = Shaders::clouds();
        shader.planet.set(Some(planet));
        let sys = planet.solar_system.get().expect("solar system");
        let mut ld = sys.position.get();
        ld.sub(&planet.position.get());
        ld.rotate(&Vec3::Y, planet.get_rotation() + Self::rel_rot_of(speed));
        ld.nor();
        shader.light_dir.set(ld);
        shader.ambient_color.set(sys.light_color.get());
        shader.alpha.set(if std::ptr::eq(params.planet, planet) { 1.0 - params.ui_alpha } else { 1.0 });
    }
}

impl GenericMesh for HexSkyMesh {
    fn render(&self, params: &PlanetParams, projection: &Mat3D, _transform: &Mat3D) {
        let planet = self.base.planet;
        // don't waste performance rendering 0-alpha clouds
        if std::ptr::eq(params.planet, planet) && Mathf::zero_tol(1.0 - params.ui_alpha, 0.01) {
            return;
        }
        self.base.pre_render(params);
        let shader = self.base.shader.shader();
        shader.bind();
        shader.set_uniform_matrix4_values("u_proj", &projection.val);
        let mut m = Mat3D::new();
        m.set_to_translation(&planet.position.get());
        m.rotate(&Vec3::Y, planet.get_rotation() + self.rel_rot());
        shader.set_uniform_matrix4_values("u_trans", &m.val);
        self.base.shader.apply();
        self.base.mesh.borrow_mut().render(shader, Gl::triangles);
    }

    fn dispose(&self) {
        self.base.dispose();
    }
}
