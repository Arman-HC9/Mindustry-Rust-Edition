// port of: Mindustry-160.8/core/src/mindustry/world/meta/BlockGroup.java

arc_core::java_enum! {
    pub enum BlockGroup {
        none,
        walls,
        projectors,
        turrets,
        transportation,
        power,
        liquids,
        drills,
        units,
        logic,
        payloads,
        heat,
    }
}

impl BlockGroup {
    /// if true, any block in this category replaces any other block in this category. (`anyReplace`)
    pub fn any_replace(self) -> bool {
        matches!(
            self,
            BlockGroup::walls
                | BlockGroup::projectors
                | BlockGroup::turrets
                | BlockGroup::transportation
                | BlockGroup::liquids
                | BlockGroup::logic
                | BlockGroup::payloads
                | BlockGroup::heat
        )
    }
}
