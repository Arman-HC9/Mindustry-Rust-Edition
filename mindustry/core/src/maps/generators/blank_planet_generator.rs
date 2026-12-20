// port of: Mindustry-160.8/core/src/mindustry/maps/generators/BlankPlanetGenerator.java

use std::rc::Rc;

use arc_core::math::geom::vec3::Vec3;

use crate::game::rules::Rules;
use crate::maps::generators::basic_generator::{BasicGenerator, BasicGeneratorT};
use crate::maps::generators::planet_generator::{noise6_base, PlanetGenerator, PlanetGeneratorT};
use crate::maps::generators::world_generator::WorldGenerator;
use crate::type_::sector::Sector;
use crate::world::tiles::Tiles;
use crate::world::world_params::WorldParams;

/// A planet generator that provides no weather, height, color or bases. Override generate().
pub struct BlankPlanetGenerator {
    pub pg: PlanetGenerator,
}

impl BlankPlanetGenerator {
    pub fn new() -> Self {
        Self { pg: PlanetGenerator::new() }
    }
}

impl Default for BlankPlanetGenerator {
    fn default() -> Self {
        Self::new()
    }
}

/// `BlankPlanetGenerator.generate(Tiles tiles, Sector sec, WorldParams params)`
pub fn generate_sector_tiles_blank<G: PlanetGeneratorT + ?Sized>(g: &G, tiles: &Rc<Tiles>, sec: &Rc<Sector>, params: &WorldParams) {
    let pg = g.pg();
    *pg.basic.tiles.borrow_mut() = Some(tiles.clone());
    *pg.sector.borrow_mut() = Some(sec.clone());
    pg.basic.rand.borrow_mut().set_seed((sec.id as i64).wrapping_add(params.seed_offset as i64).wrapping_add(pg.base_seed.get() as i64));

    tiles.fill();

    g.generate(tiles, params);
}

impl BasicGeneratorT for BlankPlanetGenerator {
    fn basic(&self) -> &BasicGenerator {
        &self.pg.basic
    }

    fn noise6(&self, x: f32, y: f32, octaves: f64, falloff: f64, scl: f64, mag: f64) -> f32 {
        noise6_base(self, x, y, octaves, falloff, scl, mag)
    }
}

impl WorldGenerator for BlankPlanetGenerator {
    fn generate(&self, tiles: &Rc<Tiles>, _params: &WorldParams) {
        self.basic_generate(tiles);
    }
}

impl PlanetGeneratorT for BlankPlanetGenerator {
    fn class_name(&self) -> &'static str {
        "BlankPlanetGenerator"
    }

    fn pg(&self) -> &PlanetGenerator {
        &self.pg
    }

    fn add_weather(&self, _sector: &Sector, _rules: &mut Rules) {}

    fn generate_sector_tiles(&self, tiles: &Rc<Tiles>, sec: &Rc<Sector>, params: &WorldParams) {
        generate_sector_tiles_blank(self, tiles, sec, params);
    }

    fn get_height(&self, _position: &Vec3) -> f32 {
        0.0
    }
}
