// port of: Mindustry-160.8/core/src/mindustry/world/meta/BlockStatus.java

use arc_core::graphics::color::Color;

use crate::graphics::pal::Pal;

arc_core::java_enum! {
    pub enum BlockStatus {
        active,
        noOutput,
        noInput,
        logicDisable,
        /// identical to inactive, but makes blocks draw a special timer over them when hovered
        inactiveUnitFactory,
        inactive,
    }
}

impl BlockStatus {
    /// `color`
    pub fn color(self) -> Color {
        match self {
            BlockStatus::active => Color::from_rgba8888(0x5ce677ffu32 as i32),
            BlockStatus::noOutput => Color::orange,
            BlockStatus::noInput => Pal::remove,
            BlockStatus::logicDisable => Color::from_rgba8888(0x8a73c6ffu32 as i32),
            BlockStatus::inactiveUnitFactory => Color::lightGray,
            BlockStatus::inactive => Color::lightGray,
        }
    }
}
