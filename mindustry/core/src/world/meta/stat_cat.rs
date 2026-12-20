// port of: Mindustry-160.8/core/src/mindustry/world/meta/StatCat.java

//! A specific category for a stat.
//!
//! Port notes: instances are leaked (`&'static StatCat`, compared by identity); the constants are `StatCat::general()`
//! etc.

use std::cmp::Ordering;
use std::fmt;

use arc_core::core::Core;
use arc_core::rt::global::Global;

static ALL: Global<Vec<&'static StatCat>> = Global::lazy(Vec::new);

pub struct StatCat {
    pub name: String,
    pub id: i32,
}

impl StatCat {
    /// `all`
    pub fn all() -> &'static Vec<&'static StatCat> {
        ALL.get()
    }

    pub fn new(name: &str) -> &'static StatCat {
        let all = ALL.get();
        let cat: &'static StatCat = Box::leak(Box::new(StatCat { name: name.to_string(), id: all.len() as i32 }));
        all.push(cat);
        cat
    }

    pub fn localized(&self) -> String {
        Core::bundle().get(&format!("category.{}", self.name))
    }

    /// `compareTo(StatCat o)`
    pub fn compare_to(&self, o: &StatCat) -> i32 {
        self.id - o.id
    }
}

impl PartialEq for StatCat {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

impl Eq for StatCat {}

impl PartialOrd for StatCat {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for StatCat {
    fn cmp(&self, other: &Self) -> Ordering {
        self.compare_to(other).cmp(&0)
    }
}

impl fmt::Display for StatCat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

impl fmt::Debug for StatCat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

arc_core::java_statics! {
    StatCat {
        general = StatCat::new("general"),
        power = StatCat::new("power"),
        liquids = StatCat::new("liquids"),
        items = StatCat::new("items"),
        crafting = StatCat::new("crafting"),
        function = StatCat::new("function"),
        optional = StatCat::new("optional"),
    }
}
