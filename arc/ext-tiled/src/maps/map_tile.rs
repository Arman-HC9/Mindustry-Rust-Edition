// port of: Arc-160.8/extensions/tiled/src/arc/maps/MapTile.java

//! A tile of a `TileSet` (shared by the tile set, the tile layer cells and tile objects: [`MapTileRef`]).

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::maps::map_object::MapObjectRef;
use crate::maps::map_properties::MapProperties;

/// A shared tile.
pub type MapTileRef = Rc<RefCell<MapTile>>;

pub struct MapTile {
    pub id: i32,
    pub region: TextureRegion,
    pub offset_x: f32,
    pub offset_y: f32,
    properties: Option<MapProperties>,
    objects: Option<Vec<MapObjectRef>>,
}

impl MapTile {
    pub fn new(region: TextureRegion) -> Self {
        MapTile { id: 0, region, offset_x: 0.0, offset_y: 0.0, properties: None, objects: None }
    }

    /// @return tile's properties set
    pub fn get_properties(&mut self) -> &mut MapProperties {
        self.properties.get_or_insert_with(MapProperties::new)
    }

    /// @return collection of objects contained in the tile
    pub fn get_objects(&mut self) -> &mut Vec<MapObjectRef> {
        self.objects.get_or_insert_with(Vec::new)
    }
}
