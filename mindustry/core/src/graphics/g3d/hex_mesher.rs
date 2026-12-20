// port of: Mindustry-160.8/core/src/mindustry/graphics/g3d/HexMesher.java

use arc_core::graphics::color::Color;
use arc_core::math::geom::vec3::Vec3;

use crate::maps::generators::planet_generator::PlanetGeneratorT;

/// Defines color and height for a planet mesh.
pub trait HexMesher {
    /// `getHeight(Vec3 position)`
    fn get_height(&self, _position: &Vec3) -> f32 {
        0.0
    }

    /// `getColor(Vec3 position, Color out)`
    fn get_color(&self, _position: &Vec3, _out: &mut Color) {}

    /// `getEmissiveColor(Vec3 position, Color out)`
    fn get_emissive_color(&self, _position: &Vec3, _out: &mut Color) {}

    /// `isEmissive()`
    fn is_emissive(&self) -> bool {
        false
    }

    /// `skip(Vec3 position)`
    fn skip(&self, _position: &Vec3) -> bool {
        false
    }

    /// `if(mesher instanceof PlanetGenerator generator) generator.seed = generator.baseSeed;` of `MeshBuilder.buildHex`
    fn reset_seed(&self) {}
}

/// A planet generator is a `HexMesher` (Java: `PlanetGenerator implements HexMesher`).
pub struct GeneratorMesher(pub &'static dyn PlanetGeneratorT);

impl HexMesher for GeneratorMesher {
    fn get_height(&self, position: &Vec3) -> f32 {
        PlanetGeneratorT::get_height(self.0, position)
    }

    fn get_color(&self, position: &Vec3, out: &mut Color) {
        PlanetGeneratorT::get_color(self.0, position, out)
    }

    fn get_emissive_color(&self, position: &Vec3, out: &mut Color) {
        PlanetGeneratorT::get_emissive_color(self.0, position, out)
    }

    fn is_emissive(&self) -> bool {
        PlanetGeneratorT::is_emissive(self.0)
    }

    fn skip(&self, position: &Vec3) -> bool {
        PlanetGeneratorT::skip(self.0, position)
    }

    fn reset_seed(&self) {
        let pg = self.0.pg();
        pg.seed.set(pg.base_seed.get());
    }
}
