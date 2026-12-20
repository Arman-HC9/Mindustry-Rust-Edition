// port of: Mindustry-160.8/core/src/mindustry/world/blocks/heat/HeatBlock.java

/// `HeatBlock`
pub trait HeatBlock {
    /// `heat()`
    fn heat(&self) -> f32;

    /// @return heat as a fraction of max heat
    /// `heatFrac()`
    fn heat_frac(&self) -> f32;
}
