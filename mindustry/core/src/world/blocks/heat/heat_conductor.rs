// port of: Mindustry-160.8/core/src/mindustry/world/blocks/heat/HeatConductor.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::logic::l_access::LAccess;
use std::cell::RefCell;
use arc_core::struct_::int_set::IntSet;
use crate::vars::Vars;
use crate::world::blocks::heat::heat_block::HeatBlock;
use crate::world::blocks::heat::heat_consumer::HeatConsumer;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `HeatConductor`
pub struct HeatConductor {
    pub block: Block,
    pub visual_max_heat: Cell<f32>,
    pub split_heat: Cell<bool>,
    pub drawer: Cell<&'static dyn crate::world::draw::draw_block::DrawBlockT>,
}

impl std::ops::Deref for HeatConductor {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(HeatConductor, block, HeatConductor::VT, unlockable);
crate::impl_block!(HeatConductor, HeatConductor::BVT);

impl HeatConductor {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.heat.HeatConductor", load: Self::load_drawer, ..Block::VT };
    /// `load()`: the parent's, then `drawer.load(this)`
    pub fn load_drawer(this: &dyn crate::ctype::content::ContentT) {
        (Block::VT.load)(this);
        let b = this.find_class::<HeatConductor>().expect("ClassCastException: not a HeatConductor");
        b.drawer.get().load(b.this());
    }

    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        draw_plan_region: Self::dpr,
 build_type: Some(HeatConductorBuild::create), icons: Self::icons_vt, ..Block::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<HeatConductor>().expect("ClassCastException: not a HeatConductor");
        b.drawer.get().final_icons(this)
    }

    /// The fields and the constructor body of `HeatConductor(String name)`.
    pub fn new_part(name: &str) -> HeatConductor {
        let this = HeatConductor {
            block: Block::new_part(name),
            visual_max_heat: Cell::new(15.0),
            split_heat: Cell::new(false),
            drawer: Cell::new(crate::world::draw::draw_default::DrawDefault::new()),
        };
        this.update.set(true);
        this.solid.set(true);
        this.rotate.set(true);
        this.rotate_draw.set(false);
        this.size.set(3);
        this.no_update_disabled.set(true);
        this
    }

    /// `HeatConductor(String name)`
    pub fn new(name: &str) -> &'static HeatConductor {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `HeatConductor.HeatConductorBuild`
pub struct HeatConductorBuild {
    pub building: Building,
    /// the outer block (`HeatConductor.this`)
    pub outer: &'static HeatConductor,
    pub heat: Cell<f32>,
    pub side_heat: RefCell<Vec<f32>>,
    pub came_from: RefCell<IntSet>,
    pub last_heat_update: Cell<i64>,
}

impl std::ops::Deref for HeatConductorBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(HeatConductorBuild, building, HeatConductorBuild::VT);

impl HeatConductorBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: |this| Self::of(this).outer.drawer.get().draw(this),
        draw_light: |this| { (Building::VT.draw_light)(this); Self::of(this).outer.drawer.get().draw_light(this); },
        as_heat_block: |this| Some(Self::of(this)),
        as_heat_consumer: |this| Some(Self::of(this)),
        update_tile: |this| Self::of(this).update_heat(this),
        sense: Self::sense,
        warmup: |this| Self::of(this).heat.get(),
        simple_class_name: |_| "HeatConductorBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `HeatConductorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> HeatConductorBuild {
        let c: &'static dyn ContentT = outer;
        HeatConductorBuild {
            building: Building::new_part(),
            outer: c.find_class::<HeatConductor>().expect("ClassCastException: not a HeatConductor"),
            heat: Cell::new(0.0),
            side_heat: RefCell::new(vec![0.0; 4]),
            came_from: RefCell::new(IntSet::new()),
            last_heat_update: Cell::new(-1),
        }
    }

    /// `new HeatConductorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(HeatConductorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &HeatConductorBuild {
        this.find_class::<HeatConductorBuild>().expect("ClassCastException: not a HeatConductorBuild")
    }

    /// `updateHeat()`
    pub fn update_heat(&self, this: &dyn Buildingc) {
        if self.last_heat_update.get() == Vars::state().update_id {
            return;
        }
        self.last_heat_update.set(Vars::state().update_id);
        let h = if this.enabled() {
            let mut side = self.side_heat.borrow().clone();
            let h = this.calculate_heat_came_from(&mut side, Some(&self.came_from));
            *self.side_heat.borrow_mut() = side;
            h
        } else {
            0.0
        };
        self.heat.set(h);
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        if sensor == LAccess::heat {
            return Self::of(this).heat.get() as f64;
        }
        (Building::VT.sense)(this, sensor)
    }
}

impl HeatBlock for HeatConductorBuild {
    /// `heat()`
    fn heat(&self) -> f32 {
        self.heat.get()
    }

    /// `heatFrac()`
    fn heat_frac(&self) -> f32 {
        (self.heat.get() / self.outer.visual_max_heat.get()) / (if self.outer.split_heat.get() { 3.0 } else { 1.0 })
    }
}

impl HeatConsumer for HeatConductorBuild {
    /// `sideHeat()`
    fn side_heat(&self) -> std::cell::RefMut<'_, Vec<f32>> {
        self.side_heat.borrow_mut()
    }

    /// `heatRequirement()`
    fn heat_requirement(&self) -> f32 {
        self.outer.visual_max_heat.get()
    }
}

#[allow(unused_variables)]
impl HeatConductor {

    fn dpr(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<HeatConductor>().expect("ClassCastException: not a HeatConductor");
        this_.drawer.get().draw_plan(this, plan, list);
    }

}

#[allow(unused_variables)]
impl HeatConductor {
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<HeatConductor>().expect("ClassCastException: not a HeatConductor");
        let vmh = a.visual_max_heat.get();
        a.add_bar("heat", std::rc::Rc::new(move |entity| {
            let (e1, e2) = (entity.clone(), entity.clone());
            Some(crate::ui::bar::Bar::new_prov(
                std::rc::Rc::new(move || arc_core::core::Core::bundle().format("bar.heatamount", &[arc_core::rt::message_format::FmtArg::Long((HeatConductorBuild::of(&*e1).heat.get() + 0.001) as i32 as i64)])),
                std::rc::Rc::new(|| crate::graphics::pal::Pal::lightOrange),
                std::rc::Rc::new(move || HeatConductorBuild::of(&*e2).heat.get() / vmh),
            ))
        }));
    }

}
