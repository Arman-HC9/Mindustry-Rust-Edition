// port of: Mindustry-160.8/core/src/mindustry/game/GameStats.java

//! Port notes: the `ObjectIntMap<Block>`/`ObjectIntMap<Item>` counters are keyed by object identity (the addresses of the
//! leaked content); they are never iterated.

use std::collections::HashMap;

use crate::type_::item::Item;
use crate::world::block::BlockT;

/// A counter by content object (`ObjectIntMap<T>` keyed by identity).
#[derive(Default)]
pub struct CountMap(HashMap<usize, i32>);

impl CountMap {
    fn key<T: ?Sized>(o: &T) -> usize {
        o as *const T as *const () as usize
    }

    /// `get(key, default)`
    pub fn get<T: ?Sized>(&self, key: &T, default: i32) -> i32 {
        *self.0.get(&Self::key(key)).unwrap_or(&default)
    }

    /// `increment(key)`
    pub fn increment<T: ?Sized>(&mut self, key: &T) {
        *self.0.entry(Self::key(key)).or_insert(0) += 1;
    }

    /// `put(key, value)`
    pub fn put<T: ?Sized>(&mut self, key: &T, value: i32) {
        self.0.insert(Self::key(key), value);
    }

    /// `clear()`
    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// The entries: (address of the key object, value).
    pub fn entries(&self) -> Vec<(usize, i32)> {
        self.0.iter().map(|(k, v)| (*k, *v)).collect()
    }

    /// `put(key, value)` for a content found by name.
    pub fn put_content(&mut self, key: &'static dyn crate::ctype::content::ContentT, value: i32) {
        self.0.insert(Self::key(key), value);
    }
}

/// `GameStats`
#[derive(Default)]
pub struct GameStats {
    /// Enemy (red team) units destroyed.
    pub enemy_units_destroyed: i32,
    /// Total waves lasted.
    pub waves_lasted: i32,
    /// Friendly buildings fully built.
    pub buildings_built: i32,
    /// Friendly buildings fully deconstructed.
    pub buildings_deconstructed: i32,
    /// Friendly buildings destroyed.
    pub buildings_destroyed: i32,
    /// Total units created by any means.
    pub units_created: i32,
    /// Record of blocks that have been placed by count. Used for objectives only.
    pub placed_block_count: CountMap,
    /// Record of enemy blocks that have been destroyed (from any source) by count.
    pub destroyed_block_count: CountMap,
    /// Record of items that have entered the core through transport blocks. Used for tutorial objectives only.
    /// This can easily be "spoofed" with unloaders, so don't use it for anything remotely important.
    pub core_item_count: CountMap,
}

impl GameStats {
    /// `getPlaced(Block block)`
    pub fn get_placed(&self, block: &dyn BlockT) -> i32 {
        self.placed_block_count.get(block, 0)
    }

    /// `getDestroyed(Block block)`
    pub fn get_destroyed(&self, block: &dyn BlockT) -> i32 {
        self.destroyed_block_count.get(block, 0)
    }

    /// `coreItemCount.increment(item)`
    pub fn core_item_increment(&mut self, item: &Item) {
        self.core_item_count.increment(item);
    }
}
