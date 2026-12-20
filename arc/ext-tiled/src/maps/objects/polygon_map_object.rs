// port of: Arc-160.8/extensions/tiled/src/arc/maps/objects/PolygonMapObject.java

//! Represents `Polygon` map objects

use arc_core::math::geom::polygon::Polygon;

use crate::maps::map_object::MapObject;

pub struct PolygonMapObject {
    pub base: MapObject,
    pub polygon: Polygon,
}

crate::impl_map_object!(PolygonMapObject, base);

impl Default for PolygonMapObject {
    /// Creates empty polygon
    fn default() -> Self {
        Self::from_vertices(Vec::new())
    }
}

impl PolygonMapObject {
    /// @param vertices polygon defining vertices (at least 3) (`PolygonMapObject(float[] vertices)`)
    pub fn from_vertices(vertices: Vec<f32>) -> Self {
        PolygonMapObject { base: MapObject::new(), polygon: Polygon::with_vertices(vertices) }
    }

    /// @param polygon the polygon (`PolygonMapObject(Polygon polygon)`)
    pub fn new(polygon: Polygon) -> Self {
        PolygonMapObject { base: MapObject::new(), polygon }
    }
}
