// port of: Mindustry-160.8/core/src/mindustry/entities/units/BuildPlan.java

//! Port notes: plans are shared and mutated in place (builder queues, input selections): they are used as
//! `Rc<BuildPlan>` with `Cell`/`RefCell` fields. `toString` prints arrays in `config` as `Type[]` (the Java identity
//! hash of an array is not reproducible).

use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::Rc;

use arc_core::math::geom::point2::Point2;
use arc_core::math::geom::position::Position;
use arc_core::math::geom::quad_tree::QuadTreeObject;
use arc_core::math::geom::rect::Rect;

use crate::content::blocks::Blocks;
use crate::ctype::content::ContentT;
use crate::game::team::Team;
use crate::gen_::Buildingc;
use crate::io::type_io::JObj;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::tile::Tile;

fn same(a: &'static dyn BlockT, b: &'static dyn BlockT) -> bool {
    std::ptr::addr_eq(a as *const dyn BlockT, b as *const dyn BlockT)
}

/// Class for storing build plans. Can be either a place or remove plan.
#[derive(Default)]
pub struct BuildPlan {
    /// Position and rotation of this plan.
    pub x: Cell<i32>,
    pub y: Cell<i32>,
    pub rotation: Cell<i32>,
    /// Block being placed. If null, this is a breaking plan.
    pub block: Cell<Option<&'static dyn BlockT>>,
    /// Whether this is a break plan.
    pub breaking: Cell<bool>,
    /// Config int. Not used unless hasConfig is true.
    pub config: RefCell<Option<JObj>>,
    /// Last progress.
    pub progress: Cell<f32>,
    /// Whether construction has started for this plan.
    pub initialized: Cell<bool>,
    pub stuck: Cell<bool>,
    pub cached_valid: Cell<bool>,
    /// If true, this plan is in the world. If false, it is being rendered in a schematic.
    pub world_context: Cell<bool>,
    /// Visual scale. Used only for rendering.
    pub anim_scale: Cell<f32>,
    /// Schematic previews: `tile()` returns the shared empty tile (the anonymous subclass of `Schematics.getBuffer`).
    pub preview: Cell<bool>,
}

impl BuildPlan {
    /// This creates a build plan.
    /// `BuildPlan(int x, int y, int rotation, Block block)`
    pub fn new(x: i32, y: i32, rotation: i32, block: Option<&'static dyn BlockT>) -> BuildPlan {
        let p = BuildPlan::new_empty();
        p.x.set(x);
        p.y.set(y);
        if let Some(b) = block {
            p.rotation.set(b.plan_rotation(rotation));
        }
        p.block.set(block);
        p.breaking.set(false);
        p
    }

    /// This creates a build plan with a config.
    /// `BuildPlan(int x, int y, int rotation, Block block, Object config)`
    pub fn new_config(x: i32, y: i32, rotation: i32, block: Option<&'static dyn BlockT>, config: Option<JObj>) -> BuildPlan {
        let p = Self::new(x, y, rotation, block);
        *p.config.borrow_mut() = config;
        p
    }

    /// This creates a remove plan.
    /// `BuildPlan(int x, int y)`
    pub fn new_remove(x: i32, y: i32) -> BuildPlan {
        let p = BuildPlan::new_empty();
        p.x.set(x);
        p.y.set(y);
        p.rotation.set(-1);
        let tile = Vars::world().tile(x, y).unwrap_or_else(|| panic!("NullPointerException: no tile at {x}, {y}"));
        p.block.set(Some(tile.block()));
        p.breaking.set(true);
        p
    }

    /// `BuildPlan()`
    pub fn new_empty() -> BuildPlan {
        BuildPlan { world_context: Cell::new(true), ..Default::default() }
    }

    /// `placeable(Team team)`
    pub fn placeable(&self, team: &'static Team) -> bool {
        crate::world::build_::Build::valid_place(self.block.get().expect("NullPointerException: block"), team, self.x.get(), self.y.get(), self.rotation.get())
    }

    /// `isRotation(Team team)`
    pub fn is_rotation(&self, team: &'static Team) -> bool {
        if self.breaking.get() {
            return false;
        }
        let Some(tile) = self.tile() else { return false };
        std::ptr::eq(tile.team(), team)
            && self.block.get().is_some_and(|b| same(tile.block(), b))
            && tile.build().is_some_and(|b| b.rotation() != self.rotation.get())
    }

    /// `isDerelictRepair()`
    pub fn is_derelict_repair(&self) -> bool {
        if self.breaking.get() || !Vars::state().rules.derelict_repair {
            return false;
        }
        let Some(tile) = self.tile() else { return false };
        std::ptr::eq(tile.team(), Team::derelict()) && self.block.get().is_some_and(|b| same(tile.block(), b)) && tile.build().is_some()
    }

    /// `samePos(BuildPlan other)`
    pub fn same_pos(&self, other: &BuildPlan) -> bool {
        self.x.get() == other.x.get() && self.y.get() == other.y.get()
    }

    /// Transforms the internal position of this config using the specified function, and return the result.
    /// `pointConfig(Block block, Object config, Cons<Point2> cons)`
    pub fn point_config_of(block: Option<&'static dyn BlockT>, config: Option<JObj>, cons: &mut dyn FnMut(&mut Point2)) -> Option<JObj> {
        match config {
            Some(JObj::Point2(point)) => {
                let mut p = point.cpy();
                cons(&mut p);
                Some(JObj::Point2(p))
            }
            Some(JObj::Point2Array(points)) => Some(JObj::Point2Array(
                points
                    .iter()
                    .map(|p| {
                        let mut r = p.cpy();
                        cons(&mut r);
                        r
                    })
                    .collect(),
            )),
            config => match block {
                Some(b) => b.point_config(config, cons),
                None => config,
            },
        }
    }

    /// Transforms the internal position of this config using the specified function.
    /// `pointConfig(Cons<Point2> cons)`
    pub fn point_config(&self, cons: &mut dyn FnMut(&mut Point2)) {
        let config = self.config.borrow_mut().take();
        let result = Self::point_config_of(self.block.get(), config, cons);
        *self.config.borrow_mut() = result;
    }

    /// `copy()`
    pub fn copy(&self) -> BuildPlan {
        let copy = BuildPlan::new_empty();
        copy.x.set(self.x.get());
        copy.y.set(self.y.get());
        copy.rotation.set(self.rotation.get());
        copy.block.set(self.block.get());
        copy.breaking.set(self.breaking.get());
        *copy.config.borrow_mut() = self.config.borrow().clone();
        copy.progress.set(self.progress.get());
        copy.initialized.set(self.initialized.get());
        copy.anim_scale.set(self.anim_scale.get());
        copy
    }

    /// `bounds(Rect rect)`
    pub fn bounds<'a>(&self, rect: &'a mut Rect) -> &'a mut Rect {
        if self.breaking.get() {
            rect.set(-100.0, -100.0, 0.0, 0.0)
        } else {
            self.block().bounds(self.x.get(), self.y.get(), rect)
        }
    }

    /// `set(int x, int y, int rotation, Block block)`
    pub fn set(&self, x: i32, y: i32, rotation: i32, block: Option<&'static dyn BlockT>) -> &Self {
        self.x.set(x);
        self.y.set(y);
        if let Some(b) = block {
            self.rotation.set(b.plan_rotation(rotation));
        }
        self.block.set(block);
        self.breaking.set(false);
        self
    }

    /// `block` (NullPointerException when unset, as in Java)
    pub fn block(&self) -> &'static dyn BlockT {
        self.block.get().unwrap_or_else(|| panic!("NullPointerException: BuildPlan.block is null"))
    }

    /// `drawx()`
    pub fn drawx(&self) -> f32 {
        (self.x.get() * Vars::tilesize) as f32 + self.block.get().map_or(0.0, |b| b.offset.get())
    }

    /// `drawy()`
    pub fn drawy(&self) -> f32 {
        (self.y.get() * Vars::tilesize) as f32 + self.block.get().map_or(0.0, |b| b.offset.get())
    }

    /// `isDone()`
    pub fn is_done(&self) -> bool {
        let Some(tile) = Vars::world().tile(self.x.get(), self.y.get()) else { return true };
        let tblock = tile.block();
        if self.breaking.get() {
            same(tblock, Blocks::air()) || same(tblock, tile.floor())
        } else {
            self.block.get().is_some_and(|b| same(tblock, b)) && tile.build().is_none_or(|b| b.rotation() == self.rotation.get())
        }
    }

    /// `tile()`
    pub fn tile(&self) -> Option<Rc<Tile>> {
        if self.preview.get() {
            // fake tile to return for previews to work properly
            let empty = Vars::empty_tile()?;
            empty.x.set(self.x.get() as i16);
            empty.y.set(self.y.get() as i16);
            return Some(empty);
        }
        Vars::world().tile(self.x.get(), self.y.get())
    }

    /// `build()`
    pub fn build(&self) -> Option<Rc<dyn Buildingc>> {
        Vars::world().build(self.x.get(), self.y.get())
    }
}

impl QuadTreeObject for BuildPlan {
    fn hitbox(&self, out: &mut Rect) {
        let ts = Vars::tilesize as f32;
        match self.block.get() {
            Some(b) => {
                out.set_centered(self.x.get() as f32 * ts + b.offset.get(), self.y.get() as f32 * ts + b.offset.get(), (b.size.get() * Vars::tilesize) as f32);
            }
            None => {
                out.set_centered(self.x.get() as f32 * ts, self.y.get() as f32 * ts, ts);
            }
        }
    }
}

impl Position for BuildPlan {
    fn get_x(&self) -> f32 {
        self.drawx()
    }

    fn get_y(&self) -> f32 {
        self.drawy()
    }
}

impl fmt::Display for BuildPlan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let block = match self.block.get() {
            Some(b) => (b as &dyn ContentT).to_string(),
            None => "null".into(),
        };
        let config = match &*self.config.borrow() {
            Some(c) => c.java_to_string(),
            None => "null".into(),
        };
        write!(
            f,
            "BuildPlan{{x={}, y={}, rotation={}, block={}, breaking={}, progress={}, initialized={}, config={}}}",
            self.x.get(),
            self.y.get(),
            self.rotation.get(),
            block,
            self.breaking.get(),
            arc_core::rt::java::float_to_string(self.progress.get()),
            self.initialized.get(),
            config
        )
    }
}
