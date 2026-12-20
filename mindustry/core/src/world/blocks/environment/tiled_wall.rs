// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/TiledWall.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::world::tile::Tile;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::environment::static_wall::StaticWall;

/// `TiledWall`
pub struct TiledWall {
    pub static_wall: StaticWall,
    pub max_size: Cell<i32>,
    /// `sizedRegions[size][variant][x][y]`
    pub sized_regions: RefCell<Vec<Vec<Vec<Vec<TextureRegion>>>>>,
}

impl std::ops::Deref for TiledWall {
    type Target = StaticWall;

    fn deref(&self) -> &StaticWall {
        &self.static_wall
    }
}

crate::impl_content!(TiledWall, static_wall, TiledWall::VT, unlockable);
crate::impl_block!(TiledWall, TiledWall::BVT);

impl TiledWall {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.TiledWall", load: Self::load_tiled, ..StaticWall::VT };
    pub const BVT: BlockVt = BlockVt { block_changed: Self::block_changed_vt, draw_base: Self::draw_base_tiled, ..StaticWall::BVT };

    /// The fields and the constructor body of `TiledWall(String name)`.
    pub fn new_part(name: &str) -> TiledWall {
        
        TiledWall {
            static_wall: StaticWall::new_part(name),
            max_size: Cell::new(3),
            sized_regions: RefCell::new(Vec::new()),
        }
    }

    /// `TiledWall(String name)`
    pub fn new(name: &str) -> &'static TiledWall {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }

    /// The fields and the constructor body of `TiledWall(String name, int variants, int maxSize)`.
    pub fn new_part_variants_max_size(name: &str, variants: i32, max_size: i32) -> TiledWall {
        let this = TiledWall {
            static_wall: StaticWall::new_part(name),
            max_size: Cell::new(3),
            sized_regions: RefCell::new(Vec::new()),
        };
        this.variants.set(variants);
        this.max_size.set(max_size);
        this
    }

    /// `TiledWall(String name, int variants, int maxSize)`
    pub fn new_variants_max_size(name: &str, variants: i32, max_size: i32) -> &'static TiledWall {
        let b = leak(Self::new_part_variants_max_size(name, variants, max_size));
        Block::init(b);
        b
    }
}

impl TiledWall {
    fn of(f: &dyn crate::world::block::BlockT) -> &TiledWall {
        (f as &dyn crate::ctype::content::ContentT).find_class::<TiledWall>().expect("ClassCastException: not a TiledWall")
    }

    /// `load()`
    fn load_tiled(this: &dyn crate::ctype::content::ContentT) {
        StaticWall::load_static_wall(this);
        Self::load_sized(this);
    }

    /// `blockChanged(Tile tile)`
    fn block_changed_vt(this: &dyn crate::world::block::BlockT, tile: &Rc<Tile>) {
        use crate::gen_::TiledState;
        if crate::vars::Vars::headless() {
            return;
        }

        let t = Self::of(this);
        let world = crate::vars::Vars::world();
        if !world.is_generating() && TiledState::changes(Self::state(tile)) != world.tile_changes.get() {
            t.scan(tile);
        }
    }

    /// `drawBase(Tile tile)`
    fn draw_base_tiled(this: &dyn crate::world::block::BlockT, tile: &Rc<Tile>) {
        let t = Self::of(this);
        t.draw_tiled(tile, crate::vars::Vars::world().tile_changes.get(), StaticWall::variant);
    }
    /// `scan(Tile tile)`
    fn scan(&self, tile: &Rc<Tile>) {
        use crate::gen_::TiledState;
        let world = crate::vars::Vars::world();
        // max size possible
        let mut size = self.max_size.get();
        let changes = world.tile_changes.get();
        
        // scan to the top right for the biggest size possible
        // (the bound `size` is re-read on every iteration, as in Java)
        let mut cx = 0;
        while cx < size {
            let mut cy = 0;
            while cy < size {
                let other = tile.nearby(cx, cy);
                if other.as_ref().is_none_or(|o| !std::ptr::addr_eq(o.block() as *const dyn crate::world::block::BlockT, self.this() as *const dyn crate::world::block::BlockT) || TiledState::changes(Self::state(o)) == changes) {
                    let max = cx.max(cy);
                    size = max.min(size);
                    size = max.min(size);
                }
                cy += 1;
            }
            cx += 1;
        }

        // assign roots based on max value
        for cx in 0..size {
            for cy in 0..size {
                let Some(other) = tile.nearby(cx, cy) else { continue };
                let other_state = Self::state(&other);

                if !crate::vars::Vars::headless() && TiledState::changes(other_state) != 0 {
                    if let Some(other_root) = other.nearby(-TiledState::x(other_state), -TiledState::y(other_state)) {
                        arc_core::rt::main_post::post(move || crate::vars::Vars::renderer().blocks.floor.recache_tile(&other_root));
                    }
                }

                // mark as updated
                world.tiles.borrow().set_tmp_block_state(other.array(), TiledState::get(cx, cy, size, changes));
                if !crate::vars::Vars::headless() && other_state != 0 {
                    let o = other.clone();
                    arc_core::rt::main_post::post(move || crate::vars::Vars::renderer().blocks.floor.recache_tile(&o));
                }
            }
        }
    }

    /// `state(Tile tile)`
    fn state(tile: &Rc<Tile>) -> i64 {
        crate::vars::Vars::world().tiles.borrow().get_tmp_block_state(tile.array())
    }

    /// The `load()` body: the sized regions
    fn load_sized(this: &dyn crate::ctype::content::ContentT) {
        let t = (this as &dyn crate::ctype::content::ContentT).find_class::<TiledWall>().expect("TiledWall");
        let max_size = t.max_size.get();
        let nv = t.variants.get().max(1);
        let mut sized: Vec<Vec<Vec<Vec<TextureRegion>>>> = vec![Vec::new(); (max_size + 1) as usize];
        for size in 1..=max_size {
            let mut per_variant = Vec::new();
            for v in 0..nv {
                let mut base = Core::atlas().find(&format!("{}-{}-{}", t.name, size, v));
                let mut actual_size = size;
                if !base.found() {
                    base = Core::atlas().find(&format!("{}-{}", t.name, size));
                }
                if !base.found() {
                    actual_size = 1; // the 1x1 sprite should not be split like a larger region
                    base = t.region.borrow().clone();
                }
                per_variant.push(base.split(base.width / actual_size, base.height / actual_size).unwrap_or_default());
            }
            sized[size as usize] = per_variant;
        }
        *t.sized_regions.borrow_mut() = sized;
    }

    /// The shared tail of `drawMain`/`drawBase`.
    fn draw_tiled(&self, tile: &Rc<Tile>, changes: i32, variant: impl Fn(i32, i32, i32) -> i32) {
        use crate::gen_::TiledState;
        let mut state = Self::state(tile);
        // stale state, start scanning.
        if TiledState::changes(state) != changes {
            self.scan(tile);
            // state has most likely updated
            state = Self::state(tile);
        }

        let size = TiledState::size(state).clamp(1, self.max_size.get());
        let (cx, cy) = (TiledState::x(state), TiledState::y(state));
        let variant = variant(tile.x.get() as i32 - cx, tile.y.get() as i32 - cy, self.variants.get());

        let sized = self.sized_regions.borrow();
        let regions = &sized[size as usize][variant as usize];

        Draw::rect_region(&regions[cx.clamp(0, regions.len() as i32 - 1) as usize][(size - 1 - cy).clamp(0, regions[0].len() as i32 - 1) as usize], tile.worldx(), tile.worldy());
    }
}
