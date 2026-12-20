// port of: Mindustry-160.8/core/src/mindustry/maps/generators/WorldGenerator.java

use std::rc::Rc;

use crate::world::tiles::Tiles;
use crate::world::world_params::WorldParams;

pub trait WorldGenerator {
    fn generate(&self, tiles: &Rc<Tiles>, params: &WorldParams);

    /// Do not modify tiles here. This is only for specialized configuration.
    fn post_generate(&self, _tiles: &Rc<Tiles>) {}
}
