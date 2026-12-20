// port of: Arc-160.8/extensions/tiled/src/arc/maps/objects/PolylineMapObject.java

//! Represents `Polyline` map objects

use arc_core::math::geom::polyline::Polyline;

use crate::maps::map_object::MapObject;

pub struct PolylineMapObject {
    pub base: MapObject,
    pub polyline: Polyline,
}

crate::impl_map_object!(PolylineMapObject, base);

impl Default for PolylineMapObject {
    /// Creates empty polyline
    fn default() -> Self {
        Self::from_vertices(Vec::new())
    }
}

impl PolylineMapObject {
    /// @param vertices polyline defining vertices (at least 3) (`PolylineMapObject(float[] vertices)`)
    pub fn from_vertices(vertices: Vec<f32>) -> Self {
        PolylineMapObject { base: MapObject::new(), polyline: Polyline::with_vertices(vertices) }
    }

    /// @param polyline the polyline (`PolylineMapObject(Polyline polyline)`)
    pub fn new(polyline: Polyline) -> Self {
        PolylineMapObject { base: MapObject::new(), polyline }
    }
}
