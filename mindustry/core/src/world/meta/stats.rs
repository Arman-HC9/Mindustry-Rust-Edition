// port of: Mindustry-160.8/core/src/mindustry/world/meta/Stats.java

//! Hold and organizes a list of block stats.

use std::fmt::Display;

use arc_core::core::Core;
use arc_core::rt::java::JavaHash;
use arc_core::scene::ui::layout::cell::Cell;
use arc_core::struct_::ordered_map::OrderedMap;

use crate::world::meta::stat::Stat;
use crate::world::meta::stat_cat::StatCat;
use crate::world::meta::stat_unit::StatUnit;
use crate::world::meta::stat_values::{StatValueRef, StatValues};

impl JavaHash for &'static StatCat {
    /// Java uses the identity hash (unspecified); `toMap()` orders the keys anyway.
    fn java_hash(&self) -> i32 {
        self.id
    }
}

impl JavaHash for &'static Stat {
    fn java_hash(&self) -> i32 {
        self.id
    }
}

#[derive(Default)]
pub struct Stats {
    /// Whether to display stats with categories. If false, categories are completely ignored during display.
    pub use_categories: bool,
    /// @deprecated does nothing, will be removed in v9
    pub intialized: bool,
    /// Production time period in ticks. Used for crafters.
    pub time_period: f32,
    map: Option<OrderedMap<&'static StatCat, OrderedMap<&'static Stat, Vec<StatValueRef>>>>,
    dirty: bool,
}

impl Stats {
    pub fn new() -> Self {
        Stats { use_categories: false, intialized: false, time_period: -1.0, map: None, dirty: false }
    }

    /// `add(Stat, float, StatUnit)` for any numeric value (Java widens int/long/float arguments).
    pub fn add_num(&mut self, stat: &'static Stat, value: impl Into<f64>, unit: &'static StatUnit) {
        self.add_float_unit(stat, value.into() as f32, unit);
    }

    /// Adds a single float value with this stat, formatted to 2 decimal places. (`add(Stat, float, StatUnit)`)
    pub fn add_float_unit(&mut self, stat: &'static Stat, value: f32, unit: &'static StatUnit) {
        self.add(stat, StatValues::number(value, unit));
    }

    /// Adds a single float value with this stat and no unit. (`add(Stat, float)`)
    pub fn add_float(&mut self, stat: &'static Stat, value: f32) {
        self.add_float_unit(stat, value, StatUnit::none());
    }

    /// Adds an integer percent stat value. Value is assumed to be in the 0-1 range.
    pub fn add_percent(&mut self, stat: &'static Stat, value: f32) {
        self.add(stat, StatValues::number((value * 100.0) as i32 as f32, StatUnit::percent()));
    }

    /// Adds a multiplicative modifier stat value. Value is assumed to be in the 0-1 range.
    pub fn add_mult_modifier(&mut self, stat: &'static Stat, value: f32) {
        self.add(stat, StatValues::multiplier_modifier(value));
    }

    /// Adds an percent modifier stat value. Value is assumed to be in the 0-1 range.
    pub fn add_percent_modifier(&mut self, stat: &'static Stat, value: f32) {
        self.add(stat, StatValues::percent_modifier(value));
    }

    /// Adds a single y/n boolean value. (`add(Stat, boolean)`)
    pub fn add_bool(&mut self, stat: &'static Stat, value: bool) {
        self.add(stat, StatValues::bool(value));
    }

    /// Adds a single string value with this stat. (`add(Stat, String, Object...)`)
    pub fn add_string(&mut self, stat: &'static Stat, format: &str, args: &[&dyn Display]) {
        self.add(stat, StatValues::string(format, args));
    }

    /// Replaces a stat, removing the old value if it exists.
    pub fn replace(&mut self, stat: &'static Stat, value: StatValueRef) {
        self.remove(stat);
        self.add(stat, value);
    }

    /// Adds a stat value. (`add(Stat, StatValue)`)
    pub fn add(&mut self, stat: &'static Stat, value: StatValueRef) {
        let map = self.map.get_or_insert_with(OrderedMap::new);
        if !map.contains_key(&stat.category) {
            map.put(stat.category, OrderedMap::new());
        }
        map.get_mut(&stat.category).unwrap().get_or_insert_with(stat, Vec::new).push(value);
        self.dirty = true;
    }

    /// Removes a stat, if it exists.
    pub fn remove(&mut self, stat: &'static Stat) {
        let map = self.map.get_or_insert_with(OrderedMap::new);
        if !map.contains_key(&stat.category) {
            return;
        }
        map.get_mut(&stat.category).unwrap().remove(&stat);
        self.dirty = true;
    }

    /// `toMap()`
    pub fn to_map(&mut self) -> &OrderedMap<&'static StatCat, OrderedMap<&'static Stat, Vec<StatValueRef>>> {
        let map = self.map.get_or_insert_with(OrderedMap::new);
        //sort stats by index if they've been modified
        if self.dirty {
            map.ordered_keys_mut().sort();
            map.for_each_value_mut(|_, value| {
                value.ordered_keys_mut().sort();
            });
            self.dirty = false;
        }
        map
    }

    pub fn stat_info<T: arc_core::scene::element::Element>(cell: Option<&Cell<T>>, stat: Option<&'static Stat>) {
        let (Some(cell), Some(stat)) = (cell, stat) else { return };
        let key = format!("stat.{}", stat.name.to_lowercase());
        if Core::bundle().has(&format!("{key}.info")) {
            cell.tooltip(&format!("@{key}.info"));
        }
    }
}

