// port of: Mindustry-160.8/core/src/mindustry/world/TileGen.java

use crate::content::blocks::Blocks;
use crate::world::block::BlockT;

/// `TileGen`
pub struct TileGen {
    pub floor: &'static dyn BlockT,
    pub block: &'static dyn BlockT,
    pub overlay: &'static dyn BlockT,
}

impl TileGen {
    /// `new TileGen()` (the instance initializer calls `reset()`)
    pub fn new() -> TileGen {
        TileGen { floor: Blocks::stone(), block: Blocks::air(), overlay: Blocks::air() }
    }

    /// `reset()`
    pub fn reset(&mut self) {
        self.floor = Blocks::stone();
        self.block = Blocks::air();
        self.overlay = Blocks::air();
    }
}

impl Default for TileGen {
    fn default() -> Self {
        Self::new()
    }
}
