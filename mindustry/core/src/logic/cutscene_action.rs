// port of: Mindustry-160.8/core/src/mindustry/logic/CutsceneAction.java

arc_core::java_enum! {
    pub enum CutsceneAction {
        active,
        pan,
        zoom,
        stop,
        shake,
        getHud,
        setHud,
    }
}

impl CutsceneAction {
    /// `all`
    pub const all: &'static [CutsceneAction] = <CutsceneAction as arc_core::rt::java::JavaEnum>::ALL;
}
