// port of: Mindustry-160.8/core/src/mindustry/graphics/g3d/SunMesh.java

use arc_core::graphics::color::Color;
use arc_core::math::geom::vec3::Vec3;
use arc_core::math::mathf::Mathf;
use arc_core::util::noise::simplex::Simplex;

use crate::graphics::g3d::hex_mesh::HexMesh;
use crate::graphics::g3d::hex_mesher::HexMesher;
use crate::graphics::g3d::planet_mesh::PlanetMesh;
use crate::graphics::shaders::Shaders;
use crate::type_::planet::Planet;

/// `SunMesh` (a `HexMesh`)
pub struct SunMesh;

struct SunMesher {
    octaves: f64,
    persistence: f64,
    scl: f64,
    pow: f64,
    mag: f64,
    color_scale: f32,
    colors: Vec<Color>,
}

impl HexMesher for SunMesher {
    fn get_height(&self, _position: &Vec3) -> f32 {
        0.0
    }

    fn get_color(&self, position: &Vec3, out: &mut Color) {
        let height = arc_core::rt::fdlibm::pow(Simplex::noise3d(0, self.octaves, self.persistence, self.scl, position.x as f64, position.y as f64, position.z as f64) as f64, self.pow) * self.mag;
        out.set_color(&self.colors[Mathf::clamp_int((height * self.colors.len() as f64) as i32, 0, self.colors.len() as i32 - 1) as usize]);
        out.mul_f(self.color_scale);
    }
}

#[allow(clippy::new_ret_no_self)]
impl SunMesh {
    /// `SunMesh(Planet planet, int divisions, double octaves, double persistence, double scl, double pow, double mag, float colorScale, Color... colors)`
    #[allow(clippy::too_many_arguments)]
    pub fn new(planet: &'static Planet, divisions: i32, octaves: f64, persistence: f64, scl: f64, pow: f64, mag: f64, color_scale: f32, colors: Vec<Color>) -> PlanetMesh {
        let mesher = SunMesher { octaves, persistence, scl, pow, mag, color_scale, colors };
        HexMesh::with_mesher(planet, &mesher, divisions, Shaders::unlit())
    }
}
