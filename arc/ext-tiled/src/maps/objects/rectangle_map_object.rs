// port of: Arc-160.8/extensions/tiled/src/arc/maps/objects/RectangleMapObject.java

//! Represents a rectangle shaped map object

use arc_core::math::geom::rect::Rect;

use crate::maps::map_object::MapObject;

pub struct RectangleMapObject {
    pub base: MapObject,
    pub rect: Rect,
}

crate::impl_map_object!(RectangleMapObject, base);

impl Default for RectangleMapObject {
    /// Creates a rectangle object which lower left corner is at (0, 0) with width=1 and height=1
    fn default() -> Self {
        Self::new(0.0, 0.0, 1.0, 1.0)
    }
}

impl RectangleMapObject {
    /// Creates a `Rect` object with the given X and Y coordinates along with a given width and height.
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        RectangleMapObject { base: MapObject::new(), rect: Rect::new(x, y, width, height) }
    }
}
