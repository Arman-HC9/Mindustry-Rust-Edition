// port of: Mindustry-160.8/core/src/mindustry/world/blocks/UnitTetherBlock.java

/// `UnitTetherBlock`
pub trait UnitTetherBlock {
    /// `spawned(int id)`
    fn spawned(&self, id: i32);
}
