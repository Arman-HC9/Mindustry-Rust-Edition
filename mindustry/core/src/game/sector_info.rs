// port of: Mindustry-160.8/core/src/mindustry/game/SectorInfo.java


use std::rc::Rc;

use arc_core::math::windowed_mean::WindowedMean;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::struct_::seq::Seq;
use arc_core::util::interval::Interval;

use crate::content::blocks::Blocks;
use crate::ctype::unlockable_content::UnlockableT;
use crate::type_::item::Item;
use crate::type_::item_seq::ItemSeq;
use crate::type_::item_stack::ItemStack;
use crate::type_::sector::Sector;
use crate::vars::Vars;
use crate::world::block::BlockT;

/// average window size in samples
const VALUE_WINDOW: usize = 60;
/// refresh period of export in ticks
const REFRESH_PERIOD: f32 = 60.0;

/// An item key compared by identity.
#[derive(Clone, Copy)]
pub struct ItemKey(pub &'static Item);

impl PartialEq for ItemKey {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

impl arc_core::rt::java::JavaHash for ItemKey {
    fn java_hash(&self) -> i32 {
        self.0.id.get() as i32
    }
}

pub struct SectorInfo {
    /// Core input statistics.
    pub production: ObjectMap<ItemKey, ExportStat>,
    /// Raw item production statistics.
    pub raw_production: ObjectMap<ItemKey, ExportStat>,
    /// Export statistics.
    pub export: ObjectMap<ItemKey, ExportStat>,
    /// Import statistics, based on what launch pads are actually receiving.
    pub imports: ObjectMap<ItemKey, ExportStat>,
    /// Items stored in all cores.
    pub items: ItemSeq,
    /// The best available core type.
    pub best_core_type: Option<&'static dyn BlockT>,
    /// Max storage capacity.
    pub storage_capacity: i32,
    /// Whether a core is available here.
    pub has_core: bool,
    /// Last sector preset name set to this sector.
    pub last_preset_name: Option<String>,
    /// Last size of the map.
    pub last_width: i32,
    pub last_height: i32,
    /// Whether this sector was ever fully captured.
    pub was_captured: bool,
    /// Sector that was launched from.
    pub origin: Option<Rc<Sector>>,
    /// Launch destination.
    pub destination: Option<Rc<Sector>>,
    /// Resources known to occur at this sector.
    pub resources: Vec<&'static dyn UnlockableT>,
    /// Whether waves are enabled here.
    pub waves: bool,
    /// Whether attack mode is enabled here.
    pub attack: bool,
    /// Whether this sector has any enemy spawns.
    pub has_spawns: bool,
    /// How many times the player has tried to land at this sector with a fresh core.
    pub attempts: i32,
    /// Wave # from state
    pub wave: i32,
    pub win_wave: i32,
    /// Time between waves.
    pub wave_spacing: f32,
    /// Packed core spawn position.
    pub spawn_position: i32,
    /// How many minutes this sector has been captured.
    pub minutes_captured: f32,
    /// Light coverage in terms of radius.
    pub light_coverage: f32,
    /// Display name.
    pub name: Option<String>,
    /// Displayed icon.
    pub icon: Option<String>,
    /// Displayed icon, as content.
    pub content_icon: Option<&'static dyn UnlockableT>,
    /// Version of generated waves. When it doesn't match, new waves are generated.
    pub wave_version: i32,
    /// Whether this sector was indicated to the player or not.
    pub shown: bool,

    pub import_cooldown_timers: arc_core::struct_::object_float_map::ObjectFloatMap<ItemKey>,
    pub import_rate_cache: Option<Vec<f32>>,

    /// Temporary seq for last imported items. Do not use.
    pub last_imported: ItemSeq,

    /// Counter refresh state.
    time: Interval,
    /// Core item storage input/output deltas.
    core_deltas: Option<Vec<i32>>,
    /// Core item storage input/output deltas.
    production_deltas: Option<Vec<i32>>,
}

impl Default for SectorInfo {
    fn default() -> Self {
        Self::new()
    }
}

impl SectorInfo {
    pub fn new() -> Self {
        Self {
            production: ObjectMap::new(),
            raw_production: ObjectMap::new(),
            export: ObjectMap::new(),
            imports: ObjectMap::new(),
            items: ItemSeq::new(),
            best_core_type: Blocks::core_shard_opt().map(|b| b as &'static dyn BlockT),
            storage_capacity: 0,
            has_core: true,
            last_preset_name: None,
            last_width: 0,
            last_height: 0,
            was_captured: false,
            origin: None,
            destination: None,
            resources: Vec::new(),
            waves: true,
            attack: false,
            has_spawns: true,
            attempts: 0,
            wave: 1,
            win_wave: -1,
            wave_spacing: 2.0 * arc_core::util::time::toMinutes,
            spawn_position: 0,
            minutes_captured: 0.0,
            light_coverage: 0.0,
            name: None,
            icon: None,
            content_icon: None,
            wave_version: -1,
            shown: false,
            import_cooldown_timers: arc_core::struct_::object_float_map::ObjectFloatMap::new(),
            import_rate_cache: None,
            last_imported: ItemSeq::new(),
            time: Interval::new(),
            core_deltas: None,
            production_deltas: None,
        }
    }

    /// @return whether the sector was last saved with the same preset. if false, this means the preset changed, and thus the
    /// spawn/plan data should be discarded.
    pub fn sector_data_matches(&self, sector: &Sector) -> bool {
        if let Some(preset) = sector.preset.get() {
            let map = preset.generator().map();
            if map.width.get() != self.last_width || map.height.get() != self.last_height {
                return false;
            }
        }
        sector.preset.get().map(|p| p.name.clone()) == self.last_preset_name
    }

    /// Handles core item changes.
    pub fn handle_core_item(&mut self, item: &Item, amount: i32) {
        let n = Vars::content().items().len();
        let deltas = self.core_deltas.get_or_insert_with(|| vec![0; n]);
        deltas[item.id.get() as usize] += amount;
    }

    /// Handles raw production stats.
    pub fn handle_production(&mut self, item: &Item, amount: i32) {
        let n = Vars::content().items().len();
        let deltas = self.production_deltas.get_or_insert_with(|| vec![0; n]);
        deltas[item.id.get() as usize] += amount;
    }

    /// Updates export statistics. (`handleItemExport(ItemStack stack)`)
    pub fn handle_item_export_stack(&mut self, stack: &ItemStack) {
        self.handle_item_export(stack.item, stack.amount);
    }

    /// Updates export statistics.
    pub fn handle_item_export(&mut self, item: &'static Item, amount: i32) {
        self.export.get_or_insert_with(ItemKey(item), ExportStat::new).counter += amount as f32;
    }

    /// Updates import statistics.
    pub fn handle_item_import(&mut self, item: &'static Item, amount: i32) {
        self.imports.get_or_insert_with(ItemKey(item), ExportStat::new).counter += amount as f32;
    }

    pub fn get_export(&mut self, item: &'static Item) -> f32 {
        self.export.get_or_insert_with(ItemKey(item), ExportStat::new).mean
    }

    pub fn has_export(&self, item: &'static Item) -> bool {
        self.export.get(&ItemKey(item)).is_some_and(|e| e.mean > 0.0)
    }

    /// `exportRates()`
    pub fn export_rates(&self) -> arc_core::struct_::object_float_map::ObjectFloatMap<ItemKey> {
        let mut map = arc_core::struct_::object_float_map::ObjectFloatMap::new();
        self.export.each(|item, value| {
            map.put(*item, value.mean);
        });
        map
    }

    pub fn any_exports(&self) -> bool {
        if self.export.size() == 0 {
            return false;
        }
        let mut returnf = 0.0f32;
        self.export.each(|_, e| returnf += e.mean);
        returnf >= 0.01
    }

    fn update_stats(map: &mut ObjectMap<ItemKey, ExportStat>) {
        for (_, stat) in map.entries_mut() {
            // initialize stat after loading
            if !stat.loaded {
                stat.means.fill(stat.mean);
                stat.loaded = true;
            }

            stat.means.add(stat.counter.max(0.0));
            stat.counter = 0.0;
            stat.mean = stat.means.raw_mean();
        }
    }

    fn update_delta(item: &'static Item, map: &mut ObjectMap<ItemKey, ExportStat>, deltas: &[i32]) {
        let stat = map.get_or_insert_with(ItemKey(item), ExportStat::new);
        if !stat.loaded {
            stat.means.fill(stat.mean);
            stat.loaded = true;
        }

        // store means
        stat.means.add(deltas[item.id.get() as usize] as f32);
        stat.mean = stat.means.raw_mean();
    }

    /// `prepare(Sector sector)`: prepare data for writing to a save.
    pub fn prepare(&mut self, sector: &Sector) {
        let state = Vars::state();
        // update core items
        self.items.clear();

        let entity = state.rules.default_team.core();

        if let Some(entity) = &entity {
            if let Some(items) = entity.items().as_ref() {
                for i in 0..items.length() {
                    if let Some(item) = Vars::content().item(i) {
                        self.items.set(item, items.get(item));
                    }
                }
            }

            // don't change the spawn position after the sector spawn is set by the generator once
            if self.spawn_position == 0 {
                self.spawn_position = entity.pos();
            }
        }

        self.wave_spacing = state.rules.wave_spacing;
        self.wave = state.wave;
        self.win_wave = state.rules.win_wave;
        self.waves = state.rules.waves;
        self.attack = state.rules.attack_mode;
        self.has_core = entity.is_some();
        self.best_core_type = if !self.has_core {
            Some(Blocks::air())
        } else {
            let cores = state.rules.default_team.cores();
            cores.iter().max_by_key(|e| e.block().size.get()).map(|e| e.block())
        };
        self.storage_capacity = entity.as_ref().map_or(0, |e| crate::world::blocks::storage::core_block::CoreBuild::of(&**e).storage_capacity.get());
        self.has_spawns = Vars::spawner().count_spawns() > 0;
        self.last_preset_name = sector.preset.get().map(|p| p.name.clone());
        self.last_width = Vars::world().width();
        self.last_height = Vars::world().height();

        self.light_coverage = 0.0;
        let data = state.rules.default_team.data();
        for build in data.buildings.borrow().iter() {
            if build.block().emit_light.get() {
                self.light_coverage += build.block().light_radius.get() * build.efficiency();
            }
        }

        self.light_coverage += data.units.borrow().iter().map(|u| u.type_().light_radius.get() / 2.0).sum::<f32>();

        // cap production at raw production.
        let mut caps: Vec<(&'static Item, f32)> = Vec::new();
        self.production.each(|item, stat| {
            let raw = self.raw_production.get(item).map_or(0.0, |s| s.mean);
            caps.push((item.0, stat.mean.min(raw)));
        });
        for (item, mean) in caps {
            if let Some(st) = self.production.get_mut(&ItemKey(item)) {
                st.mean = mean;
            }
        }

        let pads = Vars::indexer().get_flagged(state.rules.default_team, crate::world::meta::block_flag::BlockFlag::launchPad);

        // disable export when launch pads are disabled, or there aren't any active ones
        if pads.size() == 0 || !pads.iter().any(|t| t.efficiency() > 0.0) {
            self.export.clear();
        }
    }

    /// Write contents of meta into main storage.
    /// `write()`
    pub fn write(&mut self) {
        let state = Vars::state();
        // enable attack mode when there's a core.
        let planet = state.rules.sector.as_ref().expect("NullPointerException: state.rules.sector").planet;
        if state.rules.wave_team.core().is_some() {
            self.attack = true;
            if !planet.allow_waves.get() {
                self.win_wave = 0;
            }
        }

        // if there are infinite waves and no win wave, add a win wave.
        if self.win_wave <= 0 && !self.attack && planet.allow_waves.get() {
            self.win_wave = 30;
        }

        if let Some(preset) = state.rules.sector.as_ref().and_then(|s| s.preset.get()) {
            if preset.capture_wave.get() > 0 && !planet.allow_waves.get() {
                self.win_wave = preset.capture_wave.get();
            }
        }

        state.wave = self.wave;
        state.rules.waves = self.waves;
        state.rules.wave_spacing = self.wave_spacing;
        state.rules.win_wave = self.win_wave;
        state.rules.attack_mode = self.attack;

        if let Some(entity) = state.rules.default_team.core() {
            if let Some(items) = entity.items().as_ref() {
                items.clear();
                items.add_seq(&self.items);
                // ensure capacity.
                let cap = crate::world::blocks::storage::core_block::CoreBuild::of(&*entity).storage_capacity.get();
                let mut all: Vec<(&'static Item, i32)> = Vec::new();
                items.each(|i, a| all.push((i, a)));
                for (i, a) in all {
                    items.set(i, arc_core::math::mathf::Mathf::clamp_int(a, 0, cap));
                }
            }
        }
    }

    /// Update averages of various stats, updates some special sector logic.
    /// Called every frame.
    pub fn update(&mut self) {
        self.update_with(None);
    }

    /// `update()` with the import rates of this sector (`getImportRates(state.getPlanet())`, computed by [`Sector::update_info`]).
    pub fn update_with(&mut self, import_rates: Option<&[f32]>) {
        // updating in multiplayer as a client doesn't make sense
        if Vars::net().client() {
            return;
        }

        // refresh throughput
        if self.time.get(REFRESH_PERIOD) {
            Self::update_stats(&mut self.export);
            Self::update_stats(&mut self.imports);

            let n = Vars::content().items().len();
            let core_deltas = self.core_deltas.get_or_insert_with(|| vec![0; n]).clone();
            let production_deltas = self.production_deltas.get_or_insert_with(|| vec![0; n]).clone();

            // refresh core items
            let items: Vec<&'static Item> = Vars::content().items();
            for item in items {
                Self::update_delta(item, &mut self.production, &core_deltas);
                Self::update_delta(item, &mut self.raw_production, &production_deltas);

                // cap production/export by production
                let raw = self.raw_production.get(&ItemKey(item)).map_or(0.0, |s| s.mean);
                {
                    let p = self.production.get_mut(&ItemKey(item)).unwrap();
                    p.mean = p.mean.min(raw);
                }

                let prod_mean = self.production.get(&ItemKey(item)).unwrap().mean;
                if let Some(e) = self.export.get_mut(&ItemKey(item)) {
                    // export can, at most, be the raw items being produced from factories + the items being taken from the core
                    e.mean = e.mean.min(raw + (-prod_mean).max(0.0));
                }

                if let (Some(rates), Some(i)) = (import_rates, self.imports.get_mut(&ItemKey(item))) {
                    // import can't exceed max import rate
                    i.mean = i.mean.min(rates[item.id.get() as usize]);
                }
            }

            for d in self.core_deltas.as_mut().unwrap().iter_mut() {
                *d = 0;
            }
            for d in self.production_deltas.as_mut().unwrap().iter_mut() {
                *d = 0;
            }
        }
    }
}

pub struct ExportStat {
    pub counter: f32,
    pub means: WindowedMean,
    pub loaded: bool,

    /// mean in terms of items produced per refresh rate (currently, per second)
    pub mean: f32,
}

impl ExportStat {
    pub fn new() -> Self {
        Self { counter: 0.0, means: WindowedMean::new(VALUE_WINDOW as i32), loaded: false, mean: 0.0 }
    }

    /// `toString()`
    pub fn java_to_string(&self) -> String {
        arc_core::rt::java::float_to_string(self.mean)
    }
}

impl Default for ExportStat {
    fn default() -> Self {
        Self::new()
    }
}

#[allow(dead_code)]
fn _unused(_: &Seq<()>) {}

// region JSON (`Core.settings.putJson(planet.name + "-s-" + id + "-info", info)`)

use arc_core::rt::reflect::{self as r, Class, ClassOf, FromValue, Reflect, ToValue, Value};
use arc_core::util::serialization::json::{JResult, Json, JsonSerializable};
use arc_core::util::serialization::json_value::JsonValue;

/// `SectorInfo` for reflection: written field by field in Java's declaration order (Java's `Json` skips fields equal to a
/// default `SectorInfo`; reading accepts both).
pub static SECTOR_INFO_CLASS: Class = Class { new_instance: Some(|| Value::obj(SectorInfo::new())), ..Class::plain("mindustry.game.SectorInfo", Some(&r::OBJECT)) };

impl Reflect for SectorInfo {
    fn get_class(&self) -> &'static Class {
        &SECTOR_INFO_CLASS
    }

    fn as_json_serializable(&mut self) -> Option<&mut dyn JsonSerializable> {
        Some(self)
    }
}

impl ClassOf for SectorInfo {
    const CLASS: &'static Class = &SECTOR_INFO_CLASS;
}

impl ToValue for SectorInfo {
    fn to_value(&self) -> Value {
        panic!("UnsupportedOperationException: SectorInfo is written through `SectorInfo::write_json`")
    }
}

impl FromValue for SectorInfo {
    fn from_value(_v: &Value) -> Self {
        panic!("UnsupportedOperationException: SectorInfo is read through `SectorInfo::read_json`")
    }
}

fn write_stats(json: &mut Json, name: &str, map: &ObjectMap<ItemKey, ExportStat>) -> JResult<()> {
    json.write_object_start_named(name)?;
    for (k, v) in map.entries() {
        json.write_object_start_named(&k.0.name)?;
        json.write_value_named("mean", &Value::Float(v.mean))?;
        json.write_object_end()?;
    }
    json.write_object_end()
}

fn read_stats(data: Option<JsonValue>, map: &mut ObjectMap<ItemKey, ExportStat>) {
    let Some(data) = data else { return };
    let mut c = data.child();
    while let Some(entry) = c {
        let name = entry.name().unwrap_or_default();
        if let Some(item) = Vars::content().by_name(&name).and_then(|c| c.find_class::<Item>()) {
            let mut stat = ExportStat::new();
            stat.mean = entry.get_float_or("mean", 0.0);
            map.put(ItemKey(item), stat);
        }
        c = entry.next();
    }
}

fn sector_name(s: &Sector) -> String {
    format!("{}-{}", s.planet.name, s.id)
}

fn read_sector(name: &str) -> Option<Rc<Sector>> {
    let idx = name.rfind('-')?;
    let planet = Vars::content().get_by_name(crate::ctype::content_type::ContentType::planet, Some(&name[..idx]))?;
    let planet = planet.find_class::<crate::type_::planet::Planet>()?;
    let id: usize = name[idx + 1..].parse().ok()?;
    planet.sectors.borrow().get(id).cloned()
}

impl JsonSerializable for SectorInfo {
    fn write(&mut self, json: &mut Json) -> JResult<()> {
        write_stats(json, "production", &self.production)?;
        write_stats(json, "rawProduction", &self.raw_production)?;
        write_stats(json, "export", &self.export)?;
        write_stats(json, "imports", &self.imports)?;
        json.write_value_named("items", &Value::obj(self.items.clone()))?;
        if let Some(b) = self.best_core_type {
            json.write_value_named("bestCoreType", &Value::str(&b.name))?;
        }
        json.write_value_named("storageCapacity", &Value::Int(self.storage_capacity))?;
        json.write_value_named("hasCore", &Value::Bool(self.has_core))?;
        if let Some(n) = &self.last_preset_name {
            json.write_value_named("lastPresetName", &Value::str(n))?;
        }
        json.write_value_named("lastWidth", &Value::Int(self.last_width))?;
        json.write_value_named("lastHeight", &Value::Int(self.last_height))?;
        json.write_value_named("wasCaptured", &Value::Bool(self.was_captured))?;
        if let Some(o) = &self.origin {
            json.write_value_named("origin", &Value::str(&sector_name(o)))?;
        }
        if let Some(d) = &self.destination {
            json.write_value_named("destination", &Value::str(&sector_name(d)))?;
        }
        json.write_array_start_named("resources")?;
        for u in &self.resources {
            json.write_value(&Value::str(&u.name))?;
        }
        json.write_array_end()?;
        json.write_value_named("waves", &Value::Bool(self.waves))?;
        json.write_value_named("attack", &Value::Bool(self.attack))?;
        json.write_value_named("hasSpawns", &Value::Bool(self.has_spawns))?;
        json.write_value_named("attempts", &Value::Int(self.attempts))?;
        json.write_value_named("wave", &Value::Int(self.wave))?;
        json.write_value_named("winWave", &Value::Int(self.win_wave))?;
        json.write_value_named("waveSpacing", &Value::Float(self.wave_spacing))?;
        json.write_value_named("spawnPosition", &Value::Int(self.spawn_position))?;
        json.write_value_named("minutesCaptured", &Value::Float(self.minutes_captured))?;
        json.write_value_named("lightCoverage", &Value::Float(self.light_coverage))?;
        if let Some(n) = &self.name {
            json.write_value_named("name", &Value::str(n))?;
        }
        if let Some(n) = &self.icon {
            json.write_value_named("icon", &Value::str(n))?;
        }
        if let Some(c) = self.content_icon {
            json.write_value_named("contentIcon", &Value::str(&c.name))?;
        }
        json.write_value_named("waveVersion", &Value::Int(self.wave_version))?;
        json.write_value_named("shown", &Value::Bool(self.shown))?;
        Ok(())
    }

    fn read(&mut self, json: &mut Json, d: &JsonValue) -> JResult<()> {
        self.production = ObjectMap::new();
        self.raw_production = ObjectMap::new();
        self.export = ObjectMap::new();
        self.imports = ObjectMap::new();
        read_stats(d.get("production"), &mut self.production);
        read_stats(d.get("rawProduction"), &mut self.raw_production);
        read_stats(d.get("export"), &mut self.export);
        read_stats(d.get("imports"), &mut self.imports);
        if let Some(i) = d.get("items") {
            self.items.read(json, &i)?;
        }
        if let Some(n) = d.get_string_or("bestCoreType", None) {
            if let Some(c) = Vars::content().block_by_name(&n) {
                self.best_core_type = Some(c);
            }
        }
        self.storage_capacity = d.get_int_or("storageCapacity", self.storage_capacity);
        self.has_core = d.get_boolean_or("hasCore", self.has_core);
        self.last_preset_name = d.get_string_or("lastPresetName", None);
        self.last_width = d.get_int_or("lastWidth", 0);
        self.last_height = d.get_int_or("lastHeight", 0);
        self.was_captured = d.get_boolean_or("wasCaptured", false);
        self.origin = d.get_string_or("origin", None).and_then(|n| read_sector(&n));
        self.destination = d.get_string_or("destination", None).and_then(|n| read_sector(&n));
        self.resources.clear();
        if let Some(res) = d.get("resources") {
            let mut c = res.child();
            while let Some(e) = c {
                if !e.is_null() {
                    if let Some(u) = e.as_string().and_then(|n| Vars::content().by_name(&n)).and_then(|c| c.as_unlockable()) {
                        self.resources.push(unsafe { &*(u as *const dyn UnlockableT) });
                    }
                }
                c = e.next();
            }
        }
        self.waves = d.get_boolean_or("waves", true);
        self.attack = d.get_boolean_or("attack", false);
        self.has_spawns = d.get_boolean_or("hasSpawns", true);
        self.attempts = d.get_int_or("attempts", 0);
        self.wave = d.get_int_or("wave", 1);
        self.win_wave = d.get_int_or("winWave", -1);
        self.wave_spacing = d.get_float_or("waveSpacing", self.wave_spacing);
        self.spawn_position = d.get_int_or("spawnPosition", 0);
        self.minutes_captured = d.get_float_or("minutesCaptured", 0.0);
        self.light_coverage = d.get_float_or("lightCoverage", 0.0);
        self.name = d.get_string_or("name", None);
        self.icon = d.get_string_or("icon", None);
        self.content_icon = d.get_string_or("contentIcon", None).and_then(|n| Vars::content().by_name(&n)).and_then(|c| c.as_unlockable()).map(|u| unsafe { &*(u as *const dyn UnlockableT) });
        self.wave_version = d.get_int_or("waveVersion", -1);
        self.shown = d.get_boolean_or("shown", false);
        Ok(())
    }
}

