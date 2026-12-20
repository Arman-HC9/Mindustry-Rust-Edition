// port of: Mindustry-160.8/core/src/mindustry/logic/FetchType.java

arc_core::java_enum! {
    pub enum FetchType {
        unit,
        unitCount,
        player,
        playerCount,
        core,
        coreCount,
        build,
        buildCount,
    }
}

impl FetchType {
    /// `all`
    pub const all: &'static [FetchType] = <FetchType as arc_core::rt::java::JavaEnum>::ALL;
}
