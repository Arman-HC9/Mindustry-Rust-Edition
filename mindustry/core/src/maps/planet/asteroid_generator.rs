// port of: Mindustry-160.8/core/src/mindustry/maps/planet/AsteroidGenerator.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::vec3::Vec3;
use arc_core::math::mathf::Mathf;
use arc_core::math::rand::Rand;
use arc_core::util::noise::ridged::Ridged;
use arc_core::util::noise::simplex::Simplex;

use crate::content::blocks::Blocks;
use crate::content::loadouts::Loadouts;
use crate::ctype::content::same;
use crate::game::schematics::Schematics;
use crate::game::waves::Waves;
use crate::graphics::g3d::planet_params::PlanetParams;
use crate::maps::generators::basic_generator::{BasicGenerator, BasicGeneratorT};
use crate::maps::generators::blank_planet_generator::BlankPlanetGenerator;
use crate::maps::generators::planet_generator::{noise6_base, PlanetGenerator, PlanetGeneratorT};
use crate::maps::generators::world_generator::WorldGenerator;
use crate::type_::sector::Sector;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::floor::Floor;
use crate::world::tiles::Tiles;
use crate::world::world_params::WorldParams;

pub struct AsteroidGenerator {
    pub blank: BlankPlanetGenerator,
    pub min: Cell<i32>,
    pub max: Cell<i32>,
    pub octaves: Cell<i32>,
    pub foct: Cell<i32>,
    pub rad_min: Cell<f32>,
    pub rad_max: Cell<f32>,
    pub persistence: Cell<f32>,
    pub scale: Cell<f32>,
    pub mag: Cell<f32>,
    pub thresh: Cell<f32>,
    pub fmag: Cell<f32>,
    pub fscl: Cell<f32>,
    pub fper: Cell<f32>,
    pub stone_chance: Cell<f32>,
    pub ice_chance: Cell<f32>,
    pub carbon_chance: Cell<f32>,
    pub beryl_chance: Cell<f32>,
    pub ferric_chance: Cell<f32>,

    pub thorium_scl: Cell<f32>,
    pub copper_scale: Cell<f32>,
    pub lead_scale: Cell<f32>,
    pub graphite_scale: Cell<f32>,
    pub beryllium_scale: Cell<f32>,

    /// `rand` of this class (it shadows the one of `BasicGenerator`).
    rand: RefCell<Option<Rand>>,
    /// `seed` of this class (it shadows the one of `PlanetGenerator`).
    seed: Cell<i32>,
}

impl AsteroidGenerator {
    pub fn new() -> &'static AsteroidGenerator {
        let g = AsteroidGenerator {
            blank: BlankPlanetGenerator::new(),
            min: Cell::new(20),
            max: Cell::new(30),
            octaves: Cell::new(2),
            foct: Cell::new(3),
            rad_min: Cell::new(12.0),
            rad_max: Cell::new(60.0),
            persistence: Cell::new(0.4),
            scale: Cell::new(30.0),
            mag: Cell::new(0.46),
            thresh: Cell::new(1.0),
            fmag: Cell::new(0.5),
            fscl: Cell::new(50.0),
            fper: Cell::new(0.6),
            stone_chance: Cell::new(0.0),
            ice_chance: Cell::new(0.0),
            carbon_chance: Cell::new(0.0),
            beryl_chance: Cell::new(0.0),
            ferric_chance: Cell::new(1.0),
            thorium_scl: Cell::new(1.0),
            copper_scale: Cell::new(1.0),
            lead_scale: Cell::new(1.0),
            graphite_scale: Cell::new(1.0),
            beryllium_scale: Cell::new(1.0),
            rand: RefCell::new(None),
            seed: Cell::new(0),
        };
        *g.blank.pg.basic.default_loadout.borrow_mut() = Some(Loadouts::basic_nucleus());
        Box::leak(Box::new(g))
    }

    fn rand(&self) -> std::cell::RefMut<'_, Rand> {
        std::cell::RefMut::map(self.rand.borrow_mut(), |r| r.as_mut().expect("NullPointerException: rand"))
    }

    fn asteroid(&self, ax: i32, ay: i32, radius: i32) {
        let floor: &'static dyn BlockT = if self.rand().chance(self.ice_chance.get() as f64) {
            Blocks::ice()
        } else if self.rand().chance(self.carbon_chance.get() as f64) {
            Blocks::carbon_stone()
        } else if self.rand().chance(self.beryl_chance.get() as f64) {
            Blocks::beryllic_stone()
        } else if self.rand().chance(self.ferric_chance.get() as f64) {
            Blocks::ferric_stone()
        } else {
            Blocks::stone()
        };

        let tiles = self.tiles();
        for x in (ax - radius)..=(ax + radius) {
            for y in (ay - radius)..=(ay + radius) {
                if tiles.in_(x, y)
                    && Mathf::dst(x as f32, y as f32, ax as f32, ay as f32) / radius as f32
                        + Simplex::noise2d(
                            self.seed.get(),
                            self.octaves.get() as f64,
                            self.persistence.get() as f64,
                            (1.0 / self.scale.get()) as f64,
                            x as f64,
                            y as f64,
                        ) * self.mag.get()
                        < self.thresh.get()
                {
                    tiles.getn(x, y).set_floor(floor);
                }
            }
        }
    }
}

impl BasicGeneratorT for AsteroidGenerator {
    fn basic(&self) -> &BasicGenerator {
        &self.blank.pg.basic
    }

    fn noise6(&self, x: f32, y: f32, octaves: f64, falloff: f64, scl: f64, mag: f64) -> f32 {
        noise6_base(self, x, y, octaves, falloff, scl, mag)
    }

    fn generate0(&self) {
        let b = self.basic();
        let state = Vars::state();
        self.seed.set(state.rules.sector.as_ref().unwrap().planet.id.get() as i32);
        let sx = self.width() / 2;
        let sy = self.height() / 2;
        *self.rand.borrow_mut() = Some(Rand::with_seed(self.seed.get() as i64));

        let background: &'static dyn BlockT = Blocks::empty();
        let tiles = self.tiles();

        tiles.each_tile(|t| t.set_floor(background));

        // spawn asteroids
        let r = self.rand().random_int_range(30, 50);
        self.asteroid(sx, sy, r);

        let amount = self.rand().random_int_range(self.min.get(), self.max.get());
        for _ in 0..amount {
            let radius = self.rand().random_range(self.rad_min.get(), self.rad_max.get());
            let ax = self.rand().random_range(radius, self.width() as f32 - radius);
            let ay = self.rand().random_range(radius, self.height() as f32 - radius);

            self.asteroid(ax as i32, ay as i32, radius as i32);
        }

        // tiny asteroids
        let smalls = self.rand().random_int_range(self.min.get(), self.max.get()) * 3;
        for _ in 0..smalls {
            let radius = self.rand().random_int_range(1, 8) as f32;
            let ax = self.rand().random_range(radius, self.width() as f32 - radius);
            let ay = self.rand().random_range(radius, self.height() as f32 - radius);

            self.asteroid(ax as i32, ay as i32, radius as i32);
        }

        let seed = self.seed.get();

        // random noise stone
        self.pass(&mut |x, y| {
            if !same(b.floor.get().unwrap(), background)
                && Ridged::noise2d_full(seed, x as f64, y as f64, self.foct.get(), self.fper.get() as f64, (1.0 / self.fscl.get()) as f64)
                    - Ridged::noise2d_full(seed, x as f64, y as f64, 1, 1.0, 5.0) / 2.7
                    > self.fmag.get()
            {
                b.floor.set(Some(Blocks::stone()));
            }
        });

        // walls at insides
        self.pass(&mut |x, y| {
            if same(b.floor.get().unwrap(), background)
                || Ridged::noise2d_full(seed + 1, x as f64, y as f64, 4, 0.7, (1.0f32 / 60.0) as f64) > 0.45
                || Mathf::within(
                    x as f32,
                    y as f32,
                    sx as f32,
                    sy as f32,
                    20.0 + Ridged::noise2d_full(seed, x as f64, y as f64, 3, 0.5, (1.0f32 / 30.0) as f64) * 6.0,
                )
            {
                return;
            }

            let radius = 6;
            for dx in (x - radius)..=(x + radius) {
                for dy in (y - radius)..=(y + radius) {
                    if Mathf::within(dx as f32, dy as f32, x as f32, y as f32, radius as f32 + 0.0001)
                        && tiles.in_(dx, dy)
                        && same(tiles.getn(dx, dy).floor(), background)
                    {
                        return;
                    }
                }
            }

            b.block.set(Floor::of_block(b.floor.get().unwrap()).wall.get());
        });

        // random craters
        self.pass(&mut |_x, _y| {
            if same(b.floor.get().unwrap(), Blocks::ferric_stone()) && self.rand().chance(0.02) {
                b.floor.set(Some(Blocks::ferric_craters()));
            }
            if same(b.floor.get().unwrap(), Blocks::stone()) && self.rand().chance(0.02) {
                b.floor.set(Some(Blocks::craters()));
            }
        });

        self.decoration(0.017);

        // lead generates around stone walls
        self.ore_around(Blocks::ore_lead(), Blocks::stone_wall(), 3, 70.0, 0.6 * self.lead_scale.get());

        // copper only generates on ferric stone
        self.ore(Blocks::ore_copper(), Blocks::ferric_stone(), 5.0, 0.8 * self.copper_scale.get());

        // thorium only generates on beryllic stone and graphitic stone
        self.ore(Blocks::ore_thorium(), Blocks::beryllic_stone(), 4.0, 0.9 * self.thorium_scl.get());
        self.ore(Blocks::ore_thorium(), Blocks::carbon_stone(), 4.0, 0.9 * self.thorium_scl.get());

        self.wall_ore(Blocks::carbon_wall(), Blocks::graphitic_wall(), 35.0, 0.57 * self.graphite_scale.get());

        self.wall_ore(Blocks::beryllic_stone_wall(), Blocks::wall_ore_beryllium(), 50.0, 0.62 * self.beryllium_scale.get());

        // titanium
        self.pass(&mut |x, y| {
            if !same(b.floor.get().unwrap(), Blocks::stone()) {
                return;
            }
            let i = 4;

            if (0.5f32 - self.noise5(x as f32, (y + i * 999) as f32 - x as f32 * 1.5, 2.0, 0.65, (60 + i * 2) as f64)).abs() > 0.26 * 1.0 {
                b.ore.set(Some(Blocks::ore_titanium()));
            }
        });

        let spawn_side = self.rand().random_int(3);
        let size_offset = self.width() / 2 - 1;
        let d = arc_core::math::geom::geometry::Geometry::d8edge(spawn_side);
        tiles
            .getn(size_offset * d.x + self.width() / 2, size_offset * d.y + self.height() / 2)
            .set_overlay(Blocks::spawn());

        Schematics::place_launch_loadout(sx, sy);

        let planet = self.blank.pg.sector.borrow().as_ref().expect("NullPointerException: sector").planet;
        state.rules.planet_background =
            Some(PlanetParams { planet, zoom: 1.0, cam_pos: Vec3::new(1.2388899, 1.6047299, 2.4758825), ..PlanetParams::new() });

        state.rules.drag_multiplier = 0.7; // yes, space actually has 0 drag but true 0% drag is very annoying
        state.rules.border_darkness = false;
        state.rules.waves = true;

        // TODO maybe make this off by default everywhere
        state.rules.hide_spawns = false;
        // TODO better wavegen, do it by hand even
        state.rules.spawns = Waves::generate_naval(0.5, &mut self.rand(), false, true, false);
    }
}

impl WorldGenerator for AsteroidGenerator {
    fn generate(&self, tiles: &Rc<Tiles>, _params: &WorldParams) {
        self.basic_generate(tiles);
    }
}

impl PlanetGeneratorT for AsteroidGenerator {
    fn class_name(&self) -> &'static str {
        "AsteroidGenerator"
    }

    fn pg(&self) -> &PlanetGenerator {
        &self.blank.pg
    }

    fn add_weather(&self, _sector: &Sector, _rules: &mut crate::game::rules::Rules) {}

    fn generate_sector_tiles(&self, tiles: &Rc<Tiles>, sec: &Rc<Sector>, params: &WorldParams) {
        crate::maps::generators::blank_planet_generator::generate_sector_tiles_blank(self, tiles, sec, params);
    }

    fn get_sector_size(&self, _sector: &Sector) -> i32 {
        500
    }
}

#[allow(dead_code)]
fn _unused() {
    let _ = Geometry::d4;
}
