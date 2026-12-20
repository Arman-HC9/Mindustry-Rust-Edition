// port of: Mindustry-160.8/core/src/mindustry/maps/generators/PlanetGenerator.java

// PORT-INCOMPLETE: getLockedText/getLockedIcon (Iconc, Fonts) and the `Sector.items()` checks of findLaunchCandidate.

//! Port notes: `PlanetGenerator` is abstract; the state is [`PlanetGenerator`] (embedding the `BasicGenerator` state) and
//! the overridable methods are default methods of [`PlanetGeneratorT`] (the subclasses override them and reach the
//! superclass bodies through the `*_base` functions). `HexMesher` is folded into the same trait.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::math::geom::vector::Vector;
use arc_core::math::geom::vec3::Vec3;
use arc_core::struct_::seq::Seq;
use arc_core::util::noise::simplex::Simplex;

use crate::content::blocks::Blocks;
use crate::content::liquids::Liquids;
use crate::content::weathers::Weathers;
use crate::ctype::content::same;
use crate::game::rules::Rules;
use crate::maps::generators::basic_generator::{BasicGenerator, BasicGeneratorT};
use crate::maps::generators::world_generator::WorldGenerator;
use crate::type_::sector::Sector;
use crate::type_::weather_class::WeatherEntry;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::tile::Tile;
use crate::world::tile_gen::TileGen;
use crate::world::tiles::Tiles;
use crate::world::world_params::WorldParams;

/// The state of a `PlanetGenerator`.
pub struct PlanetGenerator {
    pub basic: BasicGenerator,
    pub base_seed: Cell<i32>,
    pub seed: Cell<i32>,
    pub sector: RefCell<Option<Rc<Sector>>>,
}

impl PlanetGenerator {
    pub fn new() -> Self {
        Self { basic: BasicGenerator::new(), base_seed: Cell::new(0), seed: Cell::new(0), sector: RefCell::new(None) }
    }
}

impl Default for PlanetGenerator {
    fn default() -> Self {
        Self::new()
    }
}

pub trait PlanetGeneratorT: BasicGeneratorT + WorldGenerator {
    /// The `PlanetGenerator` state.
    fn pg(&self) -> &PlanetGenerator;

    /// `getClass().getSimpleName()`
    fn class_name(&self) -> &'static str;

    fn generate_sector(&self, _sector: &Rc<Sector>) {}

    fn on_sector_captured(&self, _sector: &Sector) {}

    fn on_sector_lost(&self, _sector: &Sector) {}

    fn before_save_write(&self, _sector: &Sector) {}

    /// `getLockedText(Sector hovered, StringBuilder out)`
    fn get_locked_text(&self, hovered: &Sector, out: &mut String) {
        get_locked_text_base(hovered, out);
    }

    /// `getLockedIcon(Sector hovered)`
    fn get_locked_icon(&self, hovered: &Sector) -> Option<arc_core::graphics::g2d::texture_region::TextureRegion> {
        if hovered.preset.get().is_none() && !hovered.planet.allow_launch_to_numbered.get() {
            None
        } else {
            Some(crate::ui::fonts::Fonts::get_large_icon("lock"))
        }
    }

    /// @return whether to allow landing on the specified procedural sector
    fn allow_landing(&self, sector: &Sector) -> bool {
        sector.planet.allow_launch_to_numbered.get() && (sector.has_base() || sector.near().iter().any(|s| s.has_base()))
    }

    /// `findLaunchCandidate(Sector destination, Sector selected)`
    fn find_launch_candidate(&self, destination: &Rc<Sector>, selected: Option<&Rc<Sector>>) -> Option<Rc<Sector>> {
        find_launch_candidate_base(destination, selected)
    }

    /// @return whether to allow landing on the specified procedural sector
    fn allow_accelerator_landing(&self, sector: &Sector) -> bool {
        sector.planet.allow_launch_to_numbered.get()
    }

    fn add_weather(&self, sector: &Sector, rules: &mut Rules) {
        add_weather_base(sector, rules);
    }

    fn gen_tile(&self, _position: &Vec3, _tile: &mut TileGen) {}

    /// @return the scaling factor for sector rects.
    fn get_size_scl(&self) -> f32 {
        3200.0
    }

    fn get_sector_size(&self, sector: &Sector) -> i32 {
        let res = (sector.rect.radius * self.get_size_scl()) as i32;
        if res % 2 == 0 { res } else { res + 1 }
    }

    /// `generate(Tiles tiles, Sector sec, WorldParams params)`
    fn generate_sector_tiles(&self, tiles: &Rc<Tiles>, sec: &Rc<Sector>, params: &WorldParams) {
        generate_sector_tiles_base(self, tiles, sec, params);
    }

    // HexMesher
    fn get_height(&self, _position: &Vec3) -> f32 {
        0.0
    }

    fn get_color(&self, _position: &Vec3, _out: &mut Color) {}

    fn get_emissive_color(&self, _position: &Vec3, _out: &mut Color) {}

    fn is_emissive(&self) -> bool {
        false
    }

    fn skip(&self, _position: &Vec3) -> bool {
        false
    }
}

/// `PlanetGenerator.findLaunchCandidate(Sector destination, Sector selected)`
pub fn find_launch_candidate_base(destination: &Rc<Sector>, selected: Option<&Rc<Sector>>) -> Option<Rc<Sector>> {
    use crate::type_::item_seq::ItemSeq;
    if !destination.allow_launch_loadout() && destination.preset.get().is_some() {
        let mut tmp_items = ItemSeq::new();

        let preset = destination.preset.get().unwrap();
        let rules = preset.generator().map().rules();
        for stack in rules.loadout.iter() {
            if crate::ctype::unlockable_content::UnlockableExt::is_on_planet(stack.item, Some(destination.planet)) {
                tmp_items.add_amount(stack.item, stack.amount);
            }
        }

        // currently played (selected) sector has all the resources
        if let Some(sel) = selected {
            if std::ptr::eq(sel.planet, destination.planet) && sel.has_base() && sel.items().has_seq(&tmp_items) && !sel.is_attacked() {
                return Some(sel.clone());
            }
        }
        // find the closest sector that has resources (ranked by distance, not item quantity)
        let mut best: Option<(f32, Rc<Sector>)> = None;
        for s in destination.planet.sectors.borrow().iter() {
            if s.has_base() && !s.is_attacked() && s.items().has_seq(&tmp_items) {
                let d = s.tile.v.dst(&destination.tile.v);
                if best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                    best = Some((d, s.clone()));
                }
            }
        }
        best.map(|(_, s)| s)
    } else {
        let launch_sector = match selected {
            Some(sel) if std::ptr::eq(sel.planet, destination.planet) && sel.has_base() && !sel.is_attacked() => Some(sel.clone()),
            _ => None,
        };
        // directly nearby.
        if let Some(ls) = &launch_sector {
            if destination.near().iter().any(|s| Rc::ptr_eq(s, ls)) {
                return Some(ls.clone());
            }
        }

        let mut launch_from = launch_sector.clone();
        if launch_from.is_none() || destination.preset.get().is_none() {
            // TODO pick one with the most resources
            launch_from = destination.near().iter().find(|s| s.has_base() && !s.is_attacked()).cloned();
            if launch_from.is_none() && destination.preset.get().is_some() {
                if launch_sector.is_some() {
                    return launch_sector;
                }
                let mut best: Option<(f32, Rc<Sector>)> = None;
                for s in destination.planet.sectors.borrow().iter() {
                    if s.has_base() && !s.is_attacked() {
                        let d = s.tile.v.dst2(&destination.tile.v);
                        if best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                            best = Some((d, s.clone()));
                        }
                    }
                }
                launch_from = best.map(|(_, s)| s);
            }
        }

        launch_from
    }
}

/// `PlanetGenerator.noise(float x, float y, double octaves, double falloff, double scl, double mag)`
pub fn noise6_base(g: &dyn PlanetGeneratorT, x: f32, y: f32, octaves: f64, falloff: f64, scl: f64, mag: f64) -> f32 {
    let sector = g.pg().sector.borrow();
    let v = sector.as_ref().expect("NullPointerException: sector").rect.project(x, y);
    Simplex::noise3d(0, octaves, falloff, 1.0 / scl, v.x as f64, v.y as f64, v.z as f64) * mag as f32
}

/// `PlanetGenerator.addWeather(Sector sector, Rules rules)`
pub fn add_weather_base(_sector: &Sector, rules: &mut Rules) {
    rules.weather.clear();

    // apply weather based on terrain
    let mut floorc: Vec<(&'static dyn BlockT, i32)> = Vec::new();
    let mut content: Vec<usize> = Vec::new();
    let water = Liquids::water() as *const dyn crate::type_::liquid::LiquidT as *const () as usize;
    let world = Vars::world();

    for tile in world.tiles().iter() {
        if world.get_darkness(tile.x.get() as i32, tile.y.get() as i32) >= 3.0 {
            continue;
        }

        if let Some(i) = tile.floor().item_drop.get() {
            content.push(i as *const _ as usize);
        }
        if let Some(i) = tile.overlay().item_drop.get() {
            content.push(i as *const _ as usize);
        }
        if let Some(l) = tile.floor().liquid_drop.get() {
            content.push(l as *const dyn crate::type_::liquid::LiquidT as *const () as usize);
        }

        if !tile.block().block().is_static() {
            increment(&mut floorc, tile.floor());
            if !same(tile.overlay(), Blocks::air()) {
                increment(&mut floorc, tile.overlay());
            }
        }
    }

    // sort counts in descending order
    floorc.sort_by_key(|e| -e.1);
    // remove all blocks occurring < 30 times - unimportant
    floorc.retain(|e| e.1 >= 30);

    let floors: Vec<&'static dyn BlockT> = floorc.iter().map(|e| e.0).collect();

    // bad contains() code, but will likely never be fixed
    let name0 = floors.first().map(|f| f.block().name.clone());
    let has_snow = name0.as_ref().is_some_and(|n| n.contains("ice") || n.contains("snow"));
    let has_rain = name0.is_some() && !has_snow && content.contains(&water) && !name0.as_ref().unwrap().contains("sand");
    let has_desert = name0.is_some() && !has_snow && !has_rain && same(floors[0], Blocks::sand());
    let has_spores =
        name0.as_ref().is_some_and(|n| n.contains("spore") || n.contains("moss") || n.contains("tainted"));

    if has_snow {
        rules.weather.add(WeatherEntry::new(Weathers::snow()));
    }

    if has_rain {
        rules.weather.add(WeatherEntry::new(Weathers::rain()));
        rules.weather.add(WeatherEntry::new(Weathers::fog()));
    }

    if has_desert {
        rules.weather.add(WeatherEntry::new(Weathers::sandstorm()));
    }

    if has_spores {
        rules.weather.add(WeatherEntry::new(Weathers::sporestorm()));
    }
}

fn increment(list: &mut Vec<(&'static dyn BlockT, i32)>, key: &'static dyn BlockT) {
    for e in list.iter_mut() {
        if same(e.0, key) {
            e.1 += 1;
            return;
        }
    }
    list.push((key, 1));
}

/// `PlanetGenerator.getLockedText`
pub fn get_locked_text_base(_hovered: &Sector, out: &mut String) {
    out.push_str("[gray]");
    out.push(char::from_u32(crate::gen_::Iconc::lock as u32).unwrap_or(' '));
    out.push(' ');
    out.push_str(&arc_core::core::Core::bundle().get("locked"));
}

/// `PlanetGenerator.generate(Tiles tiles, Sector sec, WorldParams params)`
pub fn generate_sector_tiles_base<G: PlanetGeneratorT + ?Sized>(g: &G, tiles: &Rc<Tiles>, sec: &Rc<Sector>, params: &WorldParams) {
    let pg = g.pg();
    let b = &pg.basic;
    *b.tiles.borrow_mut() = Some(tiles.clone());
    pg.seed.set(params.seed_offset.wrapping_add(pg.base_seed.get()));
    *pg.sector.borrow_mut() = Some(sec.clone());
    b.width.set(tiles.width);
    b.height.set(tiles.height);
    b.rand.borrow_mut().set_seed((sec.id as i64).wrapping_add(params.seed_offset as i64).wrapping_add(pg.base_seed.get() as i64));

    let mut tgen = TileGen::new();
    for y in 0..b.height.get() {
        for x in 0..b.width.get() {
            tgen.reset();
            let position = sec.rect.project(x as f32 / tiles.width as f32, y as f32 / tiles.height as f32);

            g.gen_tile(&position, &mut tgen);
            tiles.set(x, y, Tile::new_blocks(x, y, tgen.floor, tgen.overlay, tgen.block));
        }
    }

    g.generate(tiles, params);
}

#[allow(dead_code)]
fn _unused(_: &Seq<()>) {}
