// port of: Mindustry-160.8/core/src/mindustry/world/blocks/heat/HeatConsumer.java

/// `HeatConsumer`
pub trait HeatConsumer {
    /// `sideHeat()`
    fn side_heat(&self) -> std::cell::RefMut<'_, Vec<f32>>;

    /// `heatRequirement()`
    fn heat_requirement(&self) -> f32;
}
