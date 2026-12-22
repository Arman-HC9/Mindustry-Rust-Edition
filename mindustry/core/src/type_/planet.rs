// port of: Mindustry-160.8/core/src/mindustry/type/Planet.java


use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::rt::reflect::{FromValue, Value};
use arc_core::graphics::color::Color;
use arc_core::math::angles::Angles;
use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::object_int_map::ObjectIntMap;

use arc_core::graphics::color::Color as ArcColor;
use arc_core::graphics::gl_class::Gl;
use arc_core::graphics::blending::Blending;
use arc_core::math::geom::bezier::Bezier;
use arc_core::math::geom::path::Path;
use arc_core::util::time::Time;
use arc_ext_g3d::graphics::g3d::vertex_batch3_d::VertexBatch3D;
use arc_ext_g3d::graphics::g3d::plane_batch3_d::PlaneBatch3D;
use arc_ext_g3d::math::geom::intersector3_d::Intersector3D;
use arc_ext_g3d::math::geom::mat3_d::Mat3D;
use arc_ext_g3d::math::geom::ray::Ray;

use crate::graphics::g3d::generic_mesh::GenericMesh;
use crate::graphics::g3d::mesh_builder::MeshBuilder;
use crate::graphics::g3d::planet_params::PlanetParams;
use crate::graphics::g3d::planet_renderer::{PlanetRenderer, OUTLINE_RAD};
use crate::graphics::g3d::shader_sphere_mesh::ShaderSphereMesh;
use crate::graphics::shaders::Shaders;
use crate::content::blocks::Blocks;
use crate::content::planets::Planets;
use crate::content::tech_tree::{TechNode, TechTree};
use crate::ctype::content::{leak, ContentExt, ContentT, ContentVt};
use crate::ctype::content_type::ContentType;
use crate::ctype::unlockable_content::{UnlockableContent, UnlockableT};
use crate::game::campaign_rules::CampaignRules;
use crate::game::campaign_stats::CampaignStats;
use crate::game::rules::Rules;
use crate::graphics::g3d::planet_grid::{Ptile, PlanetGrid};
use crate::maps::generators::planet_generator::PlanetGeneratorT;
use crate::type_::sector::Sector;
use crate::type_::sector_preset::SectorPreset;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::attributes::Attributes;
use crate::world::meta::env::Env;

/// `Planet.PlanetData`
#[derive(Default)]
pub struct PlanetData {
    pub presets: ObjectIntMap<String>,
    pub attack_sectors: Vec<i32>,
}

pub struct Planet {
    pub unlockable: UnlockableContent,

    /// Position in global coordinates. Will be 0,0,0 until the Universe updates it.
    pub position: Cell<Vec3>,
    /// Grid used for the sectors on the planet. Null if this planet can't be landed on.
    pub grid: RefCell<Option<Rc<PlanetGrid>>>,
    /// Generator that will make the planet. Can be null for planets that don't need to be landed on.
    pub generator: Cell<Option<&'static dyn PlanetGeneratorT>>,
    /// Array of sectors; directly maps to tiles in the grid.
    pub sectors: RefCell<Vec<Rc<Sector>>>,
    /// Default spacing between planet orbits in world units. This is defined per-parent!
    pub orbit_spacing: Cell<f32>,
    /// Radius of this planet's sphere. Does not take into account satellites.
    pub radius: Cell<f32>,
    /// Camera radius offset.
    pub cam_radius: Cell<f32>,
    /// Minimum camera zoom value.
    pub min_zoom: Cell<f32>,
    /// Maximum camera zoom value.
    pub max_zoom: Cell<f32>,
    /// Whether to draw the orbital circle.
    pub draw_orbit: Cell<bool>,
    /// Atmosphere radius adjustment parameters.
    pub atmosphere_rad_in: Cell<f32>,
    pub atmosphere_rad_out: Cell<f32>,
    /// Frustum sphere clip radius.
    pub clip_radius: Cell<f32>,
    /// Orbital radius around the sun. Do not change unless you know exactly what you are doing.
    pub orbit_radius: Cell<f32>,
    /// Total radius of this planet and all its children.
    pub total_radius: Cell<f32>,
    /// Time for the planet to orbit around the sun once, in seconds. One year.
    pub orbit_time: Cell<f32>,
    /// Time for the planet to perform a full revolution, in seconds. One day.
    pub rotate_time: Cell<f32>,
    /// Random orbit angle offset to prevent planets from starting out in a line.
    pub orbit_offset: Cell<f32>,
    /// Approx. radius of one sector.
    pub sector_approx_radius: Cell<f32>,
    /// Whether this planet is tidally locked relative to its parent - see https://en.wikipedia.org/wiki/Tidal_locking
    pub tidal_lock: Cell<bool>,
    /// Whether this planet is listed in the planet access UI.
    pub accessible: Cell<bool>,
    /// Environment flags for sectors on this planet.
    pub default_env: Cell<i32>,
    /// Environment attributes.
    pub default_attributes: RefCell<Attributes>,
    /// If true, a day/night cycle is simulated.
    pub update_lighting: Cell<bool>,
    /// Day/night cycle parameters.
    pub light_src_from: Cell<f32>,
    pub light_src_to: Cell<f32>,
    pub light_dst_from: Cell<f32>,
    pub light_dst_to: Cell<f32>,
    /// The default starting sector displayed to the map dialog.
    pub start_sector: Cell<i32>,
    /// Seed for sector base generation on this planet. -1 to use a random one based on ID.
    pub sector_seed: Cell<i32>,
    /// multiplier for core item capacity when launching
    pub launch_capacity_multiplier: Cell<f32>,
    /// Whether the bloom render effect is enabled.
    pub bloom: Cell<bool>,
    /// Whether this planet is displayed.
    pub visible: Cell<bool>,
    /// Tint of clouds displayed when landing.
    pub land_cloud_color: Cell<Color>,
    /// For suns, this is the color that shines on other planets. Does nothing for children.
    pub light_color: Cell<Color>,
    /// Atmosphere tint for landable planets.
    pub atmosphere_color: Cell<Color>,
    /// Icon for appearance in planet list.
    pub icon_color: Cell<Color>,
    /// Whether this planet has an atmosphere.
    pub has_atmosphere: Cell<bool>,
    /// Whether to allow users to specify a custom launch schematic for this map.
    pub allow_launch_schematics: Cell<bool>,
    /// Whether to allow users to specify the resources they take to this map.
    pub allow_launch_loadout: Cell<bool>,
    /// Whether to simulate sector invasions from enemy bases.
    pub allow_sector_invasion: Cell<bool>,
    /// If true, legacy launch pads can be enabled.
    pub allow_legacy_launch_pads: Cell<bool>,
    /// If true, sectors saves are cleared when lost.
    pub clear_sector_on_lose: Cell<bool>,
    /// Multiplier for enemy rebuild speeds; only applied in campaign (not standard rules)
    pub enemy_build_speed_multiplier: Cell<f32>,
    /// Default activation delay for enemy factories, if not set in the campaign.
    pub enemy_factory_activation_delay: Cell<f32>,
    /// If true, the enemy team always has infinite items.
    pub enemy_infinite_items: Cell<bool>,
    /// If true, enemy cores are replaced with spawnpoints on this planet (for invasions)
    pub enemy_core_spawn_replace: Cell<bool>,
    /// If true, blocks in the radius of the core will be removed and "built up" in a shockwave upon landing.
    pub prebuild_base: Cell<bool>,
    /// If true, waves are created on sector loss. TODO remove.
    pub allow_waves: Cell<bool>,
    /// If false, players are unable to land on this planet's numbered sectors.
    pub allow_launch_to_numbered: Cell<bool>,
    /// If true, the player is allowed to change the difficulty/rules in the planet UI.
    pub allow_campaign_rules: Cell<bool>,
    /// If true, this overrides the game setting to always play ambient music.
    pub always_play_music: Cell<bool>,
    /// Plays in the planet dialog when this planet is selected.
    pub launch_music: RefCell<std::sync::Arc<arc_core::audio::music::Music>>,
    /// Overrides random ambient music to be played.
    pub ambient_music: RefCell<Option<Vec<std::sync::Arc<arc_core::audio::music::Music>>>>,
    /// Overrides music that is played in certain situations, like during boss waves or low core health.
    pub dark_music: RefCell<Option<Vec<std::sync::Arc<arc_core::audio::music::Music>>>>,
    /// Icon as displayed in the planet selection dialog. This is a string, as drawables are null at load time.
    pub icon: RefCell<String>,
    /// Default core block for launching.
    pub default_core: Cell<Option<&'static dyn BlockT>>,
    /// Parent body that this planet orbits around. If null, this planet is considered to be in the middle of the solar system.
    pub parent: Cell<Option<&'static Planet>>,
    /// The root parent of the whole solar system this planet is in.
    pub solar_system: Cell<Option<&'static Planet>>,
    /// All planets orbiting this one, in ascending order of radius.
    pub children: RefCell<Vec<&'static Planet>>,
    /// Default root node shown when the tech tree is opened here.
    pub tech_tree: Cell<Option<&'static TechNode>>,
    /// Planets that can be launched to from this one.
    pub launch_candidates: RefCell<Vec<&'static Planet>>,
    /// Whether interplanetary accelerators can launch to 'any' procedural sector on this planet's surface.
    pub allow_self_sector_launch: Cell<bool>,
    /// If true, all content in this planet's tech tree will be assigned this planet in their shownPlanets.
    pub auto_assign_planet: Cell<bool>,
    /// Content (usually planet-specific) that is unlocked upon landing here.
    pub unlocked_on_land: RefCell<Vec<&'static dyn UnlockableT>>,

    /// If set, this planet will have the same stats as its parent. Use for shared campaigns.
    pub stat_parent: Cell<Option<&'static Planet>>,

    /// Planets that are allowed to update at the same time as this one for background calculations.
    pub update_group: RefCell<Vec<&'static Planet>>,
    /// Global difficulty/modifier settings for this planet's campaign.
    pub campaign_rules: RefCell<CampaignRules>,
    /// Defaults applied to the rules.
    pub campaign_rule_defaults: RefCell<CampaignRules>,
    /// Sets up rules on game load for any sector on this planet. In JSON mods, this field is called "rules", and expects an object.
    pub rule_setter: RefCell<Rc<dyn Fn(&mut Rules)>>,
    /// Replaces specific blocks on the map upon sector capture. Used for metal floor tiles on Serpulo. Unstable API, may be removed!
    pub sector_capture_replacements: RefCell<Vec<(&'static dyn BlockT, &'static dyn BlockT)>>,
    /// If true, RTS AI can be customized.
    pub show_rts_ai_rule: Cell<bool>,

    /// If true, planet data is loaded as 'planets/{name}.json'. This is only tested/functional in vanilla!
    pub load_planet_data: Cell<bool>,
    /// Data indicating attack sector positions and sector mappings.
    pub data: RefCell<Option<PlanetData>>,

    /// Statistics of this planet campaign. If statParent is not null, this planet shares the same stats as the parent.
    campaign_stats: RefCell<CampaignStats>,

    /// Mesh used for rendering. Created on load() - will be null on the server!
    pub mesh: RefCell<Option<Rc<dyn GenericMesh>>>,
    /// Mesh used for rendering planet clouds. Null if no clouds are present.
    pub cloud_mesh: RefCell<Option<Rc<dyn GenericMesh>>>,
    /// Mesh used for rendering planet grid outlines. Null on server or if grid is null.
    pub grid_mesh: RefCell<Option<arc_core::graphics::mesh::Mesh>>,
    /// `meshLoader` (the planet is passed in place of the Java closure capture; `None` = a `ShaderSphereMesh` with `unlitWhite`)
    pub mesh_loader: RefCell<Option<Rc<dyn Fn(&'static Planet) -> Rc<dyn GenericMesh>>>>,
    /// the number of `reloadMeshAsync()` calls
    pub(crate) mesh_reload: Cell<u32>,
    /// Loads the planet grid outline mesh. Clientside only. (`None` = `MeshBuilder.buildPlanetGrid(grid, outlineColor, outlineRad * radius)`)
    pub grid_mesh_loader: RefCell<Option<Rc<dyn Fn(&'static Planet) -> arc_core::graphics::mesh::Mesh>>>,
    /// `cloudMeshLoader` (`None` = no clouds)
    pub cloud_mesh_loader: RefCell<Option<Rc<dyn Fn(&'static Planet) -> Option<Rc<dyn GenericMesh>>>>>,
}

impl std::ops::Deref for Planet {
    type Target = UnlockableContent;

    fn deref(&self) -> &UnlockableContent {
        &self.unlockable
    }
}

crate::impl_content!(Planet, unlockable, Planet::VT, unlockable);
crate::content_value!(Planet, &PLANET_CLASS);

pub static PLANET_CLASS: arc_core::rt::reflect::Class =
    arc_core::rt::reflect::Class::plain("mindustry.type.Planet", Some(&crate::ctype::content::UNLOCKABLE_CONTENT_CLASS));

impl Planet {
    pub const VT: ContentVt = ContentVt {
        class_name: "mindustry.type.Planet",
        get_content_type: |_| ContentType::planet,
        remove_content: Self::remove_content,
        load: Self::load_content,
        init: Self::init_content,
        is_hidden: |_| true,
        ..UnlockableContent::VT
    };

    /// `Planet(String name, Planet parent, float radius)`
    pub fn new(name: &str, parent: Option<&'static Planet>, radius: f32) -> &'static Planet {
        let p: &'static Planet = leak(Planet {
            unlockable: UnlockableContent::new_part(name),
            position: Cell::new(Vec3::default()),
            grid: RefCell::new(None),
            generator: Cell::new(None),
            sectors: RefCell::new(Vec::new()),
            orbit_spacing: Cell::new(12.0),
            radius: Cell::new(radius),
            cam_radius: Cell::new(0.0),
            min_zoom: Cell::new(0.5),
            max_zoom: Cell::new(2.0),
            draw_orbit: Cell::new(true),
            atmosphere_rad_in: Cell::new(0.0),
            atmosphere_rad_out: Cell::new(0.3),
            clip_radius: Cell::new(-1.0),
            orbit_radius: Cell::new(0.0),
            total_radius: Cell::new(0.0),
            orbit_time: Cell::new(0.0),
            rotate_time: Cell::new(24.0 * 60.0),
            orbit_offset: Cell::new(0.0),
            sector_approx_radius: Cell::new(0.0),
            tidal_lock: Cell::new(false),
            accessible: Cell::new(true),
            default_env: Cell::new(Env::terrestrial | Env::spores | Env::groundOil | Env::groundWater | Env::oxygen),
            default_attributes: RefCell::new(Attributes::new()),
            update_lighting: Cell::new(true),
            light_src_from: Cell::new(0.0),
            light_src_to: Cell::new(0.8),
            light_dst_from: Cell::new(0.2),
            light_dst_to: Cell::new(1.0),
            start_sector: Cell::new(0),
            sector_seed: Cell::new(-1),
            launch_capacity_multiplier: Cell::new(0.25),
            bloom: Cell::new(false),
            visible: Cell::new(true),
            land_cloud_color: Cell::new(Color::rgbaf(1.0, 1.0, 1.0, 0.5)),
            light_color: Cell::new(Color::white),
            atmosphere_color: Cell::new(Color::rgbaf(0.3, 0.7, 1.0, 1.0)),
            icon_color: Cell::new(Color::white),
            has_atmosphere: Cell::new(true),
            allow_launch_schematics: Cell::new(false),
            allow_launch_loadout: Cell::new(false),
            allow_sector_invasion: Cell::new(false),
            allow_legacy_launch_pads: Cell::new(false),
            clear_sector_on_lose: Cell::new(false),
            enemy_build_speed_multiplier: Cell::new(1.0),
            enemy_factory_activation_delay: Cell::new(0.0),
            enemy_infinite_items: Cell::new(true),
            enemy_core_spawn_replace: Cell::new(false),
            prebuild_base: Cell::new(true),
            allow_waves: Cell::new(false),
            allow_launch_to_numbered: Cell::new(true),
            allow_campaign_rules: Cell::new(false),
            always_play_music: Cell::new(false),
            launch_music: RefCell::new(crate::gen_::Musics::launch()),
            ambient_music: RefCell::new(None),
            dark_music: RefCell::new(None),
            icon: RefCell::new("planet".to_string()),
            default_core: Cell::new(Blocks::core_shard_opt().map(|b| b as &'static dyn BlockT)),
            parent: Cell::new(parent),
            solar_system: Cell::new(None),
            children: RefCell::new(Vec::new()),
            tech_tree: Cell::new(None),
            launch_candidates: RefCell::new(Vec::new()),
            allow_self_sector_launch: Cell::new(false),
            auto_assign_planet: Cell::new(true),
            unlocked_on_land: RefCell::new(Vec::new()),
            stat_parent: Cell::new(None),
            update_group: RefCell::new(Vec::new()),
            campaign_rules: RefCell::new(CampaignRules::new()),
            campaign_rule_defaults: RefCell::new(CampaignRules::new()),
            rule_setter: RefCell::new(Rc::new(|_| {})),
            sector_capture_replacements: RefCell::new(Vec::new()),
            show_rts_ai_rule: Cell::new(false),
            load_planet_data: Cell::new(false),
            data: RefCell::new(None),
            campaign_stats: RefCell::new(CampaignStats::new()),
            mesh: RefCell::new(None),
            cloud_mesh: RefCell::new(None),
            grid_mesh: RefCell::new(None),
            mesh_loader: RefCell::new(None),
            mesh_reload: Cell::new(0),
            grid_mesh_loader: RefCell::new(None),
            cloud_mesh_loader: RefCell::new(None),
        });
        UnlockableContent::init(p);

        p.orbit_offset.set(Mathf::random_seed_max(p.id.get() as i64 + 1, 360.0));

        // total radius is initially just the radius
        p.total_radius.set(radius);

        // get orbit radius by extending past the parent's total radius
        p.orbit_radius.set(match parent {
            None => 0.0,
            Some(par) => par.total_radius.get() + par.orbit_spacing.get() + p.total_radius.get(),
        });

        // orbit time is based on radius [kepler's third law]
        p.orbit_time.set(Mathf::pow(p.orbit_radius.get(), 1.5) * 1000.0);

        // add this planet to list of children and update parent's radius
        if let Some(par) = parent {
            par.children.borrow_mut().push(p);
            par.update_total_radius();
        }

        // calculate solar system
        let mut s = p;
        while let Some(par) = s.parent.get() {
            s = par;
        }
        p.solar_system.set(Some(s));
        p.allow_campaign_rules.set(p.is_vanilla());
        p
    }

    /// `Planet(String name, Planet parent, float radius, int sectorSize)`
    pub fn new_grid(name: &str, parent: Option<&'static Planet>, radius: f32, sector_size: i32) -> &'static Planet {
        let p = Self::new(name, parent, radius);

        if sector_size > 0 {
            let grid = PlanetGrid::create(sector_size);

            let mut sectors = Vec::with_capacity(grid.tiles.len());
            for i in 0..grid.tiles.len() {
                sectors.push(Sector::new(p, grid.tiles[i].clone(), Some(grid.clone())));
            }
            let first = &sectors[0];
            let c0 = first.corner(0).v;
            p.sector_approx_radius.set(first.tile.v.dst(&c0));
            *p.sectors.borrow_mut() = sectors;
            *p.grid.borrow_mut() = Some(grid);
        }
        p
    }

    /// `sectors.add(new Sector(this, Ptile.empty))` for single-sector bodies (asteroids).
    pub fn add_empty_sector(&'static self) {
        self.sectors.borrow_mut().push(Sector::new(self, Ptile::empty(), None));
    }

    fn of(this: &dyn ContentT) -> &Planet {
        this.find_class::<Planet>().unwrap()
    }

    fn remove_content(this: &dyn ContentT) {
        (UnlockableContent::VT.remove_content)(this);
        let p = Self::of(this);
        if let Some(par) = p.parent.get() {
            par.children.borrow_mut().retain(|c| !std::ptr::eq(*c, p));
            par.update_total_radius();
            if let Some(m) = p.mesh.borrow().as_ref() {
                m.dispose();
            }
            if let Some(m) = p.cloud_mesh.borrow().as_ref() {
                m.dispose();
            }
        }
    }

    pub fn save_rules(&self) {
        Core::settings().put_json(&format!("{}-campaign-rules", self.name), &Value::obj(self.campaign_rules.borrow().clone()));
    }

    pub fn load_rules(&self) {
        let cur = self.campaign_rules.borrow().clone();
        let v = Core::settings().get_json(&format!("{}-campaign-rules", self.name), Some(&crate::game::campaign_rules::CAMPAIGN_RULES_CLASS), || Value::obj(cur));
        *self.campaign_rules.borrow_mut() = crate::game::campaign_rules::CampaignRules::from_value(&v);
    }

    /// `stats()`
    pub fn stats(&self) -> std::cell::RefMut<'_, CampaignStats> {
        match self.stat_parent.get() {
            Some(p) => p.campaign_stats.borrow_mut(),
            None => self.campaign_stats.borrow_mut(),
        }
    }

    pub fn load_stats(&self) {
        // there is no need to load stats if the parent's ones are used
        if self.stat_parent.get().is_some_and(|p| !std::ptr::eq(p, self)) {
            return;
        }
        let v = Core::settings().get_json(&format!("{}-campaign-stats", self.name), Some(&crate::game::campaign_stats::CAMPAIGN_STATS_CLASS), || Value::obj(CampaignStats::new()));
        if let Value::Obj(o) = v {
            *self.campaign_stats.borrow_mut() = std::mem::take(o.borrow_mut().downcast_mut::<CampaignStats>().expect("CampaignStats"));
        }
    }

    pub fn save_stats(&self) {
        if let Some(p) = self.stat_parent.get() {
            if !std::ptr::eq(p, self) {
                p.save_stats();
            }
        }
        let taken = std::mem::take(&mut *self.campaign_stats.borrow_mut());
        let value = Value::obj(taken);
        Core::settings().put_json(&format!("{}-campaign-stats", self.name), &value);
        if let Value::Obj(o) = value {
            *self.campaign_stats.borrow_mut() = std::mem::take(o.borrow_mut().downcast_mut::<CampaignStats>().expect("CampaignStats"));
        }
    }

    pub fn clear_stats(&self) {
        if let Some(p) = self.stat_parent.get() {
            if !std::ptr::eq(p, self) {
                p.clear_stats();
                return;
            }
        }
        *self.campaign_stats.borrow_mut() = CampaignStats::new();
        self.save_stats();
    }

    /// `getStartSector()`
    pub fn get_start_sector(&self) -> Option<Rc<Sector>> {
        let sectors = self.sectors.borrow();
        if sectors.is_empty() { None } else { Some(sectors[self.start_sector.get() as usize].clone()) }
    }

    /// `applyRules(Rules rules)`
    pub fn apply_rules(&'static self, rules: &mut Rules) {
        self.apply_rules_custom(rules, false);
    }

    /// `applyRules(Rules rules, boolean customGame)`
    pub fn apply_rules_custom(&'static self, rules: &mut Rules, custom_game: bool) {
        let setter = self.rule_setter.borrow().clone();
        setter(rules);

        rules.attributes.clear();
        rules.attributes.add(&mut self.default_attributes.borrow().clone());
        rules.env = self.default_env.get();
        rules.planet = Some(self);

        if !custom_game {
            self.campaign_rules.borrow().apply(self, rules);
        }
    }

    /// `applyDefaultRules(CampaignRules rules)`
    pub fn apply_default_rules(&self, rules: &mut CampaignRules) {
        // JsonIO.copy(campaignRuleDefaults, rules)
        *rules = self.campaign_rule_defaults.borrow().clone();
    }

    pub fn get_last_sector(&self) -> Option<Rc<Sector>> {
        let sectors = self.sectors.borrow();
        if sectors.is_empty() {
            return None;
        }
        let i = Core::settings().get_int_or(&format!("{}-last-sector", self.name), self.start_sector.get()).min(sectors.len() as i32 - 1);
        Some(sectors[i as usize].clone())
    }

    pub fn set_last_sector(&self, sector: &Sector) {
        Core::settings().put_int(&format!("{}-last-sector", self.name), sector.id);
    }

    pub fn preset(&self, index: i32, preset: &'static SectorPreset) {
        self.sectors.borrow()[index as usize].preset.set(Some(preset));
    }

    /// @return whether this planet has a sector grid to select.
    pub fn has_grid(&self) -> bool {
        self.grid.borrow().is_some() && self.generator.get().is_some() && !self.sectors.borrow().is_empty()
    }

    /// @return whether this planet has any sectors to land on.
    pub fn is_landable(&self) -> bool {
        !self.sectors.borrow().is_empty()
    }

    pub fn update_total_radius(&self) {
        self.total_radius.set(self.radius.get());
        for planet in self.children.borrow().iter() {
            // max with highest outer bound planet
            self.total_radius.set(self.total_radius.get().max(planet.orbit_radius.get() + planet.total_radius.get()));
        }
    }

    /// Calculates orbital rotation based on universe time.
    pub fn get_orbit_angle(&self) -> f32 {
        (self.orbit_offset.get() + Vars::universe().secondsf() / (self.orbit_time.get() / 360.0)) % 360.0
    }

    /// Calculates rotation on own axis based on universe time.
    pub fn get_rotation(&self) -> f32 {
        // tidally locked planets always face toward parents
        if self.tidal_lock.get() {
            return -self.get_orbit_angle() + 90.0;
        }
        // random offset for more variability
        let offset = Mathf::random_seed_max(self.id.get() as i64 + 1, 360.0);
        (offset + Vars::universe().secondsf() / (self.rotate_time.get() / 360.0)) % 360.0
    }

    /// Adds this planet's offset relative to its parent to the vector. Used for calculating world positions.
    pub fn add_parent_offset(&self, in_: &mut Vec3) {
        // planets with no parents are at the center, so they appear at 0,0
        if self.parent.get().is_none() || Mathf::zero(self.orbit_radius.get()) {
            return;
        }

        let angle = self.get_orbit_angle();
        in_.add_xyz(Angles::trnsx(angle, self.orbit_radius.get()), 0.0, Angles::trnsy(angle, self.orbit_radius.get()));
    }

    /// Gets the absolute world position of this planet, taking into account all parents. O(n) complexity.
    pub fn get_world_position(&'static self, in_: &mut Vec3) {
        in_.set_zero();
        let mut current = Some(self);
        while let Some(c) = current {
            c.add_parent_offset(in_);
            current = c.parent.get();
        }
    }

    /// Updates wave coverage of bases.
    pub fn update_base_coverage(&self) {
        let sectors = self.sectors.borrow().clone();
        for sector in sectors.iter() {
            let mut sum = 1.0f32;
            for other in sector.near().iter() {
                if other.generate_enemy_base.get() {
                    sum += 0.9;
                }
            }

            if sector.has_enemy_base() {
                sum += 0.88;
            }

            sector.threat.set(match sector.preset.get() {
                Some(p) if p.require_unlock.get() || p.difficulty.get() != 0.0 => Mathf::clamp(p.difficulty.get() / 10.0, 0.0, 1.0),
                _ => (sum / 5.0).min(1.2).max(0.3), // low threat sectors are pointless
            });
        }
    }

    fn init_content(this: &dyn ContentT) {
        let p: &'static Planet = Self::of(this.this());
        let mut rules = p.campaign_rules.borrow().clone();
        p.apply_default_rules(&mut rules);
        *p.campaign_rules.borrow_mut() = rules;
        p.load_rules();
        p.load_stats();

        if p.tech_tree.get().is_none() {
            p.tech_tree.set(TechTree::roots().into_iter().find(|n| n.planet.get().is_some_and(|q| std::ptr::eq(q, p))));
        }

        if let Some(tt) = p.tech_tree.get() {
            if p.auto_assign_planet.get() {
                tt.add_database_tab(p);
                tt.add_planet(p);
            }
        }

        let sectors = p.sectors.borrow().clone();
        for sector in sectors.iter() {
            sector.load_info();
        }

        if let Some(g) = p.generator.get() {
            for sector in sectors.iter() {
                g.generate_sector(sector);
            }

            p.update_base_coverage();
        }

        p.clip_radius.set(p.clip_radius.get().max(p.radius.get() + p.atmosphere_rad_out.get() + 0.5));
    }

    /// `getData()`: the `planets/{name}.json` data of this planet, loaded on first use.
    pub fn get_data(&self) -> Option<std::cell::Ref<'_, PlanetData>> {
        if self.load_planet_data.get() && self.data.borrow().is_none() {
            let file = Vars::tree().get(&format!("planets/{}.json", self.name));
            if file.exists() {
                let root = arc_core::util::serialization::json_reader::JsonReader::new().parse(&file.read_string());
                let mut data = PlanetData::default();
                if let Some(presets) = root.get("presets") {
                    let mut c = presets.child();
                    while let Some(v) = c {
                        data.presets.put(v.name().unwrap_or_default(), v.as_int());
                        c = v.next();
                    }
                }
                if let Some(arr) = root.get("attackSectors") {
                    let mut c = arr.child();
                    while let Some(v) = c {
                        data.attack_sectors.push(v.as_int());
                        c = v.next();
                    }
                }
                for i in data.attack_sectors.iter() {
                    let sectors = self.sectors.borrow();
                    if *i >= 0 && (*i as usize) < sectors.len() {
                        sectors[*i as usize].generate_enemy_base.set(true);
                    }
                }
                *self.data.borrow_mut() = Some(data);
            }
        }

        let d = self.data.borrow();
        if d.is_some() { Some(std::cell::Ref::map(d, |o| o.as_ref().unwrap())) } else { None }
    }

    /// `getSector(Ptile tile)`
    pub fn get_sector_tile(&self, tile: &Ptile) -> Rc<Sector> {
        self.get_sector_id(tile.id)
    }

    /// `sectors.get(tile.id)`
    pub fn get_sector_id(&self, id: i32) -> Rc<Sector> {
        self.sectors.borrow()[id as usize].clone()
    }

    pub fn visible(&self) -> bool {
        self.visible.get()
    }
}

#[allow(dead_code)]
fn _unused() {
    let _ = Planets::sun_opt;
}

// region rendering

impl Planet {
    /// `getLightNormal()`
    pub fn get_light_normal(&self) -> Vec3 {
        let mut v = self.solar_system.get().expect("solar system").position.get();
        v.sub(&self.position.get());
        v.nor();
        v
    }

    /// @return the supplied matrix with transformation applied.
    /// `getTransform(Mat3D mat)`
    pub fn get_transform<'a>(&self, mat: &'a mut Mat3D) -> &'a mut Mat3D {
        mat.set_to_translation(&self.position.get());
        mat.rotate(&Vec3::Y, self.get_rotation())
    }

    /// `loadMesh`: creates the meshes (`load()`, not on a headless launch)
    fn load_content(this: &dyn ContentT) {
        (UnlockableContent::VT.load)(this);
        let p: &'static Planet = Self::of(this.this());

        if !Vars::headless() {
            p.reload_mesh_unchecked();
            let loader = p.cloud_mesh_loader.borrow().clone();
            *p.cloud_mesh.borrow_mut() = loader.and_then(|l| l(p));
            let grid = p.grid.borrow().clone();
            if let Some(grid) = grid {
                let loader = p.grid_mesh_loader.borrow().clone();
                *p.grid_mesh.borrow_mut() = Some(match loader {
                    Some(l) => l(p),
                    None => MeshBuilder::build_planet_grid(&grid, &crate::graphics::g3d::planet_renderer::outline_color(), OUTLINE_RAD * p.radius.get()),
                });
            }
        }
    }

    /// `meshLoader.get()`
    fn load_mesh(&'static self) -> Rc<dyn GenericMesh> {
        let loader = self.mesh_loader.borrow().clone();
        match loader {
            Some(l) => l(self),
            None => Rc::new(ShaderSphereMesh::new(self, Shaders::unlitWhite(), 2)) as Rc<dyn GenericMesh>,
        }
    }

    fn reload_mesh_unchecked(&'static self) {
        let m = self.load_mesh();
        *self.mesh.borrow_mut() = Some(m);
    }

    /// Regenerates the planet mesh.
    /// `reloadMesh()`
    pub fn reload_mesh(&'static self) {
        if Vars::headless() {
            return;
        }

        if let Some(m) = self.mesh.borrow().as_ref() {
            m.dispose();
        }
        self.reload_mesh_unchecked();
    }

    /// `reloadMeshAsync()`: the Java builds the mesh on the main executor; here it is built on the main thread, a few milliseconds per
    /// frame (the planet generators read the state of the sectors, which other threads cannot see).
    pub fn reload_mesh_async(&'static self) {
        if Vars::headless() {
            return;
        }

        let reload = self.mesh_reload.get() + 1;
        self.mesh_reload.set(reload);

        let (new_mesh, builds) = MeshBuilder::deferred(|| self.load_mesh());
        MeshBuilder::finish_later(
            builds,
            // (a newer reload replaces this one)
            Rc::new(move || self.mesh_reload.get() == reload),
            Box::new(move |complete| {
                if !complete {
                    new_mesh.dispose();
                    return;
                }
                let old = self.mesh.borrow_mut().replace(new_mesh);
                if let Some(old) = old {
                    old.dispose();
                }
            }),
        );
    }

    /// `getSector(Ray ray)`: the sector that is hit by this ray, or null if nothing intersects it.
    pub fn get_sector_ray(&self, ray: &Ray) -> Option<Rc<Sector>> {
        self.get_sector_ray_radius(ray, self.radius.get())
    }

    /// `getSector(Ray ray, float radius)`
    pub fn get_sector_ray_radius(&self, ray: &Ray, radius: f32) -> Option<Rc<Sector>> {
        let mut vec = self.intersect(ray, radius)?;
        vec.sub(&self.position.get());
        vec.rotate(&Vec3::Y, self.get_rotation());
        let sectors = self.sectors.borrow();
        let mut best: Option<(f32, &Rc<Sector>)> = None;
        for t in sectors.iter() {
            let mut v = t.tile.v;
            v.set_length(radius);
            let d = v.dst2(&vec);
            if best.is_none_or(|(bd, _)| d <= bd) {
                best = Some((d, t));
            }
        }
        best.map(|(_, s)| s.clone())
    }

    /// @return the point where this ray hits the sphere of this planet, or null if nothing intersects it.
    /// `intersect(Ray ray, float radius)`
    pub fn intersect(&self, ray: &Ray, radius: f32) -> Option<Vec3> {
        let mut result = Vec3::default();
        if Intersector3D::intersect_ray_sphere(ray, &self.position.get(), radius, Some(&mut result)) { Some(result) } else { None }
    }

    /// `draw(PlanetParams params, Mat3D projection, Mat3D transform)`
    pub fn draw(&self, params: &PlanetParams, projection: &Mat3D, transform: &Mat3D) {
        let mesh = self.mesh.borrow().clone();
        if let Some(m) = mesh {
            m.render(params, projection, transform);
        }
    }

    /// `drawAtmosphere(Mesh atmosphere, Camera3D cam)` (the camera is the planet renderer's)
    pub fn draw_atmosphere(&'static self, atmosphere: &mut arc_core::graphics::mesh::Mesh) {
        // atmosphere does not contribute to depth buffer
        Gl::depth_mask(false);

        Blending::additive.apply();

        let shader = Shaders::atmosphere();
        shader.planet.set(Some(self));
        shader.shader.bind();
        arc_core::graphics::gl::shader::ShaderImpl::apply(&*shader);

        atmosphere.render(&shader.shader, Gl::triangles);

        Blending::normal.apply();

        Gl::depth_mask(true);
    }

    /// `drawClouds(PlanetParams params, Mat3D projection, Mat3D transform)`
    pub fn draw_clouds(&self, params: &PlanetParams, projection: &Mat3D, transform: &Mat3D) {
        let mesh = self.cloud_mesh.borrow().clone();
        if let Some(m) = mesh {
            m.render(params, projection, transform);
        }
    }

    /// Draws sector borders. Supply the batch with triangle vertices.
    /// `drawBorders(VertexBatch3D batch, Sector sector, Color base, float alpha)`
    pub fn draw_borders(&self, batch: &mut VertexBatch3D, sector: &Sector, base: &ArcColor, alpha: f32) {
        let grid = self.grid.borrow().clone().expect("planet grid");
        let mut color = *base;
        color.a = (base.a + 0.3 + Mathf::absin(Time::get().global_time, 5.0, 0.3)) * alpha;

        let r1 = self.radius.get();
        let r2 = OUTLINE_RAD * self.radius.get() + 0.001;

        let corners = &sector.tile.corners;
        for i in 0..corners.len() {
            let c = &grid.corners[corners[i] as usize];
            let next = &grid.corners[corners[(i + 1) % corners.len()] as usize];

            let (mut v31, mut v32, mut v33) = (c.v, next.v, c.v);
            v31.set_length(r2);
            v32.set_length(r2);
            v33.set_length(r1);

            batch.tri2(&v31, &v32, &v33, &color);

            let (mut v31, mut v32, mut v33) = (next.v, next.v, c.v);
            v31.set_length(r2);
            v32.set_length(r1);
            v33.set_length(r1);

            batch.tri2(&v31, &v32, &v33, &color);
        }
    }

    /// Draws sector plane. Supply the batch with triangle vertices.
    /// `fill(VertexBatch3D batch, Sector sector, Color color, float offset)`
    pub fn fill(&self, batch: &mut VertexBatch3D, sector: &Sector, color: &ArcColor, offset: f32) {
        let grid = self.grid.borrow().clone().expect("planet grid");
        let rr = OUTLINE_RAD * self.radius.get() + offset;
        let corners = &sector.tile.corners;
        for i in 0..corners.len() {
            let c = &grid.corners[corners[i] as usize];
            let next = &grid.corners[corners[(i + 1) % corners.len()] as usize];
            let (mut a, mut b, mut t) = (c.v, next.v, sector.tile.v);
            a.set_length(rr);
            b.set_length(rr);
            t.set_length(rr);
            batch.tri(&a, &b, &t, color);
        }
    }

    /// Draws sector when selected. Supply the batch with triangle vertices.
    /// `drawSelection(VertexBatch3D batch, Sector sector, Color color, float stroke, float length)`
    pub fn draw_selection(&self, batch: &mut VertexBatch3D, sector: &Sector, color: &ArcColor, stroke: f32, length: f32) {
        let grid = self.grid.borrow().clone().expect("planet grid");
        let arad = (OUTLINE_RAD + length) * self.radius.get();

        let corners = &sector.tile.corners;
        for i in 0..corners.len() {
            let next = &grid.corners[corners[(i + 1) % corners.len()] as usize];
            let curr = &grid.corners[corners[i] as usize];

            let (mut nv, mut cv, mut tv) = (next.v, curr.v, sector.tile.v);
            nv.scl(arad);
            cv.scl(arad);
            tv.scl(arad);

            let mut v31 = cv;
            v31.sub(&tv).set_length(cv.dst(&tv) - stroke).add(&tv);
            let mut v32 = nv;
            v32.sub(&tv).set_length(nv.dst(&tv) - stroke).add(&tv);

            batch.quad(&cv, &nv, &v32, &v31, color);
        }
    }

    /// Renders sector outlines.
    /// `renderSectors(VertexBatch3D batch, Camera3D cam, PlanetParams params)`
    pub fn render_sectors(&self, renderer: &PlanetRenderer, params: &PlanetParams) {
        let mut mat = Mat3D::new();
        // apply transformed position
        {
            self.get_transform(&mut mat);
            renderer.batch.borrow_mut().proj().mul(&mat);
        }

        if let Some(r) = params.renderer.clone() {
            r.render_sectors(Planets_of(self));
        }

        // render sector grid
        let scaled_outline_rad = OUTLINE_RAD * self.radius.get();
        let shader = Shaders::planetGrid();
        let ray = *renderer.cam.borrow_mut().get_mouse_ray();
        let tile = self.intersect(&ray, scaled_outline_rad);
        let mut target = match tile {
            None => Vec3::Zero,
            Some(mut t) => {
                t.sub(&self.position.get());
                t.rotate(&Vec3::Y, self.get_rotation());
                t
            }
        };
        let mut mouse = shader.mouse.get();
        mouse.lerp(&target, 0.2);
        shader.mouse.set(mouse);
        let _ = &mut target;

        shader.shader.bind();
        {
            let cam = renderer.cam.borrow();
            shader.shader.set_uniform_matrix4_values("u_proj", &cam.combined.val);
        }
        self.get_transform(&mut mat);
        shader.shader.set_uniform_matrix4_values("u_trans", &mat.val);
        arc_core::graphics::gl::shader::ShaderImpl::apply(&*shader);
        if let Some(m) = self.grid_mesh.borrow_mut().as_mut() {
            m.render(&shader.shader, Gl::lines);
        }
    }

    /// the three control points of the arcs of `drawArc`/`drawArcLine`
    fn arc_points(&self, a: &Vec3, b: &Vec3, length: f32) -> [Vec3; 3] {
        // increase curve height when on opposite side of planet, so it doesn't tunnel through
        let scaled_outline_rad = OUTLINE_RAD * self.radius.get();
        let (mut na, mut nb) = (*a, *b);
        na.nor();
        nb.nor();
        let dot = 1.0 - (na.dot(&nb) + 1.0) / 2.0;

        let mut avg = *b;
        avg.add(a).scl(0.5);
        avg.set_length(self.radius.get() * (1.0 + length) + dot * 1.35);

        let (mut p0, mut p2) = (*b, *a);
        p0.set_length(scaled_outline_rad);
        p2.set_length(scaled_outline_rad);
        [p0, avg, p2]
    }

    /// Draws an arc from one point to another on the planet.
    /// `drawArc(VertexBatch3D batch, Vec3 a, Vec3 b, Color from, Color to, float length, float timeScale, int pointCount)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw_arc(&self, batch: &mut VertexBatch3D, a: &Vec3, b: &Vec3, from: &ArcColor, to: &ArcColor, length: f32, time_scale: f32, point_count: i32) {
        let points = self.arc_points(a, b, length);
        let mut bz = Bezier::<Vec3>::default();
        bz.set(&points);

        let mut out = Vec3::default();
        for i in 0..point_count + 1 {
            let f = i as f32 / point_count as f32;
            let mut c = *from;
            c.lerp(to, (f + Time::get().global_time / time_scale) % 1.0);
            batch.color(&c);
            bz.value_at(&mut out, f);
            batch.vertex(out.x, out.y, out.z);
        }
        batch.flush(Gl::lineStrip);
    }

    /// Draws an arc from one point to another on the planet. Has thickness.
    /// `drawArcLine(VertexBatch3D batch, Vec3 a, Vec3 b, Color from, Color to, float length, float timeScale, int pointCount, float stroke)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw_arc_line(&self, batch: &mut VertexBatch3D, a: &Vec3, b: &Vec3, from: &ArcColor, to: &ArcColor, length: f32, time_scale: f32, point_count: i32, stroke: f32) {
        let points = self.arc_points(a, b, length);
        let mut bz = Bezier::<Vec3>::default();
        bz.set(&points);

        let (point1, point2, point3) = (points[0], points[1], points[2]);
        let mut normal = point1;
        normal.sub(&point2).crs_xyz(point2.x - point3.x, point2.y - point3.y, point2.z - point3.z).nor();

        let mut out = Vec3::default();
        for i in 0..point_count + 1 {
            let f = i as f32 / point_count as f32;
            let mut c = *from;
            c.lerp(to, (f + Time::get().global_time / time_scale) % 1.0);
            batch.color(&c);
            bz.value_at(&mut out, f);
            out.add_scl(&normal, stroke);
            batch.vertex(out.x, out.y, out.z);
            batch.color(&c);
            bz.value_at(&mut out, f);
            out.add_scl(&normal, -stroke);
            batch.vertex(out.x, out.y, out.z);
        }
        Gl::disable(Gl::cullFace);
        batch.flush(Gl::triangleStrip);
        Gl::enable(Gl::cullFace);
    }

    /// `lookAt(Sector sector, Vec3 out)`
    pub fn look_at<'a>(&self, sector: &Sector, out: &'a mut Vec3) -> &'a mut Vec3 {
        out.set(&sector.tile.v);
        out.rotate(&Vec3::Y, -self.get_rotation())
    }

    /// `project(Sector sector, Camera3D cam, Vec3 out)`
    pub fn project<'a>(&self, sector: &Sector, cam: &arc_ext_g3d::graphics::g3d::camera3_d::Camera3D, out: &'a mut Vec3) -> &'a mut Vec3 {
        out.set(&sector.tile.v);
        out.set_length(OUTLINE_RAD * self.radius.get());
        out.rotate(&Vec3::Y, -self.get_rotation());
        out.add(&self.position.get());
        cam.project(out)
    }

    /// `setPlane(Sector sector, PlaneBatch3D projector)`
    pub fn set_plane(&self, sector: &Sector, projector: &PlaneBatch3D) {
        let rotation = -self.get_rotation();
        let length = 0.01;

        // origin on sector position
        let mut v33 = sector.tile.v;
        v33.set_length((OUTLINE_RAD + length) * self.radius.get());
        v33.rotate(&Vec3::Y, rotation);
        v33.add(&self.position.get());
        // face up
        let mut v32 = sector.tile.v;
        v32.add(&Vec3::Y);
        sector.plane.project(&mut v32);
        v32.sub_scl(&sector.tile.v, self.radius.get());
        v32.rotate(&Vec3::Y, rotation);
        v32.nor();
        // right vector
        let mut v31 = v32;
        v31.rotate(&Vec3::Y, -rotation);
        v31.add(&sector.tile.v);
        v31.rotate(&sector.tile.v, 90.0);
        v31.sub(&sector.tile.v);
        v31.rotate(&Vec3::Y, rotation);
        v31.nor();

        projector.set_plane(&v33, &v32, &v31);
    }
}

#[allow(non_snake_case)]
fn Planets_of(p: &Planet) -> &'static Planet {
    // SAFETY: planets are leaked at creation (`&'static Planet`) and never freed.
    unsafe { &*(p as *const Planet) }
}
