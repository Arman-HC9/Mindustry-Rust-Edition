// port of: Mindustry-160.8/core/src/mindustry/world/blocks/power/PowerDiode.java


#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::math::mathf::Mathf;
use std::cell::RefCell;

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `PowerDiode`
#[mindustry_attrs::loads]
pub struct PowerDiode {
    pub block: Block,
    #[load("@-arrow")]
    pub arrow: RefCell<TextureRegion>,
}

impl std::ops::Deref for PowerDiode {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(PowerDiode, block, PowerDiode::VT, unlockable);
crate::impl_block!(PowerDiode, PowerDiode::BVT);

impl PowerDiode {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.power.PowerDiode", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        draw_plan_region: Self::dpr,
 build_type: Some(PowerDiodeBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `PowerDiode(String name)`.
    pub fn new_part(name: &str) -> PowerDiode {
        let this = PowerDiode {
            block: Block::new_part(name),
            arrow: RefCell::new(Default::default()),
        };
        this.rotate.set(true);
        this.update.set(true);
        this.solid.set(true);
        this.insulated.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::power);
        this.no_update_disabled.set(true);
        this.schematic_priority.set(10);
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space);
        this
    }

    /// `PowerDiode(String name)`
    pub fn new(name: &str) -> &'static PowerDiode {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl PowerDiode {
    /// `bar(Building tile)`
    pub fn bar(&self, tile: Option<&Rc<dyn Buildingc>>) -> f32 {
        match tile {
            Some(t) if t.block().has_power.get() => {
                let p = t.power();
                let g = &p.as_ref().unwrap().graph;
                g.get_last_power_stored() / g.get_total_battery_capacity()
            }
            _ => 0.0,
        }
    }
}

/// `PowerDiode.PowerDiodeBuild`
pub struct PowerDiodeBuild {
    pub building: Building,
    /// the outer block (`PowerDiode.this`)
    pub outer: &'static PowerDiode,
}

impl std::ops::Deref for PowerDiodeBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(PowerDiodeBuild, building, PowerDiodeBuild::VT);

impl PowerDiodeBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        update_tile: Self::update_tile,
        simple_class_name: |_| "PowerDiodeBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        Draw::rect_rot(&this.block().region.borrow(), this.x(), this.y(), 0.0);
        Draw::rect_rot(&Self::of(this).outer.arrow.borrow(), this.x(), this.y(), if this.block().rotate.get() { this.rotdeg() } else { 0.0 });
    }

    /// The fields of a new `PowerDiodeBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> PowerDiodeBuild {
        let c: &'static dyn ContentT = outer;
        PowerDiodeBuild {
            building: Building::new_part(),
            outer: c.find_class::<PowerDiode>().expect("ClassCastException: not a PowerDiode"),
        }
    }

    /// `new PowerDiodeBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(PowerDiodeBuild)build`
    pub fn of(this: &dyn Buildingc) -> &PowerDiodeBuild {
        this.find_class::<PowerDiodeBuild>().expect("ClassCastException: not a PowerDiodeBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        (Building::VT.update_tile)(this);
        let (Some(front), Some(back)) = (this.front(), this.back()) else { return };
        if !back.block().has_power.get() || !front.block().has_power.get() || !std::ptr::eq(back.team(), this.team()) || !std::ptr::eq(front.team(), this.team()) {
            return;
        }

        let back_graph = back.power().as_ref().unwrap().graph.clone();
        let front_graph = front.power().as_ref().unwrap().graph.clone();
        if Rc::ptr_eq(&back_graph, &front_graph) {
            return;
        }

        let back_stored = back_graph.get_battery_stored();
        let back_capacity = back_graph.get_total_battery_capacity();
        let front_stored = front_graph.get_battery_stored();
        let front_capacity = front_graph.get_total_battery_capacity();

        // sorry, but this is actually necessary
        if back_stored / back_capacity <= front_stored / front_capacity {
            return;
        }

        // targetPercentage = (stored + stored) / (capacity + capacity)
        let target_percentage = (front_stored + back_stored) / (front_capacity + back_capacity);
        // amount of power to transfer
        let mut amount = (target_percentage * front_capacity - front_stored) / 2.0;
        amount = Mathf::clamp(amount, 0.0, front_capacity - front_stored);

        back_graph.transfer_power(-amount);
        front_graph.transfer_power(amount);
    }
}

#[allow(unused_variables)]
impl PowerDiode {

    fn dpr(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<PowerDiode>().expect("ClassCastException: not a PowerDiode");
        use arc_core::graphics::g2d::draw::Draw;
        Draw::rect_region(&this.full_icon.borrow().clone().unwrap_or_default(), plan.drawx(), plan.drawy());
        Draw::rect_rot(&this_.arrow.borrow(), plan.drawx(), plan.drawy(), if !this.block().rotate.get() { 0.0 } else { (plan.rotation.get() * 90) as f32 });
    }

}

#[allow(unused_variables)]
impl PowerDiode {
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<PowerDiode>().expect("ClassCastException: not a PowerDiode");
        a.add_bar("back", std::rc::Rc::new(move |entity| {
            let e = entity.clone();
            Some(crate::ui::bar::Bar::new("bar.input", &crate::graphics::pal::Pal::powerBar, std::rc::Rc::new(move || { let me = (e.block() as &dyn crate::ctype::content::ContentT).find_class::<PowerDiode>().expect("PowerDiode"); me.bar(e.back().as_ref()) })))
        }));
        a.add_bar("front", std::rc::Rc::new(move |entity| {
            let e = entity.clone();
            Some(crate::ui::bar::Bar::new("bar.output", &crate::graphics::pal::Pal::powerBar, std::rc::Rc::new(move || { let me = (e.block() as &dyn crate::ctype::content::ContentT).find_class::<PowerDiode>().expect("PowerDiode"); me.bar(e.front().as_ref()) })))
        }));
    }

}
