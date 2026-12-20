// port of: Mindustry-160.8/core/src/mindustry/graphics/g3d/NoiseMesh.java

use arc_core::graphics::color::Color;
use arc_core::math::geom::vec3::Vec3;
use arc_core::util::noise::simplex::Simplex;

use crate::graphics::g3d::hex_mesh::HexMesh;
use crate::graphics::g3d::hex_mesher::HexMesher;
use crate::graphics::g3d::planet_mesh::PlanetMesh;
use crate::graphics::shaders::Shaders;
use crate::type_::planet::Planet;

/// `NoiseMesh` (a `HexMesh`)
pub struct NoiseMesh;

struct OneColor {
    seed: i32,
    octaves: f64,
    persistence: f64,
    scale: f64,
    mag: f32,
    color: Color,
}

impl HexMesher for OneColor {
    fn get_height(&self, position: &Vec3) -> f32 {
        Simplex::noise3d(7 + self.seed, self.octaves, self.persistence, self.scale, (5.0f32 + position.x) as f64, (5.0f32 + position.y) as f64, (5.0f32 + position.z) as f64) * self.mag
    }

    fn get_color(&self, _position: &Vec3, out: &mut Color) {
        out.set_color(&self.color);
    }
}

struct TwoColor {
    base: OneColor,
    color2: Color,
    coct: f64,
    cper: f64,
    cscl: f64,
    cthresh: f32,
}

impl HexMesher for TwoColor {
    fn get_height(&self, position: &Vec3) -> f32 {
        self.base.get_height(position)
    }

    fn get_color(&self, position: &Vec3, out: &mut Color) {
        let n = Simplex::noise3d(8 + self.base.seed, self.coct, self.cper, self.cscl, (5.0f32 + position.x) as f64, (5.0f32 + position.y) as f64, (5.0f32 + position.z) as f64);
        out.set_color(if n > self.cthresh { &self.color2 } else { &self.base.color });
    }
}

#[allow(clippy::new_ret_no_self)]
impl NoiseMesh {
    /// `NoiseMesh(Planet planet, int seed, int divisions, Color color, float radius, int octaves, float persistence, float scale, float mag)`
    #[allow(clippy::too_many_arguments)]
    pub fn new(planet: &'static Planet, seed: i32, divisions: i32, color: Color, radius: f32, octaves: i32, persistence: f32, scale: f32, mag: f32) -> PlanetMesh {
        let mesher = OneColor { seed, octaves: octaves as f64, persistence: persistence as f64, scale: scale as f64, mag, color };
        let mesh = crate::graphics::g3d::mesh_builder::MeshBuilder::build_hex(&mesher, divisions, radius, 0.2);
        HexMesh::finish(PlanetMesh::new(planet, mesh, Shaders::planet()))
    }

    /// Two-color variant.
    #[allow(clippy::too_many_arguments)]
    pub fn new_two_color(planet: &'static Planet, seed: i32, divisions: i32, radius: f32, octaves: i32, persistence: f32, scale: f32, mag: f32, color1: Color, color2: Color, coct: i32, cper: f32, cscl: f32, cthresh: f32) -> PlanetMesh {
        let mesher = TwoColor {
            base: OneColor { seed, octaves: octaves as f64, persistence: persistence as f64, scale: scale as f64, mag, color: color1 },
            color2,
            coct: coct as f64,
            cper: cper as f64,
            cscl: cscl as f64,
            cthresh,
        };
        let mesh = crate::graphics::g3d::mesh_builder::MeshBuilder::build_hex(&mesher, divisions, radius, 0.2);
        HexMesh::finish(PlanetMesh::new(planet, mesh, Shaders::planet()))
    }
}
