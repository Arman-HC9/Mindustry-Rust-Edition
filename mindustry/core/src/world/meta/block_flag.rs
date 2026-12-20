// port of: Mindustry-160.8/core/src/mindustry/world/meta/BlockFlag.java

//! Stores special flags of blocks for easy querying.

arc_core::java_enum! {
    pub enum BlockFlag {
        /// Enemy core; primary target for all units.
        core,
        /// Vault/container/etc
        storage,
        /// Something that generates power.
        generator,
        /// Any turret.
        turret,
        /// A block that transforms resources.
        factory,
        /// Repair point.
        repair,
        /// Block that stored power for resupply.
        battery,
        /// Any reactor block.
        reactor,
        /// Blocks that extinguishes fires.
        extinguisher,
        /// Is a drill.
        drill,
        /// Force projector block.
        shield,
        //special, internal identifiers
        launchPad,
        unitCargoUnloadPoint,
        unitAssembler,
        hasFogRadius,
        steamVent,
        blockRepair,
        synced,
    }
}

impl BlockFlag {
    /// `all`
    pub const all: &'static [BlockFlag] = <BlockFlag as arc_core::rt::java::JavaEnum>::ALL;

    /// Values for logic only. Filters out some internal flags.
    pub const allLogic: &'static [BlockFlag] = &[
        BlockFlag::core,
        BlockFlag::storage,
        BlockFlag::generator,
        BlockFlag::turret,
        BlockFlag::factory,
        BlockFlag::repair,
        BlockFlag::battery,
        BlockFlag::reactor,
        BlockFlag::drill,
        BlockFlag::shield,
    ];
}
