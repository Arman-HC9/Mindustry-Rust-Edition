// port of: Mindustry-160.8/core/src/mindustry/type/Sector.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_core::struct_::seq::Seq;
use arc_ext_g3d::math::geom::plane::Plane;

use crate::game::saves::SaveSlot;
use crate::game::sector_info::SectorInfo;
use crate::graphics::g3d::planet_grid::{Corner, PlanetGrid, Ptile};
use crate::type_::item::Item;
use crate::type_::item_seq::ItemSeq;
use crate::type_::planet::Planet;
use crate::world::blocks::storage::core_block::CoreBuild;
use crate::type_::sector_preset::SectorPreset;
use crate::vars::Vars;
use crate::ctype::unlockable_content::UnlockableExt;
use arc_core::core::Core;
use crate::content::blocks::Blocks;

/// A small section of a planet.
pub struct Sector {
    pub rect: SectorRect,
    pub plane: Plane,
    pub planet: &'static Planet,
    pub tile: Ptile,
    /// The grid `tile`'s corner ids point into.
    grid: Option<Rc<PlanetGrid>>,
    pub id: i32,

    pub save: RefCell<Option<Rc<SaveSlot>>>,
    pub preset: Cell<Option<&'static SectorPreset>>,
    pub shield_target: RefCell<Option<Rc<Sector>>>,
    pub info: RefCell<SectorInfo>,

    /// Number 0-1 indicating the difficulty based on nearby bases.
    pub threat: Cell<f32>,
    pub generate_enemy_base: Cell<bool>,
}

const THREATS: [&str; 5] = ["low", "medium", "high", "extreme", "eradication"];

impl Sector {
    /// `Sector(Planet planet, Ptile tile)`
    pub fn new(planet: &'static Planet, tile: Ptile, grid: Option<Rc<PlanetGrid>>) -> Rc<Sector> {
        let mut plane = Plane::new();
        // empty sector tile needs a special rect
        let rect = if tile.corners.is_empty() {
            SectorRect::new(1.0, Vec3::Zero, Vec3::Y, Vec3::X, 0.0)
        } else {
            Self::make_rect(planet, &tile, grid.as_ref().unwrap(), &mut plane)
        };
        let id = tile.id;
        Rc::new(Sector {
            rect,
            plane,
            planet,
            tile,
            grid,
            id,
            save: RefCell::new(None),
            preset: Cell::new(None),
            shield_target: RefCell::new(None),
            info: RefCell::new(SectorInfo::new()),
            threat: Cell::new(0.0),
            generate_enemy_base: Cell::new(false),
        })
    }

    /// `tile.corners[i]`
    pub fn corner(&self, i: usize) -> &Corner {
        &self.grid.as_ref().unwrap().corners[self.tile.corners[i] as usize]
    }

    /// `near()`: the sectors around this one.
    pub fn near(&self) -> Seq<Rc<Sector>> {
        let mut out = Seq::new();
        for t in &self.tile.tiles {
            out.add(self.planet.get_sector_id(*t));
        }
        out
    }

    /// `near(Cons<Sector> cons)`
    pub fn near_each(&self, mut cons: impl FnMut(Rc<Sector>)) {
        for t in &self.tile.tiles {
            cons(self.planet.get_sector_id(*t));
        }
    }

    pub fn is_near(&self, other: &Sector) -> bool {
        for t in &self.tile.tiles {
            if std::ptr::eq(&*self.planet.get_sector_id(*t), other) {
                return true;
            }
        }
        false
    }

    /// @return whether this sector can be landed on at all.
    /// Only sectors adjacent to non-wave sectors can be landed on.
    pub fn unlocked(&self) -> bool {
        self.has_base() || self.preset.get().is_some_and(|p| p.always_unlocked.get())
    }

    pub fn allow_launch_schematics(&self) -> bool {
        match self.preset.get() {
            Some(p) if p.override_launch_defaults.get() => p.allow_launch_schematics.get(),
            _ => self.planet.allow_launch_schematics.get(),
        }
    }

    pub fn allow_launch_loadout(&self) -> bool {
        match self.preset.get() {
            Some(p) if p.override_launch_defaults.get() => p.allow_launch_loadout.get(),
            _ => self.planet.allow_launch_loadout.get(),
        }
    }

    /// `clearInfo()`: removes any sector info.
    pub fn clear_info(&self) {
        *self.info.borrow_mut() = SectorInfo::new();
        arc_core::core::Core::settings().remove(&format!("{}-s-{}-info", self.planet.name, self.id));
    }

    pub fn is_shielded(&self) -> bool {
        match self.preset.get() {
            Some(p) => {
                let shields = p.shield_sectors.borrow();
                !shields.is_empty() && !self.is_captured() && shields.iter().any(|s| !s.is_captured())
            }
            None => false,
        }
    }

    pub fn is_attacked(&self) -> bool {
        if self.is_being_played() {
            let rules = &Vars::state().rules;
            return rules.waves || rules.attack_mode;
        }
        let info = self.info.borrow();
        self.save.borrow().is_some() && (info.waves || info.attack) && info.has_core
    }

    /// @return whether the player has a base (active save with a core) here.
    pub fn has_base(&self) -> bool {
        let state = Vars::state();
        self.save.borrow().is_some()
            && self.info.borrow().has_core
            && !(state.is_game() && state.rules.sector.as_ref().is_some_and(|s| std::ptr::eq(&**s, self)) && state.game_over)
    }

    pub fn is_frozen(&self) -> bool {
        self.is_attacked() && !self.is_being_played()
    }

    /// @return whether the enemy has a generated base here.
    pub fn has_enemy_base(&self) -> bool {
        let preset = self.preset.get();
        ((self.generate_enemy_base.get() && preset.is_none()) || preset.is_some_and(|p| p.capture_wave.get() == 0))
            && (self.save.borrow().is_none() || self.info.borrow().attack || !self.has_base())
    }

    pub fn is_being_played(&self) -> bool {
        // after the launch dialog, a sector is no longer considered being played
        let state = Vars::state();
        state.is_game() && state.rules.sector.as_ref().is_some_and(|s| std::ptr::eq(&**s, self)) && !state.game_over && !Vars::net().client()
    }

    pub fn name(&self) -> String {
        let info = self.info.borrow();
        if let Some(p) = self.preset.get() {
            if info.name.is_none() && (p.require_unlock.get() || p.show_hidden.get()) {
                return p.localized_name.borrow().clone();
            }
        }
        // single-sector "planets" use their own name for the sector name.
        if info.name.is_none() && self.planet.sectors.borrow().len() == 1 {
            return self.planet.localized_name.borrow().clone();
        }
        match &info.name {
            None => self.id.to_string(),
            Some(n) => n.clone(),
        }
    }

    pub fn is_captured(&self) -> bool {
        if self.is_being_played() {
            let rules = &Vars::state().rules;
            return !rules.waves && !rules.attack_mode;
        }
        let info = self.info.borrow();
        self.save.borrow().is_some() && !info.waves && !info.attack
    }

    pub fn has_save(&self) -> bool {
        self.save.borrow().is_some()
    }

    pub fn locked(&self) -> bool {
        !self.unlocked()
    }

    /// @return light dot product in the range [0, 1].
    pub fn get_light(&self) -> f32 {
        let mut normal = self.tile.v;
        normal.rotate(&Vec3::Y, -self.planet.get_rotation()).nor();
        let mut light = self.planet.solar_system.get().unwrap().position.get();
        light.sub(&self.planet.position.get()).nor();
        // lightness in [0, 1]
        (normal.dot(&light) + 1.0) / 2.0
    }

    /// @return the sector size, in tiles
    pub fn get_size(&self) -> i32 {
        match self.planet.generator.get() {
            None => 1,
            Some(g) => g.get_sector_size(self),
        }
    }

    pub fn remove_items(&self, items: &ItemSeq) {
        let mut copy = items.copy();
        let entries: Vec<(&'static Item, i32)> = {
            let mut v = Vec::new();
            items.each(|i, a| v.push((i, a)));
            v
        };
        for (i, a) in entries {
            copy.set(i, -a);
        }
        self.add_items(&copy);
    }

    pub fn remove_item(&self, item: &Item, amount: i32) {
        let mut seq = ItemSeq::new();
        seq.add_amount(item, -amount);
        self.add_items(&seq);
    }

    pub fn add_items(&self, items: &ItemSeq) {
        if self.is_being_played() {
            let state = Vars::state();
            if let Some(core) = state.rules.default_team.core() {
                let storage = core.items().as_ref().unwrap().clone();
                let cap = core.find_class::<CoreBuild>().expect("CoreBuild").storage_capacity.get();
                items.each(|item, amount| storage.add(item, (cap - storage.get(item)).min(amount)));
            }
        } else if self.has_base() {
            let mut info = self.info.borrow_mut();
            let cap = info.storage_capacity;
            items.each(|item, amount| {
                let have = info.items.get(item);
                info.items.add_amount(item, (cap - have).min(amount));
            });
            info.items.check_negative();
            drop(info);
            self.save_info();
        }
    }

    /// @return items currently in this sector, taking into account playing state.
    pub fn items(&self) -> ItemSeq {
        let mut count = ItemSeq::new();

        // for sectors being played on, add items directly
        if self.is_being_played() {
            if let Some(core) = Vars::state().rules.default_team.core() {
                core.items().as_ref().unwrap().each(|i, a| count.add_amount(i, a));
            }
        } else {
            // add items already present
            count.add_seq(&self.info.borrow().items);
        }

        count
    }

    /// `saveInfo()`
    pub fn save_info(&self) {
        use arc_core::rt::reflect::Value;
        let taken = std::mem::take(&mut *self.info.borrow_mut());
        let value = Value::obj(taken);
        Core::settings().put_json(&format!("{}-s-{}-info", self.planet.name, self.id), &value);
        if let Value::Obj(o) = value {
            *self.info.borrow_mut() = std::mem::take(o.borrow_mut().downcast_mut::<SectorInfo>().expect("SectorInfo"));
        }
    }

    /// `loadInfo()`
    pub fn load_info(&self) {
        use arc_core::rt::reflect::Value;
        let v = Core::settings().get_json(&format!("{}-s-{}-info", self.planet.name, self.id), Some(&crate::game::sector_info::SECTOR_INFO_CLASS), || Value::obj(SectorInfo::new()));
        let mut info = match v {
            Value::Obj(o) => std::mem::take(o.borrow_mut().downcast_mut::<SectorInfo>().expect("SectorInfo")),
            _ => SectorInfo::new(),
        };

        // fix an old naming bug; this doesn't happen with new saves, but old saves need manual fixes
        let water = Blocks::water() as *const _ as *const ();
        let before = info.resources.len();
        info.resources.retain(|u| !std::ptr::eq(*u as *const _ as *const (), water));
        if info.resources.len() != before {
            info.resources.push(crate::content::liquids::Liquids::water().as_unlockable().expect("unlockable"));
        }

        *self.info.borrow_mut() = info;
    }

    /// `toString()`
    pub fn java_to_string(&self) -> String {
        format!("{}#{} ({})", self.planet.name, self.id, self.name())
    }

    /// `SectorInfo.getImportRates(Planet planet)`
    pub fn get_import_rates(this: &Rc<Sector>, planet: &Planet) -> Vec<f32> {
        if this.info.borrow().import_rate_cache.is_none() {
            Self::refresh_import_rates(this, planet);
        }
        this.info.borrow().import_rate_cache.clone().expect("importRateCache")
    }

    /// `SectorInfo.update()`: the import rates are computed first (they read the other sectors' infos).
    pub fn update_info(this: &Rc<Sector>) {
        let rates = Vars::state().get_planet().map(|p| Self::get_import_rates(this, p));
        this.info.borrow_mut().update_with(rates.as_deref());
    }

    /// `SectorInfo.getImportRate(Planet planet, Item item)`: the import rate of an item as item/second. This is the *raw* max import rate, not what landing pads are actually using.
    pub fn get_import_rate(this: &Rc<Sector>, planet: &Planet, item: &Item) -> f32 {
        Self::get_import_rates(this, planet)[item.id.get() as usize]
    }

    /// `SectorInfo.refreshImportRates(Planet planet)`
    pub fn refresh_import_rates(this: &Rc<Sector>, planet: &Planet) {
        let n = Vars::content().items_size() as usize;
        let mut cache = vec![0.0f32; n];
        Self::each_import(this, planet, |sector| {
            sector.info.borrow().export.each(|item, stat| {
                cache[item.0.id.get() as usize] += stat.mean;
            });
        });
        this.info.borrow_mut().import_rate_cache = Some(cache);
    }

    /// `setName(String name)`
    pub fn set_name(&self, name: &str) {
        self.info.borrow_mut().name = Some(name.to_string());
        self.save_info();
    }

    /// Iterates through every sector this one imports from.
    /// `eachImport(Planet planet, Cons<Sector> cons)` (`SectorInfo.eachImport`)
    pub fn each_import(this: &Rc<Sector>, planet: &Planet, mut cons: impl FnMut(&Rc<Sector>)) {
        for sector in planet.sectors.borrow().iter() {
            if Rc::ptr_eq(sector, this) || !sector.has_base() {
                continue;
            }
            let dest = sector.info.borrow().destination.clone();
            if dest.is_some_and(|d| Rc::ptr_eq(&d, this)) && sector.info.borrow().any_exports() {
                cons(sector);
            }
        }
    }

    /// `displayThreat()`
    pub fn display_threat(&self) -> String {
        let step = 0.25f32;
        let mut c = arc_core::graphics::color::Color::white;
        c.lerp(&arc_core::graphics::color::Color::scarlet, arc_core::math::mathf::Mathf::round_step(self.threat.get(), step));
        // TODO: rework this in the future
        let key = match self.preset.get() {
            Some(p) if arc_core::math::mathf::Mathf::equal(p.difficulty.get(), crate::type_::sector_difficulty::SectorDifficulty::unreasonable as f32) => "unreasonable",
            _ => self.threat_name(),
        };
        format!("[#{}]{}", c, Core::bundle().get(&format!("threat.{key}")))
    }

    /// `icon()`
    pub fn icon(&self) -> Option<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let info = self.info.borrow();
        if let Some(c) = info.content_icon {
            return c.ui_icon.borrow().clone();
        }
        match &info.icon {
            None => {
                if let Some(p) = self.preset.get() {
                    let ui = p.ui_icon.borrow().clone();
                    if p.require_unlock.get() && UnlockableExt::unlocked(p) && ui.as_ref().is_some_and(|r| r.found()) {
                        return ui;
                    }
                }
                None
            }
            Some(i) => Some(crate::ui::fonts::Fonts::get_large_icon(i)),
        }
    }

    /// `iconChar()`
    pub fn icon_char(&self) -> Option<String> {
        let info = self.info.borrow();
        if let Some(c) = info.content_icon {
            return Some(c.emoji());
        }
        if let Some(i) = &info.icon {
            let code = crate::gen_::Iconc::codes().get(&i.to_string());
            return char::from_u32(code as u32).map(|c| c.to_string());
        }
        None
    }

    /// `threats[Math.min((int)(threat / step), threats.length - 1)]`
    pub fn threat_name(&self) -> &'static str {
        let step = 0.25f32;
        THREATS[(((self.threat.get() / step) as i32).min(THREATS.len() as i32 - 1)) as usize]
    }

    /// Projects this sector onto a 4-corner square for use in map gen.
    /// Allocates a new object. Do not call in the main loop.
    fn make_rect(planet: &Planet, tile: &Ptile, grid: &PlanetGrid, plane: &mut Plane) -> SectorRect {
        let mut corners: Vec<Vec3> = Vec::with_capacity(tile.corners.len());
        for c in &tile.corners {
            let mut v = grid.corners[*c as usize].v.cpy();
            v.set_length(planet.radius.get());
            corners.push(v);
        }

        let mut v33 = Vec3::default();
        v33.set_zero();
        for c in &corners {
            v33.add(c);
        }
        // v33 is now the center of this shape
        let center = *v33.scl(1.0 / corners.len() as f32);
        // radius of circle
        let radius = v33.dst(&corners[0]) * 0.98;

        // get plane that these points are on
        plane.set_points(&corners[0], &corners[2], &corners[4]);

        // relative vectors
        let mut up = center.cpy();
        up.add_xyz(0.0, 1.0, 0.0);
        let mut plane_top = *plane.project(&mut up);
        plane_top.sub(&center).set_length(radius);
        let mut rot = center.cpy();
        rot.rotate(&Vec3::Y, -4.0);
        let mut plane_right = *plane.project(&mut rot);
        plane_right.sub(&center).set_length(radius);

        // get angle from first corner to top vector
        let mut first = corners[1].cpy();
        first.sub(&center); // first vector relative to center
        let angle = first.angle(&plane_top);

        SectorRect::new(radius, center, plane_top, plane_right, angle)
    }
}

pub struct SectorRect {
    pub center: Vec3,
    pub top: Vec3,
    pub right: Vec3,
    pub result: Cell<Vec3>,
    pub radius: f32,
    pub rotation: f32,
}

impl SectorRect {
    /// `SectorRect(float radius, Vec3 center, Vec3 top, Vec3 right, float rotation)`
    pub fn new(radius: f32, center: Vec3, top: Vec3, right: Vec3, rotation: f32) -> Self {
        Self { center, top, right, result: Cell::new(Vec3::default()), radius, rotation }
    }

    /// Project a coordinate into 3D space.
    /// Both coordinates should be normalized to floats in the range [0, 1]
    pub fn project(&self, x: f32, y: f32) -> Vec3 {
        let nx = (x - 0.5) * 2.0;
        let ny = (y - 0.5) * 2.0;
        let mut r = self.center.cpy();
        r.add_scl(&self.right, nx).add_scl(&self.top, ny);
        self.result.set(r);
        r
    }
}

/// `mindustry.type.Sector` for reflection (the `Rules.sector` field).
pub static SECTOR_CLASS: arc_core::rt::reflect::Class = arc_core::rt::reflect::Class::plain("mindustry.type.Sector", Some(&arc_core::rt::reflect::OBJECT));

/// A sector seen as a reflection value (`Value::Obj`): identity equality like the Java object.
pub struct SectorValue(pub Rc<Sector>);

impl arc_core::rt::reflect::Reflect for SectorValue {
    fn get_class(&self) -> &'static arc_core::rt::reflect::Class {
        &SECTOR_CLASS
    }

    fn java_hash_code(&self) -> i32 {
        Rc::as_ptr(&self.0) as usize as i32
    }

    fn java_equals(&self, other: &dyn arc_core::rt::reflect::Reflect) -> bool {
        other.downcast_ref::<SectorValue>().is_some_and(|o| Rc::ptr_eq(&o.0, &self.0))
    }

    fn java_to_string(&self) -> String {
        format!("{}#{}", self.0.planet.name, self.0.id)
    }
}

/// The nullable `Sector` field of `Rules` (the `Option` in a type of its own so that it has reflection conversions: the orphan rules
/// do not allow them on `Rc<Sector>`). Dereferences to the `Option`.
#[derive(Clone, Default)]
pub struct RulesSector(pub Option<Rc<Sector>>);

impl std::ops::Deref for RulesSector {
    type Target = Option<Rc<Sector>>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for RulesSector {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<Option<Rc<Sector>>> for RulesSector {
    fn from(v: Option<Rc<Sector>>) -> Self {
        RulesSector(v)
    }
}

impl arc_core::rt::reflect::ClassOf for RulesSector {
    const CLASS: &'static arc_core::rt::reflect::Class = &SECTOR_CLASS;
}

impl arc_core::rt::reflect::ToValue for RulesSector {
    fn to_value(&self) -> arc_core::rt::reflect::Value {
        match &self.0 {
            Some(s) => arc_core::rt::reflect::Value::obj(SectorValue(s.clone())),
            None => arc_core::rt::reflect::Value::Null,
        }
    }
}

impl arc_core::rt::reflect::FromValue for RulesSector {
    fn from_value(v: &arc_core::rt::reflect::Value) -> Self {
        match v {
            arc_core::rt::reflect::Value::Obj(o) => RulesSector(Some(o.borrow().downcast_ref::<SectorValue>().expect("ClassCastException: not a Sector").0.clone())),
            _ => RulesSector(None),
        }
    }
}
