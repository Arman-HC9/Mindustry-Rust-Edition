// port of: Mindustry-160.8/core/src/mindustry/io/SaveMeta.java

use std::rc::Rc;

use arc_core::struct_::string_map::StringMap;
use arc_core::util::serialization::json_reader::JsonReader;

use crate::game::rules::Rules;
use crate::maps::map::Map;

/// `SaveMeta`
pub struct SaveMeta {
    pub version: i32,
    pub build: i32,
    pub timestamp: i64,
    pub time_played: i64,
    pub map: Option<Rc<Map>>,
    pub wave: i32,
    pub rules: Rules,
    pub tags: StringMap,
    pub mods: Vec<String>,
}

impl SaveMeta {
    /// `SaveMeta(int version, long timestamp, long timePlayed, int build, String map, int wave, Rules rules, StringMap tags)`
    pub fn new(version: i32, timestamp: i64, time_played: i64, build: i32, map: Option<&str>, wave: i32, rules: Rules, tags: StringMap) -> SaveMeta {
        // JsonIO.read(String[].class, tags.get("mods", "[]"))
        let mods_text = tags.get(&"mods".to_string()).cloned().unwrap_or_else(|| "[]".to_string());
        let mods_json = JsonReader::new().parse(&mods_text);
        let mods = mods_json.as_string_array().into_iter().map(|s| s.unwrap_or_default()).collect();
        SaveMeta { version, build, timestamp, time_played, map: crate::vars::Vars::maps_opt().and_then(|maps| maps.all().into_iter().find(|m| Some(m.name().as_str()) == map)), wave, rules, tags, mods }
    }

    /// `isMap()`
    pub fn is_map(&self) -> bool {
        self.tags.contains_key(&"name".to_string())
    }
}
