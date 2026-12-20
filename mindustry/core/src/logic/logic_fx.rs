// port of: Mindustry-160.8/core/src/mindustry/logic/LogicFx.java

//! Port notes: `data` (`Class<?>`) is whether the entry takes a `Block` (the only class used).

use std::cell::RefCell;

use crate::content::fx::Fx;
use crate::entities::effect_class::Effect;

/// `LogicFx.EffectEntry`
#[derive(Clone)]
pub struct EffectEntry {
    pub name: String,
    pub effect: &'static Effect,
    pub size: bool,
    pub rotate: bool,
    pub color: bool,
    /// `data != null` (`Block.class`)
    pub data: bool,
    /// cached bounds for this effect, negative if unset
    pub bounds: f32,
}

impl EffectEntry {
    /// `EffectEntry(Effect effect)`
    pub fn new(effect: &'static Effect) -> EffectEntry {
        EffectEntry { name: String::new(), effect, size: false, rotate: false, color: false, data: false, bounds: -1.0 }
    }
}

thread_local! {
    /// `map` (an `OrderedMap`: insertion order)
    static MAP: RefCell<Vec<EffectEntry>> = const { RefCell::new(Vec::new()) };
}

fn init() {
    MAP.with(|m| {
        if !m.borrow().is_empty() {
            return;
        }
        let rows: &[(&str, &'static Effect, bool, bool, bool, bool, f32)] = &[
            ("warn", Fx::unit_cap_kill(), false, false, false, false, -1.0),
            ("cross", Fx::unit_env_kill(), false, false, false, false, -1.0),
            ("blockFall", Fx::block_crash(), false, false, false, true, 100.0),
            ("placeBlock", Fx::place_block(), true, false, false, false, -1.0),
            ("placeBlockSpark", Fx::core_launch_construct(), true, false, false, false, -1.0),
            ("breakBlock", Fx::break_block(), true, false, false, false, -1.0),
            ("spawn", Fx::spawn(), false, false, false, false, -1.0),
            ("trail", Fx::color_trail(), true, false, true, false, -1.0),
            ("breakProp", Fx::break_prop(), true, false, true, false, -1.0),
            ("smokeCloud", Fx::missile_trail_smoke(), false, false, true, false, -1.0),
            ("vapor", Fx::vapor(), false, false, true, false, -1.0),
            ("hit", Fx::hit_bullet_color(), false, false, true, false, -1.0),
            ("hitSquare", Fx::hit_squares_color(), false, false, true, false, -1.0),
            ("shootSmall", Fx::shoot_small(), false, true, true, false, -1.0),
            ("shootBig", Fx::shoot_titan(), false, true, true, false, -1.0),
            ("smokeSmall", Fx::shoot_small_smoke(), false, true, false, false, -1.0),
            ("smokeBig", Fx::shoot_big_smoke(), false, true, false, false, -1.0),
            ("smokeColor", Fx::shoot_smoke_titan(), false, true, true, false, -1.0),
            ("smokeSquare", Fx::shoot_smoke_square(), false, true, true, false, -1.0),
            ("smokeSquareBig", Fx::shoot_smoke_square_big(), false, true, true, false, -1.0),
            ("spark", Fx::hit_laser_blast(), false, false, true, false, -1.0),
            ("sparkBig", Fx::circle_color_spark(), false, false, true, false, -1.0),
            ("sparkShoot", Fx::color_spark(), false, true, true, false, -1.0),
            ("sparkShootBig", Fx::rand_life_spark(), false, true, true, false, -1.0),
            ("drill", Fx::mine(), false, false, true, false, -1.0),
            ("drillBig", Fx::mine_huge(), false, false, true, false, -1.0),
            ("lightBlock", Fx::light_block(), true, false, true, false, -1.0),
            ("explosion", Fx::dynamic_explosion(), true, false, false, false, -1.0),
            ("smokePuff", Fx::smoke_puff(), false, false, true, false, -1.0),
            ("sparkExplosion", Fx::titan_explosion(), false, false, true, false, -1.0),
            ("crossExplosion", Fx::dynamic_spikes(), true, false, true, false, -1.0),
            ("wave", Fx::dynamic_wave(), true, false, true, false, -1.0),
            ("bubble", Fx::air_bubble(), false, false, false, false, -1.0),
        ];
        let mut map = m.borrow_mut();
        for (name, effect, size, rotate, color, data, bounds) in rows {
            map.push(EffectEntry { name: name.to_string(), effect, size: *size, rotate: *rotate, color: *color, data: *data, bounds: *bounds });
        }
    });
}

/// `LogicFx`
pub struct LogicFx;

impl LogicFx {
    /// `entries()`
    pub fn entries() -> Vec<EffectEntry> {
        init();
        MAP.with(|m| m.borrow().clone())
    }

    /// `get(String name)`
    pub fn get(name: &str) -> Option<EffectEntry> {
        init();
        MAP.with(|m| m.borrow().iter().find(|e| e.name == name).cloned())
    }

    /// Adds an effect entry to the map.
    /// `add(String name, EffectEntry entry)`
    pub fn add(name: &str, mut entry: EffectEntry) {
        init();
        entry.name = name.to_string();
        MAP.with(|m| {
            let mut m = m.borrow_mut();
            match m.iter_mut().find(|e| e.name == name) {
                Some(e) => *e = entry,
                None => m.push(entry),
            }
        });
    }

    /// `all()`
    pub fn all() -> Vec<String> {
        init();
        MAP.with(|m| m.borrow().iter().map(|e| e.name.clone()).collect())
    }
}
