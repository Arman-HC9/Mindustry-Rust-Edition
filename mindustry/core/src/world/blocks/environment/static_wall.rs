// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/StaticWall.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::world::tile::Tile;

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::environment::prop::Prop;

/// `StaticWall`
#[mindustry_attrs::loads]
pub struct StaticWall {
    pub prop: Prop,
    #[load("@-large")]
    pub large: RefCell<TextureRegion>,
    /// If true, this wall uses autotiling; variants are not supported. See https://github.com/GglLfr/tile-gen
    pub autotile: Cell<bool>,
    /// If >1, the middle region of the autotile has random variants.
    pub autotile_mid_variants: Cell<i32>,
    pub split: RefCell<Vec<Vec<TextureRegion>>>,
    pub autotile_regions: RefCell<Vec<TextureRegion>>,
    pub autotile_mid_regions: RefCell<Vec<TextureRegion>>,
    /// The class table of the overridable `checkAutotileSame` (ColoredWall, TiledWall...).
    pub swvt: Cell<&'static StaticWallVt>,
}

/// The methods of `StaticWall` that subclasses override.
pub struct StaticWallVt {
    /// `checkAutotileSame(Tile tile, Tile other)`
    pub check_autotile_same: fn(&StaticWall, &Rc<Tile>, Option<&Rc<Tile>>) -> bool,
}

impl std::ops::Deref for StaticWall {
    type Target = Prop;

    fn deref(&self) -> &Prop {
        &self.prop
    }
}

crate::impl_content!(StaticWall, prop, StaticWall::VT, unlockable);
crate::impl_block!(StaticWall, StaticWall::BVT);

impl StaticWall {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.StaticWall", load: Self::load_static_wall, ..Prop::VT };
    pub const BVT: BlockVt = BlockVt { draw_base: Self::draw_base_vt, can_replace: Self::can_replace_vt, ..Prop::BVT };
    pub const SWVT: StaticWallVt = StaticWallVt { check_autotile_same: Self::check_autotile_same_wall };

    /// The fields and the constructor body of `StaticWall(String name)`.
    pub fn new_part(name: &str) -> StaticWall {
        let this = StaticWall {
            prop: Prop::new_part(name),
            large: RefCell::new(Default::default()),
            autotile: Cell::new(false),
            autotile_mid_variants: Cell::new(1),
            split: RefCell::new(Vec::new()),
            autotile_regions: RefCell::new(Vec::new()),
            autotile_mid_regions: RefCell::new(Vec::new()),
            swvt: Cell::new(&Self::SWVT),
        };
        this.breakable.set(false);
        this.always_replace.set(false);
        this.unit_move_breakable.set(false);
        this.solid.set(true);
        this.variants.set(2);
        this.cache_layer.set(crate::graphics::cache_layer::CacheLayer::walls_opt());
        this.allow_rectangle_placement.set(true);
        this.place_effect.set(crate::content::fx::Fx::rotate_block().this());
        this.instant_build.set(true);
        this.ignore_build_darkness.set(true);
        this.placeable_liquid.set(true);
        this
    }

    /// `StaticWall(String name)`
    pub fn new(name: &str) -> &'static StaticWall {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl StaticWall {
    /// `(StaticWall)block`
    pub fn of(this: &dyn crate::ctype::content::ContentT) -> &StaticWall {
        this.find_class::<StaticWall>().expect("ClassCastException: not a StaticWall")
    }

    /// `drawBase(Tile tile)`
    fn draw_base_vt(this: &dyn crate::world::block::BlockT, tile: &Rc<Tile>) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::mathf::Mathf;
        let w = Self::of(this as &dyn crate::ctype::content::ContentT);
        if w.autotile.get() {
            let mut bits = 0usize;

            for i in 0..8 {
                let other = tile.nearby_point(arc_core::math::geom::geometry::Geometry::d8(i));
                if w.check_autotile_same(tile, other.as_ref()) {
                    bits |= 1 << i;
                }
            }

            let bit = crate::world::blocks::tile_bitmask::TileBitmask::values[bits];

            let mid = w.autotile_mid_regions.borrow();
            let region = if bit == 13 && w.autotile_mid_variants.get() > 1 {
                mid[Self::variant(tile.x.get() as i32, tile.y.get() as i32, mid.len() as i32) as usize].clone()
            } else {
                w.autotile_regions.borrow()[bit as usize].clone()
            };

            Draw::rect_region(&region, tile.worldx(), tile.worldy());
        } else {
            let rx = tile.x.get() as i32 / 2 * 2;
            let ry = tile.y.get() as i32 / 2 * 2;

            let split = w.split.borrow();
            if arc_core::core::Core::atlas().is_found(&w.large.borrow())
                && w.eq(rx, ry)
                && Mathf::random_seed(arc_core::math::geom::point2::Point2::pack(rx, ry) as i64) < 0.5
                && split.len() >= 2
                && split[0].len() >= 2
            {
                Draw::rect_region(&split[(tile.x.get() as i32 % 2) as usize][(1 - tile.y.get() as i32 % 2) as usize], tile.worldx(), tile.worldy());
            } else if w.variants.get() > 0 {
                let vr = w.variant_regions.borrow();
                Draw::rect_region(&vr[Mathf::random_seed_int(tile.pos() as i64, 0, 0.max(vr.len() as i32 - 1)) as usize], tile.worldx(), tile.worldy());
            } else {
                Draw::rect_region(&w.region.borrow(), tile.worldx(), tile.worldy());
            }
        }

        // draw ore on top
        if tile.overlay().wall_ore.get() {
            tile.overlay().draw_base(tile);
        }
    }

    /// `variant(int x, int y, int max)`
    pub fn variant(x: i32, y: i32, max: i32) -> i32 {
        arc_core::math::mathf::Mathf::random_seed_int(arc_core::math::geom::point2::Point2::pack(x, y) as i64, 0, 0.max(max - 1))
    }

    /// `checkAutotileSame(Tile tile, Tile other)`
    pub fn check_autotile_same(&self, tile: &Rc<Tile>, other: Option<&Rc<Tile>>) -> bool {
        (self.swvt.get().check_autotile_same)(self, tile, other)
    }

    /// `checkAutotileSame(Tile tile, Tile other)` of StaticWall itself
    pub fn check_autotile_same_wall(&self, _tile: &Rc<Tile>, other: Option<&Rc<Tile>>) -> bool {
        other.is_some_and(|o| std::ptr::addr_eq(o.block() as *const dyn crate::world::block::BlockT, self.this() as *const dyn crate::world::block::BlockT))
    }

    /// `load()`
    pub fn load_static_wall(this: &dyn crate::ctype::content::ContentT) {
        (Prop::VT.load)(this);
        let w = Self::of(this);
        let size = w.large.borrow().width / 2;
        if let Some(split) = w.large.borrow().split(size, size) {
            let scl = w.region.borrow().scale;
            let mut split = split;
            for arr in split.iter_mut() {
                for reg in arr.iter_mut() {
                    reg.scale = scl;
                }
            }
            *w.split.borrow_mut() = split;
        }

        if w.autotile.get() {
            *w.autotile_regions.borrow_mut() = crate::world::blocks::tile_bitmask::TileBitmask::load(&w.name);

            if w.autotile_mid_variants.get() > 1 {
                let n = w.autotile_mid_variants.get();
                *w.autotile_mid_regions.borrow_mut() = (0..n)
                    .map(|i| arc_core::core::Core::atlas().find(&if i == 0 { format!("{}-13", w.name) } else { format!("{}-mid-{}", w.name, i + 1) }))
                    .collect();
            }
        }
    }

    /// `canReplace(Block other)`
    fn can_replace_vt(this: &dyn crate::world::block::BlockT, other: &dyn crate::world::block::BlockT) -> bool {
        (other as &dyn crate::ctype::content::ContentT).find_class::<StaticWall>().is_some() || (Prop::BVT.can_replace)(this, other)
    }

    /// `eq(int rx, int ry)`
    fn eq(&self, rx: i32, ry: i32) -> bool {
        let world = crate::vars::Vars::world();
        let same = |x: i32, y: i32| world.tile(x, y).is_some_and(|t| std::ptr::addr_eq(t.block() as *const dyn crate::world::block::BlockT, self.this() as *const dyn crate::world::block::BlockT));
        rx < world.width() - 1 && ry < world.height() - 1 && same(rx + 1, ry) && same(rx, ry + 1) && same(rx, ry) && same(rx + 1, ry + 1)
    }
}
