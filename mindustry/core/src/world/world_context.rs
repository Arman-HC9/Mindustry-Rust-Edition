// port of: Mindustry-160.8/core/src/mindustry/world/WorldContext.java

use std::rc::Rc;

use crate::world::tile::Tile;

/// `WorldContext`
pub trait WorldContext {
    /// Return a tile in the tile array.
    /// `tile(int index)`
    fn tile(&self, index: i32) -> Rc<Tile>;

    /// Create the tile array.
    /// `resize(int width, int height)`
    fn resize(&self, width: i32, height: i32);

    /// This should create a tile and put it into the tile array, then return it.
    /// `create(int x, int y, int floorID, int overlayID, int wallID)`
    fn create(&self, x: i32, y: i32, floor_id: i32, overlay_id: i32, wall_id: i32) -> Rc<Tile>;

    /// Returns whether the world is already generating.
    /// `isGenerating()`
    fn is_generating(&self) -> bool;

    /// Begins generating.
    /// `begin()`
    fn begin(&self);

    /// End generating, prepares tiles.
    /// `end()`
    fn end(&self);

    /// Called when a building is finished reading.
    /// `onReadBuilding()`
    fn on_read_building(&self) {}

    /// Called when data finishes reading for a tile.
    /// `onReadTileData()`
    fn on_read_tile_data(&self) {}

    /// `getSector()`
    fn get_sector(&self) -> Option<Rc<crate::type_::sector::Sector>> {
        None
    }

    /// @return whether the SaveLoadEvent fired after the end should be counted as a new map load.
    /// `isMap()`
    fn is_map(&self) -> bool {
        false
    }
}
