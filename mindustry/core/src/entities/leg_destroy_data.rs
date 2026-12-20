// port of: Mindustry-160.8/core/src/mindustry/entities/LegDestroyData.java

use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::math::geom::vec2::Vec2;

/// `LegDestroyData`
#[derive(Clone)]
pub struct LegDestroyData {
    pub a: Vec2,
    pub b: Vec2,
    pub region: TextureRegion,
}

impl LegDestroyData {
    /// `LegDestroyData(Vec2 a, Vec2 b, TextureRegion region)`
    pub fn new(a: Vec2, b: Vec2, region: TextureRegion) -> LegDestroyData {
        LegDestroyData { a, b, region }
    }
}
