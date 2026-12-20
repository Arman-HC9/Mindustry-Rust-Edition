// port of: Mindustry-160.8/core/src/mindustry/maps/planet/ErekirPlanetGenerator.java

use std::cell::Cell;
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::position::Position;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vec3::Vec3;
use arc_core::math::mathf::Mathf;
use arc_core::util::noise::ridged::Ridged;
use arc_core::util::noise::simplex::Simplex;

use crate::ai::astar::manhattan;
use crate::content::blocks::Blocks;
use crate::content::loadouts::Loadouts;
use crate::ctype::content::same;
use crate::game::schematics::Schematics;
use crate::maps::generators::basic_generator::{BasicGenerator, BasicGeneratorT};
use crate::maps::generators::planet_generator::{noise6_base, PlanetGenerator, PlanetGeneratorT};
use crate::maps::generators::world_generator::WorldGenerator;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::floor::Floor;
use crate::world::blocks::environment::steam_vent::SteamVent;
use crate::world::blocks::environment::tall_block::TallBlock;
use crate::world::meta::attribute::Attribute;
use crate::world::tile::Tile;
use crate::world::tile_gen::TileGen;
use crate::world::tiles::Tiles;
use crate::world::world_params::WorldParams;

// TODO inline/remove
pub const ARK_THRESH: f32 = 0.28;
pub const ARK_SCL: f32 = 0.83;
pub const ARK_SEED: i32 = 7;
pub const ARK_OCT: i32 = 2;
pub const LIQ_THRESH: f32 = 0.64;
pub const LIQ_SCL: f32 = 87.0;
pub const RED_THRESH: f32 = 3.1;
pub const NO_ARK_THRESH: f32 = 0.3;
pub const CRYSTAL_SEED: i32 = 8;
pub const CRYSTAL_OCT: i32 = 2;
pub const CRYSTAL_SCL: f32 = 0.9;
pub const CRYSTAL_MAG: f32 = 0.3;
pub const AIR_THRESH: f32 = 0.13;
pub const AIR_SCL: f32 = 14.0;

pub struct ErekirPlanetGenerator {
    pub pg: PlanetGenerator,
    pub height_scl: Cell<f32>,
    pub octaves: Cell<f32>,
    pub persistence: Cell<f32>,
    pub height_pow: Cell<f32>,
    pub height_mult: Cell<f32>,

    terrain: [&'static dyn BlockT; 8],
}

impl ErekirPlanetGenerator {
    pub fn new() -> &'static ErekirPlanetGenerator {
        let g = ErekirPlanetGenerator {
            pg: PlanetGenerator::new(),
            height_scl: Cell::new(0.9),
            octaves: Cell::new(8.0),
            persistence: Cell::new(0.7),
            height_pow: Cell::new(3.0),
            height_mult: Cell::new(1.6),
            terrain: [
                Blocks::regolith(),
                Blocks::regolith(),
                Blocks::regolith(),
                Blocks::regolith(),
                Blocks::yellow_stone(),
                Blocks::rhyolite(),
                Blocks::rhyolite(),
                Blocks::carbon_stone(),
            ],
        };
        g.pg.base_seed.set(2);
        *g.pg.basic.default_loadout.borrow_mut() = Some(Loadouts::basic_bastion());
        Box::leak(Box::new(g))
    }

    fn raw_height(&self, position: &Vec3) -> f32 {
        Simplex::noise3d(
            self.pg.seed.get(),
            self.octaves.get() as f64,
            self.persistence.get() as f64,
            (1.0 / self.height_scl.get()) as f64,
            (10.0 + position.x) as f64,
            (10.0 + position.y) as f64,
            (10.0 + position.z) as f64,
        )
    }

    fn raw_temp(&self, position: &Vec3) -> f32 {
        position.dst_xyz(0.0, 0.0, 1.0) * 2.2
            - Simplex::noise3d(
                self.pg.seed.get(),
                8.0,
                0.54f32 as f64,
                1.4f32 as f64,
                (10.0 + position.x) as f64,
                (10.0 + position.y) as f64,
                (10.0 + position.z) as f64,
            ) * 2.9
    }

    fn get_block(&self, position: &Vec3) -> &'static dyn BlockT {
        let px = position.x;
        let py = position.y;
        let pz = position.z;
        let seed = self.pg.seed.get();

        let ice = self.raw_temp(position);
        let mut height = self.raw_height(position);

        height *= 1.2;
        height = Mathf::clamp(height, 0.0, 1.0);

        let mut result = self.terrain[Mathf::clamp_int((height * self.terrain.len() as f32) as i32, 0, self.terrain.len() as i32 - 1) as usize];

        if (ice as f64)
            < 0.3 + ((Ridged::noise3d_octaves(seed + CRYSTAL_SEED, (px + 4.0) as f64, (py + 8.0) as f64, (pz + 1.0) as f64, CRYSTAL_OCT, CRYSTAL_SCL)).abs() * CRYSTAL_MAG) as f64
        {
            return Blocks::crystalline_stone();
        }

        if (ice as f64) < 0.6 && (same(result, Blocks::rhyolite()) || same(result, Blocks::yellow_stone()) || same(result, Blocks::regolith())) {
            // TODO bio(?) luminescent stuff? ice?
            return Blocks::carbon_stone(); // TODO perhaps something else.
        }

        // TODO tweak this to make it more natural
        // TODO edge distortion?
        if ice < RED_THRESH - NO_ARK_THRESH
            && Ridged::noise3d_octaves(seed + ARK_SEED, (px + 2.0) as f64, (py + 8.0) as f64, (pz + 1.0) as f64, ARK_OCT, ARK_SCL) > ARK_THRESH
        {
            // TODO arkyic in middle
            result = Blocks::beryllic_stone();
        }

        if ice > RED_THRESH {
            result = Blocks::red_stone();
        } else if ice > RED_THRESH - 0.4 {
            // TODO this may increase the amount of regolith, but it's too obvious a transition.
            result = Blocks::regolith();
        }

        result
    }
}

impl BasicGeneratorT for ErekirPlanetGenerator {
    fn basic(&self) -> &BasicGenerator {
        &self.pg.basic
    }

    fn noise6(&self, x: f32, y: f32, octaves: f64, falloff: f64, scl: f64, mag: f64) -> f32 {
        noise6_base(self, x, y, octaves, falloff, scl, mag)
    }

    fn generate0(&self) {
        let b = self.basic();
        let tiles = self.tiles();
        let width = self.width();
        let height = self.height();
        let world = Vars::world();
        let state = Vars::state();
        let sector = self.pg.sector.borrow().clone().expect("NullPointerException: sector");

        let temp = self.raw_temp(&sector.tile.v);

        if temp > 0.7 {
            self.pass(&mut |x, y| {
                if !same(b.floor.get().unwrap(), Blocks::red_ice()) {
                    let noise = self.noise6((x + 782) as f32, y as f32, 7.0, 0.8f32 as f64, 280.0, 1.0);
                    if noise > 0.62 {
                        if noise > 0.635 {
                            b.floor.set(Some(Blocks::slag()));
                        } else {
                            b.floor.set(Some(Blocks::yellow_stone()));
                        }
                        b.ore.set(Some(Blocks::air()));
                    }

                    // TODO this needs to be tweaked
                    if noise > 0.55 && same(b.floor.get().unwrap(), Blocks::beryllic_stone()) {
                        b.floor.set(Some(Blocks::yellow_stone()));
                    }
                }
            });
        }

        self.cells(4);

        // regolith walls for more dense terrain
        self.pass(&mut |x, y| {
            if same(b.floor.get().unwrap(), Blocks::regolith()) && self.noise6(x as f32, y as f32, 3.0, 0.4f32 as f64, 13.0, 1.0) > 0.59 {
                b.block.set(Some(Blocks::regolith_wall()));
            }
        });

        // TODO: yellow regolith biome tweaks
        // TODO ice biome

        let length = width as f32 / 2.6;
        let mut trns = Vec2::default();
        trns.trns(b.rand.borrow_mut().random(360.0), length);
        let spawn_x = (trns.x + width as f32 / 2.0) as i32;
        let spawn_y = (trns.y + height as f32 / 2.0) as i32;
        let end_x = (-trns.x + width as f32 / 2.0) as i32;
        let end_y = (-trns.y + height as f32 / 2.0) as i32;
        let maxd = Mathf::dst(width as f32 / 2.0, height as f32 / 2.0, 0.0, 0.0);

        self.erase(spawn_x, spawn_y, 15);
        let path = self.pathfind(
            spawn_x,
            spawn_y,
            end_x,
            end_y,
            &|tile: &Tile| (if tile.solid() { 300.0f32 } else { 0.0 }) + maxd - tile.dst_xy(width as f32 / 2.0, height as f32 / 2.0) / 10.0,
            manhattan,
        );
        let mut path_seq = arc_core::struct_::seq::Seq::new();
        for t in path {
            path_seq.add(t);
        }
        self.brush(&path_seq, 9);
        self.erase(end_x, end_y, 15);

        // arkycite
        self.pass(&mut |x, y| {
            if !same(b.floor.get().unwrap(), Blocks::beryllic_stone()) {
                return;
            }

            // TODO bad
            if (self.noise6(x as f32, y as f32 + 500.0, 5.0, 0.6f32 as f64, 40.0, 1.0) - 0.5).abs() < 0.09 {
                b.floor.set(Some(Blocks::arkyic_stone()));
            }

            if self.near_wall(x, y) {
                return;
            }

            let noise = self.noise6((x + 300) as f32, y as f32 - x as f32 * 1.6 + 100.0, 4.0, 0.8f32 as f64, LIQ_SCL as f64, 1.0);

            if noise > LIQ_THRESH {
                b.floor.set(Some(Blocks::arkycite_floor()));
            }
        });

        self.median_t(2, 0.6, Some(Blocks::arkycite_floor()));

        self.blend(Blocks::arkycite_floor(), Blocks::arkyic_stone(), 4.0);

        // TODO may overwrite floor blocks under walls and look bad
        self.blend(Blocks::slag(), Blocks::yellow_stone_plates(), 4.0);

        self.distort(10.0, 12.0);
        self.distort(5.0, 7.0);

        // does arkycite need smoothing?
        self.median_t(2, 0.6, Some(Blocks::arkycite_floor()));

        // smooth out slag to prevent random 1-tile patches
        self.median_t(3, 0.6, Some(Blocks::slag()));

        self.pass(&mut |x, y| {
            // rough rhyolite
            if self.noise6(x as f32, (y + 600 + x) as f32, 5.0, 0.86f32 as f64, 60.0, 1.0) < 0.41 && same(b.floor.get().unwrap(), Blocks::rhyolite()) {
                b.floor.set(Some(Blocks::rough_rhyolite()));
            }

            if same(b.floor.get().unwrap(), Blocks::slag())
                && Mathf::within(
                    x as f32,
                    y as f32,
                    spawn_x as f32,
                    spawn_y as f32,
                    30.0 + self.noise6(x as f32, y as f32, 2.0, 0.8f32 as f64, 9.0, 15.0),
                )
            {
                b.floor.set(Some(Blocks::yellow_stone_plates()));
            }

            if (same(b.floor.get().unwrap(), Blocks::arkycite_floor()) || same(b.floor.get().unwrap(), Blocks::arkyic_stone()))
                && b.block.get().unwrap().block().is_static()
            {
                b.block.set(Some(Blocks::arkyic_wall()));
            }

            let mut max = 0.0f32;
            for p in Geometry::get_d8_points() {
                // TODO I think this is the cause of lag
                max = max.max(world.get_darkness(x + p.x, y + p.y));
            }
            if max > 0.0 {
                b.block.set(Floor::of_block(b.floor.get().unwrap()).wall.get());
                if same(b.block.get().unwrap(), Blocks::air()) {
                    b.block.set(Some(Blocks::yellow_stone_wall()));
                }
            }

            if same(b.floor.get().unwrap(), Blocks::yellow_stone_plates())
                && self.noise6((x + 78 + y) as f32, y as f32, 3.0, 0.8f32 as f64, 6.0, 1.0) > 0.44
            {
                b.floor.set(Some(Blocks::yellow_stone()));
            }

            if same(b.floor.get().unwrap(), Blocks::red_stone()) && self.noise6((x + 78 - y) as f32, y as f32, 4.0, 0.73f32 as f64, 19.0, 1.0) > 0.63 {
                b.floor.set(Some(Blocks::dense_red_stone()));
            }
        });

        self.inverse_flood_fill(&tiles.getn(spawn_x, spawn_y));

        // TODO veins, blend after inverse flood fill?
        self.blend(Blocks::red_stone_wall(), Blocks::dense_red_stone(), 4.0);

        // make sure enemies have room
        self.erase(end_x, end_y, 6);

        // TODO enemies get stuck on 1x1 passages.

        tiles.getn(end_x, end_y).set_overlay(Blocks::spawn());

        // ores
        self.pass(&mut |x, y| {
            if !same(b.block.get().unwrap(), Blocks::air()) {
                if self.near_air(x, y) {
                    if same(b.block.get().unwrap(), Blocks::carbon_wall()) && self.noise6((x + 78) as f32, y as f32, 4.0, 0.7f32 as f64, 33.0, 1.0) > 0.52 {
                        b.block.set(Some(Blocks::graphitic_wall()));
                    } else if !same(b.block.get().unwrap(), Blocks::carbon_wall())
                        && self.noise6((x + 782) as f32, y as f32, 4.0, 0.8f32 as f64, 38.0, 1.0) > 0.665
                    {
                        b.ore.set(Some(Blocks::wall_ore_beryllium()));
                    }
                }
            } else if !self.near_wall(x, y) {
                if self.noise6((x + 150) as f32, (y + x * 2 + 100) as f32, 4.0, 0.8f32 as f64, 55.0, 1.0) > 0.76 {
                    b.ore.set(Some(Blocks::ore_tungsten()));
                }

                // TODO design ore generation so it doesn't overlap
                if self.noise6((x + 999) as f32, (y + 600 - x) as f32, 4.0, 0.63f32 as f64, 45.0, 1.0) < 0.27
                    && same(b.floor.get().unwrap(), Blocks::crystalline_stone())
                {
                    b.ore.set(Some(Blocks::ore_crystal_thorium()));
                }
            }

            if self.noise6((x + 999) as f32, (y + 600 - x) as f32, 5.0, 0.8f32 as f64, 45.0, 1.0) < 0.44
                && same(b.floor.get().unwrap(), Blocks::crystalline_stone())
            {
                b.floor.set(Some(Blocks::crystal_floor()));
            }

            if same(b.block.get().unwrap(), Blocks::air())
                && (same(b.floor.get().unwrap(), Blocks::crystalline_stone()) || same(b.floor.get().unwrap(), Blocks::crystal_floor()))
                && b.rand.borrow_mut().chance(0.09)
                && self.near_wall(x, y)
                && !self.near(x, y, 4, Blocks::crystal_cluster())
                && !self.near(x, y, 4, Blocks::vibrant_crystal_cluster())
            {
                b.block.set(Some(if same(b.floor.get().unwrap(), Blocks::crystal_floor()) {
                    Blocks::vibrant_crystal_cluster()
                } else {
                    Blocks::crystal_cluster()
                }));
                b.ore.set(Some(Blocks::air()));
            }

            if same(b.block.get().unwrap(), Blocks::arkyic_wall())
                && b.rand.borrow_mut().chance(0.23)
                && self.near_air(x, y)
                && !self.near(x, y, 3, Blocks::crystal_orbs())
            {
                b.block.set(Some(Blocks::crystal_orbs()));
                b.ore.set(Some(Blocks::air()));
            }

            // TODO test, different placement
            // TODO this biome should have more blocks in general
            if same(b.block.get().unwrap(), Blocks::regolith_wall())
                && b.rand.borrow_mut().chance(0.3)
                && self.near_air(x, y)
                && !self.near(x, y, 3, Blocks::crystal_blocks())
            {
                b.block.set(Some(Blocks::crystal_blocks()));
                b.ore.set(Some(Blocks::air()));
            }
        });

        // remove props near ores, they're too annoying
        self.pass(&mut |x, y| {
            if Floor::of_block(b.ore.get().unwrap()).wall_ore.get()
                || b.block.get().unwrap().block().item_drop.get().is_some()
                || (same(b.block.get().unwrap(), Blocks::air()) && !same(b.ore.get().unwrap(), Blocks::air()))
            {
                self.remove_wall(x, y, 3, &|bl| (bl as &dyn crate::ctype::content::ContentT).find_class::<TallBlock>().is_some());
            }
        });

        self.trim_dark();

        let min_vents = b.rand.borrow_mut().random_int_range(6, 9);
        let mut vent_count = 0;

        // vents
        'outer: for tile in tiles.iter() {
            let floor = tile.floor();
            if (same(floor, Blocks::rhyolite()) || same(floor, Blocks::rough_rhyolite())) && b.rand.borrow_mut().chance(0.002) {
                let radius = 2;
                for x in -radius..=radius {
                    for y in -radius..=radius {
                        match tiles.get(x + tile.x.get() as i32, y + tile.y.get() as i32) {
                            Some(other)
                                if (same(other.floor(), Blocks::rhyolite()) || same(other.floor(), Blocks::rough_rhyolite()))
                                    && !other.block().block().solid.get() => {}
                            _ => continue 'outer,
                        }
                    }
                }

                vent_count += 1;
                for pos in SteamVent::OFFSETS.iter() {
                    let other = tiles.get(pos.x + tile.x.get() as i32 + 1, pos.y + tile.y.get() as i32 + 1).unwrap();
                    other.set_floor(Blocks::rhyolite_vent());
                }
            }
        }

        let mut iterations = 0;
        let max_iterations = 5;

        // try to add additional vents, but only several times to prevent infinite loops in bad maps
        while vent_count < min_vents && {
            let it = iterations;
            iterations += 1;
            it < max_iterations
        } {
            'outer2: for tile in tiles.iter() {
                if b.rand.borrow_mut().chance(0.00018 * (1 + iterations) as f64)
                    && !Mathf::within(tile.x.get() as f32, tile.y.get() as f32, spawn_x as f32, spawn_y as f32, 5.0)
                {
                    // skip crystals, but only when directly on them
                    if same(tile.floor(), Blocks::crystalline_stone()) || same(tile.floor(), Blocks::crystal_floor()) {
                        continue;
                    }

                    let radius = 1;
                    for x in -radius..=radius {
                        for y in -radius..=radius {
                            let other = tiles.get(x + tile.x.get() as i32, y + tile.y.get() as i32);
                            // skip solids / other vents / arkycite / slag
                            match other {
                                Some(o)
                                    if !o.block().block().solid.get()
                                        && o.floor().attributes.borrow_mut().get(Attribute::steam()) == 0.0
                                        && !same(o.floor(), Blocks::slag())
                                        && !same(o.floor(), Blocks::arkycite_floor()) => {}
                                _ => continue 'outer2,
                            }
                        }
                    }

                    let mut floor: &'static dyn BlockT = Blocks::rhyolite();
                    let mut second_floor: &'static dyn BlockT = Blocks::rhyolite_crater();
                    let mut vent: &'static dyn BlockT = Blocks::rhyolite_vent();

                    let mut x_dir = 1;
                    // set target material depending on what's encountered
                    let tf = tile.floor();
                    if same(tf, Blocks::beryllic_stone()) || same(tf, Blocks::arkyic_stone()) {
                        floor = Blocks::arkyic_stone();
                        second_floor = Blocks::arkyic_stone();
                        vent = Blocks::arkyic_vent();
                    } else if same(tf, Blocks::yellow_stone()) || same(tf, Blocks::yellow_stone_plates()) || same(tf, Blocks::regolith()) {
                        floor = Blocks::yellow_stone();
                        second_floor = Blocks::yellow_stone_plates();
                        vent = Blocks::yellow_stone_vent();
                    } else if same(tf, Blocks::red_stone()) || same(tf, Blocks::dense_red_stone()) {
                        floor = Blocks::dense_red_stone();
                        second_floor = Blocks::red_stone();
                        vent = Blocks::red_stone_vent();
                        x_dir = -1;
                    } else if same(tf, Blocks::carbon_stone()) {
                        floor = Blocks::carbon_stone();
                        second_floor = Blocks::carbon_stone();
                        vent = Blocks::carbon_vent();
                    }

                    vent_count += 1;
                    for pos in SteamVent::OFFSETS.iter() {
                        let other = tiles.get(pos.x + tile.x.get() as i32 + 1, pos.y + tile.y.get() as i32 + 1).unwrap();
                        other.set_floor(vent);
                    }

                    // "circle" for blending
                    // TODO should it replace akrycite? slag?
                    let crad = b.rand.borrow_mut().random_int_range(6, 14);
                    let crad2 = crad * crad;
                    for cx in -crad..=crad {
                        for cy in -crad..=crad {
                            let rx = cx + tile.x.get() as i32;
                            let ry = cy + tile.y.get() as i32;
                            // skew circle Y
                            let rcy = cy as f32 + cx as f32 * 0.9;
                            if (cx * cx) as f32 + rcy * rcy
                                <= crad2 as f32 - self.noise6(rx as f32, ry as f32 + (rx as f32 * 2.0 * x_dir as f32), 2.0, 0.7f32 as f64, 8.0, crad2 as f64 * 1.1f32 as f64)
                            {
                                if let Some(dest) = tiles.get(rx, ry) {
                                    if dest.floor().attributes.borrow_mut().get(Attribute::steam()) == 0.0
                                        && !same(dest.floor(), Blocks::rough_rhyolite())
                                        && !same(dest.floor(), Blocks::arkycite_floor())
                                        && !same(dest.floor(), Blocks::slag())
                                    {
                                        dest.set_floor(if b.rand.borrow_mut().chance(0.08) { second_floor } else { floor });

                                        if dest.block().block().is_static() {
                                            dest.set_block(Floor::of_block(floor).wall.get().unwrap());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        for tile in tiles.iter() {
            if tile.overlay().needs_surface.get() && !tile.floor().has_surface() {
                tile.set_overlay(Blocks::air());
            }
        }

        self.decoration(0.017);

        // it is very hot
        state.rules.env = sector.planet.default_env.get();
        state.rules.place_range_check = true;

        // TODO remove slag and arkycite around core.
        Schematics::place_launch_loadout(spawn_x, spawn_y);

        // all sectors are wave sectors
        state.rules.waves = false;
        state.rules.hide_spawns = false;
    }
}

impl WorldGenerator for ErekirPlanetGenerator {
    fn generate(&self, tiles: &Rc<Tiles>, _params: &WorldParams) {
        self.basic_generate(tiles);
    }
}

impl PlanetGeneratorT for ErekirPlanetGenerator {
    fn class_name(&self) -> &'static str {
        "ErekirPlanetGenerator"
    }

    fn pg(&self) -> &PlanetGenerator {
        &self.pg
    }

    fn get_height(&self, position: &Vec3) -> f32 {
        Mathf::pow(self.raw_height(position), self.height_pow.get()) * self.height_mult.get()
    }

    fn get_color(&self, position: &Vec3, out: &mut Color) {
        let mut block = self.get_block(position);

        // more obvious color
        if same(block, Blocks::crystalline_stone()) {
            block = Blocks::crystal_floor();
        }

        out.set_color(&block.block().map_color.get()).set_a(1.0 - block.block().albedo.get());
    }

    fn get_size_scl(&self) -> f32 {
        2000.0 * 1.07 * 6.0 / 5.0
    }

    fn gen_tile(&self, position: &Vec3, tile: &mut TileGen) {
        tile.floor = self.get_block(position);

        if same(tile.floor, Blocks::rhyolite()) && self.pg.basic.rand.borrow_mut().chance(0.01) {
            tile.floor = Blocks::rhyolite_crater();
        }

        tile.block = Floor::of_block(tile.floor).wall.get().unwrap();

        let seed = self.pg.seed.get();
        if Ridged::noise3d_octaves(seed + 1, position.x as f64, position.y as f64, position.z as f64, 2, AIR_SCL) > AIR_THRESH {
            tile.block = Blocks::air();
        }

        // TODO only certain places should have carbon stone...
        if Ridged::noise3d_octaves(seed + 2, position.x as f64, (position.y + 4.0) as f64, position.z as f64, 3, 6.0) > 0.6 {
            tile.floor = Blocks::carbon_stone();
        }
    }
}
