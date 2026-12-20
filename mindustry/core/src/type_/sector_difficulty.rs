// port of: Mindustry-160.8/core/src/mindustry/type/SectorDifficulty.java

//! Note: Don't use this class; difficulty will be reworked in v9 to use specific discrete values instead of arbitrary
//! numbers.

pub struct SectorDifficulty;

/// Note that these values represent the minimum integer value. Thus, low would be 0-2, medium would be 3-4, etc.
#[allow(non_upper_case_globals)]
impl SectorDifficulty {
    pub const low: i32 = 0;
    pub const medium: i32 = 3;
    pub const high: i32 = 5;
    pub const extreme: i32 = 8;
    pub const eradication: i32 = 10;
    /// special difficulty reserved for 27
    pub const unreasonable: i32 = 13;
}
