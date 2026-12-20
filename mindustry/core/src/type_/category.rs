// port of: Mindustry-160.8/core/src/mindustry/type/Category.java

arc_core::java_enum! {
    pub enum Category {
        /// Offensive turrets.
        turret,
        /// Blocks that produce raw resources, such as drills.
        production,
        /// Blocks that move items around.
        distribution,
        /// Blocks that move liquids around.
        liquid,
        /// Blocks that generate or transport power.
        power,
        /// Walls and other defensive structures.
        defense,
        /// Blocks that craft things.
        crafting,
        /// Blocks that create units.
        units,
        /// Things for storage or passive effects.
        effect,
        /// Blocks related to logic.
        logic,
    }
}

impl Category {
    /// `all`
    pub const all: &'static [Category] = <Category as arc_core::rt::java::JavaEnum>::ALL;

    pub fn prev(self) -> Category {
        let len = Self::all.len() as i32;
        Self::all[((self.ordinal() - 1 + len) % len) as usize]
    }

    pub fn next(self) -> Category {
        let len = Self::all.len() as i32;
        Self::all[((self.ordinal() + 1) % len) as usize]
    }
}
