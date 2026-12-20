// port of: Mindustry-160.8/core/src/mindustry/editor/DrawOperation.java

use std::cell::RefCell;

use crate::gen_::{TileOp, TileOpData};
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::floor::Floor;
use crate::world::tile::Tile;
use crate::game::team::Team;
use std::rc::Rc;

/// `TileOpStruct`: read by the struct generator (`gen_::TileOp`).
#[cfg(any())]
#[struct_]
struct TileOpStruct {
    #[struct_field(14)]
    x: i32,
    #[struct_field(14)]
    y: i32,
    #[struct_field(3)]
    type_: i32,
    value: i32,
}

/// `TileOpDataStruct`: read by the struct generator (`gen_::TileOpData`).
#[cfg(any())]
#[struct_]
struct TileOpDataStruct {
    data: i8,
    floor_data: i8,
    overlay_data: i8,
}

/// `DrawOperation`
pub struct DrawOperation {
    array: RefCell<Vec<i64>>,
}

impl DrawOperation {
    pub const opFloor: i8 = 0;
    pub const opBlock: i8 = 1;
    pub const opRotation: i8 = 2;
    pub const opTeam: i8 = 3;
    pub const opOverlay: i8 = 4;
    /// overlay/floor/data field
    pub const opData: i8 = 5;
    /// extraData
    pub const opDataExtra: i8 = 6;

    /// `DrawOperation()`
    pub fn new() -> DrawOperation {
        DrawOperation { array: RefCell::new(Vec::new()) }
    }

    /// `isEmpty()`
    pub fn is_empty(&self) -> bool {
        self.array.borrow().is_empty()
    }

    /// `size`
    pub fn size(&self) -> i32 {
        self.array.borrow().len() as i32
    }

    /// `remove(int amount)`
    pub fn remove(&self, amount: i32) {
        let mut a = self.array.borrow_mut();
        let n = (a.len() as i32 - amount).max(0) as usize;
        a.truncate(n);
    }

    /// `addOperation(long op)`
    pub fn add_operation(&self, op: i64) {
        self.array.borrow_mut().push(op);
    }

    /// `undo()`
    pub fn undo(&self) {
        let n = self.array.borrow().len();
        for i in (0..n).rev() {
            self.update_tile(i);
        }
    }

    /// `redo()`
    pub fn redo(&self) {
        let n = self.array.borrow().len();
        for i in 0..n {
            self.update_tile(i);
        }
    }

    fn update_tile(&self, i: usize) {
        let l = self.array.borrow()[i];
        let editor = Vars::editor();
        let tile = editor.tile(TileOp::x(l), TileOp::y(l));
        let new = TileOp::get(TileOp::x(l), TileOp::y(l), TileOp::type_(l), Self::get_tile(&tile, TileOp::type_(l)));
        self.array.borrow_mut()[i] = new;
        Self::set_tile(&tile, TileOp::type_(l), TileOp::value(l));
    }

    /// `getTile(Tile tile, int type)`
    pub fn get_tile(tile: &Rc<Tile>, type_: i32) -> i32 {
        match type_ as i8 {
            Self::opFloor => tile.floor_id() as i32,
            Self::opOverlay => tile.overlay_id() as i32,
            Self::opBlock => tile.block_id() as i32,
            Self::opRotation => tile.build().map_or(0, |b| b.rotation() as i8 as i32),
            Self::opTeam => tile.get_team_id(),
            Self::opData => TileOpData::get(tile.data.get(), tile.floor_data.get(), tile.overlay_data.get()),
            Self::opDataExtra => tile.extra_data.get(),
            _ => panic!("IllegalArgumentException: Invalid type."),
        }
    }

    /// `setTile(Tile tile, int type, int to)`
    pub fn set_tile(tile: &Rc<Tile>, type_: i32, to: i32) {
        let editor = Vars::editor();
        let t = type_ as i8;
        if t == Self::opBlock || t == Self::opTeam || t == Self::opRotation {
            tile.get_linked_tiles(|t| {
                editor.renderer.update_block_tile(&t);
                editor.renderer.update_static(t.xi(), t.yi());
            });
        } else {
            editor.renderer.update_static(tile.xi(), tile.yi());
        }

        editor.load(|| match t {
            Self::opFloor => {
                let b = Vars::content().block(to);
                if (b as &dyn crate::ctype::content::ContentT).find_class::<Floor>().is_some() {
                    tile.set_floor(b);
                }
            }
            Self::opOverlay => {
                let b = Vars::content().block(to);
                if (b as &dyn crate::ctype::content::ContentT).find_class::<Floor>().is_some() {
                    tile.set_overlay(b);
                }
            }
            Self::opBlock => {
                let block: &'static dyn BlockT = Vars::content().block(to);
                let rot = tile.build().map_or(0, |b| b.rotation());
                tile.set_block_rot(block, tile.team(), rot);
                if let Some(b) = tile.build() {
                    b.set_enabled(true);
                }
            }
            Self::opRotation => {
                if let Some(b) = tile.build() {
                    b.set_rotation(to);
                }
            }
            Self::opTeam => tile.set_team(Team::get(to)),
            Self::opData => {
                tile.data.set(TileOpData::data(to));
                tile.floor_data.set(TileOpData::floor_data(to));
                tile.overlay_data.set(TileOpData::overlay_data(to));
            }
            Self::opDataExtra => tile.extra_data.set(to),
            _ => {}
        });

        if t == Self::opBlock || t == Self::opTeam || t == Self::opRotation {
            tile.get_linked_tiles(|t| {
                editor.renderer.update_block_tile(&t);
                editor.renderer.update_static(t.xi(), t.yi());
            });
        }
    }
}

impl Default for DrawOperation {
    fn default() -> Self {
        Self::new()
    }
}
