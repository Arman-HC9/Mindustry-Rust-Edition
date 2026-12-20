// port of: Mindustry-160.8/core/src/mindustry/graphics/BuildingCacheLayer.java

use crate::graphics::layer::Layer;

arc_core::java_enum! {
    /// `BuildingCacheLayer`
    pub enum BuildingCacheLayer {
        under,
        normal,
    }
}

impl BuildingCacheLayer {
    /// `all`
    pub const all: [BuildingCacheLayer; 2] = [BuildingCacheLayer::under, BuildingCacheLayer::normal];
    /// `amount`
    pub const amount: i32 = 2;
    /// `layers`
    pub const layers: [f32; 2] = [Layer::block - 0.5, Layer::block];

    /// `layer`
    pub fn layer(self) -> f32 {
        match self {
            BuildingCacheLayer::under => Layer::block - 0.5,
            BuildingCacheLayer::normal => Layer::block,
        }
    }
}
