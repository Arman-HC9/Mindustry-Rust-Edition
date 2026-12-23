// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/turrets/BaseTurret.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::math::mathf::{java_fmax, Mathf};
use crate::logic::ranged::Ranged;
use crate::vars::Vars;
use crate::world::blocks::rot_block::RotBlock;
use crate::world::consumers::consume_coolant::ConsumeCoolant;
use crate::world::meta::block_status::BlockStatus;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `BaseTurret`
pub struct BaseTurret {
    pub block: Block,
    pub range: Cell<f32>,
    pub place_overlap_margin: Cell<f32>,
    pub rotate_speed: Cell<f32>,
    pub fog_radius_multiplier: Cell<f32>,
    pub disable_overlap_check: Cell<bool>,
    /// How much time to start shooting after placement.
    pub activation_time: Cell<f32>,
    /// Effect displayed when coolant is used.
    pub cool_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    /// How much reload is lowered by for each unit of liquid of heat capacity.
    pub coolant_multiplier: Cell<f32>,
    pub coolant: Cell<Option<&'static dyn crate::world::consumers::consume::ConsumeT>>,
}

impl std::ops::Deref for BaseTurret {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(BaseTurret, block, BaseTurret::VT, unlockable);
crate::impl_block!(BaseTurret, BaseTurret::BVT);

impl BaseTurret {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.turrets.BaseTurret", init: Self::init_content, ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        draw_place: Self::draw_place_vt,
        build_type: Some(BaseTurretBuild::create),
        reinitialize_consumers: |this| {
            (this as &dyn ContentT).find_class::<BaseTurret>().expect("ClassCastException: not a BaseTurret").check_init_coolant();
            (Block::BVT.reinitialize_consumers)(this);
        },
        ..Block::BVT
    };

    /// The fields and the constructor body of `BaseTurret(String name)`.
    pub fn new_part(name: &str) -> BaseTurret {
        let this = BaseTurret {
            block: Block::new_part(name),
            range: Cell::new(80.0),
            place_overlap_margin: Cell::new(8.0 * 7.0),
            rotate_speed: Cell::new(5.0),
            fog_radius_multiplier: Cell::new(1.0),
            disable_overlap_check: Cell::new(false),
            activation_time: Cell::new(0.0),
            cool_effect: Cell::new(crate::content::fx::Fx::fuelburn().this()),
            coolant_multiplier: Cell::new(5.0),
            coolant: Cell::new(None),
        };
        this.update.set(true);
        this.solid.set(true);
        this.outline_icon.set(true);
        this.attacks.set(true);
        this.priority.set(crate::entities::target_priority::TargetPriority::turret);
        this.group.set(crate::world::meta::block_group::BlockGroup::turrets);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::turret]);
        this
    }

    /// `BaseTurret(String name)`
    pub fn new(name: &str) -> &'static BaseTurret {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl BaseTurret {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<BaseTurret>().expect("BaseTurret");
        Self::init_base(this);
        crate::world::block::Block::init_block(c);
    }

    /// the part of `init()` before `super.init()`
    pub fn init_base(this: &BaseTurret) {
        if this.coolant.get().is_none() {
            this.coolant.set(this.find_consumer(|c| c.as_any().is::<ConsumeCoolant>()));
        }

        this.check_init_coolant();

        if !this.disable_overlap_check.get() {
            this.place_overlap_range.set(java_fmax(this.place_overlap_range.get(), this.range.get() + this.place_overlap_margin.get()));
        }

        this.fog_radius.set(std::cmp::max(Mathf::round(this.range.get() / Vars::tilesize as f32 * this.fog_radius_multiplier.get()), this.fog_radius.get()));
    }

    /// `checkInitCoolant()`
    pub fn check_init_coolant(&self) {
        if let Some(coolant) = self.coolant.get() {
            coolant.consume().update.set(false);
            coolant.consume().booster.set(true);
            coolant.consume().optional.set(true);
            if !self.has_consumer(coolant) {
                self.consume_dyn(coolant);
            }
        }
    }
}

/// `BaseTurret.BaseTurretBuild`
/// The methods of `BaseTurretBuild` that subclasses override.
pub struct BaseTurretBuildVt {
    pub estimate_dps: fn(&dyn Buildingc) -> f32,
}

pub struct BaseTurretBuild {
    pub building: Building,
    /// the outer block (`BaseTurret.this`)
    pub outer: &'static BaseTurret,
    pub turret_rotation: Cell<f32>,
    pub activation_timer: Cell<f32>,
    pub btvt: Cell<&'static BaseTurretBuildVt>,
}

impl std::ops::Deref for BaseTurretBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(BaseTurretBuild, building, BaseTurretBuild::VT);

impl BaseTurretBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        as_ranged: |this| Some(Self::of(this)),
        as_rot_block: |this| Some(Self::of(this)),
        placed: Self::placed,
        status: Self::status,
        simple_class_name: |_| "BaseTurretBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `BaseTurretBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> BaseTurretBuild {
        let c: &'static dyn ContentT = outer;
        BaseTurretBuild {
            building: Building::new_part(),
            outer: c.find_class::<BaseTurret>().expect("ClassCastException: not a BaseTurret"),
            turret_rotation: Cell::new(90.0),
            activation_timer: Cell::new(0.0),
            btvt: Cell::new(&Self::BTVT),
        }
    }

    /// `new BaseTurretBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(BaseTurretBuild)build`
    pub fn of(this: &dyn Buildingc) -> &BaseTurretBuild {
        this.find_class::<BaseTurretBuild>().expect("ClassCastException: not a BaseTurretBuild")
    }

    pub const BTVT: BaseTurretBuildVt = BaseTurretBuildVt { estimate_dps: |_| 0.0 };

    /// `placed()`
    pub fn placed(this: &dyn Buildingc) {
        (Building::VT.placed)(this);
        let me = Self::of(this);
        me.activation_timer.set(me.outer.activation_time.get());
    }

    /// `status()`
    pub fn status(this: &dyn Buildingc) -> BlockStatus {
        if Self::of(this).activation_timer.get() <= 0.0 { (Building::VT.status)(this) } else { BlockStatus::inactive }
    }

    /// `estimateDps()`
    pub fn estimate_dps(this: &dyn Buildingc) -> f32 {
        (Self::of(this).btvt.get().estimate_dps)(this)
    }
}

impl Ranged for BaseTurretBuild {
    /// `range()`
    fn range(&self) -> f32 {
        self.outer.range.get()
    }
}

impl RotBlock for BaseTurretBuild {
    /// `buildRotation()`
    fn build_rotation(&self) -> f32 {
        self.turret_rotation.get()
    }
}

#[allow(unused_variables)]
impl BaseTurret {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (Block::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<BaseTurret>().expect("ClassCastException: not a BaseTurret");
        use crate::graphics::drawf::Drawf;
        let ts = crate::vars::Vars::tilesize as f32;
        let (cx, cy) = (x as f32 * ts + this_.offset.get(), y as f32 * ts + this_.offset.get());
        Drawf::dash_circle(cx, cy, this_.range.get(), crate::graphics::pal::Pal::placing);

        if this_.fog_radius_multiplier.get() < 0.99 && crate::vars::Vars::state().rules.fog {
            Drawf::dash_circle(cx, cy, this_.range.get() * this_.fog_radius_multiplier.get(), crate::graphics::pal::Pal::lightishGray);
        }
    }

}

#[allow(unused_variables)]
impl BaseTurret {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<BaseTurret>().expect("ClassCastException: not a BaseTurret");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let ts = crate::vars::Vars::tilesize as f32;
        stats.add_float_unit(Stat::shootRange(), a.range.get() / ts, StatUnit::blocks());
        if a.activation_time.get() > 0.0 {
            stats.add_float_unit(Stat::activationTime(), a.activation_time.get() / 60.0, StatUnit::seconds());
        }
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<BaseTurret>().expect("ClassCastException: not a BaseTurret");
        if a.activation_time.get() > 0.0 {
            let at = a.activation_time.get();
            a.add_bar("activationtimer", std::rc::Rc::new(move |entity| {
                let (e1, e2, e3) = (entity.clone(), entity.clone(), entity.clone());
                Some(crate::ui::bar::Bar::new_prov(
                    std::rc::Rc::new(move || {
                        let t = BaseTurretBuild::of(&*e1).activation_timer.get();
                        if t > 0.0 { arc_core::core::Core::bundle().format("bar.activationtimer", &[arc_core::rt::message_format::FmtArg::Long(arc_core::math::mathf::Mathf::ceil(t / 60.0) as i64)]) } else { arc_core::core::Core::bundle().get("bar.activated") }
                    }),
                    std::rc::Rc::new(move || if BaseTurretBuild::of(&*e2).activation_timer.get() > 0.0 { crate::graphics::pal::Pal::lightOrange } else { crate::graphics::pal::Pal::techBlue }),
                    std::rc::Rc::new(move || 1.0 - BaseTurretBuild::of(&*e3).activation_timer.get() / at),
                ))
            }));
        }
    }

}

#[allow(unused_variables, unused_imports)]
impl BaseTurretBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        Drawf::dash_circle(x, y, this.as_ranged().map_or(me.outer.range.get(), |r| r.range()), Teamc::team(this).color.get());
    }
}
