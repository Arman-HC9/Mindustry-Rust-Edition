// port of: Mindustry-160.8/core/src/mindustry/logic/TileLayer.java

arc_core::java_enum! {
    pub enum TileLayer {
        floor,
        ore,
        block,
        building,
    }
}

impl TileLayer {
    /// `all`
    pub const all: &'static [TileLayer] = <TileLayer as arc_core::rt::java::JavaEnum>::ALL;
    /// `settable`
    pub const settable: &'static [TileLayer] = &[TileLayer::floor, TileLayer::ore, TileLayer::block];
}
