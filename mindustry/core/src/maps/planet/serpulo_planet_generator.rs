// port of: Mindustry-160.8/core/src/mindustry/maps/planet/SerpuloPlanetGenerator.java

// PORT-INCOMPLETE: onSectorCaptured/onSectorLost/beforeSaveWrite (`reloadMeshAsync` only
// rebuilds the client mesh).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::math::angles::Angles;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::point2::Point2;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_core::math::interp::Interp;
use arc_core::math::mathf::Mathf;
use arc_core::math::rand::Rand;
use arc_core::struct_::float_seq::FloatSeq;
use arc_core::struct_::int_seq::IntSeq;
use arc_core::struct_::seq::Seq;
use arc_core::util::noise::ridged::Ridged;
use arc_core::util::noise::simplex::Simplex;
use arc_core::util::structs::Structs;

use crate::ai::astar::manhattan;
use crate::ai::base_registry::BasePart;
use crate::content::blocks::Blocks;
use crate::content::liquids::Liquids;
use crate::content::planets::Planets;
use crate::ctype::content::same;
use crate::game::schematics::Schematics;
use crate::game::team::Team;
use crate::game::waves::Waves;
use crate::maps::generators::base_generator::{BaseGenerator, RandCell};
use crate::maps::generators::basic_generator::{BasicGenerator, BasicGeneratorT};
use crate::maps::generators::planet_generator::{PlanetGenerator, PlanetGeneratorT};
use crate::maps::generators::world_generator::WorldGenerator;
use crate::type_::sector::Sector;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::floor::Floor;
use crate::world::tile::Tile;
use crate::world::tile_gen::TileGen;
use crate::world::tiles::Tiles;
use crate::world::world_params::WorldParams;

/// alternate, less direct generation
pub const INDIRECT_PATHS: bool = false;
/// random water patches
pub const GEN_LAKES: bool = false;

const METAL_DST_SCL: f64 = 0.25;

type BlockRow = [&'static dyn BlockT; 13];

pub struct SerpuloPlanetGenerator {
    pub pg: PlanetGenerator,
    basegen: BaseGenerator,
    height_y_offset: f32,
    scl: f32,
    water_offset: f32,
    height_scl: f32,
    arr: Vec<BlockRow>,
    dec: Vec<(&'static dyn BlockT, &'static dyn BlockT)>,
    tars: Vec<(&'static dyn BlockT, &'static dyn BlockT)>,
    water: f32,
    /// megabase position
    base_pos: Vec3,
    _unused: Cell<()>,
}

/// `ObjectMap.get(key, default)` on a small identity map.
fn lookup(map: &[(&'static dyn BlockT, &'static dyn BlockT)], key: &'static dyn BlockT, default: &'static dyn BlockT) -> &'static dyn BlockT {
    for (k, v) in map {
        if same(*k, key) {
            return *v;
        }
    }
    default
}

impl SerpuloPlanetGenerator {
    pub fn new() -> &'static SerpuloPlanetGenerator {
        let b = |_: ()| ();
        let _ = b;
        let arr: Vec<BlockRow> = vec![
            [Blocks::water(), Blocks::darksand_water(), Blocks::darksand(), Blocks::darksand(), Blocks::darksand(), Blocks::darksand(), Blocks::sand(), Blocks::sand(), Blocks::sand(), Blocks::sand(), Blocks::darksand_tainted_water(), Blocks::stone(), Blocks::stone()],
            [Blocks::water(), Blocks::darksand_water(), Blocks::darksand(), Blocks::darksand(), Blocks::sand(), Blocks::sand(), Blocks::sand(), Blocks::sand(), Blocks::sand(), Blocks::darksand_tainted_water(), Blocks::stone(), Blocks::stone(), Blocks::stone()],
            [Blocks::water(), Blocks::darksand_water(), Blocks::darksand(), Blocks::sand(), Blocks::salt(), Blocks::sand(), Blocks::sand(), Blocks::sand(), Blocks::sand(), Blocks::darksand_tainted_water(), Blocks::stone(), Blocks::stone(), Blocks::stone()],
            [Blocks::water(), Blocks::sand_water(), Blocks::sand(), Blocks::salt(), Blocks::salt(), Blocks::salt(), Blocks::sand(), Blocks::stone(), Blocks::stone(), Blocks::stone(), Blocks::snow(), Blocks::ice_snow(), Blocks::ice()],
            [Blocks::deepwater(), Blocks::water(), Blocks::sand_water(), Blocks::sand(), Blocks::salt(), Blocks::sand(), Blocks::sand(), Blocks::basalt(), Blocks::snow(), Blocks::snow(), Blocks::snow(), Blocks::snow(), Blocks::ice()],
            [Blocks::deepwater(), Blocks::water(), Blocks::sand_water(), Blocks::sand(), Blocks::sand(), Blocks::sand(), Blocks::moss(), Blocks::ice_snow(), Blocks::snow(), Blocks::snow(), Blocks::ice(), Blocks::snow(), Blocks::ice()],
            [Blocks::deepwater(), Blocks::sand_water(), Blocks::sand(), Blocks::sand(), Blocks::moss(), Blocks::moss(), Blocks::snow(), Blocks::basalt(), Blocks::basalt(), Blocks::basalt(), Blocks::ice(), Blocks::snow(), Blocks::ice()],
            [Blocks::deep_tainted_water(), Blocks::darksand_tainted_water(), Blocks::darksand(), Blocks::darksand(), Blocks::basalt(), Blocks::moss(), Blocks::basalt(), Blocks::hotrock(), Blocks::basalt(), Blocks::ice(), Blocks::snow(), Blocks::ice(), Blocks::ice()],
            [Blocks::darksand_water(), Blocks::darksand(), Blocks::darksand(), Blocks::darksand(), Blocks::moss(), Blocks::spore_moss(), Blocks::snow(), Blocks::basalt(), Blocks::basalt(), Blocks::ice(), Blocks::snow(), Blocks::ice(), Blocks::ice()],
            [Blocks::darksand_water(), Blocks::darksand(), Blocks::darksand(), Blocks::spore_moss(), Blocks::ice(), Blocks::ice(), Blocks::snow(), Blocks::snow(), Blocks::snow(), Blocks::snow(), Blocks::ice(), Blocks::ice(), Blocks::ice()],
            [Blocks::deep_tainted_water(), Blocks::darksand_tainted_water(), Blocks::darksand(), Blocks::spore_moss(), Blocks::spore_moss(), Blocks::ice(), Blocks::ice(), Blocks::snow(), Blocks::snow(), Blocks::ice(), Blocks::ice(), Blocks::ice(), Blocks::ice()],
            [Blocks::tainted_water(), Blocks::darksand_tainted_water(), Blocks::darksand(), Blocks::spore_moss(), Blocks::moss(), Blocks::spore_moss(), Blocks::ice_snow(), Blocks::snow(), Blocks::ice(), Blocks::ice(), Blocks::ice(), Blocks::ice(), Blocks::ice()],
            [Blocks::darksand_water(), Blocks::darksand(), Blocks::snow(), Blocks::ice(), Blocks::ice_snow(), Blocks::snow(), Blocks::snow(), Blocks::snow(), Blocks::ice(), Blocks::ice(), Blocks::ice(), Blocks::ice(), Blocks::ice()],
        ];
        let water = 2.0 / arr[0].len() as f32;
        let g = SerpuloPlanetGenerator {
            pg: PlanetGenerator::new(),
            basegen: BaseGenerator::new(),
            height_y_offset: 42.7,
            scl: 5.0,
            water_offset: 0.04,
            height_scl: 1.01,
            arr,
            dec: vec![
                (Blocks::spore_moss(), Blocks::spore_cluster()),
                (Blocks::moss(), Blocks::spore_cluster()),
                (Blocks::tainted_water(), Blocks::water()),
                (Blocks::darksand_tainted_water(), Blocks::darksand_water()),
            ],
            tars: vec![(Blocks::spore_moss(), Blocks::shale()), (Blocks::moss(), Blocks::shale())],
            water,
            base_pos: Vec3::new(0.9341721f64 as f32, 0.0, 0.3568221f64 as f32),
            _unused: Cell::new(()),
        };
        Box::leak(Box::new(g))
    }

    fn raw_height(&self, position: &Vec3) -> f32 {
        (Mathf::pow(
            Simplex::noise3d(
                self.pg.seed.get(),
                7.0,
                0.5f32 as f64,
                (1.0f32 / 3.0) as f64,
                (position.x * self.scl) as f64,
                (position.y * self.scl + self.height_y_offset) as f64,
                (position.z * self.scl) as f64,
            ) * self.height_scl,
            2.3,
        ) + self.water_offset)
            / (1.0 + self.water_offset)
    }

    pub fn allow_numbered_launch(&self, s: &Sector) -> bool {
        let state = Vars::state();
        s.has_base()
            && !s.is_attacked()
            && (s.info.borrow().best_core_type.is_some_and(|b| b.block().size.get() >= 4)
                || s.is_being_played() && state.rules.default_team.cores().iter().any(|b| b.block().block().size.get() >= 4))
    }

    fn get_block(&self, position: &Vec3, visual_only: bool) -> &'static dyn BlockT {
        let seed = self.pg.seed.get();
        let mut height = self.raw_height(position);
        let px = position.x * self.scl;
        let py = position.y * self.scl;
        let pz = position.z * self.scl;

        let rad = self.scl;
        let mut temp = Mathf::clamp((py * 2.0).abs() / rad, 0.0, 1.0);
        let tnoise = Simplex::noise3d(seed, 7.0, 0.56, (1.0f32 / 3.0) as f64, px as f64, (py + 999.0 - 0.1) as f64, pz as f64);
        temp = Mathf::lerp(temp, tnoise, 0.5);
        height *= 1.2;
        height = Mathf::clamp(height, 0.0, 1.0);

        let tar = Simplex::noise3d(seed, 4.0, 0.55f32 as f64, (1.0f32 / 2.0) as f64, px as f64, (py + 999.0) as f64, pz as f64) * 0.3
            + position.dst_xyz(0.0, 0.0, 1.0) * 0.2;

        let res = self.arr[Mathf::clamp_int((temp * self.arr.len() as f32) as i32, 0, self.arr[0].len() as i32 - 1) as usize]
            [Mathf::clamp_int((height * self.arr[0].len() as f32) as i32, 0, self.arr[0].len() as i32 - 1) as usize];
        if tar > 0.5 {
            lookup(&self.tars, res, res)
        } else {
            if visual_only && position.within(&self.base_pos, 0.65) {
                let mut dst = 999.0f32;

                let planet = Planets::serpulo();
                for sector in planet.sectors.borrow().iter() {
                    if sector.has_enemy_base() {
                        dst = dst.min(position.dst(&sector.tile.v));
                    }
                }

                let freq = 0.05f32;
                let freq2 = 0.07f32;

                if dst * 0.85
                    + Simplex::noise3d(seed, 3.0, 0.4, 5.5f32 as f64, position.x as f64, (position.y + 200.0) as f64, position.z as f64) * 0.015
                    + (if (self.base_pos.dst(position) + 0.00) % freq < freq / 2.0 { 1.0 } else { 0.0 }) * 0.07
                    < 0.15
                {
                    return if (self.base_pos.dst(position) + 0.01) % freq2 < freq2 * 0.65 { Blocks::metal_floor() } else { Blocks::dark_panel6() };
                }
            }
            res
        }
    }
}

struct Room {
    x: i32,
    y: i32,
    radius: i32,
    id: usize,
    connected: RefCell<Vec<usize>>,
}

impl Room {
    fn new(id: usize, x: i32, y: i32, radius: i32) -> Rc<Room> {
        let r = Rc::new(Room { x, y, radius, id, connected: RefCell::new(Vec::new()) });
        r.connected.borrow_mut().push(id);
        r
    }

    fn join(&self, g: &SerpuloPlanetGenerator, x1: i32, y1: i32, x2: i32, y2: i32) {
        let b = &g.pg.basic;
        let nscl = b.rand.borrow_mut().random_range(100.0, 140.0) * 6.0;
        let stroke = b.rand.borrow_mut().random_int_range(3, 9);
        let path = g.pathfind(
            x1,
            y1,
            x2,
            y2,
            &|tile: &Tile| (if tile.solid() { 50.0f32 } else { 0.0 }) + g.noise5(tile.x.get() as f32, tile.y.get() as f32, 2.0, 0.4f32 as f64, (1.0f32 / nscl) as f64) * 500.0,
            manhattan,
        );
        let mut seq = Seq::new();
        for t in path {
            seq.add(t);
        }
        g.brush(&seq, stroke);
    }

    fn connect(self: &Rc<Room>, g: &SerpuloPlanetGenerator, to: &Rc<Room>) {
        {
            let mut c = self.connected.borrow_mut();
            if c.contains(&to.id) {
                return;
            }
            c.push(to.id);
        }
        if to.id == self.id {
            return;
        }

        let b = &g.pg.basic;
        let (width, height) = (g.width(), g.height());
        let mut midpoint = Vec2::default();
        midpoint.set_xy(to.x as f32, to.y as f32).add_xy(self.x as f32, self.y as f32).scl(0.5);
        b.rand.borrow_mut().next_float();

        if INDIRECT_PATHS {
            let mut v2 = Vec2::default();
            let sign = if b.rand.borrow_mut().chance(0.5) { 1.0 } else { -1.0 };
            v2.set_xy(1.0, 0.0).set_angle(Angles::angle(to.x as f32, to.y as f32, self.x as f32, self.y as f32) + 90.0 * sign).scl(midpoint.dst_xy(self.x as f32, self.y as f32) * 2.0);
            midpoint.add(&v2);
        } else {
            // add randomized offset to avoid straight lines
            let mut v2 = Vec2::default();
            v2.set_to_random_direction_with(&mut b.rand.borrow_mut()).scl(midpoint.dst_xy(self.x as f32, self.y as f32));
            midpoint.add(&v2);
        }

        midpoint.sub_xy(width as f32 / 2.0, height as f32 / 2.0).limit(width as f32 / 2.0 / arc_core::math::mathf::sqrt3).add_xy(width as f32 / 2.0, height as f32 / 2.0);

        let mx = midpoint.x as i32;
        let my = midpoint.y as i32;

        self.join(g, self.x, self.y, mx, my);
        self.join(g, mx, my, to.x, to.y);
    }

    fn join_liquid(&self, g: &SerpuloPlanetGenerator, x1: i32, y1: i32, x2: i32, y2: i32) {
        let b = &g.pg.basic;
        let (width, height) = (g.width(), g.height());
        let tiles = g.tiles();
        let nscl = b.rand.borrow_mut().random_range(100.0, 140.0) * 6.0;
        let rad = b.rand.borrow_mut().random_int_range(7, 11);
        let avoid = 2 + rad;
        let path = g.pathfind(
            x1,
            y1,
            x2,
            y2,
            &|tile: &Tile| {
                (if tile.solid() || !tile.floor().is_liquid.get() { 70.0f32 } else { 0.0 })
                    + g.noise5(tile.x.get() as f32, tile.y.get() as f32, 2.0, 0.4f32 as f64, (1.0f32 / nscl) as f64) * 500.0
            },
            manhattan,
        );
        for t in path.iter() {
            // don't place liquid paths near the core
            if Mathf::dst2(t.x.get() as f32, t.y.get() as f32, x2 as f32, y2 as f32) <= (avoid * avoid) as f32 {
                continue;
            }

            for x in -rad..=rad {
                for y in -rad..=rad {
                    let wx = t.x.get() as i32 + x;
                    let wy = t.y.get() as i32 + y;
                    if Structs::in_bounds(wx, wy, width, height) && Mathf::within_origin(x as f32, y as f32, rad as f32) {
                        let other = tiles.getn(wx, wy);
                        other.set_block(Blocks::air());
                        if Mathf::within_origin(x as f32, y as f32, (rad - 1) as f32) && !other.floor().is_liquid.get() {
                            let floor = other.floor();
                            // TODO does not respect tainted floors
                            other.set_floor(if same(floor, Blocks::sand()) || same(floor, Blocks::salt()) {
                                Blocks::sand_water()
                            } else {
                                Blocks::darksand_tainted_water()
                            });
                        }
                    }
                }
            }
        }
    }

    fn connect_liquid(&self, g: &SerpuloPlanetGenerator, to: &Rc<Room>) {
        if to.id == self.id {
            return;
        }

        let b = &g.pg.basic;
        let (width, height) = (g.width(), g.height());
        let mut midpoint = Vec2::default();
        midpoint.set_xy(to.x as f32, to.y as f32).add_xy(self.x as f32, self.y as f32).scl(0.5);
        b.rand.borrow_mut().next_float();

        // add randomized offset to avoid straight lines
        let mut v2 = Vec2::default();
        v2.set_to_random_direction_with(&mut b.rand.borrow_mut()).scl(midpoint.dst_xy(self.x as f32, self.y as f32));
        midpoint.add(&v2);
        midpoint.sub_xy(width as f32 / 2.0, height as f32 / 2.0).limit(width as f32 / 2.0 / arc_core::math::mathf::sqrt3).add_xy(width as f32 / 2.0, height as f32 / 2.0);

        let mx = midpoint.x as i32;
        let my = midpoint.y as i32;

        self.join_liquid(g, self.x, self.y, mx, my);
        self.join_liquid(g, mx, my, to.x, to.y);
    }
}

impl BasicGeneratorT for SerpuloPlanetGenerator {
    fn basic(&self) -> &BasicGenerator {
        &self.pg.basic
    }

    fn noise6(&self, x: f32, y: f32, octaves: f64, falloff: f64, scl: f64, mag: f64) -> f32 {
        let sector = self.pg.sector.borrow();
        let mut v = sector.as_ref().expect("NullPointerException: sector").rect.project(x, y);
        v.scl(5.0);
        Simplex::noise3d(self.pg.seed.get(), octaves, falloff, 1.0 / scl, v.x as f64, v.y as f64, v.z as f64) * mag as f32
    }

    fn generate0(&self) {
        let b = self.basic();
        let tiles = self.tiles();
        let (width, height) = (self.width(), self.height());
        let state = Vars::state();
        let seed = self.pg.seed.get();
        let sector = self.pg.sector.borrow().clone().expect("NullPointerException: sector");
        let mut next_room = 0usize;
        let mut new_room = |x: i32, y: i32, r: i32| {
            let room = Room::new(next_room, x, y, r);
            next_room += 1;
            room
        };

        self.cells(4);
        self.distort(10.0, 12.0);

        let constraint = 1.3f32;
        let radius = width as f32 / 2.0 / arc_core::math::mathf::sqrt3;
        let rooms = b.rand.borrow_mut().random_int_range(2, 5);
        let mut roomseq: Vec<Rc<Room>> = Vec::new();

        for _ in 0..rooms {
            let mut v1 = Vec2::default();
            let angle = b.rand.borrow_mut().random(360.0);
            let amount = b.rand.borrow_mut().random(radius / constraint);
            v1.trns(angle, amount);
            let rx = width as f32 / 2.0 + v1.x;
            let ry = height as f32 / 2.0 + v1.y;
            let maxrad = radius - v1.len();
            let rrad = b.rand.borrow_mut().random_range(9.0, maxrad / 2.0).min(30.0);
            roomseq.push(new_room(rx as i32, ry as i32, rrad as i32));
        }

        // check positions on the map to place the player spawn. this needs to be in the corner of the map
        let mut spawn: Option<Rc<Room>> = None;
        let mut enemies: Vec<Rc<Room>> = Vec::new();
        let enemy_spawns = b.rand.borrow_mut().random_int_range(1, ((sector.threat.get() * 4.0) as i32).max(1));
        let offset = b.rand.borrow_mut().next_int_n(360);
        let length = width as f32 / 2.55 - b.rand.borrow_mut().random_int_range(13, 23) as f32;
        let angle_step = 5;
        let water_check_rad = 5;
        let mut i = 0;
        while i < 360 {
            let angle = offset + i;
            let cx = ((width / 2) as f32 + Angles::trnsx(angle as f32, length)) as i32;
            let cy = ((height / 2) as f32 + Angles::trnsy(angle as f32, length)) as i32;

            let mut water_tiles = 0;

            // check for water presence
            for rx in -water_check_rad..=water_check_rad {
                for ry in -water_check_rad..=water_check_rad {
                    match tiles.get(cx + rx, cy + ry) {
                        None => water_tiles += 1,
                        Some(tile) => {
                            if tile.floor().liquid_drop.get().is_some() {
                                water_tiles += 1;
                            }
                        }
                    }
                }
            }

            if water_tiles <= 4 || (i + angle_step >= 360) {
                let r = b.rand.borrow_mut().random_int_range(8, 15);
                let sp = new_room(cx, cy, r);
                spawn = Some(sp.clone());
                roomseq.push(sp);

                for _ in 0..enemy_spawns {
                    let enemy_offset = b.rand.borrow_mut().range(60.0);
                    let mut v1 = Vec2::default();
                    v1.set_xy((cx - width / 2) as f32, (cy - height / 2) as f32).rotate(180.0 + enemy_offset).add_xy((width / 2) as f32, (height / 2) as f32);
                    let r = b.rand.borrow_mut().random_int_range(8, 16);
                    let espawn = new_room(v1.x as i32, v1.y as i32, r);
                    roomseq.push(espawn.clone());
                    enemies.push(espawn);
                }

                break;
            }
            i += angle_step;
        }
        let spawn = spawn.expect("NullPointerException: spawn");

        // clear radius around each room
        for room in roomseq.iter() {
            self.erase(room.x, room.y, room.radius);
        }

        // randomly connect rooms together
        let connections = b.rand.borrow_mut().random_int_range((rooms - 1).max(1), rooms + 3);
        for _ in 0..connections {
            let a = roomseq[b.rand.borrow_mut().random_int_range(0, roomseq.len() as i32 - 1) as usize].clone();
            let c = roomseq[b.rand.borrow_mut().random_int_range(0, roomseq.len() as i32 - 1) as usize].clone();
            a.connect(self, &c);
        }

        for room in roomseq.iter() {
            spawn.connect(self, room);
        }

        let fspawn = spawn.clone();

        self.cells(1);

        let tlen = tiles.width * tiles.height;
        let mut total = 0;
        let mut waters = 0;

        for i in 0..tlen {
            let tile = tiles.geti(i).unwrap();
            if same(tile.block(), Blocks::air()) {
                total += 1;
                if tile.floor().liquid_drop.get().is_some_and(|l| same_liquid(l, Liquids::water())) {
                    waters += 1;
                }
            }
        }

        let naval = waters as f32 / total as f32 >= 0.19;

        // create water pathway if the map is flooded
        if naval {
            for room in enemies.iter() {
                room.connect_liquid(self, &spawn);
            }
        }

        self.distort(10.0, 6.0);

        // rivers
        self.pass(&mut |x, y| {
            if b.block.get().unwrap().block().solid.get() {
                return;
            }

            let v = sector.rect.project(x as f32, y as f32);

            let rr = Simplex::noise2d(sector.id, 2.0, 0.6f32 as f64, (1.0f32 / 7.0) as f64, x as f64, y as f64) * 0.1;
            // `- rawHeight(v) * 0f` of the Java expression is zero
            let value = Ridged::noise3d_octaves(2, v.x as f64, v.y as f64, v.z as f64, 1, 1.0 / 55.0) + rr;
            let rrscl = rr * 44.0 - 2.0;

            if value > 0.17 && !Mathf::within(x as f32, y as f32, fspawn.x as f32, fspawn.y as f32, 12.0 + rrscl) {
                let deep = value > 0.17 + 0.1 && !Mathf::within(x as f32, y as f32, fspawn.x as f32, fspawn.y as f32, 15.0 + rrscl);
                let floor = b.floor.get().unwrap();
                let spore = !same(floor, Blocks::sand()) && !same(floor, Blocks::salt());
                // do not place rivers on ice, they're frozen
                // ignore pre-existing liquids
                if !(same(floor, Blocks::ice()) || same(floor, Blocks::ice_snow()) || same(floor, Blocks::snow()) || Floor::of_block(floor).is_liquid.get()) {
                    b.floor.set(Some(if spore {
                        if deep { Blocks::tainted_water() } else { Blocks::darksand_tainted_water() }
                    } else if deep {
                        Blocks::water()
                    } else if same(floor, Blocks::sand()) || same(floor, Blocks::salt()) {
                        Blocks::sand_water()
                    } else {
                        Blocks::darksand_water()
                    }));
                }
            }
        });

        // shoreline setup
        self.pass(&mut |x, y| {
            let deep_radius = 3;

            let f = Floor::of_block(b.floor.get().unwrap());
            if f.is_liquid.get() && f.shallow.get() {
                for cx in -deep_radius..=deep_radius {
                    for cy in -deep_radius..=deep_radius {
                        if cx * cx + cy * cy <= deep_radius * deep_radius {
                            let wx = cx + x;
                            let wy = cy + y;

                            if let Some(tile) = tiles.get(wx, wy) {
                                if !tile.floor().is_liquid.get() || !same(tile.block(), Blocks::air()) {
                                    // found something solid, skip replacing anything
                                    return;
                                }
                            }
                        }
                    }
                }

                b.floor.set(Some(if same(b.floor.get().unwrap(), Blocks::darksand_tainted_water()) { Blocks::tainted_water() } else { Blocks::water() }));
            }
        });

        if naval {
            let deep_radius = 2;

            // TODO code is very similar, but annoying to extract into a separate function
            self.pass(&mut |x, y| {
                let f = Floor::of_block(b.floor.get().unwrap());
                if f.is_liquid.get() && !f.is_deep() && !f.shallow.get() {
                    for cx in -deep_radius..=deep_radius {
                        for cy in -deep_radius..=deep_radius {
                            if cx * cx + cy * cy <= deep_radius * deep_radius {
                                let wx = cx + x;
                                let wy = cy + y;

                                if let Some(tile) = tiles.get(wx, wy) {
                                    if tile.floor().shallow.get() || !tile.floor().is_liquid.get() {
                                        // found something shallow, skip replacing anything
                                        return;
                                    }
                                }
                            }
                        }
                    }

                    b.floor.set(Some(if same(b.floor.get().unwrap(), Blocks::water()) { Blocks::deepwater() } else { Blocks::tainted_water() }));
                }
            });
        }

        let mut ores: Vec<&'static dyn BlockT> = vec![Blocks::ore_copper(), Blocks::ore_lead()];
        let poles = sector.tile.v.y.abs();
        let nmag = 0.5f32;
        let scl = 1.0f32;
        let addscl = 1.3f32;

        let tv = sector.tile.v;
        if Simplex::noise3d(seed, 2.0, 0.5, scl as f64, tv.x as f64, tv.y as f64, tv.z as f64) * nmag + poles > 0.25 * addscl {
            ores.push(Blocks::ore_coal());
        }

        if Simplex::noise3d(seed, 2.0, 0.5, scl as f64, (tv.x + 1.0) as f64, tv.y as f64, tv.z as f64) * nmag + poles > 0.5 * addscl {
            ores.push(Blocks::ore_titanium());
        }

        // 218 doesn't have thorium generation due to proximity (TODO remove the special case and replace with hidden preset)
        if Simplex::noise3d(seed, 2.0, 0.5, scl as f64, (tv.x + 2.0) as f64, tv.y as f64, tv.z as f64) * nmag + poles > 0.7 * addscl && sector.id != 218 {
            ores.push(Blocks::ore_thorium());
        }

        if b.rand.borrow_mut().chance(0.25) {
            ores.push(Blocks::ore_scrap());
        }

        let mut frequencies = FloatSeq::new();
        for i in 0..ores.len() {
            let r = b.rand.borrow_mut().random_range(-0.1, 0.01);
            frequencies.add(r - i as f32 * 0.01 + poles * 0.04);
        }

        self.pass(&mut |x, y| {
            if !Floor::of_block(b.floor.get().unwrap()).has_surface() {
                return;
            }

            let offset_x = x - 4;
            let offset_y = y + 23;
            let mut i = ores.len() as i32 - 1;
            while i >= 0 {
                let entry = ores[i as usize];
                let freq = frequencies.get(i);
                if ((0.5f32 - self.noise5(offset_x as f32, (offset_y + i * 999) as f32, 2.0, 0.7, (40 + i * 2) as f64)).abs() as f64) > 0.22f32 as f64 + i as f64 * 0.01
                    && (0.5f32 - self.noise5(offset_x as f32, (offset_y - i * 999) as f32, 1.0, 1.0, (30 + i * 4) as f64)).abs() > 0.37 + freq
                {
                    b.ore.set(Some(entry));
                    break;
                }
                i -= 1;
            }

            if same(b.ore.get().unwrap(), Blocks::ore_scrap()) && b.rand.borrow_mut().chance(0.33) {
                b.floor.set(Some(Blocks::metal_floor_damaged()));
            }
        });

        self.trim_dark();

        self.median(2);

        self.inverse_flood_fill(&tiles.getn(spawn.x, spawn.y));

        self.tech();

        self.pass(&mut |x, y| {
            // random moss
            if same(b.floor.get().unwrap(), Blocks::spore_moss()) && ((0.5f32 - self.noise5((x - 90) as f32, y as f32, 4.0, 0.8, 65.0)).abs() as f64) > 0.02 {
                b.floor.set(Some(Blocks::moss()));
            }

            // tar
            if same(b.floor.get().unwrap(), Blocks::darksand())
                && (0.5f32 - self.noise5((x - 40) as f32, y as f32, 2.0, 0.7, 80.0)).abs() > 0.25
                && (0.5f32 - self.noise5(x as f32, (y + sector.id * 10) as f32, 1.0, 1.0, 60.0)).abs() > 0.41
                && !roomseq.iter().any(|r| Mathf::within(x as f32, y as f32, r.x as f32, r.y as f32, 30.0))
            {
                b.floor.set(Some(Blocks::tar()));
            }

            // hotrock tweaks
            if same(b.floor.get().unwrap(), Blocks::hotrock()) {
                if ((0.5f32 - self.noise5((x - 90) as f32, y as f32, 4.0, 0.8, 80.0)).abs() as f64) > 0.035 {
                    b.floor.set(Some(Blocks::basalt()));
                } else {
                    b.ore.set(Some(Blocks::air()));
                    let mut all = true;
                    for p in Geometry::get_d4_points() {
                        match tiles.get(x + p.x, y + p.y) {
                            Some(other) if same(other.floor(), Blocks::hotrock()) || same(other.floor(), Blocks::magmarock()) => {}
                            _ => all = false,
                        }
                    }
                    if all {
                        b.floor.set(Some(Blocks::magmarock()));
                    }
                }
            } else if GEN_LAKES
                && !same(b.floor.get().unwrap(), Blocks::basalt())
                && !same(b.floor.get().unwrap(), Blocks::ice())
                && Floor::of_block(b.floor.get().unwrap()).has_surface()
            {
                let noise = self.noise5((x + 782) as f32, y as f32, 5.0, 0.75f32 as f64, 260.0);
                if noise > 0.67 && !roomseq.iter().any(|e| Mathf::within(x as f32, y as f32, e.x as f32, e.y as f32, 14.0)) {
                    let floor = b.floor.get().unwrap();
                    if noise > 0.72 {
                        b.floor.set(Some(if noise > 0.78 {
                            Blocks::tainted_water()
                        } else if same(floor, Blocks::sand()) {
                            Blocks::sand_water()
                        } else {
                            Blocks::darksand_tainted_water()
                        }));
                    } else {
                        b.floor.set(Some(if same(floor, Blocks::sand()) { floor } else { Blocks::darksand() }));
                    }
                }
            }

            if b.rand.borrow_mut().chance(0.0075) {
                // random spore trees
                let mut any = false;
                let mut all = true;
                for p in Geometry::get_d4_points() {
                    match tiles.get(x + p.x, y + p.y) {
                        Some(other) if same(other.block(), Blocks::air()) => any = true,
                        _ => all = false,
                    }
                }
                let block = b.block.get().unwrap();
                if any
                    && ((same(block, Blocks::snow_wall()) || same(block, Blocks::ice_wall()))
                        || (all && same(block, Blocks::air()) && same(b.floor.get().unwrap(), Blocks::snow()) && b.rand.borrow_mut().chance(0.03)))
                {
                    b.block.set(Some(if b.rand.borrow_mut().chance(0.5) { Blocks::white_tree() } else { Blocks::white_tree_dead() }));
                }
            }

            // random stuff
            'dec: {
                for i in 0..4 {
                    let d = Geometry::d4(i);
                    if let Some(near) = tiles.get(x + d.x, y + d.y) {
                        if !same(near.block(), Blocks::air()) {
                            break 'dec;
                        }
                    }
                }

                if b.rand.borrow_mut().chance(0.01) && Floor::of_block(b.floor.get().unwrap()).has_surface() && same(b.block.get().unwrap(), Blocks::air()) {
                    let floor = b.floor.get().unwrap();
                    let deco = Floor::of_block(floor).decoration.get();
                    b.block.set(match self.dec.iter().find(|(k, _)| same(*k, floor)) {
                        Some((_, v)) => Some(*v),
                        None => deco,
                    });
                }
            }
        });

        let difficulty = sector.threat.get();
        let ruin_count = b.rand.borrow_mut().random_int_range(-2, 4);

        if ruin_count > 0 {
            let mut ints = IntSeq::with_capacity(width * height / 4);

            let padding = 25;

            // create list of potential positions
            for x in padding..(width - padding) {
                for y in padding..(height - padding) {
                    let tile = tiles.getn(x, y);
                    if !tile.solid() && (Tile::drop(&tile).is_some() || tile.floor().liquid_drop.get().is_some()) {
                        ints.add(tile.pos());
                    }
                }
            }

            ints.shuffle_with(&mut b.rand.borrow_mut());

            let mut placed = 0;
            let diff_range = 0.4f32;
            let bases = Vars::bases();
            // try each position
            let mut i = 0;
            while i < ints.size && placed < ruin_count {
                let val = ints.items[i as usize];
                let x = Point2::x_of(val) as i32;
                let y = Point2::y_of(val) as i32;
                i += 1;

                // do not overwrite player spawn
                if Mathf::within(x as f32, y as f32, spawn.x as f32, spawn.y as f32, 18.0) {
                    continue;
                }

                let range = difficulty + b.rand.borrow_mut().random(diff_range);

                let tile = tiles.getn(x, y);
                let mut part: Option<Rc<BasePart>> = None;
                let frac = |parts: &[Rc<BasePart>]| -> Option<Rc<BasePart>> {
                    if parts.is_empty() {
                        None
                    } else {
                        Some(parts[Mathf::clamp_int((range * parts.len() as f32) as i32, 0, parts.len() as i32 - 1) as usize].clone())
                    }
                };
                if tile.overlay().item_drop.get().is_some() {
                    part = frac(&bases.for_resource(Tile::drop(&tile).unwrap()));
                } else if tile.floor().liquid_drop.get().is_some() && b.rand.borrow_mut().chance(0.05) {
                    part = frac(&bases.for_resource(tile.floor().liquid_drop.get().unwrap()));
                } else if b.rand.borrow_mut().chance(0.05) {
                    // ore-less parts are less likely to occur.
                    part = frac(&bases.parts);
                }

                // actually place the part
                if let Some(part) = part {
                    let ok = BaseGenerator::try_place_pos(
                        &part,
                        x,
                        y,
                        Team::derelict(),
                        &b.rand,
                        Some(&mut |cx, cy| {
                            let other = tiles.getn(cx, cy);
                            if other.floor().has_surface() {
                                other.set_overlay(Blocks::ore_scrap());
                                for j in 1..=2 {
                                    for p in Geometry::get_d8_points() {
                                        if let Some(t) = tiles.get(cx + p.x * j, cy + p.y * j) {
                                            if t.floor().has_surface() && b.rand.borrow_mut().chance(if j == 1 { 0.4 } else { 0.2 }) {
                                                t.set_overlay(Blocks::ore_scrap());
                                            }
                                        }
                                    }
                                }
                            }
                        }),
                    );
                    if ok {
                        placed += 1;

                        let debris_radius = part.schematic.width.max(part.schematic.height) / 2 + 3;
                        arc_core::math::geom::geometry::Geometry::circle_bounded(x, y, tiles.width, tiles.height, debris_radius, |cx, cy| {
                            let dst = Mathf::dst(cx as f32, cy as f32, x as f32, y as f32);
                            let remove_chance = Mathf::lerp(0.05, 0.5, dst / debris_radius as f32);

                            let other = tiles.getn(cx, cy);
                            if let Some(build) = other.build() {
                                if other.is_center() {
                                    if std::ptr::eq(other.team(), Team::derelict()) && b.rand.borrow_mut().chance(remove_chance as f64) {
                                        other.remove();
                                    } else if b.rand.borrow_mut().chance(0.5) {
                                        let h = build.health();
                                        let r = b.rand.borrow_mut().random(h * 0.9);
                                        build.set_health(h - r);
                                    }
                                }
                            }
                        });
                    }
                }
            }
        }

        // remove invalid ores
        for tile in tiles.iter() {
            if tile.overlay().needs_surface.get() && !tile.floor().has_surface() {
                tile.set_overlay(Blocks::air());
            }
        }

        Schematics::place_launch_loadout(spawn.x, spawn.y);

        for espawn in enemies.iter() {
            tiles.getn(espawn.x, espawn.y).set_overlay(Blocks::spawn());
        }

        if sector.has_enemy_base() {
            let cores: Vec<Rc<Tile>> = enemies.iter().map(|r| tiles.getn(r.x, r.y)).collect();
            self.basegen.generate(&tiles, cores, &tiles.get(spawn.x, spawn.y).unwrap(), state.rules.wave_team, &sector, difficulty);

            state.rules.attack_mode = true;
            sector.info.borrow_mut().attack = true;
        } else {
            let w = 10 + 5 * ((difficulty * 10.0).max(1.0) as i32);
            state.rules.win_wave = w;
            sector.info.borrow_mut().win_wave = w;
        }

        let wave_time_dec = 0.4f32;

        state.rules.wave_spacing = Mathf::lerp((60 * 65 * 2) as f32, 60.0 * 60.0 * 1.0, (difficulty - wave_time_dec).max(0.0));
        state.rules.waves = true;
        state.rules.env = sector.planet.default_env.get();
        state.rules.enemy_core_build_radius = 600.0;

        // spawn air only when spawn is blocked
        state.rules.spawns = Waves::generate_naval(
            difficulty,
            &mut Rand::with_seed(sector.id as i64),
            state.rules.attack_mode,
            state.rules.attack_mode && Vars::spawner().count_ground_spawns() == 0,
            naval,
        );
    }
}

fn same_liquid(a: &'static dyn crate::type_::liquid::LiquidT, b: &'static dyn crate::type_::liquid::LiquidT) -> bool {
    std::ptr::addr_eq(a as *const dyn crate::type_::liquid::LiquidT, b as *const dyn crate::type_::liquid::LiquidT)
}

impl WorldGenerator for SerpuloPlanetGenerator {
    fn generate(&self, tiles: &Rc<Tiles>, _params: &WorldParams) {
        self.basic_generate(tiles);
    }

    fn post_generate(&self, _tiles: &Rc<Tiles>) {
        let sector = self.pg.sector.borrow().clone().expect("NullPointerException: sector");
        if sector.has_enemy_base() {
            self.basegen.post_generate();

            // spawn air enemies
            if Vars::spawner().count_ground_spawns() == 0 {
                Vars::state().rules.spawns =
                    Waves::generate_naval(sector.threat.get(), &mut Rand::with_seed(sector.id as i64), Vars::state().rules.attack_mode, true, false);
            }
        }
    }
}

impl PlanetGeneratorT for SerpuloPlanetGenerator {
    fn class_name(&self) -> &'static str {
        "SerpuloPlanetGenerator"
    }

    fn pg(&self) -> &PlanetGenerator {
        &self.pg
    }

    fn on_sector_captured(&self, _sector: &Sector) {
        // `sector.planet.reloadMeshAsync()`: rebuilds the client mesh only
    }

    fn on_sector_lost(&self, _sector: &Sector) {}

    fn before_save_write(&self, _sector: &Sector) {}

    fn is_emissive(&self) -> bool {
        true
    }

    fn allow_landing(&self, sector: &Sector) -> bool {
        sector.planet.allow_launch_to_numbered.get() && (sector.has_base() || sector.near().iter().any(|s| self.allow_numbered_launch(s)))
    }

    fn get_locked_text(&self, hovered: &Sector, out: &mut String) {
        if hovered.preset.get().is_none_or(|p| !p.require_unlock.get()) && hovered.near().iter().any(|s| s.has_base()) {
            if hovered.is_shielded() {
                out.push_str("[red]");
                out.push(char::from_u32(crate::gen_::Iconc::defense as u32).unwrap_or(' '));
                out.push_str("[]");
                out.push_str(&arc_core::core::Core::bundle().get("sector.shielded"));
            } else {
                out.push_str("[red]");
                out.push(char::from_u32(crate::gen_::Iconc::cancel as u32).unwrap_or(' '));
                out.push_str("[]");
                out.push_str(&crate::ctype::unlockable_content::UnlockableExt::emoji(crate::content::blocks::Blocks::core_foundation()));
                out.push_str(&arc_core::core::Core::bundle().get("sector.foundationrequired"));
            }
        } else {
            crate::maps::generators::planet_generator::get_locked_text_base(hovered, out);
        }
    }

    fn find_launch_candidate(&self, destination: &Rc<Sector>, selected: Option<&Rc<Sector>>) -> Option<Rc<Sector>> {
        if destination.preset.get().is_none_or(|p| !p.require_unlock.get()) {
            if let Some(sel) = selected {
                if sel.is_near(destination) && self.allow_numbered_launch(sel) {
                    return Some(sel.clone());
                }
            }
            destination.near().iter().find(|s| self.allow_numbered_launch(s)).cloned()
        } else {
            crate::maps::generators::planet_generator::find_launch_candidate_base(destination, selected)
        }
    }

    fn get_height(&self, position: &Vec3) -> f32 {
        let height = self.raw_height(position);
        height.max(self.water)
    }

    fn get_color(&self, position: &Vec3, out: &mut Color) {
        let mut block = self.get_block(position, true);
        // replace salt with sand color
        if same(block, Blocks::salt()) {
            block = Blocks::sand();
        }
        out.set_color(&block.block().map_color.get()).set_a(1.0 - block.block().albedo.get());
    }

    fn get_emissive_color(&self, position: &Vec3, out: &mut Color) {
        let seed = self.pg.seed.get();
        let mut dst = 999.0f32;
        let mut capture_dst = 999.0f32;
        let mut light_scl = 0.0f32;

        let planet = Planets::serpulo();
        for sector in planet.sectors.borrow().iter() {
            if sector.has_enemy_base() && !sector.is_captured() {
                dst = dst.min(
                    position.dst(&sector.tile.v)
                        - (match sector.preset.get() {
                            Some(p) => p.difficulty.get() / 10.0 * 0.03 - 0.03,
                            None => 0.0,
                        }),
                );
            } else if sector.has_base() {
                let cdst = position.dst(&sector.tile.v);
                if cdst < capture_dst {
                    capture_dst = cdst;
                    light_scl = sector.info.borrow().light_coverage;
                }
            }
        }

        light_scl = (light_scl / 50000.0).min(1.3);
        if light_scl < 1.0 {
            light_scl = arc_core::math::interp::pow5Out.apply(light_scl);
        }

        let freq = 0.05f32;
        // TODO: once the old megabase returns, change it to 0.55f
        let near_base = position.dst(&self.base_pos) < 0.3;
        let cond = if near_base {
            let lhs: f64 = dst as f64 * METAL_DST_SCL
                + (Simplex::noise3d(seed + 1, 3.0, 0.4, 5.5f32 as f64, position.x as f64, (position.y + 200.0) as f64, position.z as f64) * 0.08) as f64
                + ((if (self.base_pos.dst(position) + 0.00) % freq < freq / 2.0 { 1.0f32 } else { 0.0 }) * 0.07) as f64;
            lhs < 0.08f32 as f64
        } else {
            let lhs: f64 = dst as f64 * METAL_DST_SCL
                + (Simplex::noise3d(seed, 3.0, 0.4, 9.0, position.x as f64, (position.y + 370.0) as f64, position.z as f64) * 0.06) as f64;
            lhs < 0.045
        };
        if cond {
            let crux = Team::crux().color.get();
            let sharded = Team::sharded().color.get();
            out.set_color(&crux)
                .mul_f(0.8 + Simplex::noise3d(seed, 1.0, 1.0, 9.0, position.x as f64, (position.y + 99.0) as f64, position.z as f64) * 0.4)
                .lerp(&sharded, 0.2 * Simplex::noise3d(seed, 1.0, 1.0, 9.0, position.x as f64, (position.y + 999.0) as f64, position.z as f64));
        } else if (capture_dst as f64 * METAL_DST_SCL
            + (Simplex::noise3d(seed, 3.0, 0.4, 9.0, position.x as f64, (position.y + 600.0) as f64, position.z as f64) * 0.07) as f64)
            < 0.05 * light_scl as f64
        {
            let crux = Team::crux().color.get();
            let sharded = Team::sharded().color.get();
            out.set_color(&sharded)
                .mul_f(0.7 + Simplex::noise3d(seed, 1.0, 1.0, 9.0, position.x as f64, (position.y + 99.0) as f64, position.z as f64) * 0.4)
                .lerp(&crux, 0.3 * Simplex::noise3d(seed, 1.0, 1.0, 9.0, position.x as f64, (position.y + 999.0) as f64, position.z as f64));
        }
    }

    fn gen_tile(&self, position: &Vec3, tile: &mut TileGen) {
        let seed = self.pg.seed.get();
        tile.floor = self.get_block(position, false);
        if same(tile.floor, Blocks::dark_panel6()) {
            tile.floor = Blocks::dark_panel3();
        }
        tile.block = Floor::of_block(tile.floor).wall.get().unwrap();

        if Ridged::noise3d_octaves(seed + 1, position.x as f64, position.y as f64, position.z as f64, 2, 22.0) > 0.31 {
            tile.block = Blocks::air();
        }
    }
}

#[allow(dead_code)]
fn _unused(_: &dyn RandCell, _: &Seq<()>, _: &Rand) {}
