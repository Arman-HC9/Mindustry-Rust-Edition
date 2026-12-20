// port of: Mindustry-160.8/core/src/mindustry/maps/planet/TantrosPlanetGenerator.java

use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::util::noise::simplex::Simplex;

use crate::content::blocks::Blocks;
use crate::ctype::content::same;
use crate::game::rules::Rules;
use crate::game::schematics::Schematics;
use crate::maps::generators::basic_generator::{BasicGenerator, BasicGeneratorT};
use crate::maps::generators::planet_generator::{noise6_base, PlanetGenerator, PlanetGeneratorT};
use crate::maps::generators::world_generator::WorldGenerator;
use crate::type_::sector::Sector;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::floor::Floor;
use crate::world::tile_gen::TileGen;
use crate::world::tiles::Tiles;
use crate::world::world_params::WorldParams;

pub struct TantrosPlanetGenerator {
    pub pg: PlanetGenerator,
    c1: Color,
    c2: Color,
    arr: [[&'static dyn BlockT; 5]; 1],
}

impl TantrosPlanetGenerator {
    pub fn new() -> &'static TantrosPlanetGenerator {
        let g = TantrosPlanetGenerator {
            pg: PlanetGenerator::new(),
            c1: Color::value_of("5057a6"),
            c2: Color::value_of("272766"),
            arr: [[Blocks::redmat(), Blocks::redmat(), Blocks::darksand(), Blocks::bluemat(), Blocks::bluemat()]],
        };
        g.pg.base_seed.set(1);
        Box::leak(Box::new(g))
    }

    fn raw_height(&self, position: &Vec3) -> f32 {
        Simplex::noise3d(self.pg.seed.get(), 8.0, 0.7f32 as f64, 1.0, position.x as f64, position.y as f64, position.z as f64)
    }

    fn get_block(&self, position: &Vec3) -> &'static dyn BlockT {
        let mut height = self.raw_height(position);
        let mut p = *position;
        p.scl(2.0);
        let temp = Simplex::noise3d(self.pg.seed.get(), 8.0, 0.6, 0.5, p.x as f64, (p.y + 99.0) as f64, p.z as f64);
        height *= 1.2;
        height = Mathf::clamp(height, 0.0, 1.0);

        self.arr[Mathf::clamp_int((temp * self.arr.len() as f32) as i32, 0, self.arr[0].len() as i32 - 1) as usize]
            [Mathf::clamp_int((height * self.arr[0].len() as f32) as i32, 0, self.arr[0].len() as i32 - 1) as usize]
    }
}

impl BasicGeneratorT for TantrosPlanetGenerator {
    fn basic(&self) -> &BasicGenerator {
        &self.pg.basic
    }

    fn noise6(&self, x: f32, y: f32, octaves: f64, falloff: f64, scl: f64, mag: f64) -> f32 {
        noise6_base(self, x, y, octaves, falloff, scl, mag)
    }

    fn generate0(&self) {
        let b = self.basic();
        let world = Vars::world();
        self.pass(&mut |x, y| {
            let mut max = 0.0f32;
            for p in Geometry::get_d8_points() {
                max = max.max(world.get_darkness(x + p.x, y + p.y));
            }
            if max > 0.0 {
                b.block.set(Floor::of_block(b.floor.get().unwrap()).wall.get());
            }

            if self.noise4(x as f32, y as f32, 40.0, 1.0) > 0.9 {
                // block = Blocks.coralChunk;
            }
        });

        Schematics::place_launch_loadout(self.width() / 2, self.height() / 2);
    }
}

impl WorldGenerator for TantrosPlanetGenerator {
    fn generate(&self, tiles: &Rc<Tiles>, _params: &WorldParams) {
        self.basic_generate(tiles);
    }
}

impl PlanetGeneratorT for TantrosPlanetGenerator {
    fn class_name(&self) -> &'static str {
        "TantrosPlanetGenerator"
    }

    fn pg(&self) -> &PlanetGenerator {
        &self.pg
    }

    fn get_height(&self, _position: &Vec3) -> f32 {
        0.0
    }

    fn get_color(&self, position: &Vec3, out: &mut Color) {
        let depth = Simplex::noise3d(self.pg.seed.get(), 2.0, 0.56, 1.7f32 as f64, position.x as f64, position.y as f64, position.z as f64) / 2.0;
        out.set_color(&self.c1).lerp(&self.c2, Mathf::clamp(Mathf::round_step(depth, 0.15), 0.0, 1.0)).set_a(1.0 - 0.2);
    }

    fn get_size_scl(&self) -> f32 {
        2000.0
    }

    fn add_weather(&self, _sector: &Sector, _rules: &mut Rules) {
        // no weather... yet
    }

    fn gen_tile(&self, position: &Vec3, tile: &mut TileGen) {
        tile.floor = self.get_block(position);

        if same(tile.floor, Blocks::redmat()) && self.pg.basic.rand.borrow_mut().chance(0.1) {
            tile.block = Blocks::redweed();
        }

        if same(tile.floor, Blocks::bluemat()) && self.pg.basic.rand.borrow_mut().chance(0.03) {
            tile.block = Blocks::purbush();
        }

        if same(tile.floor, Blocks::bluemat()) && self.pg.basic.rand.borrow_mut().chance(0.002) {
            tile.block = Blocks::yellow_coral();
        }
    }
}
