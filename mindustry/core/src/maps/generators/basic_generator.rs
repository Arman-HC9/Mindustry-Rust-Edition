// port of: Mindustry-160.8/core/src/mindustry/maps/generators/BasicGenerator.java

//! Port notes: `BasicGenerator` is an abstract class; its state lives in [`BasicGenerator`] (interior mutability, the
//! Java protected fields) and its methods in the trait [`BasicGeneratorT`], whose required `noise6` is the abstract
//! `noise(float, float, double, double, double, double)`. Overloads: `noise4` = `noise(x, y, scl, mag)`, `noise5` =
//! `noise(x, y, octaves, falloff, scl)`, `noise_blocks` = `noise(Block, Block, int, float, float, float)`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::math::geom::geometry::Geometry;
use arc_core::math::mathf::Mathf;
use arc_core::math::rand::Rand;
use arc_core::struct_::grid_bits::GridBits;
use arc_core::struct_::int_seq::IntSeq;
use arc_core::struct_::seq::Seq;
use arc_core::struct_::short_seq::ShortSeq;
use arc_core::util::structs::Structs;

use crate::ai::astar::{Astar, DistanceHeuristic, TileHeuristic};
use crate::content::blocks::Blocks;
use crate::content::loadouts::Loadouts;
use crate::ctype::content::same;
use crate::game::schematic::Schematic;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::floor::Floor;
use crate::world::tile::Tile;
use crate::world::tiles::Tiles;

/// The state of a `BasicGenerator` (its protected fields).
pub struct BasicGenerator {
    pub rand: RefCell<Rand>,

    pub width: Cell<i32>,
    pub height: Cell<i32>,
    pub tiles: RefCell<Option<Rc<Tiles>>>,

    // for drawing
    pub floor: Cell<Option<&'static dyn BlockT>>,
    pub block: Cell<Option<&'static dyn BlockT>>,
    pub ore: Cell<Option<&'static dyn BlockT>>,

    pub default_loadout: RefCell<Option<Rc<Schematic>>>,
}

impl BasicGenerator {
    pub fn new() -> Self {
        Self {
            rand: RefCell::new(Rand::new()),
            width: Cell::new(0),
            height: Cell::new(0),
            tiles: RefCell::new(None),
            floor: Cell::new(None),
            block: Cell::new(None),
            ore: Cell::new(None),
            default_loadout: RefCell::new(Loadouts::basic_shard_opt()),
        }
    }
}

impl Default for BasicGenerator {
    fn default() -> Self {
        Self::new()
    }
}

thread_local! {
    static INTS1: RefCell<ShortSeq> = RefCell::new(ShortSeq::new());
    static INTS2: RefCell<ShortSeq> = RefCell::new(ShortSeq::new());
}

pub trait BasicGeneratorT {
    /// The generator state.
    fn basic(&self) -> &BasicGenerator;

    /// `noise(float x, float y, double octaves, double falloff, double scl, double mag)` (abstract)
    fn noise6(&self, x: f32, y: f32, octaves: f64, falloff: f64, scl: f64, mag: f64) -> f32;

    /// `generate()`: the protected no-argument hook of the Java class.
    fn generate0(&self) {}

    fn tiles(&self) -> Rc<Tiles> {
        self.basic().tiles.borrow().clone().expect("NullPointerException: tiles")
    }

    fn width(&self) -> i32 {
        self.basic().width.get()
    }

    fn height(&self) -> i32 {
        self.basic().height.get()
    }

    /// `generate(Tiles tiles, WorldParams params)` of BasicGenerator.
    fn basic_generate(&self, tiles: &Rc<Tiles>) {
        let b = self.basic();
        *b.tiles.borrow_mut() = Some(tiles.clone());
        b.width.set(tiles.width);
        b.height.set(tiles.height);

        self.generate0();
    }

    /// `median(int radius)`
    fn median(&self, radius: i32) {
        self.median_p(radius, 0.5);
    }

    /// `median(int radius, double percentile)`
    fn median_p(&self, radius: i32, percentile: f64) {
        self.median_t(radius, percentile, None);
    }

    /// `median(int radius, double percentile, Block targetFloor)`
    fn median_t(&self, radius: i32, percentile: f64, target_floor: Option<&'static dyn BlockT>) {
        let tiles = self.tiles();
        let width = self.width();
        let height = self.height();
        let mut blocks = vec![0i16; (tiles.width * tiles.height) as usize];
        let mut floors = vec![0i16; blocks.len()];

        tiles.each(|x, y| {
            if let Some(t) = target_floor {
                if !same(tiles.getn(x, y).floor(), t) {
                    return;
                }
            }

            INTS1.with(|i1| {
                INTS2.with(|i2| {
                    let mut ints1 = i1.borrow_mut();
                    let mut ints2 = i2.borrow_mut();
                    ints1.clear();
                    ints2.clear();
                    Geometry::circle_bounded(x, y, width, height, radius, |cx, cy| {
                        ints1.add(tiles.getn(cx, cy).floor_id());
                        ints2.add(tiles.getn(cx, cy).block_id());
                    });
                    ints1.sort();
                    ints2.sort();

                    floors[(x + y * width) as usize] =
                        ints1.get(Mathf::clamp_int((ints1.size as f64 * percentile) as i32, 0, ints1.size - 1));
                    blocks[(x + y * width) as usize] =
                        ints2.get(Mathf::clamp_int((ints2.size as f64 * percentile) as i32, 0, ints2.size - 1));
                });
            });
        });

        let b = self.basic();
        self.pass(&mut |x, y| {
            if let Some(t) = target_floor {
                if !b.floor.get().is_some_and(|f| same(f, t)) {
                    return;
                }
            }

            b.block.set(Some(Vars::content().block(blocks[(x + y * width) as usize] as i32)));
            b.floor.set(Some(Vars::content().block(floors[(x + y * width) as usize] as i32)));
        });
    }

    /// `ores(Seq<Block> ores)`
    fn ores(&self, ores: &Seq<&'static dyn BlockT>) {
        let b = self.basic();
        self.pass(&mut |x, y| {
            if !Floor::of_block(b.floor.get().unwrap()).has_surface() {
                return;
            }

            let offset_x = x - 4;
            let offset_y = y + 23;
            let mut i = ores.size() - 1;
            while i >= 0 {
                let entry = *ores.get(i);
                if (0.5f32 - self.noise5(offset_x as f32, (offset_y + i * 999) as f32, 2.0, 0.7, (40 + i * 2) as f64)).abs() > 0.26
                    && (0.5f32 - self.noise5(offset_x as f32, (offset_y - i * 999) as f32, 1.0, 1.0, (30 + i * 4) as f64)).abs() > 0.37
                {
                    b.ore.set(Some(entry));
                    break;
                }
                i -= 1;
            }
        });
    }

    /// `ore(Block dest, Block src, float i, float thresh)`
    fn ore(&self, dest: &'static dyn BlockT, src: &'static dyn BlockT, i: f32, thresh: f32) {
        let b = self.basic();
        self.pass(&mut |x, y| {
            if !b.floor.get().is_some_and(|f| same(f, src)) {
                return;
            }

            if (0.5f32 - self.noise5(x as f32, y as f32 + i * 999.0, 2.0, 0.7, (40.0 + i * 2.0) as f64)).abs() > 0.26 * thresh
                && (0.5f32 - self.noise5(x as f32, y as f32 - i * 999.0, 1.0, 1.0, (30.0 + i * 4.0) as f64)).abs() > 0.37 * thresh
            {
                b.ore.set(Some(dest));
            }
        });
    }

    /// `oreAround(Block ore, Block wall, int radius, float scl, float thresh)`
    fn ore_around(&self, ore: &'static dyn BlockT, wall: &'static dyn BlockT, radius: i32, scl: f32, thresh: f32) {
        let tiles = self.tiles();
        for tile in tiles.iter() {
            let x = tile.x.get() as i32;
            let y = tile.y.get() as i32;

            if same(tile.block(), Blocks::air())
                && tile.floor().has_surface()
                && self.noise4(x as f32, (y + ore.content().id.get() as i32 * 999) as f32, scl as f64, 1.0) > thresh
            {
                let mut found = false;

                'outer: for dx in (x - radius)..=(x + radius) {
                    for dy in (y - radius)..=(y + radius) {
                        if Mathf::within(dx as f32, dy as f32, x as f32, y as f32, radius as f32 + 0.001)
                            && tiles.in_(dx, dy)
                            && same(tiles.get(dx, dy).unwrap().block(), wall)
                        {
                            found = true;
                            break 'outer;
                        }
                    }
                }

                if found {
                    tile.set_overlay(ore);
                }
            }
        }
    }

    /// `wallOre(Block src, Block dest, float scl, float thresh)`
    fn wall_ore(&self, src: &'static dyn BlockT, dest: &'static dyn BlockT, scl: f32, thresh: f32) {
        let b = self.basic();
        let tiles = self.tiles();
        let overlay = dest.block().is_overlay();
        self.pass(&mut |x, y| {
            if !same(b.block.get().unwrap(), Blocks::air()) {
                let mut empty = false;
                for p in Geometry::get_d8_points() {
                    if let Some(other) = tiles.get(x + p.x, y + p.y) {
                        if same(other.block(), Blocks::air()) {
                            empty = true;
                            break;
                        }
                    }
                }

                if empty && self.noise6((x + 78) as f32, y as f32, 4.0, 0.7f32 as f64, scl as f64, 1.0) > thresh && same(b.block.get().unwrap(), src) {
                    if overlay {
                        b.ore.set(Some(dest));
                    } else {
                        b.block.set(Some(dest));
                    }
                }
            }
        });
    }

    /// `cliffs()`
    fn cliffs(&self) {
        let tiles = self.tiles();
        for tile in tiles.iter() {
            if !tile.block().block().is_static() || same(tile.block(), Blocks::cliff()) {
                continue;
            }

            let mut rotation = 0;
            for i in 0..8 {
                let d = Geometry::d8(i);
                if let Some(other) = tiles.get(tile.x.get() as i32 + d.x, tile.y.get() as i32 + d.y) {
                    if !other.block().block().is_static() {
                        rotation |= 1 << i;
                    }
                }
            }

            if rotation != 0 {
                tile.set_block(Blocks::cliff());
            }

            tile.data.set(rotation as i8);
        }

        for tile in tiles.iter() {
            if !same(tile.block(), Blocks::cliff()) && tile.block().block().is_static() {
                tile.set_block(Blocks::air());
            }
        }
    }

    /// `terrain(Block dst, float scl, float mag, float cmag)`
    fn terrain(&self, dst: &'static dyn BlockT, scl: f32, mag: f32, cmag: f32) {
        let b = self.basic();
        let width = self.width();
        let height = self.height();
        self.pass(&mut |x, y| {
            let mut rocks = self.noise5(x as f32, y as f32, 5.0, 0.5, scl as f64) as f64 * mag as f64
                + Mathf::dst(x as f32 / width as f32, y as f32 / height as f32, 0.5, 0.5) as f64 * cmag as f64;

            let edge_dist = x.min(y.min((x - (width - 1)).abs().min((y - (height - 1)).abs()))) as f64;
            let transition = 5.0f64;
            if edge_dist < transition {
                rocks += (transition - edge_dist) / transition / 1.5;
            }

            if rocks > 0.9 {
                b.block.set(Some(dst));
            }
        });
    }

    /// `noise(Block floor, Block block, int octaves, float falloff, float scl, float threshold)`
    fn noise_blocks(&self, floor: &'static dyn BlockT, block: &'static dyn BlockT, octaves: i32, falloff: f32, scl: f32, threshold: f32) {
        let b = self.basic();
        let tiles = self.tiles();
        self.pass(&mut |x, y| {
            // Java resolves `noise(octaves, falloff, scl, x, y)` to noise(float x, float y, double octaves, double falloff,
            // double scl): the arguments are not in the order the method name suggests, and are ported as written.
            if self.noise5(octaves as f32, falloff, scl as f64, x as f64, y as f64) > threshold {
                let tile = tiles.getn(x, y);
                b.floor.set(Some(floor));
                if tile.block().block().solid.get() {
                    b.block.set(Some(block));
                }
            }
        });
    }

    /// `overlay(Block floor, Block block, float chance, int octaves, float falloff, float scl, float threshold)`
    fn overlay(&self, floor: &'static dyn BlockT, block: &'static dyn BlockT, chance: f32, octaves: i32, falloff: f32, scl: f32, threshold: f32) {
        let b = self.basic();
        let tiles = self.tiles();
        self.pass(&mut |x, y| {
            if self.noise5(x as f32, y as f32, octaves as f64, falloff as f64, scl as f64) > threshold
                && b.rand.borrow_mut().chance(chance as f64)
                && same(tiles.getn(x, y).floor(), floor)
            {
                b.ore.set(Some(block));
            }
        });
    }

    /// `tech()`
    fn tech(&self) {
        self.tech_blocks(Blocks::dark_panel3(), Blocks::dark_panel4(), Blocks::dark_metal());
    }

    /// `tech(Block floor1, Block floor2, Block wall)`
    fn tech_blocks(&self, floor1: &'static dyn BlockT, floor2: &'static dyn BlockT, wall: &'static dyn BlockT) {
        let b = self.basic();
        let sec_size = 20;
        self.pass(&mut |x, y| {
            if !Floor::of_block(b.floor.get().unwrap()).has_surface() {
                return;
            }

            let mx = x % sec_size;
            let my = y % sec_size;
            let sclx = x / sec_size;
            let scly = y / sec_size;
            if self.noise4(sclx as f32, scly as f32, 0.2f32 as f64, 1.0) > 0.63
                && self.noise4(sclx as f32, (scly + 999) as f32, 200.0, 1.0) > 0.6
                && (mx == 0 || my == 0 || mx == sec_size - 1 || my == sec_size - 1)
            {
                if b.rand.borrow_mut().chance(self.noise4((x + 0x231523) as f32, y as f32, 40.0, 1.0) as f64) {
                    b.floor.set(Some(floor1));
                    if Mathf::dst(mx as f32, my as f32, (sec_size / 2) as f32, (sec_size / 2) as f32) > sec_size as f32 / 2.0 + 2.0 {
                        b.floor.set(Some(floor2));
                    }
                }

                if b.block.get().unwrap().block().solid.get() && b.rand.borrow_mut().chance(0.7) {
                    b.block.set(Some(wall));
                }
            }
        });
    }

    /// `distort(float scl, float mag)`
    fn distort(&self, scl: f32, mag: f32) {
        let tiles = self.tiles();
        let mut blocks = vec![0i16; (tiles.width * tiles.height) as usize];
        let mut floors = vec![0i16; blocks.len()];

        tiles.each(|x, y| {
            let idx = (y * tiles.width + x) as usize;
            let cx = x as f32 + self.noise4(x as f32 - 155.0, y as f32 - 200.0, scl as f64, mag as f64) - mag / 2.0;
            let cy = y as f32 + self.noise4(x as f32 + 155.0, y as f32 + 155.0, scl as f64, mag as f64) - mag / 2.0;
            let other = tiles.getn(
                Mathf::clamp_int(cx as i32, 0, tiles.width - 1),
                Mathf::clamp_int(cy as i32, 0, tiles.height - 1),
            );
            blocks[idx] = other.block_id();
            floors[idx] = other.floor_id();
        });

        for i in 0..blocks.len() {
            let tile = tiles.geti(i as i32).unwrap();
            tile.set_floor(Vars::content().block(floors[i] as i32));
            tile.set_block(Vars::content().block(blocks[i] as i32));
        }
    }

    /// `scatter(Block target, Block dst, float chance)`
    fn scatter(&self, target: &'static dyn BlockT, dst: &'static dyn BlockT, chance: f32) {
        let b = self.basic();
        self.pass(&mut |_x, _y| {
            if !b.rand.borrow_mut().chance(chance as f64) {
                return;
            }
            if b.floor.get().is_some_and(|f| same(f, target)) {
                b.floor.set(Some(dst));
            } else if b.block.get().is_some_and(|f| same(f, target)) {
                b.block.set(Some(dst));
            }
        });
    }

    /// `each(Intc2 r)`
    fn each(&self, r: &mut dyn FnMut(i32, i32)) {
        for x in 0..self.width() {
            for y in 0..self.height() {
                r(x, y);
            }
        }
    }

    /// `cells(int iterations)`
    fn cells(&self, iterations: i32) {
        self.cells_full(iterations, 16, 16, 3);
    }

    /// `cells(int iterations, int birthLimit, int deathLimit, int cradius)`
    fn cells_full(&self, iterations: i32, birth_limit: i32, death_limit: i32, cradius: i32) {
        let tiles = self.tiles();
        let mut write = GridBits::new(tiles.width, tiles.height);
        let mut read = GridBits::new(tiles.width, tiles.height);

        tiles.each(|x, y| read.set_value(x, y, !tiles.get(x, y).unwrap().block().block().is_air()));

        for _ in 0..iterations {
            tiles.each(|x, y| {
                let mut alive = 0;

                for cx in -cradius..=cradius {
                    for cy in -cradius..=cradius {
                        if (cx == 0 && cy == 0) || !Mathf::within_origin(cx as f32, cy as f32, cradius as f32) {
                            continue;
                        }
                        if !Structs::in_bounds(x + cx, y + cy, tiles.width, tiles.height) || read.get(x + cx, y + cy) {
                            alive += 1;
                        }
                    }
                }

                if read.get(x, y) {
                    write.set_value(x, y, alive >= death_limit);
                } else {
                    write.set_value(x, y, alive > birth_limit);
                }
            });

            // flush results
            read.set_from(&write);
        }

        for t in tiles.iter() {
            let (x, y) = (t.x.get() as i32, t.y.get() as i32);
            t.set_block(if !read.get(x, y) { Blocks::air() } else { t.floor().wall.get().unwrap() });
        }
    }

    /// `noise(float x, float y, double scl, double mag)`
    fn noise4(&self, x: f32, y: f32, scl: f64, mag: f64) -> f32 {
        self.noise6(x, y, 1.0, 1.0, scl, mag)
    }

    /// `noise(float x, float y, double octaves, double falloff, double scl)`
    fn noise5(&self, x: f32, y: f32, octaves: f64, falloff: f64, scl: f64) -> f32 {
        self.noise6(x, y, octaves, falloff, scl, 1.0)
    }

    /// `pass(Intc2 r)`
    fn pass(&self, r: &mut dyn FnMut(i32, i32)) {
        let b = self.basic();
        let tiles = self.tiles();
        for tile in tiles.iter() {
            b.floor.set(Some(tile.floor()));
            b.block.set(Some(tile.block()));
            b.ore.set(Some(tile.overlay()));
            r(tile.x.get() as i32, tile.y.get() as i32);
            tile.set_floor(b.floor.get().unwrap());
            if !same(b.block.get().unwrap(), tile.block()) {
                tile.set_block(b.block.get().unwrap());
            }
            tile.set_overlay(b.ore.get().unwrap());
        }
    }

    /// `nearWall(int x, int y)`
    fn near_wall(&self, x: i32, y: i32) -> bool {
        let tiles = self.tiles();
        for p in Geometry::get_d8_points() {
            if let Some(other) = tiles.get(x + p.x, y + p.y) {
                if !same(other.block(), Blocks::air()) {
                    return true;
                }
            }
        }
        false
    }

    /// `nearAir(int x, int y)`
    fn near_air(&self, x: i32, y: i32) -> bool {
        let tiles = self.tiles();
        for p in Geometry::get_d4_points() {
            if let Some(other) = tiles.get(x + p.x, y + p.y) {
                if same(other.block(), Blocks::air()) {
                    return true;
                }
            }
        }
        false
    }

    /// `removeWall(int cx, int cy, int rad, Boolf<Block> pred)`
    fn remove_wall(&self, cx: i32, cy: i32, rad: i32, pred: &dyn Fn(&'static dyn BlockT) -> bool) {
        let tiles = self.tiles();
        for x in -rad..=rad {
            for y in -rad..=rad {
                let wx = cx + x;
                let wy = cy + y;
                if Structs::in_bounds(wx, wy, self.width(), self.height()) && Mathf::within_origin(x as f32, y as f32, rad as f32) {
                    let other = tiles.getn(wx, wy);
                    if pred(other.block()) {
                        other.set_block(Blocks::air());
                    }
                }
            }
        }
    }

    /// `near(int cx, int cy, int rad, Block block)`
    fn near(&self, cx: i32, cy: i32, rad: i32, block: &'static dyn BlockT) -> bool {
        let tiles = self.tiles();
        for x in -rad..=rad {
            for y in -rad..=rad {
                let wx = cx + x;
                let wy = cy + y;
                if Structs::in_bounds(wx, wy, self.width(), self.height()) && Mathf::within_origin(x as f32, y as f32, rad as f32) {
                    let other = tiles.getn(wx, wy);
                    if same(other.block(), block) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// `decoration(float chance)`
    fn decoration(&self, chance: f32) {
        let b = self.basic();
        self.pass(&mut |x, y| {
            for i in 0..4 {
                let d = Geometry::d4(i);
                if let Some(near) = Vars::world().tile(x + d.x, y + d.y) {
                    if !same(near.block(), Blocks::air()) {
                        return;
                    }
                }
            }

            if b.rand.borrow_mut().chance(chance as f64)
                && Floor::of_block(b.floor.get().unwrap()).has_surface()
                && same(b.block.get().unwrap(), Blocks::air())
            {
                b.block.set(Floor::of_block(b.floor.get().unwrap()).decoration.get());
            }
        });
    }

    /// `blend(Block floor, Block around, float radius)`
    fn blend(&self, floor: &'static dyn BlockT, around: &'static dyn BlockT, radius: f32) {
        let tiles = self.tiles();
        let r2 = radius * radius;
        let cap = Mathf::ceil(radius);
        let max = tiles.width * tiles.height;
        let dest = Floor::of_block(around);

        for i in 0..max {
            let tile = tiles.geti(i).unwrap();
            if same(tile.floor(), floor) || same(tile.block(), floor) {
                for cx in -cap..=cap {
                    for cy in -cap..=cap {
                        if (cx * cx + cy * cy) as f32 <= r2 {
                            if let Some(other) = tiles.get(tile.x.get() as i32 + cx, tile.y.get() as i32 + cy) {
                                if !same(other.floor(), floor) {
                                    other.set_floor(dest);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// `brush(Seq<Tile> path, int rad)`
    fn brush(&self, path: &Seq<Rc<Tile>>, rad: i32) {
        for tile in path.iter() {
            self.erase(tile.x.get() as i32, tile.y.get() as i32, rad);
        }
    }

    /// `erase(int cx, int cy, int rad)`
    fn erase(&self, cx: i32, cy: i32, rad: i32) {
        let tiles = self.tiles();
        for x in -rad..=rad {
            for y in -rad..=rad {
                let wx = cx + x;
                let wy = cy + y;
                if Structs::in_bounds(wx, wy, self.width(), self.height()) && Mathf::within_origin(x as f32, y as f32, rad as f32) {
                    let other = tiles.getn(wx, wy);
                    other.set_block(Blocks::air());
                }
            }
        }
    }

    /// `pathfind(int startX, int startY, int endX, int endY, TileHeuristic th, DistanceHeuristic dh)`
    fn pathfind(&self, start_x: i32, start_y: i32, end_x: i32, end_y: i32, th: &dyn TileHeuristic, dh: DistanceHeuristic) -> Vec<Rc<Tile>> {
        Astar::pathfind_dh(start_x, start_y, end_x, end_y, th, dh, &|tile| Vars::world().get_darkness(tile.x.get() as i32, tile.y.get() as i32) <= 1.0)
    }

    /// `trimDark()`
    fn trim_dark(&self) {
        let tiles = self.tiles();
        let world = Vars::world();
        for tile in tiles.iter() {
            let (tx, ty) = (tile.x.get() as i32, tile.y.get() as i32);
            let mut any = world.get_darkness(tx, ty) > 0.0;
            let mut i = 0;
            while i < 4 && !any {
                let d = Geometry::d4(i);
                any = world.get_darkness(tx + d.x, ty + d.y) > 0.0;
                i += 1;
            }

            if any {
                tile.set_block(tile.floor().wall.get().unwrap());
            }
        }
    }

    /// `inverseFloodFill(Tile start)`
    fn inverse_flood_fill(&self, start: &Rc<Tile>) {
        let tiles = self.tiles();
        let mut used = GridBits::new(tiles.width, tiles.height);

        let mut arr = IntSeq::new();
        arr.add(start.pos());
        while !arr.is_empty() {
            let i = arr.pop();
            let x = arc_core::math::geom::point2::Point2::x_of(i) as i32;
            let y = arc_core::math::geom::point2::Point2::y_of(i) as i32;
            used.set(x, y);
            for point in Geometry::get_d4_points() {
                let newx = x + point.x;
                let newy = y + point.y;
                if tiles.in_(newx, newy) {
                    let child = tiles.getn(newx, newy);
                    let (cx, cy) = (child.x.get() as i32, child.y.get() as i32);
                    if same(child.block(), Blocks::air()) && !used.get(cx, cy) {
                        used.set(cx, cy);
                        arr.add(child.pos());
                    }
                }
            }
        }

        for tile in tiles.iter() {
            let (tx, ty) = (tile.x.get() as i32, tile.y.get() as i32);
            if !used.get(tx, ty) && same(tile.block(), Blocks::air()) {
                tile.set_block(tile.floor().wall.get().unwrap());
            }
        }
    }
}
