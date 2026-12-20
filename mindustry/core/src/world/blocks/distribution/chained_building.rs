// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/ChainedBuilding.java

use std::rc::Rc;

use crate::gen_::Buildingc;

/// `ChainedBuilding`
pub trait ChainedBuilding {
    /// `next()`
    fn next(&self) -> Option<Rc<dyn Buildingc>>;
}
