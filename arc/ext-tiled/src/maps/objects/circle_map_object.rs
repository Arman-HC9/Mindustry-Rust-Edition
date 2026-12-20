// port of: Arc-160.8/extensions/tiled/src/arc/maps/objects/CircleMapObject.java

//! Represents `Circle` shaped map objects

use arc_core::math::geom::circle::Circle;

use crate::maps::map_object::MapObject;

pub struct CircleMapObject {
    pub base: MapObject,
    pub circle: Circle,
}

crate::impl_map_object!(CircleMapObject, base);

impl Default for CircleMapObject {
    /// Creates a circle map object at (0,0) with r=1.0
    fn default() -> Self {
        Self::new(0.0, 0.0, 1.0)
    }
}

impl CircleMapObject {
    /// Creates a circle map object
    pub fn new(x: f32, y: f32, radius: f32) -> Self {
        CircleMapObject { base: MapObject::new(), circle: Circle::new(x, y, radius) }
    }
}
