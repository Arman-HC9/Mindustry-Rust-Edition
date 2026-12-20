// port of: Arc-160.8/arc-core/src/arc/struct/GridMap.java

use super::long_map::LongMap;

/// A map keyed by 2D integer coordinates, packed into a long (`x << 32 | y`).
#[derive(Clone)]
pub struct GridMap<T> {
    pub map: LongMap<T>,
}

impl<T> Default for GridMap<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> GridMap<T> {
    pub fn new() -> Self {
        GridMap { map: LongMap::new() }
    }

    fn get_hash(x: i32, y: i32) -> i64 {
        ((x as i64) << 32) | (y as i64 & 0xffffffff)
    }

    pub fn get(&self, x: i32, y: i32) -> Option<&T> {
        self.map.get(Self::get_hash(x, y))
    }

    pub fn get_mut(&mut self, x: i32, y: i32) -> Option<&mut T> {
        self.map.get_mut(Self::get_hash(x, y))
    }

    /// `get(int x, int y, T defaultValue)`
    pub fn get_or<'a>(&'a self, x: i32, y: i32, default_value: &'a T) -> &'a T {
        self.map.get(Self::get_hash(x, y)).unwrap_or(default_value)
    }

    pub fn contains_key(&self, x: i32, y: i32) -> bool {
        self.map.contains_key(Self::get_hash(x, y))
    }

    pub fn put(&mut self, x: i32, y: i32, t: T) {
        self.map.put(Self::get_hash(x, y), t);
    }

    pub fn remove(&mut self, x: i32, y: i32) {
        self.map.remove(Self::get_hash(x, y));
    }

    pub fn values(&self) -> impl Iterator<Item = &T> {
        self.map.values()
    }

    pub fn keys(&self) -> impl Iterator<Item = i64> + '_ {
        self.map.keys()
    }

    pub fn clear(&mut self) {
        self.map.clear();
    }

    pub fn size(&self) -> i32 {
        self.map.size()
    }
}
