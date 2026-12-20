// port of: Arc-160.8/extensions/tiled/src/arc/maps/TileSets.java

//! Collection of `TileSet`

use crate::maps::map_tile::MapTileRef;
use crate::maps::tile_set::TileSet;

#[derive(Default)]
pub struct TileSets {
    tilesets: Vec<TileSet>,
}

impl TileSets {
    /// Creates an empty collection of tilesets.
    pub fn new() -> Self {
        Self::default()
    }

    /// @param index index to get the desired `TileSet` at.
    /// @return tileset at index (`getTileSet(int index)`)
    pub fn get_tile_set(&self, index: i32) -> &TileSet {
        &self.tilesets[index as usize]
    }

    /// @param name Name of the `TileSet` to retrieve.
    /// @return tileset with matching name, null if it doesn't exist (`getTileSet(String name)`)
    pub fn get_tile_set_named(&self, name: &str) -> Option<&TileSet> {
        self.tilesets.iter().find(|t| t.name.as_deref() == Some(name))
    }

    /// @param tileset set to be added to the collection
    pub fn add_tile_set(&mut self, tileset: TileSet) {
        self.tilesets.push(tileset);
    }

    /// Removes tileset at index (`removeTileSet(int index)`)
    pub fn remove_tile_set(&mut self, index: i32) {
        self.tilesets.remove(index as usize);
    }

    /// @param tileset set to be removed (identity) (`removeTileSet(TileSet tileset)`)
    pub fn remove_tile_set_ref(&mut self, tileset: &TileSet) {
        if let Some(i) = self.tilesets.iter().position(|t| std::ptr::eq(t, tileset)) {
            self.tilesets.remove(i);
        }
    }

    /// @param id id of the `MapTile` to get.
    /// @return tile with matching id, null if it doesn't exist
    pub fn get_tile(&self, id: i32) -> Option<MapTileRef> {
        // The purpose of backward iteration here is to maintain backwards compatibility
        // with maps created with earlier versions of a shared tileset.  The assumption
        // is that the tilesets are in order of ascending firstgid, and by backward
        // iterating precedence for conflicts is given to later tilesets in the list,
        // which are likely to be the earlier version of any given gid.
        // See TiledMapModifiedExternalTilesetTest for example of this issue.
        self.tilesets.iter().rev().find_map(|tileset| tileset.get(id))
    }

    /// @return iterator to tilesets (`iterator()`)
    pub fn iter(&self) -> impl Iterator<Item = &TileSet> {
        self.tilesets.iter()
    }
}
