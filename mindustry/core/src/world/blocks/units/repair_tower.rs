// port of: Mindustry-160.8/core/src/mindustry/world/blocks/units/RepairTower.java


#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use crate::graphics::pal::Pal;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use std::rc::Rc;

use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;

use crate::ctype::content::{leak, ContentT, ContentVt};
use crate::entities::units_class::Units;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::{Buildingc, Unitc};
use crate::logic::ranged::Ranged;
use crate::world::block::{Block, BlockT, BlockVt};

/// `RepairTower`
#[mindustry_attrs::loads]
pub struct RepairTower {
    pub block: Block,
    pub range: Cell<f32>,
    pub circle_color: Cell<Color>,
    pub glow_color: Cell<Color>,
    pub circle_speed: Cell<f32>,
    pub circle_stroke: Cell<f32>,
    pub square_rad: Cell<f32>,
    pub square_spin_scl: Cell<f32>,
    pub glow_mag: Cell<f32>,
    pub glow_scl: Cell<f32>,
    pub heal_amount: Cell<f32>,
    #[load("@-glow")]
    pub glow: RefCell<TextureRegion>,
}

impl std::ops::Deref for RepairTower {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(RepairTower, block, RepairTower::VT, unlockable);
crate::impl_block!(RepairTower, RepairTower::BVT);

impl RepairTower {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.units.RepairTower", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_place: Self::draw_place_vt,
 build_type: Some(RepairTowerBuild::create), ..Block::BVT };
    pub const refreshInterval: f32 = 6.0;


    /// The fields and the constructor body of `RepairTower(String name)`.
    pub fn new_part(name: &str) -> RepairTower {
        let this = RepairTower {
            block: Block::new_part(name),
            range: Cell::new(80.0),
            circle_color: Cell::new(crate::graphics::pal::Pal::heal),
            glow_color: Cell::new({ let mut c = crate::graphics::pal::Pal::heal; c.set_a(0.5); c }),
            circle_speed: Cell::new(120.0),
            circle_stroke: Cell::new(3.0),
            square_rad: Cell::new(3.0),
            square_spin_scl: Cell::new(0.8),
            glow_mag: Cell::new(0.5),
            glow_scl: Cell::new(8.0),
            heal_amount: Cell::new(1.0),
            glow: RefCell::new(Default::default()),
        };
        this.update.set(true);
        this.solid.set(true);
        this.suppressable.set(true);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::repair]);
        this
    }

    /// `RepairTower(String name)`
    pub fn new(name: &str) -> &'static RepairTower {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `RepairTower.RepairTowerBuild`
pub struct RepairTowerBuild {
    pub building: Building,
    /// the outer block (`RepairTower.this`)
    pub outer: &'static RepairTower,
    pub refresh: Cell<f32>,
    pub warmup: Cell<f32>,
    pub total_progress: Cell<f32>,
    pub targets: RefCell<Vec<Rc<dyn Unitc>>>,
}

impl std::ops::Deref for RepairTowerBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(RepairTowerBuild, building, RepairTowerBuild::VT);

impl RepairTowerBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        draw: Self::draw,
        as_ranged: |this| Some(Self::of(this)),
        update_tile: Self::update_tile,
        should_consume: |this| !Self::of(this).targets.borrow().is_empty(),
        warmup: |this| Self::of(this).warmup.get(),
        simple_class_name: |_| "RepairTowerBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        (Building::VT.draw)(this);

        if me.warmup.get() <= 0.001 {
            return;
        }

        Draw::z(Layer::effect);
        let modv = me.total_progress.get() % 1.0;
        Draw::color_c(&o.circle_color.get());
        Lines::stroke(o.circle_stroke.get() * (1.0 - modv) * me.warmup.get());
        Lines::circle(this.x(), this.y(), o.range.get() * modv);
        Draw::color_c(&Pal::heal);
        Fill::square_rot(this.x(), this.y(), o.square_rad.get() * me.warmup.get(), Time::get().time / o.square_spin_scl.get());
        Draw::reset();

        Drawf::additive_alpha_rotation_layer(&o.glow.borrow(), o.glow_color.get(), me.warmup.get() * (1.0 - o.glow_mag.get() + Mathf::absin_time(o.glow_scl.get(), o.glow_mag.get())), this.x(), this.y(), 0.0, Layer::blockAdditive);
    }

    /// The fields of a new `RepairTowerBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> RepairTowerBuild {
        let c: &'static dyn ContentT = outer;
        RepairTowerBuild {
            building: Building::new_part(),
            outer: c.find_class::<RepairTower>().expect("ClassCastException: not a RepairTower"),
            refresh: Cell::new(Mathf::random_f(RepairTower::refreshInterval)),
            warmup: Cell::new(0.0),
            total_progress: Cell::new(0.0),
            targets: RefCell::new(Vec::new()),
        }
    }

    /// `new RepairTowerBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(RepairTowerBuild)build`
    pub fn of(this: &dyn Buildingc) -> &RepairTowerBuild {
        this.find_class::<RepairTowerBuild>().expect("ClassCastException: not a RepairTowerBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let delta = Time::get().delta;

        if this.potential_efficiency() > 0.0 && {
            me.refresh.set(me.refresh.get() + delta);
            me.refresh.get() >= RepairTower::refreshInterval
        } {
            me.targets.borrow_mut().clear();
            me.refresh.set(0.0);
            let mut found: Vec<Rc<dyn Unitc>> = Vec::new();
            Units::nearby_team(Some(this.team()), this.x(), this.y(), o.range.get(), &mut |u| {
                if u.damaged() {
                    found.push(u.clone());
                }
            });
            *me.targets.borrow_mut() = found;
        }

        if this.check_suppression() {
            me.warmup.set(0.0);
            return;
        }

        let mut any = false;
        if this.efficiency() > 0.0 {
            for target in me.targets.borrow().iter() {
                if target.damaged() {
                    target.heal_amount(o.heal_amount.get() * this.edelta());
                    any = true;
                }
            }
        }

        me.warmup.set(Mathf::lerp_delta(me.warmup.get(), if any { this.efficiency() } else { 0.0 }, 0.08));
        me.total_progress.set(me.total_progress.get() + delta / o.circle_speed.get());
    }
}

impl Ranged for RepairTowerBuild {
    /// `range()`
    fn range(&self) -> f32 {
        self.outer.range.get()
    }
}

#[allow(unused_variables)]
impl RepairTower {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (Block::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<RepairTower>().expect("ClassCastException: not a RepairTower");
        let ts = crate::vars::Vars::tilesize as f32;
        crate::graphics::drawf::Drawf::dash_circle(x as f32 * ts + this_.offset.get(), y as f32 * ts + this_.offset.get(), this_.range.get(), crate::graphics::pal::Pal::placing);
    }

}

#[allow(unused_variables)]
impl RepairTower {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<RepairTower>().expect("ClassCastException: not a RepairTower");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let ts = crate::vars::Vars::tilesize as f32;
        stats.add_num(Stat::range(), a.range.get() / ts, StatUnit::blocks());
        stats.add_num(Stat::repairSpeed(), a.heal_amount.get() * 60.0, StatUnit::perSecond());
    }

}

#[allow(unused_variables, unused_imports)]
impl RepairTowerBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        Drawf::dash_circle(x, y, me.outer.range.get(), Pal::placing);
    }
}
