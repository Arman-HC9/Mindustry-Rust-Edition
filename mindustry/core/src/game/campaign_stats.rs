// port of: Mindustry-160.8/core/src/mindustry/game/CampaignStats.java

use crate::game::game_stats::CountMap;

/// Statistics for a specific planet's campaign.
#[derive(Default)]
pub struct CampaignStats {
    /// Enemy units destroyed by type.
    pub enemy_units_destroyed: CountMap,
    /// Record of enemy blocks that have been destroyed (from any source) by count.
    pub enemy_buildings_destroyed: CountMap,
    /// Player team units produced by type.
    pub units_produced: CountMap,
    /// Player team units destroyed by type.
    pub units_destroyed: CountMap,
    /// Record of blocks that have been placed by count.
    pub buildings_built: CountMap,
    /// Record of blocks that have been placed by count.
    pub buildings_deconstructed: CountMap,
    /// Record of blocks that have been placed by count.
    pub buildings_destroyed: CountMap,
    /// Total campaign playtime in milliseconds.
    pub playtime: i64,
    /// Total game-overs.
    pub sectors_lost: i32,
    /// Total times a sector has been captured. If you lose (or get invaded) and re-capture something, this still counts.
    pub sectors_captured: i32,
    /// Total waves lasted.
    pub waves_lasted: i32,
}

impl CampaignStats {
    pub fn new() -> Self {
        Self::default()
    }
}

// region JSON (`Core.settings.putJson(name + "-campaign-stats", campaignStats)`)

use arc_core::rt::reflect::{self as r, Class, ClassOf, FromValue, Reflect, ToValue, Value};
use arc_core::util::serialization::json::{JResult, Json, JsonSerializable};
use arc_core::util::serialization::json_value::JsonValue;

use crate::ctype::content::ContentT;
use crate::vars::Vars;

/// `CampaignStats` for reflection.
pub static CAMPAIGN_STATS_CLASS: Class = Class { new_instance: Some(|| Value::obj(CampaignStats::default())), ..Class::plain("mindustry.game.CampaignStats", Some(&r::OBJECT)) };

impl Reflect for CampaignStats {
    fn get_class(&self) -> &'static Class {
        &CAMPAIGN_STATS_CLASS
    }

    fn as_json_serializable(&mut self) -> Option<&mut dyn JsonSerializable> {
        Some(self)
    }
}

impl ClassOf for CampaignStats {
    const CLASS: &'static Class = &CAMPAIGN_STATS_CLASS;
}

impl ToValue for CampaignStats {
    fn to_value(&self) -> Value {
        panic!("UnsupportedOperationException: CampaignStats is written through its JsonSerializable")
    }
}

impl FromValue for CampaignStats {
    fn from_value(_v: &Value) -> Self {
        panic!("UnsupportedOperationException: CampaignStats is read through its JsonSerializable")
    }
}

/// The content keys of a `CountMap`, by name.
fn write_counts(json: &mut Json, name: &str, map: &CountMap) -> JResult<()> {
    let entries = map.entries();
    if entries.is_empty() {
        return Ok(());
    }
    // find the content objects by address
    let mut by_addr: std::collections::HashMap<usize, &'static dyn ContentT> = std::collections::HashMap::new();
    for t in crate::ctype::content_type::ContentType::all {
        for c in Vars::content().get_by(*t).iter() {
            by_addr.insert(*c as *const dyn ContentT as *const () as usize, *c);
        }
    }
    json.write_object_start_named(name)?;
    for (addr, value) in entries {
        if let Some(u) = by_addr.get(&addr).and_then(|c| c.as_unlockable()) {
            json.write_value_named(&u.name, &Value::Int(value))?;
        }
    }
    json.write_object_end()
}

fn read_counts(d: &JsonValue, name: &str, map: &mut CountMap) {
    map.clear();
    let Some(obj) = d.get(name) else { return };
    let mut c = obj.child();
    while let Some(e) = c {
        if let Some(content) = Vars::content().by_name(&e.name().unwrap_or_default()) {
            map.put_content(content, e.as_int());
        }
        c = e.next();
    }
}

impl JsonSerializable for CampaignStats {
    fn write(&mut self, json: &mut Json) -> JResult<()> {
        write_counts(json, "enemyUnitsDestroyed", &self.enemy_units_destroyed)?;
        write_counts(json, "enemyBuildingsDestroyed", &self.enemy_buildings_destroyed)?;
        write_counts(json, "unitsProduced", &self.units_produced)?;
        write_counts(json, "unitsDestroyed", &self.units_destroyed)?;
        write_counts(json, "buildingsBuilt", &self.buildings_built)?;
        write_counts(json, "buildingsDeconstructed", &self.buildings_deconstructed)?;
        write_counts(json, "buildingsDestroyed", &self.buildings_destroyed)?;
        if self.playtime != 0 {
            json.write_value_named("playtime", &Value::Long(self.playtime))?;
        }
        if self.sectors_lost != 0 {
            json.write_value_named("sectorsLost", &Value::Int(self.sectors_lost))?;
        }
        if self.sectors_captured != 0 {
            json.write_value_named("sectorsCaptured", &Value::Int(self.sectors_captured))?;
        }
        if self.waves_lasted != 0 {
            json.write_value_named("wavesLasted", &Value::Int(self.waves_lasted))?;
        }
        Ok(())
    }

    fn read(&mut self, _json: &mut Json, d: &JsonValue) -> JResult<()> {
        read_counts(d, "enemyUnitsDestroyed", &mut self.enemy_units_destroyed);
        read_counts(d, "enemyBuildingsDestroyed", &mut self.enemy_buildings_destroyed);
        read_counts(d, "unitsProduced", &mut self.units_produced);
        read_counts(d, "unitsDestroyed", &mut self.units_destroyed);
        read_counts(d, "buildingsBuilt", &mut self.buildings_built);
        read_counts(d, "buildingsDeconstructed", &mut self.buildings_deconstructed);
        read_counts(d, "buildingsDestroyed", &mut self.buildings_destroyed);
        self.playtime = d.get_long_or("playtime", 0);
        self.sectors_lost = d.get_int_or("sectorsLost", 0);
        self.sectors_captured = d.get_int_or("sectorsCaptured", 0);
        self.waves_lasted = d.get_int_or("wavesLasted", 0);
        Ok(())
    }
}
