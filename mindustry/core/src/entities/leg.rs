// port of: Mindustry-160.8/core/src/mindustry/entities/Leg.java

use arc_core::math::geom::vec2::Vec2;

/// `Leg`
#[derive(Clone, Default)]
pub struct Leg {
    pub joint: Vec2,
    pub base: Vec2,
    pub group: i32,
    pub moving: bool,
    pub stage: f32,
}
