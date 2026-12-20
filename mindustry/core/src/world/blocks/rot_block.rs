// port of: Mindustry-160.8/core/src/mindustry/world/blocks/RotBlock.java

/// `RotBlock`
pub trait RotBlock {
    /// `buildRotation()`
    fn build_rotation(&self) -> f32;
}
