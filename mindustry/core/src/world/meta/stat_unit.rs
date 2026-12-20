// port of: Mindustry-160.8/core/src/mindustry/world/meta/StatUnit.java

//! Defines a unit of measurement for block stats.
//!
//! Port notes: instances are leaked (`&'static StatUnit`, compared by identity); the constants are `StatUnit::blocks()`
//! etc. Icons are the `Iconc` glyph characters.

use std::cell::RefCell;

use arc_core::core::Core;

use crate::gen_::Iconc;

pub struct StatUnit {
    pub space: bool,
    pub name: String,
    pub icon: RefCell<Option<String>>,
}

impl StatUnit {
    /// `StatUnit(String name, boolean space)`
    pub fn new_space(name: &str, space: bool) -> &'static StatUnit {
        Box::leak(Box::new(StatUnit { space, name: name.to_string(), icon: RefCell::new(None) }))
    }

    /// `StatUnit(String name)`
    pub fn new(name: &str) -> &'static StatUnit {
        Self::new_space(name, true)
    }

    /// `StatUnit(String name, String icon)`
    pub fn new_icon(name: &str, icon: String) -> &'static StatUnit {
        let u = Self::new_space(name, true);
        *u.icon.borrow_mut() = Some(icon);
        u
    }

    pub fn localized(&self) -> String {
        if std::ptr::eq(self, StatUnit::none()) {
            return String::new();
        }
        Core::bundle().get(&format!("unit.{}", self.name.to_lowercase()))
    }
}

impl PartialEq for StatUnit {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

/// `"[color]" + glyph + "[]"`
fn icon(color: &str, glyph: u16) -> String {
    format!("[{color}]{}[]", String::from_utf16_lossy(&[glyph]))
}

arc_core::java_statics! {
    StatUnit {
        blocks = StatUnit::new("blocks"),
        blocksSquared = StatUnit::new("blocksSquared"),
        worldUnits = StatUnit::new("worldUnits"),
        tilesSecond = StatUnit::new("tilesSecond"),
        powerSecond = StatUnit::new_icon("powerSecond", icon("accent", Iconc::power)),
        liquidSecond = StatUnit::new_icon("liquidSecond", icon("sky", Iconc::liquid)),
        itemsSecond = StatUnit::new("itemsSecond"),
        liquidUnits = StatUnit::new_icon("liquidUnits", icon("sky", Iconc::liquid)),
        powerUnits = StatUnit::new_icon("powerUnits", icon("accent", Iconc::power)),
        powerEquilibrium = StatUnit::new("powerEquilibrium"),
        heatUnits = StatUnit::new_icon("heatUnits", icon("red", Iconc::waves)),
        degrees = StatUnit::new("degrees"),
        seconds = StatUnit::new("seconds"),
        minutes = StatUnit::new("minutes"),
        shots = StatUnit::new("shots"),
        perSecond = StatUnit::new_space("perSecond", false),
        perMinute = StatUnit::new_space("perMinute", false),
        perShot = StatUnit::new_space("perShot", false),
        perLeg = StatUnit::new("perLeg"),
        perSide = StatUnit::new("perSide"),
        timesSpeed = StatUnit::new_space("timesSpeed", false),
        multiplier = StatUnit::new_space("multiplier", false),
        percent = StatUnit::new_space("percent", false),
        shieldHealth = StatUnit::new("shieldHealth"),
        none = StatUnit::new("none"),
        items = StatUnit::new("items"),
        instant = StatUnit::new("instant"),
    }
}
