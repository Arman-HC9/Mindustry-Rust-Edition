// port of: Arc-160.8/extensions/tiled/src/arc/maps/objects/TextureMapObject.java

//! Represents a map object containing a texture (region)

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::maps::map_object::MapObject;

pub struct TextureMapObject {
    pub base: MapObject,
    pub x: f32,
    pub y: f32,
    pub origin_x: f32,
    pub origin_y: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub rotation: f32,
    pub texture_region: Option<TextureRegion>,
}

crate::impl_map_object!(TextureMapObject, base);

impl Default for TextureMapObject {
    /// Creates an empty texture map object
    fn default() -> Self {
        TextureMapObject {
            base: MapObject::new(),
            x: 0.0,
            y: 0.0,
            origin_x: 0.0,
            origin_y: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            rotation: 0.0,
            texture_region: None,
        }
    }
}

impl TextureMapObject {
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates texture map object with the given region (`TextureMapObject(TextureRegion textureRegion)`)
    pub fn with_region(texture_region: TextureRegion) -> Self {
        TextureMapObject { texture_region: Some(texture_region), ..Self::default() }
    }
}
