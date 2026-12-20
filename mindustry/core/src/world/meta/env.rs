// port of: Mindustry-160.8/core/src/mindustry/world/meta/Env.java

//! Environmental flags for different types of locations.

pub struct Env;

#[allow(non_upper_case_globals)]
impl Env {
    /// is on a planet
    pub const terrestrial: i32 = 1;
    /// is in space, no atmosphere
    pub const space: i32 = 1 << 1;
    /// is underwater, on a planet
    pub const underwater: i32 = 1 << 2;
    /// has a spores
    pub const spores: i32 = 1 << 3;
    /// has a scorching env effect
    pub const scorching: i32 = 1 << 4;
    /// has oil reservoirs
    pub const groundOil: i32 = 1 << 5;
    /// has water reservoirs
    pub const groundWater: i32 = 1 << 6;
    /// has oxygen in the atmosphere
    pub const oxygen: i32 = 1 << 7;
    /// all attributes combined, only used for bitmasking purposes
    pub const any: i32 = 0xffffffffu32 as i32;
    /// no attributes (0)
    pub const none: i32 = 0;
}
