// port of: Mindustry-160.8/core/src/mindustry/entities/Sized.java

use arc_core::math::geom::position::Position;

/// `Sized` (named `Sized_`: `Sized` is a trait of the Rust prelude).
pub trait Sized_: Position {
    /// `hitSize()`
    fn hit_size(&self) -> f32;
}
