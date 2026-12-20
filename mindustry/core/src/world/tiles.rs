// port of: Mindustry-160.8/core/src/mindustry/world/Tiles.java


//! Port notes: tiles are shared `Rc<Tile>` (a building and the tiles of a multiblock refer to them). A tile and its
//! building refer to each other; dropping the container clears the tiles' buildings to break the cycle (the Java
//! garbage collector's job).

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::math::geom::point2::Point2;
use arc_core::math::mathf::Mathf;

use crate::world::tile::Tile;

/// A tile container.
pub struct Tiles {
    pub width: i32,
    pub height: i32,
    pub(crate) array: RefCell<Vec<Option<Rc<Tile>>>>,
    /// the puddles by tile array index
    puddles: RefCell<Vec<Option<Rc<dyn crate::gen_::Puddlec>>>>,
    /// the fires by tile array index
    fires: RefCell<Vec<Option<Rc<dyn crate::gen_::Firec>>>>,
    pub tmp_floor_state: RefCell<Option<Vec<i64>>>,
    pub tmp_block_state: RefCell<Option<Vec<i64>>>,
}

impl Drop for Tiles {
    fn drop(&mut self) {
        for t in self.array.get_mut().iter().flatten() {
            t.build.borrow_mut().take();
        }
    }
}

impl Tiles {
    /// `Tiles(int width, int height)`
    pub fn new(width: i32, height: i32) -> Tiles {
        Tiles {
            array: RefCell::new(vec![None; (width * height) as usize]),
            width,
            height,
            puddles: RefCell::new(vec![None; (width * height) as usize]),
            fires: RefCell::new(vec![None; (width * height) as usize]),
            tmp_floor_state: RefCell::new(None),
            tmp_block_state: RefCell::new(None),
        }
    }

    /// `getPuddle(int pos)`
    pub fn get_puddle(&self, pos: i32) -> Option<Rc<dyn crate::gen_::Puddlec>> {
        self.puddles.borrow()[pos as usize].clone()
    }

    /// `setPuddle(int pos, Puddle p)`
    pub fn set_puddle(&self, pos: i32, p: Option<Rc<dyn crate::gen_::Puddlec>>) {
        self.puddles.borrow_mut()[pos as usize] = p;
    }

    /// `getFire(int pos)`
    pub fn get_fire(&self, pos: i32) -> Option<Rc<dyn crate::gen_::Firec>> {
        self.fires.borrow()[pos as usize].clone()
    }

    /// `setFire(int pos, Fire f)`
    pub fn set_fire(&self, pos: i32, f: Option<Rc<dyn crate::gen_::Firec>>) {
        self.fires.borrow_mut()[pos as usize] = f;
    }

    fn len(&self) -> usize {
        self.array.borrow().len()
    }

    /// `getTmpFloorState(int pos)`
    pub fn get_tmp_floor_state(&self, pos: i32) -> i64 {
        self.tmp_floor_state.borrow().as_ref().map_or(0, |a| a[pos as usize])
    }

    /// `setTmpFloorState(int pos, long value)`
    pub fn set_tmp_floor_state(&self, pos: i32, value: i64) {
        let len = self.len();
        let mut s = self.tmp_floor_state.borrow_mut();
        if s.as_ref().is_none_or(|a| a.len() != len) {
            *s = Some(vec![0; len]);
        }
        s.as_mut().unwrap()[pos as usize] = value;
    }

    /// `getTmpBlockState(int pos)`
    pub fn get_tmp_block_state(&self, pos: i32) -> i64 {
        self.tmp_block_state.borrow().as_ref().map_or(0, |a| a[pos as usize])
    }

    /// `setTmpBlockState(int pos, long value)`
    pub fn set_tmp_block_state(&self, pos: i32, value: i64) {
        let len = self.len();
        let mut s = self.tmp_block_state.borrow_mut();
        if s.as_ref().is_none_or(|a| a.len() != len) {
            *s = Some(vec![0; len]);
        }
        s.as_mut().unwrap()[pos as usize] = value;
    }

    /// `each(Intc2 cons)`
    pub fn each(&self, mut cons: impl FnMut(i32, i32)) {
        for x in 0..self.width {
            for y in 0..self.height {
                cons(x, y);
            }
        }
    }

    /// fills this tile set with empty air tiles.
    pub fn fill(&self) {
        let len = self.len();
        for i in 0..len {
            let t = Tile::new(i as i32 % self.width, i as i32 / self.width);
            self.array.borrow_mut()[i] = Some(t);
        }
    }

    /// set a tile at a position; does not range-check. use with caution.
    pub fn set(&self, x: i32, y: i32, tile: Rc<Tile>) {
        self.array.borrow_mut()[(y * self.width + x) as usize] = Some(tile);
    }

    /// set a tile at a raw array position; used for fast iteration / 1-D for-loops
    pub fn seti(&self, i: i32, tile: Rc<Tile>) {
        self.array.borrow_mut()[i as usize] = Some(tile);
    }

    /// `in(int x, int y)`: whether these coordinates are in bounds
    pub fn in_(&self, x: i32, y: i32) -> bool {
        x >= 0 && x < self.width && y >= 0 && y < self.height
    }

    /// a tile at coordinates, or null if out of bounds
    pub fn get(&self, x: i32, y: i32) -> Option<Rc<Tile>> {
        if x < 0 || x >= self.width || y < 0 || y >= self.height {
            None
        } else {
            self.array.borrow()[(y * self.width + x) as usize].clone()
        }
    }

    /// a tile at coordinates; throws an exception if out of bounds
    pub fn getn(&self, x: i32, y: i32) -> Rc<Tile> {
        if x < 0 || x >= self.width || y < 0 || y >= self.height {
            panic!("IllegalArgumentException: {}, {} out of bounds: width={}, height={}", x, y, self.width, self.height);
        }
        self.array.borrow()[(y * self.width + x) as usize].clone().expect("NullPointerException")
    }

    /// a tile at coordinates, clamped.
    pub fn getc(&self, x: i32, y: i32) -> Rc<Tile> {
        let x = Mathf::clamp_int(x, 0, self.width - 1);
        let y = Mathf::clamp_int(y, 0, self.height - 1);
        self.array.borrow()[(y * self.width + x) as usize].clone().expect("NullPointerException")
    }

    /// a tile at an iteration index [0, width * height]
    pub fn geti(&self, idx: i32) -> Option<Rc<Tile>> {
        self.array.borrow()[idx as usize].clone()
    }

    /// a tile at an int position (not equivalent to geti)
    pub fn getp(&self, pos: i32) -> Option<Rc<Tile>> {
        self.get(Point2::x_of(pos) as i32, Point2::y_of(pos) as i32)
    }

    /// `eachTile(Cons<Tile> cons)`
    pub fn each_tile(&self, mut cons: impl FnMut(&Rc<Tile>)) {
        for t in self.iter() {
            cons(&t);
        }
    }

    /// `iterator()`: the tiles in array order (a snapshot of each element when reached, like the Java iterator).
    pub fn iter(&self) -> impl Iterator<Item = Rc<Tile>> + '_ {
        (0..self.len()).map(move |i| self.array.borrow()[i].clone().expect("NullPointerException"))
    }
}
