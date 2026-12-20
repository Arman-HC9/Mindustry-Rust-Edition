// port of: Mindustry-160.8/core/src/mindustry/logic/LLocate.java

arc_core::java_enum! {
    pub enum LLocate {
        ore,
        building,
        spawn,
        damaged,
    }
}

impl LLocate {
    /// `all`
    pub const all: &'static [LLocate] = <LLocate as arc_core::rt::java::JavaEnum>::ALL;
}
