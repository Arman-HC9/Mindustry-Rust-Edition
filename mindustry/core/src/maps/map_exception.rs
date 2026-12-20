// port of: Mindustry-160.8/core/src/mindustry/maps/MapException.java

use std::rc::Rc;

use crate::maps::map::Map;

/// `MapException` (a `RuntimeException` carrying the map).
#[derive(Clone)]
pub struct MapException {
    pub map: Rc<Map>,
    pub message: String,
}

impl MapException {
    /// `MapException(Map map, String s)`
    pub fn new(map: Rc<Map>, s: &str) -> Self {
        Self { map, message: s.to_string() }
    }
}

impl std::fmt::Display for MapException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::fmt::Debug for MapException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "MapException({})", self.message)
    }
}

impl std::error::Error for MapException {}
