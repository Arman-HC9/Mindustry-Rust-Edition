// port of: Mindustry-160.8/core/src/mindustry/world/WorldParams.java

/// Parameters for loading or generating a world.
#[derive(Clone, Debug, Default)]
pub struct WorldParams {
    /// For sectors: World generator seed offset.
    pub seed_offset: i32,
    /// For sectors: Whether to save the info once the map is generated. A value of 'false' is used for editor generation.
    pub save_info: bool,
    /// Position in packed x/y format - not array format. Overrides the core position when generating with a FileMapGenerator. 0 to disable.
    pub core_position_override: i32,
}

impl WorldParams {
    /// `new WorldParams()`
    pub fn new() -> WorldParams {
        WorldParams { seed_offset: 0, save_info: true, core_position_override: 0 }
    }
}
