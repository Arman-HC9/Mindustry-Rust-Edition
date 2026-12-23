// port of: Mindustry-160.8/core/src/mindustry/game/Rules.java

use arc_core::graphics::color::Color;
use arc_core::rt::reflect::{self as r, Class, ClassOf, FromValue, HasClass, Reflect, ToValue, Value};
use arc_core::struct_::int_set::IntSet;
use arc_core::struct_::object_set::ObjectSet;
use arc_core::struct_::seq::Seq;
use arc_core::struct_::string_map::StringMap;
use arc_core::util::serialization::json::{JResult, Json, JsonSerializable};
use arc_core::util::serialization::json_value::JsonValue;
use arc_core::util::time;
use mindustry_attrs::Reflect;

use crate::audio::music_container::MusicContainer;
use crate::content::items::Items;
use crate::ctype::content_type::ContentType;
use crate::game::team::Team;
use crate::graphics::g3d::planet_params::PlanetParams;
use crate::type_::item_stack::ItemStack;
use crate::type_::unit_type::UnitTypeT;
use crate::vars::Vars;
use crate::world::blocks::attributes::Attributes;

/// `Rules`
#[derive(Clone, Reflect)]
#[java(class = "mindustry.game.Rules")]
pub struct Rules {
    /// Allows editing the rules in-game. Essentially a cheat mode toggle.
    pub allow_edit_rules: bool,
    /// Sandbox mode: Enables infinite resources, build range and build speed.
    pub infinite_resources: bool,
    /// Allow building and deconstructing cores anywhere, as well as showing ui to change teams
    pub core_build_and_config: bool,
    /// Team-specific rules.
    pub teams: TeamRules,
    /// Whether the waves come automatically on a timer. If not, waves come when the play button is pressed.
    pub wave_timer: bool,
    /// Whether the waves can be manually summoned with the play button.
    pub wave_sending: bool,
    /// Whether waves are spawnable at all.
    pub waves: bool,
    /// Whether air units spawn at spawns instead of the edge of the map
    pub air_use_spawns: bool,
    /// If true, units spawn at enemy cores in attack maps with waves enabled.
    pub waves_spawn_at_cores: bool,
    /// Whether the game objective is PvP. Note that this enables automatic hosting.
    pub pvp: bool,
    /// Whether is waiting for players enabled in PvP.
    pub pvp_auto_pause: bool,
    /// Whether pause is enabled or not in singleplayer
    pub pause_disabled: bool,
    /// Whether to pause the wave timer until all enemies are destroyed.
    pub wait_enemies: bool,
    /// Determines if gamemode is attack mode.
    pub attack_mode: bool,
    /// Whether this is the editor gamemode.
    pub editor: bool,
    /// Whether blocks can be repaired by clicking them.
    pub derelict_repair: bool,
    /// Whether a gameover can happen at all. Set this to false to implement custom gameover conditions.
    pub can_game_over: bool,
    /// Whether cores change teams when they are destroyed.
    pub core_capture: bool,
    /// Whether reactors can explode and damage other blocks.
    pub reactor_explosions: bool,
    /// Whether to allow manual unit control.
    pub possession_allowed: bool,
    /// Whether schematics are allowed.
    pub schematics_allowed: bool,
    /// Whether friendly explosions can occur and set fire/damage other blocks.
    pub damage_explosions: bool,
    /// Whether fire (and neoplasm spread) is enabled.
    pub fire: bool,
    /// If true, air and ground units target random things each wave instead of only the core/generators.
    pub random_wave_ai: bool,
    /// EXPERIMENTAL! If true, blocks will update in units and share power.
    pub unit_payload_update: bool,
    /// If true, units' payloads are destroy()ed when the unit is destroyed.
    pub unit_payloads_explode: bool,
    /// Whether cores add to unit limit
    pub unit_cap_variable: bool,
    /// If true, unit spawn points are hidden.
    pub hide_spawns: bool,
    /// Multiplies power output of solar panels.
    pub solar_multiplier: f32,
    /// How fast unit factories build units.
    pub unit_build_speed_multiplier: f32,
    /// Multiplier of resources that units take to build.
    pub unit_cost_multiplier: f32,
    /// How much damage units deal.
    pub unit_damage_multiplier: f32,
    /// How much health units start with.
    pub unit_health_multiplier: f32,
    /// How much damage unit crash damage deals. (Compounds with unitDamageMultiplier)
    pub unit_crash_damage_multiplier: f32,
    /// How fast units can mine.
    pub unit_mine_speed_multiplier: f32,
    /// Time until unit factories activate (global).
    pub unit_factory_activation_delay: f32,
    /// If true, ghost blocks will appear upon destruction, letting builder blocks/units rebuild them.
    pub ghost_blocks: bool,
    /// If true, pings of players from other teams will be shown.
    pub show_other_team_pings: bool,
    /// Whether to allow logic to control units.
    pub logic_unit_control: bool,
    /// Whether to allow units to build with logic.
    pub logic_unit_build: bool,
    /// Whether to allow units to deconstruct blocks with logic.
    pub logic_unit_deconstruct: bool,
    /// If false, world processors can't link to player structures. This is used in the campaign; see issue #12091
    pub world_processor_player_link: bool,
    /// If true, world processors can be edited and placed on this map.
    pub allow_edit_world_processors: bool,
    /// If true, world processors no longer update. Used for testing.
    pub disable_world_processors: bool,
    /// How much health blocks start with.
    pub block_health_multiplier: f32,
    /// How much damage blocks (turrets) deal.
    pub block_damage_multiplier: f32,
    /// Multiplier for buildings resource cost.
    pub build_cost_multiplier: f32,
    /// Multiplier for building speed.
    pub build_speed_multiplier: f32,
    /// Multiplier for percentage of materials refunded when deconstructing.
    pub deconstruct_refund_multiplier: f32,
    /// Multiplier for time in timer objectives.
    pub objective_timer_multiplier: f32,
    /// No-build zone around enemy core radius.
    pub enemy_core_build_radius: f32,
    /// If true, no-build zones are calculated based on the closest core.
    pub polygon_core_protection: bool,
    /// If true, blocks cannot be placed near blocks that are near the enemy team.
    pub place_range_check: bool,
    /// If true, dead teams in PvP automatically have their blocks & units converted to derelict upon death.
    pub cleanup_dead_teams: bool,
    /// If true, items can only be deposited in the core.
    pub only_deposit_core: bool,
    /// If true, Serpulo unloaders can take items from the core.
    pub allow_core_unloaders: bool,
    /// Cooldown, in seconds, of item depositing for players.
    pub item_deposit_cooldown: f32,
    /// If true, every enemy block in the radius of the (enemy) core is destroyed upon death. Used for campaign maps.
    pub core_destroy_clear: bool,
    /// If true, banned blocks are hidden from the build menu.
    pub hide_banned_blocks: bool,
    /// If true, most blocks (including environmental walls) can be deconstructed. This is only meant to be used internally in sandbox/test maps.
    pub allow_environment_deconstruct: bool,
    /// If true, buildings will be constructed instantly, with no limit on blocks placed per second. This is highly experimental and may cause lag!
    pub instant_build: bool,
    /// If true, bannedBlocks becomes a whitelist.
    pub block_whitelist: bool,
    /// If true, bannedUnits becomes a whitelist.
    pub unit_whitelist: bool,
    /// Radius around enemy wave drop zones.
    pub drop_zone_radius: f32,
    /// Time between waves in ticks.
    pub wave_spacing: f32,
    /// Starting wave spacing; if <=0, uses waveSpacing * 2.
    pub initial_wave_spacing: f32,
    /// Wave after which the player 'wins'. Use a value <= 0 to disable.
    pub win_wave: i32,
    /// Base unit cap. Can still be increased by blocks.
    pub unit_cap: i32,
    /// If true, the unit cap is disabled.
    pub disable_unit_cap: bool,
    /// Environment drag multiplier.
    pub drag_multiplier: f32,
    /// Environmental flags that dictate visuals & how blocks function.
    pub env: i32,
    /// Attributes of the environment.
    pub attributes: Attributes,
    /// The sector this game is played on (`sector`).
    pub sector: crate::type_::sector::RulesSector,
    /// Overrides random ambient music to be played.
    pub ambient_music: Option<Seq<MusicContainer>>,
    /// Overrides music that is played in certain situations, like during boss waves or low core health.
    pub dark_music: Option<Seq<MusicContainer>>,
    /// If true, this overrides the game setting to always play ambient music.
    pub always_play_music: bool,
    /// If true, automatic music is disabled.
    pub disable_music: bool,
    /// Multiplier for music volume (max value is 1).
    pub music_volume: f32,
    /// Spawn groups of enemy waves in this game.
    pub spawns: Seq<crate::game::spawn_group::SpawnGroup>,
    /// Starting items put in cores.
    pub loadout: Seq<ItemStack>,
    /// Weather events that occur here.
    pub weather: Seq<crate::type_::weather_class::WeatherEntry>,
    /// Blocks that can only be placed in a limited amount (`blockLimits`, 0 = none).
    pub block_limits: BlockLimits,
    /// Blocks that cannot be built (`bannedBlocks`), by ID.
    pub banned_blocks: BlockIdSet,
    /// Unit types that cannot be built (`bannedUnits`), by ID.
    pub banned_units: UnitTypeIdSet,
    /// Reveals blocks normally not shown in the database (`revealedBlocks`), by ID.
    pub revealed_blocks: BlockIdSet,
    /// Unlocked content (`researched`), as `researched_key` strings.
    pub researched: ResearchedSet,
    /// In-map objective executor.
    pub objectives: crate::game::map_objectives::MapObjectives,
    /// Flags set by objectives. Used in world processors.
    pub objective_flags: ObjectSet<String>,
    /// If true, fog of war is enabled. Enemy units and buildings are hidden unless in radar view.
    pub fog: bool,
    /// If fog = true, this is whether static (black) fog is enabled.
    pub static_fog: bool,
    /// Color for static, undiscovered fog of war areas.
    pub static_color: Color,
    /// Color for discovered but un-monitored fog of war areas.
    pub dynamic_color: Color,
    /// Whether ambient lighting is enabled.
    pub lighting: bool,
    /// Ambient light color, used when lighting is enabled.
    pub ambient_light: Color,
    /// Whether units produce light when lighting is enabled.
    pub unit_light: bool,
    /// team of the player by default.
    pub default_team: &'static Team,
    /// team of the enemy in waves/sectors.
    pub wave_team: &'static Team,
    /// color of clouds that is displayed when the player is landing
    pub cloud_color: Color,
    /// name of the custom mode that this ruleset describes, or null.
    pub mode_name: Option<String>,
    /// Mission string displayed instead of wave/core counter. Null to disable.
    pub mission: Option<String>,
    /// Whether cores incinerate items when full, just like in the campaign.
    pub core_incinerates: bool,
    /// If false, borders fade out into darkness. Only use with custom backgrounds!
    pub border_darkness: bool,
    /// If true, the map play area is cropped based on the rectangle below.
    pub limit_map_area: bool,
    /// Map area limit rectangle.
    pub limit_x: i32,
    pub limit_y: i32,
    /// Map area limit rectangle.
    pub limit_width: i32,
    /// Map area limit rectangle.
    pub limit_height: i32,
    /// If true, blocks outside the map area are disabled.
    pub disable_outside_area: bool,
    /// special tags for additional info.
    pub tags: StringMap,
    /// Name of callback to call for background rendering in mods; see Renderer#addCustomBackground. Runs last.
    pub custom_background_callback: Option<String>,
    /// path to background texture with extension (e.g. "sprites/space.png")
    pub background_texture: Option<String>,
    /// background texture move speed scaling - bigger numbers mean slower movement. 0 to disable.
    pub background_speed: f32,
    /// background texture scaling factor
    pub background_scl: f32,
    /// background UV offsets
    pub background_offset_x: f32,
    /// background UV offsets
    pub background_offset_y: f32,
    /// Parameters for planet rendered in the background. Cannot be changed once a map is loaded.
    pub planet_background: Option<PlanetParams>,
    /// The planet these rules are for (`planet`, `Planets.serpulo` by default).
    pub planet: Option<&'static crate::type_::planet::Planet>,
    /// If the `data` instruction is allowed for world processors
    pub allow_logic_data: bool,
}

impl Default for Rules {
    fn default() -> Self {
        Rules {
            allow_edit_rules: false,
            infinite_resources: false,
            core_build_and_config: false,
            teams: TeamRules::new(),
            wave_timer: true,
            wave_sending: true,
            waves: false,
            air_use_spawns: false,
            waves_spawn_at_cores: true,
            pvp: false,
            pvp_auto_pause: true,
            pause_disabled: false,
            wait_enemies: false,
            attack_mode: false,
            editor: false,
            derelict_repair: true,
            can_game_over: true,
            core_capture: false,
            reactor_explosions: true,
            possession_allowed: true,
            schematics_allowed: true,
            damage_explosions: true,
            fire: true,
            random_wave_ai: false,
            unit_payload_update: false,
            unit_payloads_explode: false,
            unit_cap_variable: true,
            hide_spawns: true,
            solar_multiplier: 1.0,
            unit_build_speed_multiplier: 1.0,
            unit_cost_multiplier: 1.0,
            unit_damage_multiplier: 1.0,
            unit_health_multiplier: 1.0,
            unit_crash_damage_multiplier: 1.0,
            unit_mine_speed_multiplier: 1.0,
            unit_factory_activation_delay: 0.0,
            ghost_blocks: true,
            show_other_team_pings: false,
            logic_unit_control: true,
            logic_unit_build: true,
            logic_unit_deconstruct: false,
            world_processor_player_link: true,
            allow_edit_world_processors: false,
            disable_world_processors: false,
            block_health_multiplier: 1.0,
            block_damage_multiplier: 1.0,
            build_cost_multiplier: 1.0,
            build_speed_multiplier: 1.0,
            deconstruct_refund_multiplier: 0.5,
            objective_timer_multiplier: 1.0,
            enemy_core_build_radius: 400.0,
            polygon_core_protection: false,
            place_range_check: false,
            cleanup_dead_teams: true,
            only_deposit_core: false,
            allow_core_unloaders: true,
            item_deposit_cooldown: 0.5,
            core_destroy_clear: false,
            hide_banned_blocks: false,
            allow_environment_deconstruct: false,
            instant_build: false,
            block_whitelist: false,
            unit_whitelist: false,
            banned_units: UnitTypeIdSet::default(),
            banned_blocks: BlockIdSet::default(),
            revealed_blocks: BlockIdSet::default(),
            block_limits: BlockLimits::default(),
            drop_zone_radius: 300.0,
            wave_spacing: 2.0 * time::toMinutes,
            initial_wave_spacing: 0.0,
            win_wave: 0,
            unit_cap: 0,
            disable_unit_cap: false,
            drag_multiplier: 1.0,
            env: Vars::defaultEnv,
            attributes: Attributes::new(),
            sector: crate::type_::sector::RulesSector(None),
            ambient_music: None,
            dark_music: None,
            always_play_music: false,
            disable_music: false,
            music_volume: 1.0,
            loadout: Seq::from(ItemStack::list(&[(Items::copper(), 100)])),
            spawns: Seq::new(),
            researched: ResearchedSet::default(),
            weather: Seq::new(),
            objectives: crate::game::map_objectives::MapObjectives::new(),
            objective_flags: ObjectSet::new(),
            fog: false,
            static_fog: true,
            static_color: Color::rgbaf(0.0, 0.0, 0.0, 1.0),
            dynamic_color: Color::rgbaf(0.0, 0.0, 0.0, 0.5),
            lighting: false,
            ambient_light: Color::rgbaf(0.01, 0.01, 0.04, 0.99),
            unit_light: true,
            default_team: Team::sharded(),
            wave_team: Team::crux(),
            cloud_color: Color::rgbaf(0.0, 0.0, 0.0, 0.0),
            mode_name: Default::default(),
            mission: Default::default(),
            core_incinerates: true,
            border_darkness: true,
            limit_map_area: false,
            limit_x: 0,
            limit_y: 0,
            limit_width: 1,
            limit_height: 1,
            disable_outside_area: true,
            tags: StringMap::new(),
            custom_background_callback: Default::default(),
            background_texture: Default::default(),
            background_speed: 27000.0,
            background_scl: 1.0,
            background_offset_x: 0.1,
            background_offset_y: 0.1,
            planet_background: None,
            planet: crate::content::planets::Planets::serpulo_opt(),
            allow_logic_data: false,
        }
    }
}

impl Rules {
    /// When a map is played, it uses rules from the rules dialog, which cannot contain patched content, since it doesn't exist at that point in time.
    /// This means that any existing rules containing patched content will contain garbage or empty data.
    /// This function copies original map rule data from `source` (obtained after map load) that may contain new content into this ruleset.
    /// `retainContentFields(Rules source)`
    pub fn retain_content_fields(&mut self, source: &Rules) {
        // these fields can't be modified in the custom rules anyway, so force-overwriting them is fine
        self.spawns = source.spawns.clone();
        self.objectives = source.objectives.clone();
        self.weather = source.weather.clone();

        // TODO: this overwrites banned blocks/units and loadouts if someone set it in custom rules when playing; there isn't a good way to avoid this
        use crate::mod_::data_patcher::DataPatcher;
        let patched = |type_: ContentType, id: i32| Vars::content().get_by_id(type_, id).is_some_and(DataPatcher::is_patch_content);
        if source.banned_blocks.iter().any(|b| patched(ContentType::block, b)) {
            self.banned_blocks = source.banned_blocks.clone();
        }
        if source.banned_units.iter().any(|u| patched(ContentType::unit, u)) {
            self.banned_units = source.banned_units.clone();
        }
        if source.loadout.iter().any(|i| DataPatcher::is_patch_content(i.item)) {
            self.loadout = source.loadout.clone();
        }
    }

    /// Returns the gamemode that best fits these rules.
    /// `mode()`
    pub fn mode(&self) -> crate::game::gamemode::Gamemode {
        use crate::game::gamemode::Gamemode;
        if self.pvp {
            Gamemode::pvp
        } else if self.editor {
            Gamemode::editor
        } else if self.attack_mode {
            Gamemode::attack
        } else if self.infinite_resources {
            Gamemode::sandbox
        } else {
            Gamemode::survival
        }
    }

    /// `hasEnv(int env)`
    pub fn has_env(&self, env: i32) -> bool {
        (self.env & env) != 0
    }

    /// `buildRadius(Team team)`
    pub fn build_radius(&mut self, team: &'static Team) -> f32 {
        let enemy = self.enemy_core_build_radius;
        let t = self.teams.get(team);
        if !t.protect_cores { 0.0 } else { enemy + t.extra_core_build_radius }
    }

    /// `unitBuildSpeed(Team team)`
    pub fn unit_build_speed(&mut self, team: &'static Team) -> f32 {
        self.unit_build_speed_multiplier * self.teams.get(team).unit_build_speed_multiplier
    }

    /// `unitCost(Team team)`
    pub fn unit_cost(&mut self, team: &'static Team) -> f32 {
        self.unit_cost_multiplier * self.teams.get(team).unit_cost_multiplier
    }

    /// `unitDamage(Team team)`
    pub fn unit_damage(&mut self, team: &'static Team) -> f32 {
        self.unit_damage_multiplier * self.teams.get(team).unit_damage_multiplier
    }

    /// `unitHealth(Team team)`
    pub fn unit_health(&mut self, team: &'static Team) -> f32 {
        // a 0 here would be a very bad idea.
        arc_core::math::mathf::java_fmax(self.unit_health_multiplier * self.teams.get(team).unit_health_multiplier, 0.000001)
    }

    /// `unitCrashDamage(Team team)`
    pub fn unit_crash_damage(&mut self, team: &'static Team) -> f32 {
        self.unit_damage(team) * self.unit_crash_damage_multiplier * self.teams.get(team).unit_crash_damage_multiplier
    }

    /// `unitMineSpeed(Team team)`
    pub fn unit_mine_speed(&mut self, team: &'static Team) -> f32 {
        self.unit_mine_speed_multiplier * self.teams.get(team).unit_mine_speed_multiplier
    }

    /// `blockHealth(Team team)`
    pub fn block_health(&mut self, team: &'static Team) -> f32 {
        self.block_health_multiplier * self.teams.get(team).block_health_multiplier
    }

    /// `blockDamage(Team team)`
    pub fn block_damage(&mut self, team: &'static Team) -> f32 {
        self.block_damage_multiplier * self.teams.get(team).block_damage_multiplier
    }

    /// `buildSpeed(Team team)`
    pub fn build_speed(&mut self, team: &'static Team) -> f32 {
        self.build_speed_multiplier * self.teams.get(team).build_speed_multiplier
    }

    /// `unitActivationDelay(Team team)`
    pub fn unit_activation_delay(&mut self, team: &'static Team) -> f32 {
        self.unit_factory_activation_delay + self.teams.get(team).unit_factory_activation_delay
    }

    /// `isInfiniteResources(Team team)`
    pub fn is_infinite_resources(&mut self, team: &'static Team) -> bool {
        self.infinite_resources || self.teams.get(team).infinite_resources
    }

    /// `isBanned(Block block)`
    pub fn is_banned_block(&self, block: &dyn crate::world::block::BlockT) -> bool {
        self.block_whitelist != self.banned_blocks.contains(block.id.get() as i32)
    }

    /// `isBanned(UnitType unit)`
    pub fn is_banned_unit(&self, unit: &dyn UnitTypeT) -> bool {
        self.unit_whitelist != self.banned_units.contains(unit.id.get() as i32)
    }
}

/// A team-specific ruleset.
#[derive(Clone, Reflect)]
#[java(class = "mindustry.game.Rules$TeamRule")]
pub struct TeamRule {
    /// Whether, when AI is enabled, ships should be spawned from the core. TODO remove / unnecessary?
    pub ai_core_spawn: bool,
    /// Whether the core no-build radius/polygonal protection applies to this team, unprotected teams are ignored by team assigner
    pub protect_cores: bool,
    /// Whether the placeRangeCheck applies to this team
    pub check_placement: bool,
    /// If true, blocks don't require power or resources.
    pub cheat: bool,
    /// If true, the core is always filled to capacity with all items.
    pub fill_items: bool,
    /// If true, resources are not consumed when building.
    pub infinite_resources: bool,
    /// EXPERIMENTAL, DO NOT USE: Pre-built base AI. Gives the illusion of intelligent design of pre-building an attack base.
    pub prebuild_ai: bool,
    /// AI that builds random schematics.
    pub build_ai: bool,
    /// Tier of builder AI. [0, 1]
    pub build_ai_tier: f32,
    /// Enables "RTS" unit AI.
    pub rts_ai: bool,
    /// Minimum size of attack squads.
    pub rts_min_squad: i32,
    /// Maximum size of attack squads. Any groups of units above this size will attack targets regardless of weight.
    pub rts_max_squad: i32,
    /// Minimum "advantage" needed for a squad to attack. Higher -> more cautious.
    pub rts_min_weight: f32,
    /// Time until unit factories activate. This is used for enemy teams in attack maps.
    pub unit_factory_activation_delay: f32,
    /// How fast unit factories build units.
    pub unit_build_speed_multiplier: f32,
    /// How much damage units deal.
    pub unit_damage_multiplier: f32,
    /// How much damage unit crash damage deals. (Compounds with unitDamageMultiplier)
    pub unit_crash_damage_multiplier: f32,
    /// How fast units can mine.
    pub unit_mine_speed_multiplier: f32,
    /// Multiplier of resources that units take to build.
    pub unit_cost_multiplier: f32,
    /// How much health units start with.
    pub unit_health_multiplier: f32,
    /// How much health blocks start with.
    pub block_health_multiplier: f32,
    /// How much damage blocks (turrets) deal.
    pub block_damage_multiplier: f32,
    /// Multiplier for building speed.
    pub build_speed_multiplier: f32,
    /// Extra spacing added to the no-build zone around the core.
    pub extra_core_build_radius: f32,
}

/// for reading from json
/// `TeamRule()`
impl Default for TeamRule {
    fn default() -> Self {
        TeamRule {
            ai_core_spawn: true,
            protect_cores: true,
            check_placement: true,
            cheat: false,
            fill_items: false,
            infinite_resources: false,
            prebuild_ai: false,
            build_ai: false,
            build_ai_tier: 1.0,
            rts_ai: false,
            rts_min_squad: 4,
            rts_max_squad: 50,
            rts_min_weight: 1.2,
            unit_factory_activation_delay: 0.0,
            unit_build_speed_multiplier: 1.0,
            unit_damage_multiplier: 1.0,
            unit_crash_damage_multiplier: 1.0,
            unit_mine_speed_multiplier: 1.0,
            unit_cost_multiplier: 1.0,
            unit_health_multiplier: 1.0,
            block_health_multiplier: 1.0,
            block_damage_multiplier: 1.0,
            build_speed_multiplier: 1.0,
            extra_core_build_radius: 0.0,
        }
    }
}

impl TeamRule {
    /// `TeamRule(Team team)`
    pub fn new(team: &'static Team) -> TeamRule {
        let mut r = TeamRule::default();
        if std::ptr::eq(team, Team::derelict()) {
            r.protect_cores = false;
            r.check_placement = false;
        }
        r
    }
}

/// A simple map for storing TeamRules in an efficient way without hashing.
#[derive(Clone)]
pub struct TeamRules {
    values: Vec<Option<TeamRule>>,
}

impl Default for TeamRules {
    fn default() -> Self {
        TeamRules { values: vec![None; Team::all().len()] }
    }
}

impl TeamRules {
    pub fn new() -> TeamRules {
        TeamRules::default()
    }

    /// `get(Team team)`
    pub fn get(&mut self, team: &'static Team) -> &mut TeamRule {
        self.values[team.id as usize].get_or_insert_with(|| TeamRule::new(team))
    }

    /// The rules of a team, to read them (nothing is created).
    pub fn of(&self, team: &'static Team) -> std::borrow::Cow<'_, TeamRule> {
        match &self.values[team.id as usize] {
            Some(rule) => std::borrow::Cow::Borrowed(rule),
            None => std::borrow::Cow::Owned(TeamRule::new(team)),
        }
    }
}

impl JsonSerializable for TeamRules {
    fn write(&mut self, json: &mut Json) -> JResult<()> {
        for team in Team::all().iter().flatten() {
            if let Some(v) = &self.values[team.id as usize] {
                json.write_value_named_typed(&team.id.to_string(), &v.to_value(), Some(TeamRule::class()), None)?;
            }
        }
        Ok(())
    }

    fn read(&mut self, json: &mut Json, json_data: &JsonValue) -> JResult<()> {
        for value in json_data.iter() {
            let id: usize = value.name().expect("NumberFormatException").parse().expect("NumberFormatException");
            let v = json.read_value(Some(TeamRule::class()), Some(&value))?;
            self.values[id] = Some(TeamRule::from_value(&v));
        }
        Ok(())
    }
}

pub static TEAM_RULES_CLASS: Class = Class {
    new_instance: Some(|| Value::obj(TeamRules::default())),
    ..Class::plain("mindustry.game.Rules$TeamRules", Some(&r::OBJECT))
};

impl Reflect for TeamRules {
    fn get_class(&self) -> &'static Class {
        &TEAM_RULES_CLASS
    }

    fn as_json_serializable(&mut self) -> Option<&mut dyn JsonSerializable> {
        Some(self)
    }
}

impl ClassOf for TeamRules {
    const CLASS: &'static Class = &TEAM_RULES_CLASS;
}

impl ToValue for TeamRules {
    fn to_value(&self) -> Value {
        Value::obj(self.clone())
    }
}

impl FromValue for TeamRules {
    fn from_value(v: &Value) -> Self {
        match v {
            Value::Obj(o) => o.borrow().downcast_ref::<TeamRules>().expect("ClassCastException").clone(),
            _ => panic!("IllegalArgumentException: expected TeamRules"),
        }
    }
}


/// Defines a set of content IDs as the `ObjectSet<T>` of the Java field (`ContentRef` values in reflection).
macro_rules! content_id_set {
    ($(#[$m:meta])* $name:ident, $t:ty, $ctype:expr, $class:expr) => {
        $(#[$m])*
        #[derive(Clone, Default, PartialEq)]
        pub struct $name(pub IntSet);

        impl std::ops::Deref for $name {
            type Target = IntSet;
            fn deref(&self) -> &IntSet {
                &self.0
            }
        }

        impl std::ops::DerefMut for $name {
            fn deref_mut(&mut self) -> &mut IntSet {
                &mut self.0
            }
        }

        impl ClassOf for $name {
            const CLASS: &'static Class = &r::OBJECT_SET;
            const ARGS: &'static [&'static Class] = &[$class];
        }

        impl ToValue for $name {
            fn to_value(&self) -> Value {
                let items = self
                    .0
                    .iter()
                    .filter_map(|id| Vars::content().get_by_id($ctype, id))
                    .map(|c| Value::obj(crate::ctype::content::ContentRef { class: $class, content: c }))
                    .collect();
                r::DynList::with_items(&r::OBJECT_SET, items)
            }
        }

        impl FromValue for $name {
            fn from_value(v: &Value) -> Self {
                let Value::Obj(o) = v else { panic!("IllegalArgumentException: expected a set") };
                let b = o.borrow();
                let l = b.downcast_ref::<r::DynList>().expect("ClassCastException: expected a set");
                let mut set = IntSet::new();
                for x in &l.items {
                    if !x.is_null() {
                        set.add(crate::ctype::content::ContentRef::get(x).find_class::<crate::ctype::content::Content>().unwrap().id.get() as i32);
                    }
                }
                $name(set)
            }
        }
    };
}

content_id_set!(
    /// `ObjectSet<Block>`
    BlockIdSet,
    crate::world::block::Block,
    ContentType::block,
    &crate::world::block::BLOCK_CLASS
);
content_id_set!(
    /// `ObjectSet<UnitType>`
    UnitTypeIdSet,
    crate::type_::unit_type::UnitType,
    ContentType::unit,
    &crate::type_::unit_type::UNIT_TYPE_CLASS
);

/// `ObjectIntMap<Block>` (`blockLimits`): block ID -> limit.
#[derive(Clone, Default, PartialEq)]
pub struct BlockLimits(pub arc_core::struct_::int_int_map::IntIntMap);

impl std::ops::Deref for BlockLimits {
    type Target = arc_core::struct_::int_int_map::IntIntMap;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for BlockLimits {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl ClassOf for BlockLimits {
    const CLASS: &'static Class = &r::OBJECT_INT_MAP;
    const ARGS: &'static [&'static Class] = &[&crate::world::block::BLOCK_CLASS];
}

impl ToValue for BlockLimits {
    fn to_value(&self) -> Value {
        let mut m = r::DynMap::new(&r::OBJECT_INT_MAP);
        for (id, limit) in self.0.entries() {
            if let Some(c) = Vars::content().get_by_id(ContentType::block, id) {
                m.put(Value::obj(crate::ctype::content::ContentRef { class: &crate::world::block::BLOCK_CLASS, content: c }), Value::Int(*limit));
            }
        }
        Value::obj(m)
    }
}

impl FromValue for BlockLimits {
    fn from_value(v: &Value) -> Self {
        let Value::Obj(o) = v else { panic!("IllegalArgumentException: expected a map") };
        let b = o.borrow();
        let m = b.downcast_ref::<r::DynMap>().expect("ClassCastException: expected a map");
        let mut out = arc_core::struct_::int_int_map::IntIntMap::new();
        for (k, val) in &m.entries {
            let id = crate::ctype::content::ContentRef::get(k).find_class::<crate::ctype::content::Content>().unwrap().id.get() as i32;
            out.put(id, i32::from_value(val));
        }
        BlockLimits(out)
    }
}

/// `ObjectSet<UnlockableContent>` (`researched`): `researched_key` strings.
#[derive(Clone, Default, PartialEq)]
pub struct ResearchedSet(pub ObjectSet<String>);

impl std::ops::Deref for ResearchedSet {
    type Target = ObjectSet<String>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for ResearchedSet {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl ClassOf for ResearchedSet {
    const CLASS: &'static Class = &r::OBJECT_SET;
    const ARGS: &'static [&'static Class] = &[&crate::ctype::content::UNLOCKABLE_CONTENT_CLASS];
}

impl ToValue for ResearchedSet {
    fn to_value(&self) -> Value {
        let items = self
            .0
            .iter()
            .filter_map(|key| {
                let (t, name) = key.split_once(':')?;
                let ct = ContentType::value_of(t)?;
                Vars::content().get_by_name(ct, Some(name))
            })
            .map(|c| Value::obj(crate::ctype::content::ContentRef { class: &crate::ctype::content::UNLOCKABLE_CONTENT_CLASS, content: c }))
            .collect();
        r::DynList::with_items(&r::OBJECT_SET, items)
    }
}

impl FromValue for ResearchedSet {
    fn from_value(v: &Value) -> Self {
        let Value::Obj(o) = v else { panic!("IllegalArgumentException: expected a set") };
        let b = o.borrow();
        let l = b.downcast_ref::<r::DynList>().expect("ClassCastException: expected a set");
        let mut set = ObjectSet::new();
        for x in &l.items {
            if !x.is_null() {
                set.add(crate::ctype::unlockable_content::researched_key(crate::ctype::content::ContentRef::get(x)));
            }
        }
        ResearchedSet(set)
    }
}
