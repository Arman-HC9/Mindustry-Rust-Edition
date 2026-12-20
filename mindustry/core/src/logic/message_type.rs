// port of: Mindustry-160.8/core/src/mindustry/logic/MessageType.java

arc_core::java_enum! {
    pub enum MessageType {
        notify,
        announce,
        toast,
        mission,
    }
}

impl MessageType {
    /// `all`
    pub const all: &'static [MessageType] = <MessageType as arc_core::rt::java::JavaEnum>::ALL;
}
