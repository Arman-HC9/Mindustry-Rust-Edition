// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/SteamVent.java

use std::cell::Cell;
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::math::geom::point2::Point2;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockT, BlockVt};
use crate::world::blocks::environment::floor::Floor;
use crate::world::tile::Tile;

/// `SteamVent`
pub struct SteamVent {
    pub floor: Floor,
    /// `parent` (`Blocks.air`, null while air itself is built).
    pub parent: Cell<Option<&'static dyn crate::world::block::BlockT>>,
    /// `effect` (`Fx.ventSteam`)
    pub effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub effect_color: Cell<Color>,
    pub effect_spacing: Cell<f32>,
}

impl std::ops::Deref for SteamVent {
    type Target = Floor;

    fn deref(&self) -> &Floor {
        &self.floor
    }
}

crate::impl_content!(SteamVent, floor, SteamVent::VT, unlockable);
crate::impl_block!(SteamVent, SteamVent::BVT);

impl SteamVent {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.SteamVent", ..Floor::VT };
    pub const BVT: BlockVt = BlockVt {
        should_index: |this, tile| Self::of_block(this).should_index_tile(tile),
        ..Floor::BVT
    };

    pub const FVT: crate::world::blocks::environment::floor::FloorVt = crate::world::blocks::environment::floor::FloorVt {
        draw_main: Self::draw_main_vent,
        update_render: |f, tile| Self::of_block(f.this()).check_adjacent(tile),
        render_update: Self::render_update_vent,
        ..Floor::FVT
    };

    /// `drawMain(Tile tile)`
    fn draw_main_vent(f: &Floor, tile: &Rc<Tile>) {
        use arc_core::graphics::g2d::draw::Draw;
        let v = Self::of_block(f.this());
        if let Some(p) = v.parent.get() {
            if (p as &dyn crate::ctype::content::ContentT).find_class::<Floor>().is_some() {
                Floor::of(p as &dyn crate::ctype::content::ContentT).draw_main(tile);
            }
        }

        if v.check_adjacent(tile) {
            let vr = v.variant_regions.borrow();
            let ts = crate::vars::Vars::tilesize as f32;
            Draw::rect_region(&vr[arc_core::math::mathf::Mathf::random_seed_int(tile.pos() as i64, 0, 0.max(vr.len() as i32 - 1)) as usize], tile.worldx() - ts, tile.worldy() - ts);
        }
    }

    /// `renderUpdate(UpdateRenderState state)`
    fn render_update_vent(f: &Floor, state: &crate::world::blocks::environment::floor::UpdateRenderState) {
        let v = Self::of_block(f.this());
        let ts = crate::vars::Vars::tilesize as f32;
        let t = &state.tile;
        if t.nearby(-1, -1).is_some_and(|n| n.block().is_air()) {
            state.data.set(state.data.get() + arc_core::util::time::Time::get().delta);
            if state.data.get() >= v.effect_spacing.get() {
                v.effect.get().at_color(t.x.get() as f32 * ts - ts, t.y.get() as f32 * ts - ts, v.effect_color.get());
                state.data.set(0.0);
            }
        }
    }

    /// `offsets` (Java: `{(0,0),(1,0),(1,1),(0,1),(-1,1),(-1,0),(-1,-1),(0,-1),(1,-1)}`, each minus `(1, 1)` in `static{}`).
    pub const OFFSETS: [Point2; 9] = [
        Point2 { x: -1, y: -1 },
        Point2 { x: 0, y: -1 },
        Point2 { x: 0, y: 0 },
        Point2 { x: -1, y: 0 },
        Point2 { x: -2, y: 0 },
        Point2 { x: -2, y: -1 },
        Point2 { x: -2, y: -2 },
        Point2 { x: -1, y: -2 },
        Point2 { x: 0, y: -2 },
    ];

    /// The fields and the constructor body of `SteamVent(String name)`.
    pub fn new_part(name: &str) -> SteamVent {
        let this = SteamVent {
            floor: Floor::new_part(name),
            parent: Cell::new(crate::content::blocks::Blocks::air_opt()),
            effect: Cell::new(crate::content::fx::Fx::vent_steam().this()),
            effect_color: Cell::new(crate::graphics::pal::Pal::vent),
            effect_spacing: Cell::new(15.0),
        };
        this.variants.set(2);
        this.floor.fvt.set(&Self::FVT);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::steamVent]);
        this
    }

    /// `SteamVent(String name)`
    pub fn new(name: &str) -> &'static SteamVent {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }

    /// `shouldIndex(Tile tile)`
    pub fn should_index_tile(&self, tile: &Rc<Tile>) -> bool {
        self.is_center_vent(tile)
    }

    /// `isCenterVent(Tile tile)`
    pub fn is_center_vent(&self, tile: &Rc<Tile>) -> bool {
        let top_right = tile.nearby(1, 1);
        match top_right {
            Some(tr) => std::ptr::eq(tr.floor(), tile.floor()) && self.check_adjacent(&tr),
            None => false,
        }
    }

    /// note that only the top right tile works for this; render order reasons.
    /// `checkAdjacent(Tile tile)`
    pub fn check_adjacent(&self, tile: &Rc<Tile>) -> bool {
        for point in &Self::OFFSETS {
            let other = crate::vars::Vars::world().tile(tile.x.get() as i32 + point.x, tile.y.get() as i32 + point.y);
            match other {
                Some(o) if std::ptr::eq(o.floor() as *const Floor as *const (), &self.floor as *const Floor as *const ()) => {}
                _ => return false,
            }
        }
        true
    }

    fn of_block(b: &dyn BlockT) -> &SteamVent {
        (b as &dyn crate::ctype::content::ContentT).find_class::<SteamVent>().expect("ClassCastException: not a SteamVent")
    }
}
