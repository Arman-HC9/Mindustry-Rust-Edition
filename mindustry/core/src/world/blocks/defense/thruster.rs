// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/Thruster.java


#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::world::blocks::defense::wall::WallBuild;
use std::cell::RefCell;

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::defense::wall::Wall;

/// `Thruster`
#[mindustry_attrs::loads]
pub struct Thruster {
    pub wall: Wall,
    #[load("@-top")]
    pub top_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for Thruster {
    type Target = Wall;

    fn deref(&self) -> &Wall {
        &self.wall
    }
}

crate::impl_content!(Thruster, wall, Thruster::VT, unlockable);
crate::impl_block!(Thruster, Thruster::BVT);

impl Thruster {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.defense.Thruster", ..Wall::VT };
    pub const BVT: BlockVt = BlockVt {
        icons: Self::icons_vt,
        draw_plan_region: Self::draw_plan_region_vt,
 build_type: Some(ThrusterBuild::create), ..Wall::BVT };

    /// The fields and the constructor body of `Thruster(String name)`.
    pub fn new_part(name: &str) -> Thruster {
        let this = Thruster {
            wall: Wall::new_part(name),
            top_region: RefCell::new(Default::default()),
        };
        this.rotate.set(true);
        this.quick_rotate.set(false);
        this
    }

    /// `Thruster(String name)`
    pub fn new(name: &str) -> &'static Thruster {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `Thruster.ThrusterBuild`
pub struct ThrusterBuild {
    pub wall_build: WallBuild,
    /// the outer block (`Thruster.this`)
    pub outer: &'static Thruster,
}

impl std::ops::Deref for ThrusterBuild {
    type Target = WallBuild;

    fn deref(&self) -> &WallBuild {
        &self.wall_build
    }
}

crate::gen_::building::impl_building!(ThrusterBuild, wall_build, ThrusterBuild::VT);

impl ThrusterBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_cached: Self::draw_cached,
        simple_class_name: |_| "ThrusterBuild".to_string(),
        ..WallBuild::VT
    };

    /// `drawCached()`
    pub fn draw_cached(this: &dyn Buildingc) {
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
        Draw::rect_rot(&Self::of(this).outer.top_region.borrow(), this.x(), this.y(), this.rotdeg());
    }

    /// The fields of a new `ThrusterBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ThrusterBuild {
        let c: &'static dyn ContentT = outer;
        ThrusterBuild {
            wall_build: WallBuild::new_part(outer),
            outer: c.find_class::<Thruster>().expect("ClassCastException: not a Thruster"),
        }
    }

    /// `new ThrusterBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ThrusterBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ThrusterBuild {
        this.find_class::<ThrusterBuild>().expect("ClassCastException: not a ThrusterBuild")
    }
}

#[allow(unused_variables)]
impl Thruster {

    fn draw_plan_region_vt(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Thruster>().expect("ClassCastException: not a Thruster");
        use arc_core::graphics::g2d::draw::Draw;
        Draw::rect_region(&this_.region.borrow(), plan.drawx(), plan.drawy());
        Draw::rect_rot(&this_.top_region.borrow(), plan.drawx(), plan.drawy(), (plan.rotation.get() * 90) as f32);
    }

}

impl Thruster {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<Thruster>().expect("Thruster");
        vec![a.region.borrow().clone(), a.top_region.borrow().clone()]
    }
}
