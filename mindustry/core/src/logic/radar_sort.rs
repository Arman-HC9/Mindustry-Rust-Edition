// port of: Mindustry-160.8/core/src/mindustry/logic/RadarSort.java

use arc_core::math::geom::position::Position;

use crate::gen_::Unitc;

arc_core::java_enum! {
    pub enum RadarSort {
        distance,
        health,
        shield,
        armor,
        maxHealth,
    }
}

impl RadarSort {
    /// `all`
    pub const all: &'static [RadarSort] = <RadarSort as arc_core::rt::java::JavaEnum>::ALL;

    /// `func.get(Position pos, Unit other)`
    pub fn func(self, pos: &dyn Position, other: &dyn Unitc) -> f32 {
        match self {
            RadarSort::distance => -pos.dst2_xy(other.get_x(), other.get_y()),
            RadarSort::health => other.health(),
            RadarSort::shield => other.shield(),
            RadarSort::armor => other.armor(),
            RadarSort::maxHealth => other.max_health(),
        }
    }
}
