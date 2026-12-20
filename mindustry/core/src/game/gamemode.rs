// port of: Mindustry-160.8/core/src/mindustry/game/Gamemode.java

use arc_core::core::Core;

use crate::game::rules::Rules;

arc_core::java_enum! {
    /// Defines preset rule sets.
    pub enum Gamemode {
        survival,
        sandbox,
        attack,
        pvp,
        editor,
    }
}

impl Gamemode {
    /// `all`
    pub const all: &'static [Gamemode] = <Gamemode as arc_core::rt::java::JavaEnum>::ALL;

    /// `hidden`
    pub fn hidden(self) -> bool {
        matches!(self, Gamemode::editor)
    }

    /// Applies this preset to this ruleset.
    /// `apply(Rules in)`
    pub fn apply(self, rules: &mut Rules) -> &mut Rules {
        match self {
            Gamemode::survival => {
                rules.wave_timer = true;
                rules.waves = true;
            }
            Gamemode::sandbox => {
                rules.infinite_resources = true;
                rules.allow_edit_rules = true;
                rules.waves = true;
                rules.wave_timer = false;
            }
            Gamemode::attack => {
                rules.attack_mode = true;
                rules.wave_timer = true;

                rules.wave_spacing = 2.0 * arc_core::util::time::toMinutes;
                rules.wave_team.rules().infinite_resources = true;
            }
            Gamemode::pvp => {
                rules.pvp = true;
                rules.enemy_core_build_radius = 600.0;
                rules.build_cost_multiplier = 1.0;
                rules.build_speed_multiplier = 1.0;
                rules.unit_build_speed_multiplier = 2.0;
                rules.attack_mode = true;
            }
            Gamemode::editor => {
                rules.infinite_resources = true;
                rules.instant_build = true;
                rules.editor = true;
                rules.waves = false;
                rules.wave_timer = false;
            }
        }
        rules
    }

    /// `valid(Map map)`
    pub fn valid(self, map: &crate::maps::map::Map) -> bool {
        match self {
            Gamemode::survival => map.spawns.get() > 0,
            Gamemode::attack | Gamemode::pvp => map.teams.borrow().size() > 1,
            _ => true,
        }
    }

    /// `description()`
    pub fn description(self) -> String {
        Core::bundle().get(&format!("mode.{}.description", self.name()))
    }

    /// `toString()`
    pub fn to_string_(self) -> String {
        Core::bundle().get(&format!("mode.{}.name", self.name()))
    }
}
