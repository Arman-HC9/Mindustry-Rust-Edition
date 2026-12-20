// port of: Mindustry-160.8/core/src/mindustry/game/CampaignRules.java

use crate::game::difficulty::Difficulty;
use crate::game::rules::Rules;
use crate::gen_::Groups;
use crate::type_::planet::Planet;
use crate::vars::Vars;

#[derive(Clone)]
pub struct CampaignRules {
    pub difficulty: Difficulty,
    pub fog: bool,
    pub hide_spawns: bool,
    pub sector_invasion: bool,
    pub random_wave_ai: bool,
    pub legacy_launch_pads: bool,
    pub rts_ai: bool,
    pub clear_sector_on_lose: bool,
    pub pause_disabled: bool,
}

impl Default for CampaignRules {
    fn default() -> Self {
        Self {
            difficulty: Difficulty::normal,
            fog: false,
            hide_spawns: false,
            sector_invasion: false,
            random_wave_ai: false,
            legacy_launch_pads: false,
            rts_ai: false,
            clear_sector_on_lose: false,
            pause_disabled: false,
        }
    }
}

impl CampaignRules {
    pub fn new() -> Self {
        Self::default()
    }

    /// `apply(Planet planet, Rules rules)`
    pub fn apply(&self, planet: &Planet, rules: &mut Rules) {
        rules.fog = self.fog;
        rules.static_fog = self.fog;
        rules.hide_spawns = self.hide_spawns;
        rules.random_wave_ai = self.random_wave_ai;
        rules.pause_disabled = self.pause_disabled;
        rules.objective_timer_multiplier = self.difficulty.wave_time_multiplier();
        let wave_team = rules.wave_team;
        if planet.show_rts_ai_rule.get() {
            let enabled = self.rts_ai && rules.attack_mode; // if attackMode becomes false (waves enabled), turn off RTS AI
            let swapped = rules.teams.get(wave_team).rts_ai != enabled;

            rules.teams.get(wave_team).rts_ai = enabled;
            rules.teams.get(wave_team).rts_max_squad = 15;

            if swapped && Vars::state().is_game() {
                let units: Vec<_> = Groups::unit().iter().collect();
                for u in units {
                    if std::ptr::eq(u.team(), wave_team) && !u.is_player() {
                        u.reset_controller();
                    }
                }
            }
        }
        rules.teams.get(wave_team).block_health_multiplier = self.difficulty.enemy_health_multiplier();
        rules.teams.get(wave_team).unit_health_multiplier = self.difficulty.enemy_health_multiplier();
        rules.teams.get(wave_team).unit_cost_multiplier = 1.0 / self.difficulty.enemy_spawn_multiplier();
        rules.teams.get(wave_team).unit_build_speed_multiplier = self.difficulty.enemy_spawn_multiplier();
    }
}

// region JSON (`Core.settings.putJson(name + "-campaign-rules", campaignRules)`)

use arc_core::rt::reflect::{self as r, Class, ClassOf, FromValue, Reflect, ToValue, Value};
use arc_core::util::serialization::json::{JResult, Json, JsonSerializable};
use arc_core::util::serialization::json_value::JsonValue;

/// `CampaignRules` for reflection: written field by field in Java's declaration order (Java's `Json` skips fields equal to a default
/// `CampaignRules`; reading accepts both).
pub static CAMPAIGN_RULES_CLASS: Class = Class { new_instance: Some(|| Value::obj(CampaignRules::default())), ..Class::plain("mindustry.game.CampaignRules", Some(&r::OBJECT)) };

impl Reflect for CampaignRules {
    fn get_class(&self) -> &'static Class {
        &CAMPAIGN_RULES_CLASS
    }

    fn as_json_serializable(&mut self) -> Option<&mut dyn JsonSerializable> {
        Some(self)
    }
}

impl ClassOf for CampaignRules {
    const CLASS: &'static Class = &CAMPAIGN_RULES_CLASS;
}

impl ToValue for CampaignRules {
    fn to_value(&self) -> Value {
        Value::obj(self.clone())
    }
}

impl FromValue for CampaignRules {
    fn from_value(v: &Value) -> Self {
        match v {
            Value::Obj(o) => o.borrow().downcast_ref::<CampaignRules>().cloned().unwrap_or_default(),
            _ => CampaignRules::default(),
        }
    }
}

impl JsonSerializable for CampaignRules {
    fn write(&mut self, json: &mut Json) -> JResult<()> {
        let d = CampaignRules::default();
        if self.difficulty != d.difficulty {
            json.write_value_named("difficulty", &Value::str(self.difficulty.name()))?;
        }
        for (name, value, def) in [
            ("fog", self.fog, d.fog),
            ("hideSpawns", self.hide_spawns, d.hide_spawns),
            ("sectorInvasion", self.sector_invasion, d.sector_invasion),
            ("randomWaveAI", self.random_wave_ai, d.random_wave_ai),
            ("legacyLaunchPads", self.legacy_launch_pads, d.legacy_launch_pads),
            ("rtsAI", self.rts_ai, d.rts_ai),
            ("clearSectorOnLose", self.clear_sector_on_lose, d.clear_sector_on_lose),
            ("pauseDisabled", self.pause_disabled, d.pause_disabled),
        ] {
            if value != def {
                json.write_value_named(name, &Value::Bool(value))?;
            }
        }
        Ok(())
    }

    fn read(&mut self, _json: &mut Json, d: &JsonValue) -> JResult<()> {
        if let Some(n) = d.get_string_or("difficulty", None) {
            if let Some(v) = Difficulty::value_of(&n) {
                self.difficulty = v;
            }
        }
        self.fog = d.get_boolean_or("fog", self.fog);
        self.hide_spawns = d.get_boolean_or("hideSpawns", self.hide_spawns);
        self.sector_invasion = d.get_boolean_or("sectorInvasion", self.sector_invasion);
        self.random_wave_ai = d.get_boolean_or("randomWaveAI", self.random_wave_ai);
        self.legacy_launch_pads = d.get_boolean_or("legacyLaunchPads", self.legacy_launch_pads);
        self.rts_ai = d.get_boolean_or("rtsAI", self.rts_ai);
        self.clear_sector_on_lose = d.get_boolean_or("clearSectorOnLose", self.clear_sector_on_lose);
        self.pause_disabled = d.get_boolean_or("pauseDisabled", self.pause_disabled);
        Ok(())
    }
}
