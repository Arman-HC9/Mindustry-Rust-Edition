// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/DirectionLiquidBridge.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::type_::liquid::LiquidT;
use crate::world::blocks::distribution::direction_bridge::DirectionBridgeBuild;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::distribution::direction_bridge::DirectionBridge;

/// `DirectionLiquidBridge`
#[mindustry_attrs::loads]
pub struct DirectionLiquidBridge {
    pub direction_bridge: DirectionBridge,
    pub timer_flow: Cell<i32>,
    pub speed: Cell<f32>,
    pub liquid_padding: Cell<f32>,
    #[load("@-bottom")]
    pub bottom_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for DirectionLiquidBridge {
    type Target = DirectionBridge;

    fn deref(&self) -> &DirectionBridge {
        &self.direction_bridge
    }
}

crate::impl_content!(DirectionLiquidBridge, direction_bridge, DirectionLiquidBridge::VT, unlockable);
crate::impl_block!(DirectionLiquidBridge, DirectionLiquidBridge::BVT);

impl DirectionLiquidBridge {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.distribution.DirectionLiquidBridge", ..DirectionBridge::VT };
    pub const BVT: BlockVt = BlockVt {        icons: Self::icons_vt,
 build_type: Some(DuctBridgeBuild::create), ..DirectionBridge::BVT };

    /// The fields and the constructor body of `DirectionLiquidBridge(String name)`.
    pub fn new_part(name: &str) -> DirectionLiquidBridge {
        let this = DirectionLiquidBridge {
            direction_bridge: DirectionBridge::new_part(name),
            timer_flow: Cell::new(0),
            speed: Cell::new(5.0),
            liquid_padding: Cell::new(1.0),
            bottom_region: RefCell::new(Default::default()),
        };
        this.timer_flow.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.outputs_liquid.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::liquids);
        this.can_overdrive.set(false);
        this.liquid_capacity.set(20.0);
        this.has_liquids.set(true);
        this.region_rotated1.set(2);
        this
    }

    /// `DirectionLiquidBridge(String name)`
    pub fn new(name: &str) -> &'static DirectionLiquidBridge {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `DirectionLiquidBridge.DuctBridgeBuild`
pub struct DuctBridgeBuild {
    pub direction_bridge_build: DirectionBridgeBuild,
    /// the outer block (`DirectionLiquidBridge.this`)
    pub outer: &'static DirectionLiquidBridge,
}

impl std::ops::Deref for DuctBridgeBuild {
    type Target = DirectionBridgeBuild;

    fn deref(&self) -> &DirectionBridgeBuild {
        &self.direction_bridge_build
    }
}

crate::gen_::building::impl_building!(DuctBridgeBuild, direction_bridge_build, DuctBridgeBuild::VT);

impl DuctBridgeBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        draw_cached: |this| Draw::rect_region(&Self::of(this).outer.bottom_region.borrow(), this.x(), this.y()),
        update_tile: Self::update_tile,
        accept_liquid: Self::accept_liquid,
        simple_class_name: |_| "DuctBridgeBuild".to_string(),
        ..DirectionBridgeBuild::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let liquids = this.liquids();
        let liquids = liquids.as_ref().expect("NullPointerException: liquids");
        let cap = this.block().liquid_capacity.get();
        if liquids.current_amount() > 0.001 {
            crate::world::blocks::liquid::liquid_block::LiquidBlock::draw_tiled_frames(this.block().size.get(), this.x(), this.y(), o.liquid_padding.get(), liquids.current(), liquids.current_amount() / cap);
        }

        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
        Draw::rect_rot(&o.direction_bridge.dir_region.borrow(), this.x(), this.y(), this.rotdeg());

        if let Some(link) = DirectionBridgeBuild::find_link(this) {
            Draw::z(Layer::power - 1.0);
            let mut c = liquids.current().color.get();
            c.a *= liquids.current_amount() / cap;
            o.direction_bridge.draw_bridge(this.rotation(), this.x(), this.y(), link.x(), link.y(), Some(c));
        }
    }

    /// The fields of a new `DuctBridgeBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> DuctBridgeBuild {
        let c: &'static dyn ContentT = outer;
        DuctBridgeBuild {
            direction_bridge_build: DirectionBridgeBuild::new_part(outer),
            outer: c.find_class::<DirectionLiquidBridge>().expect("ClassCastException: not a DirectionLiquidBridge"),
        }
    }

    /// `new DuctBridgeBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(DuctBridgeBuild)build`
    pub fn of(this: &dyn Buildingc) -> &DuctBridgeBuild {
        this.find_class::<DuctBridgeBuild>().expect("ClassCastException: not a DuctBridgeBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let db = &me.direction_bridge_build;
        let link = DirectionBridgeBuild::find_link(this);
        *db.last_link.borrow_mut() = link.clone();
        let current = this.liquids().as_ref().unwrap().current();
        if let Some(link) = &link {
            this.move_liquid(Some(link), current);
            DirectionBridgeBuild::of(&**link).occupied.borrow_mut()[(this.rotation() % 4) as usize] = this.rc_buildingc();
        }

        if link.is_none() && this.liquids().as_ref().unwrap().current_amount() > 0.0001 && this.timer_index(me.outer.timer_flow.get(), 1.0) {
            this.move_liquid_forward(false, current);
        }

        for i in 0..4usize {
            let drop = {
                let occ = db.occupied.borrow();
                match &occ[i] {
                    None => true,
                    Some(o) => {
                        o.rotation() != i as i32
                            || !o.is_valid()
                            || !DirectionBridgeBuild::of(&**o).last_link.borrow().as_ref().is_some_and(|l| std::ptr::addr_eq(Rc::as_ptr(l), this as *const dyn Buildingc))
                    }
                }
            };
            if drop {
                db.occupied.borrow_mut()[i] = None;
            }
        }
    }

    /// `acceptLiquid(Building source, Liquid liquid)`
    pub fn accept_liquid(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, liquid: &'static dyn LiquidT) -> bool {
        let db = &Self::of(this).direction_bridge_build;
        let link = DirectionBridgeBuild::find_link(this);
        let source_links_here = source.find_class::<DirectionBridgeBuild>().is_some() && DirectionBridgeBuild::find_link(&**source).is_some_and(|l| std::ptr::addr_eq(Rc::as_ptr(&l), this as *const dyn Buildingc));
        if link.is_none() && !source_links_here {
            return false;
        }
        let rel = this.relative_to_edge(&source.tile()) as i32;
        let ok = {
            let l = this.liquids();
            let l = l.as_ref().unwrap();
            std::ptr::addr_eq(l.current() as *const dyn LiquidT, liquid as *const dyn LiquidT) || l.get(l.current()) < 0.2
        };
        let occ = db.occupied.borrow();
        let o = &occ[((rel + 2) % 4) as usize];
        this.block().has_liquids.get()
            && std::ptr::eq(this.team(), source.team())
            && ok
            && rel != this.rotation()
            && (o.is_none() || o.as_ref().is_some_and(|o| Rc::ptr_eq(o, source)))
    }
}

impl DirectionLiquidBridge {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<DirectionLiquidBridge>().expect("DirectionLiquidBridge");
        vec![a.bottom_region.borrow().clone(), a.region.borrow().clone(), a.dir_region.borrow().clone()]
    }
}
