// port of: Mindustry-160.8/core/src/mindustry/logic/LUnitControl.java

arc_core::java_enum! {
    pub enum LUnitControl {
        idle,
        stop,
        r#move,
        approach,
        pathfind,
        autoPathfind,
        boost,
        target,
        targetp,
        itemDrop,
        itemTake,
        payDrop,
        payTake,
        payEnter,
        mine,
        flag,
        build,
        deconstruct,
        getBlock,
        within,
        unbind,
    }
}

impl LUnitControl {
    /// `all`
    pub const all: &'static [LUnitControl] = <LUnitControl as arc_core::rt::java::JavaEnum>::ALL;

    /// `params`
    pub fn params(self) -> &'static [&'static str] {
        match self {
            LUnitControl::idle => &[],
            LUnitControl::stop => &[],
            LUnitControl::r#move => &["x", "y"],
            LUnitControl::approach => &["x", "y", "radius"],
            LUnitControl::pathfind => &["x", "y"],
            LUnitControl::autoPathfind => &[],
            LUnitControl::boost => &["enable"],
            LUnitControl::target => &["x", "y", "shoot"],
            LUnitControl::targetp => &["unit", "shoot"],
            LUnitControl::itemDrop => &["to", "amount"],
            LUnitControl::itemTake => &["from", "item", "amount"],
            LUnitControl::payDrop => &[],
            LUnitControl::payTake => &["takeUnits"],
            LUnitControl::payEnter => &[],
            LUnitControl::mine => &["x", "y"],
            LUnitControl::flag => &["value"],
            LUnitControl::build => &["x", "y", "block", "rotation", "config"],
            LUnitControl::deconstruct => &["x", "y"],
            LUnitControl::getBlock => &["x", "y", "type", "building", "floor"],
            LUnitControl::within => &["x", "y", "radius", "result"],
            LUnitControl::unbind => &[],
        }
    }
}
