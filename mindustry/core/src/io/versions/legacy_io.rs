// port of: Mindustry-160.8/core/src/mindustry/io/versions/LegacyIO.java

// PORT-INCOMPLETE: `readServers()` (the join dialog's `Server` type is part of the UI).

use arc_core::struct_::string_map::StringMap;

/// `LegacyIO.unitMap`: maps old unit names to new ones.
pub fn unit_map() -> StringMap {
    StringMap::of(&[
        ("titan", &"mace"),
        ("chaos-array", &"scepter"),
        ("eradicator", &"reign"),
        ("eruptor", &"atrax"),
        ("wraith", &"flare"),
        ("ghoul", &"horizon"),
        ("revenant", &"zenith"),
        ("lich", &"antumbra"),
        ("reaper", &"eclipse"),
        ("draug", &"mono"),
        ("phantom", &"poly"),
        ("spirit", &"poly"),
    ])
}
