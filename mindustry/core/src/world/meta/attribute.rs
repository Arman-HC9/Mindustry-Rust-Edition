// port of: Mindustry-160.8/core/src/mindustry/world/meta/Attribute.java

//! Port notes: attributes are leaked (`&'static Attribute`, compared by identity); `all` grows with `add()` like the
//! Java array. The constants are created together at first access, in declaration order.

use std::fmt;

use arc_core::rt::global::Global;
use arc_core::struct_::object_map::ObjectMap;

pub struct Attribute {
    pub id: i32,
    pub name: String,
}

struct Registry {
    all: Vec<&'static Attribute>,
    map: ObjectMap<String, &'static Attribute>,
}

static REGISTRY: Global<Registry> = Global::lazy(|| Registry { all: Vec::new(), map: ObjectMap::new() });

impl Attribute {
    /// @return the environmental value for this attribute.
    /// `env()`
    pub fn env(&self) -> f32 {
        match crate::vars::Vars::state_opt() {
            None => 0.0,
            Some(state) => state.env_attrs.get(self),
        }
    }

    /// `all`
    pub fn all() -> &'static Vec<&'static Attribute> {
        Self::init_class();
        &REGISTRY.get().all
    }

    /// `map`
    pub fn map() -> &'static ObjectMap<String, &'static Attribute> {
        Self::init_class();
        &REGISTRY.get().map
    }

    /// `all.clone()` and `map.copy()` (the state the data patcher restores).
    pub fn snapshot() -> (Vec<&'static Attribute>, ObjectMap<String, &'static Attribute>) {
        Self::init_class();
        let r = REGISTRY.get();
        let mut map = ObjectMap::new();
        map.put_all(&r.map);
        (r.all.clone(), map)
    }

    /// `all = oldAttributes; map = oldAttributeMap`
    pub fn restore(old: (Vec<&'static Attribute>, ObjectMap<String, &'static Attribute>)) {
        let r = REGISTRY.get();
        r.all = old.0;
        r.map = old.1;
    }

    fn init_class() {
        let _ = Attribute::heat();
    }

    /// Never returns null, may throw an exception if not found.
    pub fn get(name: &str) -> &'static Attribute {
        Self::map().get(&name.to_string()).unwrap_or_else(|| panic!("IllegalArgumentException: Unknown Attribute type: {name}"))
    }

    /// May return null.
    pub fn get_or_null(name: &str) -> Option<&'static Attribute> {
        Self::map().get(&name.to_string()).copied()
    }

    /// @return Whether an attribute exists.
    pub fn exists(name: &str) -> bool {
        Self::map().contains_key(&name.to_string())
    }

    /// Automatically registers this attribute for use. Do not call after mod init.
    pub fn add(name: &str) -> &'static Attribute {
        let registry = REGISTRY.get();
        let a: &'static Attribute = Box::leak(Box::new(Attribute { id: registry.all.len() as i32, name: name.to_string() }));
        registry.all.push(a);
        registry.map.put(name.to_string(), a);
        a
    }
}

impl PartialEq for Attribute {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

impl fmt::Display for Attribute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

impl fmt::Debug for Attribute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

arc_core::java_statics! {
    Attribute {
        /// Heat content. Used for thermal generator yield.
        heat = Attribute::add("heat"),
        /// Spore content. Used for cultivator yield.
        spores = Attribute::add("spores"),
        /// Water content. Used for water extractor yield.
        water = Attribute::add("water"),
        /// Oil content. Used for oil extractor yield.
        oil = Attribute::add("oil"),
        /// Light coverage. Negative values decrease solar panel efficiency.
        light = Attribute::add("light"),
        /// Used for sand extraction.
        sand = Attribute::add("sand"),
        /// Used for erekir vents only.
        steam = Attribute::add("steam"),
    }
}
