// port of: Mindustry-160.8/core/src/mindustry/ai/Astar.java

//! Port notes: the static buffers (`costs`, `rotations`) are kept between calls like the Java statics (thread_local);
//! the queue is created per call with the same comparator (`costs[a] + dh(a, end)`, ties in heap order).

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::math::geom::geometry::{d4, d4x, d4y};
use arc_core::rt::java::float_compare;
use arc_core::struct_::grid_bits::GridBits;
use arc_core::struct_::p_queue::PQueue;
use arc_core::util::structs::Structs;

use crate::vars::Vars;
use crate::world::tile::Tile;

/// `DistanceHeuristic`: `float cost(int x1, int y1, int x2, int y2)`
pub type DistanceHeuristic = fn(i32, i32, i32, i32) -> f32;

/// `TileHeuristic`: `float cost(Tile tile)`, and `cost(Tile from, Tile tile)` (default: `cost(tile)`).
pub trait TileHeuristic {
    fn cost(&self, tile: &Tile) -> f32;

    fn cost_from(&self, _from: &Tile, tile: &Tile) -> f32 {
        self.cost(tile)
    }
}

impl<F: Fn(&Tile) -> f32> TileHeuristic for F {
    fn cost(&self, tile: &Tile) -> f32 {
        self(tile)
    }
}

/// `manhattan`
pub fn manhattan(x1: i32, y1: i32, x2: i32, y2: i32) -> f32 {
    ((x1 - x2).abs() + (y1 - y2).abs()) as f32
}

struct Buffers {
    costs: Rc<RefCell<Vec<f32>>>,
    rotations: Vec<Vec<i8>>,
}

thread_local! {
    static BUFFERS: RefCell<Buffers> = RefCell::new(Buffers { costs: Rc::new(RefCell::new(Vec::new())), rotations: Vec::new() });
}

/// `Astar`
pub struct Astar;

impl Astar {
    /// `pathfind(Tile from, Tile to, TileHeuristic th, Boolf<Tile> passable)`
    pub fn pathfind_tiles(from: &Tile, to: &Tile, th: &dyn TileHeuristic, passable: &dyn Fn(&Tile) -> bool) -> Vec<Rc<Tile>> {
        Self::pathfind_dh(from.x.get() as i32, from.y.get() as i32, to.x.get() as i32, to.y.get() as i32, th, manhattan, passable)
    }

    /// `pathfind(int startX, int startY, int endX, int endY, TileHeuristic th, Boolf<Tile> passable)`
    pub fn pathfind(start_x: i32, start_y: i32, end_x: i32, end_y: i32, th: &dyn TileHeuristic, passable: &dyn Fn(&Tile) -> bool) -> Vec<Rc<Tile>> {
        Self::pathfind_dh(start_x, start_y, end_x, end_y, th, manhattan, passable)
    }

    /// `pathfind(int startX, int startY, int endX, int endY, TileHeuristic th, DistanceHeuristic dh, Boolf<Tile> passable)`
    pub fn pathfind_dh(start_x: i32, start_y: i32, end_x: i32, end_y: i32, th: &dyn TileHeuristic, dh: DistanceHeuristic, passable: &dyn Fn(&Tile) -> bool) -> Vec<Rc<Tile>> {
        let world = Vars::world();
        let tiles = world.tiles();

        let start = tiles.getn(start_x, start_y);
        let end = tiles.getn(end_x, end_y);

        let mut closed = GridBits::new(tiles.width, tiles.height);

        BUFFERS.with(|b| {
            let mut b = b.borrow_mut();
            let n = (tiles.width * tiles.height) as usize;
            {
                let mut costs = b.costs.borrow_mut();
                if costs.len() != n {
                    *costs = vec![0.0; n];
                }
                costs.fill(0.0);
            }
            let (w, h) = (world.width() as usize, world.height() as usize);
            if b.rotations.len() != w || b.rotations.first().map_or(0, |r| r.len()) != h {
                b.rotations = vec![vec![0i8; h]; w];
            }

            let costs = b.costs.clone();
            let (ex, ey) = (end.x.get() as i32, end.y.get() as i32);
            let key = move |a: &Rc<Tile>| costs.borrow()[a.array() as usize] + dh(a.x.get() as i32, a.y.get() as i32, ex, ey);
            let mut queue: PQueue<Rc<Tile>> = PQueue::with_comparator(200 * 200 / 4, Rc::new(move |a: &Rc<Tile>, c: &Rc<Tile>| float_compare(key(a), key(c))));
            queue.add(start.clone());

            let mut found = false;
            while !queue.empty() {
                let next = queue.poll().unwrap();
                let base_cost = b.costs.borrow()[next.array() as usize];
                if Rc::ptr_eq(&next, &end) {
                    found = true;
                    break;
                }
                closed.set(next.x.get() as i32, next.y.get() as i32);
                for point in d4.iter() {
                    let newx = next.x.get() as i32 + point.x;
                    let newy = next.y.get() as i32 + point.y;
                    if Structs::in_bounds(newx, newy, tiles.width, tiles.height) {
                        let child = tiles.getn(newx, newy);
                        if passable(&child) {
                            let new_cost = th.cost_from(&next, &child) + base_cost;
                            let (cx, cy) = (child.x.get() as i32, child.y.get() as i32);
                            if !closed.get(cx, cy) {
                                closed.set(cx, cy);
                                b.rotations[cx as usize][cy as usize] = child.relative_to(next.x.get() as i32, next.y.get() as i32);
                                b.costs.borrow_mut()[child.array() as usize] = new_cost;
                                queue.add(child);
                            }
                        }
                    }
                }
            }

            let mut out = Vec::new();

            if !found {
                return out;
            }

            let mut current = end.clone();
            while !Rc::ptr_eq(&current, &start) {
                out.push(current.clone());

                let rot = b.rotations[current.x.get() as usize][current.y.get() as usize];
                // `d4x[rot]` with a byte index: -1 (no relation) throws in Java
                let r = usize::try_from(rot).unwrap_or_else(|_| panic!("ArrayIndexOutOfBoundsException: Index {rot} out of bounds for length 4"));
                current = tiles.getn(current.x.get() as i32 + d4x[r], current.y.get() as i32 + d4y[r]);
            }

            out.reverse();

            out
        })
    }
}
