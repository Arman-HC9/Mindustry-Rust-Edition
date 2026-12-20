// port of: Mindustry-160.8/core/src/mindustry/entities/comp/PosComp.java

use arc_core::math::geom::position::Position;
use mindustry_attrs::*;

use std::rc::Rc;

use crate::content::blocks::Blocks;
use crate::core::world::World;
use crate::gen_::*;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::floor::Floor;
use crate::world::tile::Tile;

#[implements(Position)]
#[component]
pub struct PosComp {
    #[sync_field(true)]
    #[sync_local]
    x: f32,
    #[sync_field(true)]
    #[sync_local]
    y: f32,
}

impl PosComp {
    /// `set(float x, float y)`
    pub fn set<E: Posc + ?Sized>(this: &E, x: f32, y: f32) {
        this.set_x(x);
        this.set_y(y);
    }

    /// `set(Position pos)`
    pub fn set_pos<E: Posc + ?Sized>(this: &E, pos: &dyn Position) {
        this.set(pos.get_x(), pos.get_y());
    }

    /// `trns(float x, float y)`
    pub fn trns<E: Posc + ?Sized>(this: &E, x: f32, y: f32) {
        this.set(this.x() + x, this.y() + y);
    }

    /// `trns(Position pos)`
    pub fn trns_pos<E: Posc + ?Sized>(this: &E, pos: &dyn Position) {
        this.trns(pos.get_x(), pos.get_y());
    }

    /// `tileX()`
    pub fn tile_x<E: Posc + ?Sized>(this: &E) -> i32 {
        World::to_tile(this.x())
    }

    /// `tileY()`
    pub fn tile_y<E: Posc + ?Sized>(this: &E) -> i32 {
        World::to_tile(this.y())
    }

    /// Returns air if this unit is on a non-air top block.
    /// `floorOn()`
    pub fn floor_on<E: Posc + ?Sized>(this: &E) -> &'static Floor {
        match this.tile_on() {
            Some(tile) if std::ptr::addr_eq(tile.block() as *const dyn BlockT, Blocks::air() as *const dyn BlockT) => tile.floor(),
            _ => Floor::of_block(Blocks::air()),
        }
    }

    /// `blockOn()`
    pub fn block_on<E: Posc + ?Sized>(this: &E) -> &'static dyn BlockT {
        match this.tile_on() {
            None => Blocks::air(),
            Some(tile) => tile.block(),
        }
    }

    /// `buildOn()`
    pub fn build_on<E: Posc + ?Sized>(this: &E) -> Option<Rc<dyn Buildingc>> {
        Vars::world().build_world(this.x(), this.y())
    }

    /// `tileOn()`
    pub fn tile_on<E: Posc + ?Sized>(this: &E) -> Option<Rc<Tile>> {
        Vars::world().tile_world(this.x(), this.y())
    }

    /// `onSolid()`
    pub fn on_solid<E: Posc + ?Sized>(this: &E) -> bool {
        match this.tile_on() {
            None => true,
            Some(tile) => tile.solid(),
        }
    }

    /// `getX()`
    #[iface(Position)]
    pub fn get_x<E: Posc + ?Sized>(this: &E) -> f32 {
        this.x()
    }

    /// `getY()`
    #[iface(Position)]
    pub fn get_y<E: Posc + ?Sized>(this: &E) -> f32 {
        this.y()
    }
}
