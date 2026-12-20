// port of: Arc-160.8/extensions/tiled/src/arc/maps/objects/EllipseMapObject.java

//! Represents `Ellipse` map objects.

use arc_core::math::geom::ellipse::Ellipse;

use crate::maps::map_object::MapObject;

pub struct EllipseMapObject {
    pub base: MapObject,
    pub ellipse: Ellipse,
}

crate::impl_map_object!(EllipseMapObject, base);

impl Default for EllipseMapObject {
    /// Creates an `Ellipse` object whose lower left corner is at (0, 0) with width=1 and height=1
    fn default() -> Self {
        Self::new(0.0, 0.0, 1.0, 1.0)
    }
}

impl EllipseMapObject {
    /// Creates an `Ellipse` object with the given X and Y coordinates along with a given width and height.
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        EllipseMapObject { base: MapObject::new(), ellipse: Ellipse::new(x, y, width, height) }
    }
}
