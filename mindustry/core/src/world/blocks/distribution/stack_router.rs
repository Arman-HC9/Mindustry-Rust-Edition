// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/StackRouter.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::blending::Blending;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::pal::Pal;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::type_::item::Item;
use crate::world::edges::Edges;
use crate::world::blocks::distribution::duct_router::DuctRouterBuild;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::distribution::duct_router::DuctRouter;

/// `StackRouter`
#[mindustry_attrs::loads]
pub struct StackRouter {
    pub duct_router: DuctRouter,
    pub base_efficiency: Cell<f32>,
    #[load("@-glow", fallback = "arrow-glow")]
    pub glow_region: RefCell<TextureRegion>,
    pub glow_alpha: Cell<f32>,
    pub glow_color: Cell<Color>,
}

impl std::ops::Deref for StackRouter {
    type Target = DuctRouter;

    fn deref(&self) -> &DuctRouter {
        &self.duct_router
    }
}

crate::impl_content!(StackRouter, duct_router, StackRouter::VT, unlockable);
crate::impl_block!(StackRouter, StackRouter::BVT);

impl StackRouter {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.distribution.StackRouter", ..DuctRouter::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(StackRouterBuild::create), ..DuctRouter::BVT };

    /// The fields and the constructor body of `StackRouter(String name)`.
    pub fn new_part(name: &str) -> StackRouter {
        let this = StackRouter {
            duct_router: DuctRouter::new_part(name),
            base_efficiency: Cell::new(0.0),
            glow_region: RefCell::new(Default::default()),
            glow_alpha: Cell::new(1.0),
            glow_color: Cell::new(crate::graphics::pal::Pal::redLight),
        };
        this.item_capacity.set(10);
        this.draw_dynamic.set(true);
        this
    }

    /// `StackRouter(String name)`
    pub fn new(name: &str) -> &'static StackRouter {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `StackRouter.StackRouterBuild`
pub struct StackRouterBuild {
    pub duct_router_build: DuctRouterBuild,
    /// the outer block (`StackRouter.this`)
    pub outer: &'static StackRouter,
    pub unloading: Cell<bool>,
}

impl std::ops::Deref for StackRouterBuild {
    type Target = DuctRouterBuild;

    fn deref(&self) -> &DuctRouterBuild {
        &self.duct_router_build
    }
}

crate::gen_::building::impl_building!(StackRouterBuild, duct_router_build, StackRouterBuild::VT);

impl StackRouterBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        draw_cached: Self::draw_cached,
        update_tile: Self::update_tile,
        accept_item: Self::accept_item,
        simple_class_name: |_| "StackRouterBuild".to_string(),
        ..DuctRouterBuild::VT
    };

    /// `drawCached()`
    pub fn draw_cached(this: &dyn Buildingc) {
        (DuctRouterBuild::VT.draw)(this);
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let o = Self::of(this).outer;
        let status = this.power().as_ref().map_or(0.0, |p| p.status.get());
        if o.glow_region.borrow().found() && this.power().is_some() && status > 0.0 {
            Draw::z(Layer::blockAdditive);
            Draw::color_ca(&o.glow_color.get(), o.glow_alpha.get() * status);
            Draw::blend(Blending::additive);
            Draw::rect_rot(&o.glow_region.borrow(), this.x(), this.y(), (this.rotation() * 90) as f32);
            Draw::blend_reset();
            Draw::color();
        }
    }

    /// The fields of a new `StackRouterBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> StackRouterBuild {
        let c: &'static dyn ContentT = outer;
        StackRouterBuild {
            duct_router_build: DuctRouterBuild::new_part(outer),
            outer: c.find_class::<StackRouter>().expect("ClassCastException: not a StackRouter"),
            unloading: Cell::new(false),
        }
    }

    /// `new StackRouterBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(StackRouterBuild)build`
    pub fn of(this: &dyn Buildingc) -> &StackRouterBuild {
        this.find_class::<StackRouterBuild>().expect("ClassCastException: not a StackRouterBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let base = &me.duct_router_build;
        let eff = if this.enabled() { this.efficiency() + me.outer.base_efficiency.get() } else { 0.0 };
        let cap = me.outer.speed.get();
        let item_capacity = this.block().item_capacity.get();

        if !me.unloading.get() && base.current.get().is_some() && this.items().as_ref().unwrap().total() >= item_capacity {
            if base.progress.get() < cap {
                // when items are full, begin offload timer
                base.progress.set(base.progress.get() + eff);
            }

            if base.progress.get() >= cap {
                me.unloading.set(true);
                base.progress.set(base.progress.get() % cap);
            }
        }

        // unload as many as possible when in unloading state
        if let (true, Some(current)) = (me.unloading.get(), base.current.get()) {
            // unload when possible
            let mut target = base.target(this);
            while let Some(t) = target.clone() {
                if this.items().as_ref().unwrap().get(current) <= 0 {
                    break;
                }
                if let Some(me_rc) = this.rc_buildingc() {
                    t.handle_item(&me_rc, current);
                }
                this.items().as_mut().unwrap().remove(current, 1);
                target = base.target(this);
            }

            // if out of items, unloading is over
            if this.items().as_ref().unwrap().get(current) == 0 {
                base.current.set(None);
                me.unloading.set(false);
            }
        }

        let cur_empty = base.current.get().is_none_or(|c| this.items().as_ref().unwrap().get(c) == 0);
        if cur_empty && this.items().as_ref().unwrap().total() > 0 {
            base.current.set(this.items().as_ref().unwrap().first());
        }

        if this.items().as_ref().unwrap().empty() {
            me.unloading.set(false);
            base.current.set(None);
        }
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, item: &'static Item) -> bool {
        let me = Self::of(this);
        let tile = this.tile();
        !me.unloading.get()
            && me.duct_router_build.current.get().is_none_or(|c| std::ptr::eq(item, c))
            && this.items().as_ref().unwrap().total() < this.block().item_capacity.get()
            && Edges::get_facing_edge(&source.tile(), &tile).relative_to_tile(&tile) as i32 == this.rotation()
    }
}
