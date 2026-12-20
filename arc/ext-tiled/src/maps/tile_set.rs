// port of: Arc-160.8/extensions/tiled/src/arc/maps/TileSet.java

//! A set of tiles, indexed by id.

use arc_core::struct_::int_map::IntMap;

use crate::maps::map_properties::MapProperties;
use crate::maps::map_tile::MapTileRef;

#[derive(Default)]
pub struct TileSet {
    pub name: Option<String>,
    pub properties: MapProperties,
    tiles: IntMap<MapTileRef>,
}

impl TileSet {
    pub fn new() -> Self {
        Self::default()
    }

    /// @return tileset's properties set
    pub fn get_properties(&mut self) -> &mut MapProperties {
        &mut self.properties
    }

    /// Gets the `MapTile` that has the given id.
    /// @param id the id of the `MapTile` to retrieve.
    /// @return tile matching id, null if it doesn't exist
    pub fn get(&self, id: i32) -> Option<MapTileRef> {
        self.tiles.get(id).cloned()
    }

    /// @return iterator to tiles in this tileset (`iterator()`)
    pub fn iter(&self) -> impl Iterator<Item = &MapTileRef> {
        self.tiles.values()
    }

    /// Adds or replaces tile with that id
    pub fn put(&mut self, id: i32, tile: MapTileRef) {
        self.tiles.put(id, tile);
    }

    /// @param id tile's id to be removed
    pub fn remove(&mut self, id: i32) {
        self.tiles.remove(id);
    }

    /// @return the size of this TileSet.
    pub fn size(&self) -> i32 {
        self.tiles.size()
    }
}
