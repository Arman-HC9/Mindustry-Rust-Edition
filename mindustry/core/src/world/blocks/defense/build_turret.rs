// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/BuildTurret.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::math::mathf::Mathf;
use crate::world::blocks::defense::turrets::base_turret::{BaseTurret, BaseTurretBuild};

/// `BuildTurret`
#[mindustry_attrs::loads]
pub struct BuildTurret {
    pub base_turret: BaseTurret,
    pub timer_target: Cell<i32>,
    pub timer_target2: Cell<i32>,
    pub target_interval: Cell<i32>,
    #[load("@-base", fallback = "block-@size")]
    pub base_region: RefCell<TextureRegion>,
    #[load("@-glow")]
    pub glow_region: RefCell<TextureRegion>,
    pub build_speed: Cell<f32>,
    pub build_beam_offset: Cell<f32>,
    pub unit_type: Cell<Option<&'static dyn crate::type_::unit_type::UnitTypeT>>,
    pub elevation: Cell<f32>,
    pub heat_color: Cell<Color>,
}

impl std::ops::Deref for BuildTurret {
    type Target = BaseTurret;

    fn deref(&self) -> &BaseTurret {
        &self.base_turret
    }
}

crate::impl_content!(BuildTurret, base_turret, BuildTurret::VT, unlockable);
crate::impl_block!(BuildTurret, BuildTurret::BVT);

impl BuildTurret {
    /// `afterPatch()`
    fn after_patch_turret(c: &dyn crate::ctype::content::ContentT) {
        (BaseTurret::VT.after_patch)(c);
        let b = c.find_class::<BuildTurret>().expect("ClassCastException: not a BuildTurret");
        if let Some(unit) = b.unit_type.get() {
            unit.rotate_speed.set(b.rotate_speed.get());
            unit.build_beam_offset.set(b.build_beam_offset.get());
            unit.build_range.set(b.range.get());
            unit.build_speed.set(b.build_speed.get());
        }
    }

    pub const VT: ContentVt = ContentVt {
        after_patch: Self::after_patch_turret,
        set_stats: Self::set_stats_vt,
        init: Self::init_build_turret,
        class_name: "mindustry.world.blocks.defense.BuildTurret",
        ..BaseTurret::VT
    };
    pub const BVT: BlockVt = BlockVt { icons: Self::icons_vt, build_type: Some(BuildTurretBuild::create), ..BaseTurret::BVT };

    /// The fields and the constructor body of `BuildTurret(String name)`.
    pub fn new_part(name: &str) -> BuildTurret {
        let this = BuildTurret {
            base_turret: BaseTurret::new_part(name),
            timer_target: Cell::new(0),
            timer_target2: Cell::new(0),
            target_interval: Cell::new(15),
            base_region: RefCell::new(Default::default()),
            glow_region: RefCell::new(Default::default()),
            build_speed: Cell::new(1.0),
            build_beam_offset: Cell::new(5.0),
            unit_type: Cell::new(None),
            elevation: Cell::new(-1.0),
            heat_color: Cell::new({ let mut c = crate::graphics::pal::Pal::accent; c.set_a(0.9); c }),
        };
        this.timer_target.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.timer_target2.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.group.set(crate::world::meta::block_group::BlockGroup::turrets);
        this.sync.set(false);
        this.rotate_speed.set(10.0);
        this.suppressable.set(true);
        this
    }

    /// `BuildTurret(String name)`
    pub fn new(name: &str) -> &'static BuildTurret {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl BuildTurret {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<BuildTurret>().expect("ClassCastException: not a BuildTurret");
        (BaseTurret::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_percent(Stat::buildSpeed(), a.build_speed.get());
    }

}

impl BuildTurret {
    /// `init()`
    fn init_build_turret(c: &dyn crate::ctype::content::ContentT) {
        BaseTurret::init_content(c);
        let this = c.find_class::<BuildTurret>().expect("BuildTurret");

        if this.elevation.get() < 0.0 {
            this.elevation.set(this.size.get() as f32 / 2.0);
        }

        // this is super hacky, but since blocks are initialized before units it does not run into init/concurrent modification issues
        let ut = crate::type_::unit_type::UnitType::new(&format!("turret-unit-{}", this.name));
        ut.hidden.set(true);
        ut.internal.set(true);
        ut.speed.set(0.0);
        ut.hit_size.set(0.0);
        ut.health.set(1.0);
        ut.item_capacity.set(0);
        ut.rotate_speed.set(this.rotate_speed.get());
        ut.build_beam_offset.set(this.build_beam_offset.get());
        ut.build_range.set(this.range.get());
        ut.build_speed.set(this.build_speed.get());
        ut.constructor.set(Some(|| crate::gen_::BlockUnitUnit::create() as Rc<dyn crate::gen_::Entityc>));
        this.unit_type.set(Some(ut));
    }

    /// `icons()`
    fn icons_vt(this: &dyn BlockT) -> Vec<TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<BuildTurret>().expect("BuildTurret");
        vec![a.base_region.borrow().clone(), a.region.borrow().clone()]
    }
}

/// `BuildTurret.BuildTurretBuild`
pub struct BuildTurretBuild {
    pub base_turret_build: BaseTurretBuild,
    /// the outer block (`BuildTurret.this`)
    pub outer: &'static BuildTurret,
    /// `(BlockUnitc)unitType.create(team)`
    pub unit: Rc<dyn crate::gen_::Unitc>,
    pub following: RefCell<Option<Rc<dyn crate::gen_::Unitc>>>,
    pub last_plan: RefCell<Option<crate::game::teams::BlockPlan>>,
    pub warmup: Cell<f32>,
}

impl std::ops::Deref for BuildTurretBuild {
    type Target = BaseTurretBuild;

    fn deref(&self) -> &BaseTurretBuild {
        &self.base_turret_build
    }
}

crate::gen_::building::impl_building!(BuildTurretBuild, base_turret_build, BuildTurretBuild::VT);

impl BuildTurretBuild {
    pub const VT: BuildingVt = BuildingVt {
        as_control_block: |this| Some(Self::of(this)),
        as_rot_block: |this| Some(Self::of(this)),
        update_tile: Self::update_tile,
        should_consume: |this| !Self::of(this).unit.plans().is_empty() && !this.is_heal_suppressed(),
        draw: Self::draw,
        warmup: |this| Self::of(this).warmup.get(),
        write: Self::write,
        read_revision: Self::read_revision,
        sense: Self::sense,
        sense_object: Self::sense_object,
        simple_class_name: |_| "BuildTurretBuild".to_string(),
        ..BaseTurretBuild::VT
    };

    /// The fields of a new `BuildTurretBuild` of `outer`.
    pub fn new_part(outer: &'static dyn BlockT) -> BuildTurretBuild {
        let c: &'static dyn crate::ctype::content::ContentT = outer;
        let o = c.find_class::<BuildTurret>().expect("ClassCastException: not a BuildTurret");
        let unit = o.unit_type.get().expect("NullPointerException: BuildTurret.unitType").create(crate::game::team::Team::derelict());
        unit.set_rotation(90.0);
        BuildTurretBuild {
            base_turret_build: BaseTurretBuild::new_part(outer),
            outer: o,
            unit,
            following: RefCell::new(None),
            last_plan: RefCell::new(None),
            warmup: Cell::new(0.0),
        }
    }

    /// `new BuildTurretBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(BuildTurretBuild)build`
    pub fn of(this: &dyn Buildingc) -> &BuildTurretBuild {
        this.find_class::<BuildTurretBuild>().expect("ClassCastException: not a BuildTurretBuild")
    }

    fn block_unit(&self) -> &dyn crate::gen_::BlockUnitc {
        self.unit.as_block_unitc().expect("BlockUnitc")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        use crate::entities::comp::block_unit_comp::BlockUnitComp;
        use crate::gen_::{Posc, Teamc};
        let me = Self::of(this);
        let o = me.outer;
        let unit = &me.unit;
        let rc = crate::gen_::Entityc::rc_buildingc(this).expect("rc_buildingc");
        BlockUnitComp::tile_building(me.block_unit(), &rc);
        unit.set_team(Teamc::team(this));

        // only cares about where the unit itself is looking
        me.turret_rotation.set(unit.rotation());

        if unit.actively_building() {
            if let Some(bp) = unit.build_plan() {
                unit.look_at(this.angle_to(&*bp));
            }
        }

        if this.check_suppression() {
            this.set_efficiency(0.0);
            this.set_potential_efficiency(0.0);
        }

        unit.set_build_speed_multiplier(this.potential_efficiency() * this.time_scale());
        unit.set_speed_multiplier(this.potential_efficiency() * this.time_scale());

        me.warmup.set(Mathf::lerp_delta(me.warmup.get(), if unit.actively_building() { this.efficiency() } else { 0.0 }, 0.1));

        let controlled = crate::world::blocks::control_block::ControlBlock::is_controlled(me);
        if !controlled {
            unit.set_update_building(true);

            let following = me.following.borrow().clone();
            if let Some(f) = following {
                // validate follower
                if !f.is_valid() || !f.actively_building() {
                    *me.following.borrow_mut() = None;
                    unit.plans().clear();
                } else {
                    // set to follower's first build plan, whatever that is
                    unit.plans().clear();
                    if let Some(bp) = f.build_plan() {
                        unit.plans().push_front(bp);
                    }
                    *me.last_plan.borrow_mut() = None;
                }
            } else if unit.build_plan().is_none() && this.timer_index(o.timer_target.get(), o.target_interval.get() as f32) {
                // search for new stuff
                let team = Teamc::team(this);
                let mut found: Option<(usize, crate::game::teams::BlockPlan)> = None;
                {
                    let data = team.data();
                    let blocks = data.plans.borrow();
                    let ts = crate::vars::Vars::tilesize as f32;
                    for (i, block) in blocks.iter().enumerate() {
                        if this.within_xy(block.x as f32 * ts, block.y as f32 * ts, o.range.get()) {
                            let btype = block.block;

                            if crate::world::build_::Build::valid_place(btype, unit.team(), block.x as i32, block.y as i32, block.rotation as i32)
                                && (crate::vars::Vars::state().rules.infinite_resources
                                    || team.rules().infinite_resources
                                    || team.items().has_stacks_mult(&btype.requirements.borrow(), crate::vars::Vars::state().rules.build_cost_multiplier))
                            {
                                unit.add_build(Rc::new(crate::entities::units::build_plan::BuildPlan::new_config(block.x as i32, block.y as i32, block.rotation as i32, Some(block.block), block.config.clone())));
                                found = Some((i, block.clone()));
                                break;
                            }
                        }
                    }
                }
                if let Some((i, block)) = found {
                    // shift build plan to tail so next unit builds something else
                    let data = team.data();
                    let mut blocks = data.plans.borrow_mut();
                    if let Some(b) = blocks.remove(i) {
                        blocks.push_back(b);
                    }
                    *me.last_plan.borrow_mut() = Some(block);
                }

                // still not building, find someone to mimic
                if unit.build_plan().is_none() {
                    *me.following.borrow_mut() = None;
                    let (x, y) = (Posc::x(this), Posc::y(this));
                    let mut picked: Option<Rc<dyn crate::gen_::Unitc>> = None;
                    crate::entities::units_class::Units::nearby_team(Some(team), x, y, o.range.get(), &mut |u| {
                        if picked.is_some() {
                            return;
                        }

                        if u.can_build() && u.actively_building() {
                            if let Some(plan) = u.build_plan() {
                                let build = crate::vars::Vars::world().build(plan.x.get(), plan.y.get());
                                if let Some(b) = build {
                                    if b.find_class::<crate::world::blocks::construct_block::ConstructBuild>().is_some() && this.within_pos(&*b, o.range.get()) {
                                        picked = Some(u.clone());
                                    }
                                }
                            }
                        }
                    });
                    *me.following.borrow_mut() = picked;
                }
            } else if let Some(req) = unit.build_plan() {
                // validate building

                // clear break plan if another player is breaking something
                if !req.breaking.get() && this.timer_index(o.timer_target2.get(), 30.0) {
                    let players = Teamc::team(this).data().players.borrow().clone();
                    for player in players {
                        if player.is_builder() {
                            if let Some(pu) = player.unit() {
                                if pu.actively_building() {
                                    if let Some(pp) = pu.build_plan() {
                                        if pp.same_pos(&req) && pp.breaking.get() {
                                            unit.plans().pop_front();
                                            // remove from list of plans
                                            Teamc::team(this).data().plans.borrow_mut().retain(|p| p.x != req.x.get() as i16 || p.y != req.y.get() as i16);
                                            return;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                let valid = !me.last_plan.borrow().as_ref().is_some_and(|lp| lp.removed.get())
                    && (req.tile().is_some_and(|t| t.build().is_some_and(|b| b.find_class::<crate::world::blocks::construct_block::ConstructBuild>().is_some_and(|cons| std::ptr::addr_eq(cons.current.get() as *const dyn BlockT, req.block.get().expect("block") as *const dyn BlockT))))
                        || if req.breaking.get() {
                            crate::world::build_::Build::valid_break(unit.team(), req.x.get(), req.y.get())
                        } else {
                            crate::world::build_::Build::valid_place(req.block.get().expect("block"), unit.team(), req.x.get(), req.y.get(), req.rotation.get())
                        });

                if !valid {
                    // discard invalid request
                    unit.plans().pop_front();
                    *me.last_plan.borrow_mut() = None;
                }
            }
        } else {
            // is being controlled, forget everything
            *me.following.borrow_mut() = None;
            *me.last_plan.borrow_mut() = None;
        }

        // please do not commit suicide
        let self_pos = (this.tile().x.get() as i32, this.tile().y.get() as i32);
        unit.plans().retain(|b| b.build().map(|bb| (bb.tile().x.get() as i32, bb.tile().y.get() as i32)) != Some(self_pos));

        unit.update_build_logic();
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        use crate::gen_::Posc;
        use arc_core::graphics::g2d::draw::Draw;
        let me = Self::of(this);
        let o = me.outer;
        let (x, y) = (Posc::x(this), Posc::y(this));
        let rotation = me.turret_rotation.get();

        Draw::rect_region(&o.base_region.borrow(), x, y);
        Draw::color();

        Draw::z(crate::graphics::layer::Layer::turret);

        crate::graphics::drawf::Drawf::shadow_region_rotation(&o.region.borrow(), x - o.elevation.get(), y - o.elevation.get(), rotation - 90.0);
        Draw::rect_rot(&o.region.borrow(), x, y, rotation - 90.0);

        if o.glow_region.borrow().found() {
            crate::graphics::drawf::Drawf::additive_alpha_rotation_layer(&o.glow_region.borrow(), o.heat_color.get(), me.warmup.get(), x, y, rotation - 90.0, crate::graphics::layer::Layer::turretHeat);
        }

        if this.efficiency() > 0.0 {
            crate::entities::comp::builder_comp::BuilderComp::draw_building(&*me.unit);
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut arc_core::util::io::writes::Writes) {
        (BaseTurretBuild::VT.write)(this, write);
        let me = Self::of(this);
        write.f(me.turret_rotation.get());
        // TODO queue can be very large due to logic?
        let plans: Vec<Rc<crate::entities::units::build_plan::BuildPlan>> = me.unit.plans().iter().cloned().collect();
        crate::io::type_io::TypeIO::write_plans(write, Some(&plans));
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut arc_core::util::io::reads::Reads, revision: i8) {
        (BaseTurretBuild::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        let rotation = read.f();
        me.turret_rotation.set(rotation);
        me.unit.set_rotation(rotation);
        me.unit.plans().clear();
        if let Some(reqs) = crate::io::type_io::TypeIO::read_plans(read) {
            for req in reqs.into_iter().flatten() {
                me.unit.plans().push_back(req);
            }
        }
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: crate::logic::l_access::LAccess) -> f64 {
        use crate::logic::l_access::LAccess;
        match sensor {
            LAccess::buildX | LAccess::buildY => Self::of(this).unit.sense(sensor),
            _ => (BaseTurretBuild::VT.sense)(this, sensor),
        }
    }

    /// `senseObject(LAccess sensor)`
    pub fn sense_object(this: &dyn Buildingc, sensor: crate::logic::l_access::LAccess) -> crate::logic::senseable::Sensed {
        use crate::logic::l_access::LAccess;
        match sensor {
            LAccess::building | LAccess::breaking => Self::of(this).unit.sense_object(sensor),
            _ => (BaseTurretBuild::VT.sense_object)(this, sensor),
        }
    }
}

impl crate::world::blocks::rot_block::RotBlock for BuildTurretBuild {
    /// `buildRotation()`
    fn build_rotation(&self) -> f32 {
        self.unit.rotation()
    }
}

impl crate::world::blocks::control_block::ControlBlock for BuildTurretBuild {
    /// `unit()`
    fn unit(&self) -> Rc<dyn crate::gen_::Unitc> {
        use crate::gen_::Teamc;
        // make sure stats are correct
        if let Some(rc) = crate::gen_::Entityc::rc_buildingc(self) {
            crate::entities::comp::block_unit_comp::BlockUnitComp::tile_building(self.block_unit(), &rc);
        }
        self.unit.set_team(Teamc::team(self));
        self.unit.clone()
    }

    /// `canControl()`
    fn can_control(&self) -> bool {
        true
    }
}
