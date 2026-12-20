// port of: Arc-160.8/extensions/tiled/src/arc/maps/objects/TileMapObject.java

//! A `MapObject` with a `MapTile`. Can be both `StaticTiledMapTile` or `AnimatedTiledMapTile`. For compatibility
//! reasons, this extends `TextureMapObject`. Use `MapTile.region` instead of `#textureRegion`.
//! @author Daniel Holderbaum

use crate::maps::map_tile::MapTileRef;
use crate::maps::objects::texture_map_object::TextureMapObject;

pub struct TileMapObject {
    pub texture: TextureMapObject,
    pub flip_horizontally: bool,
    pub flip_vertically: bool,
    pub tile: MapTileRef,
}

crate::impl_map_object!(TileMapObject, texture.base);

impl TileMapObject {
    /// Creates a `TileMapObject` that represents a map tile.
    /// @param tile the tile used by this object
    pub fn new(tile: MapTileRef, flip_horizontally: bool, flip_vertically: bool) -> Self {
        let mut texture_region = tile.borrow().region.clone();
        texture_region.flip(flip_horizontally, flip_vertically);
        let mut texture = TextureMapObject::new();
        texture.texture_region = Some(texture_region);
        TileMapObject { texture, flip_horizontally, flip_vertically, tile }
    }
}
