// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/turrets/LaserTurret.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::world::blocks::defense::turrets::turret::{BulletEntry, TurretBuild, TurretBuildVt};
use crate::world::blocks::defense::turrets::reload_turret::ReloadTurretBuildVt;
use crate::world::blocks::defense::turrets::power_turret::PowerTurretBuild;
use crate::gen_::Bulletc;
use arc_core::math::angles::Angles;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use std::cell::RefCell;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::defense::turrets::power_turret::PowerTurret;

/// `LaserTurret`
pub struct LaserTurret {
    pub power_turret: PowerTurret,
    pub firing_move_fract: Cell<f32>,
    pub shoot_duration: Cell<f32>,
}

impl std::ops::Deref for LaserTurret {
    type Target = PowerTurret;

    fn deref(&self) -> &PowerTurret {
        &self.power_turret
    }
}

crate::impl_content!(LaserTurret, power_turret, LaserTurret::VT, unlockable);
crate::impl_block!(LaserTurret, LaserTurret::BVT);

impl LaserTurret {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.turrets.LaserTurret", init: Self::init_content, ..PowerTurret::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(LaserTurretBuild::create), ..PowerTurret::BVT };

    /// The fields and the constructor body of `LaserTurret(String name)`.
    pub fn new_part(name: &str) -> LaserTurret {
        let this = LaserTurret {
            power_turret: PowerTurret::new_part(name),
            firing_move_fract: Cell::new(0.25),
            shoot_duration: Cell::new(100.0),
        };
        this.coolant_multiplier.set(1.0);
        this
    }

    /// `LaserTurret(String name)`
    pub fn new(name: &str) -> &'static LaserTurret {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl LaserTurret {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        (crate::world::blocks::defense::turrets::turret::Turret::VT.init)(c);
        let this = c.find_class::<LaserTurret>().expect("LaserTurret");
        if this.coolant.get().is_none() {
            this.coolant.set(this.find_consumer(|c| c.as_liquid_base().is_some()));
        }
    }
}

/// `LaserTurret.LaserTurretBuild`
pub struct LaserTurretBuild {
    pub power_turret_build: PowerTurretBuild,
    /// the outer block (`LaserTurret.this`)
    pub outer: &'static LaserTurret,
    pub bullets: RefCell<Vec<Rc<BulletEntry>>>,
}

impl std::ops::Deref for LaserTurretBuild {
    type Target = PowerTurretBuild;

    fn deref(&self) -> &PowerTurretBuild {
        &self.power_turret_build
    }
}

crate::gen_::building::impl_building!(LaserTurretBuild, power_turret_build, LaserTurretBuild::VT);

impl LaserTurretBuild {
    pub const VT: BuildingVt = BuildingVt {
        should_consume: Self::should_consume,
        placed: Self::placed,
        update_tile: Self::update_tile,
        progress: Self::progress,
        simple_class_name: |_| "LaserTurretBuild".to_string(),
        ..PowerTurretBuild::VT
    };

    /// The fields of a new `LaserTurretBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> LaserTurretBuild {
        let c: &'static dyn ContentT = outer;
        LaserTurretBuild {
            power_turret_build: { let t = PowerTurretBuild::new_part(outer); t.turret_build.tvt.set(&LaserTurretBuild::TVT); t.turret_build.reload_turret_build.rvt.set(&LaserTurretBuild::RVT); t },
            outer: c.find_class::<LaserTurret>().expect("ClassCastException: not a LaserTurret"),
            bullets: RefCell::new(Vec::new()),
        }
    }

    /// `new LaserTurretBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(LaserTurretBuild)build`
    pub fn of(this: &dyn Buildingc) -> &LaserTurretBuild {
        this.find_class::<LaserTurretBuild>().expect("ClassCastException: not a LaserTurretBuild")
    }

    pub const RVT: ReloadTurretBuildVt = ReloadTurretBuildVt { update_cooling: |_| {}, ..TurretBuild::RVT };
    pub const TVT: TurretBuildVt = TurretBuildVt {
        update_reload: |_| {},
        update_shooting: Self::update_shooting,
        turn_to_target: Self::turn_to_target,
        handle_bullet: Self::handle_bullet,
        active_sound_volume: |_| 1.0,
        should_active_sound: |this| !Self::of(this).bullets.borrow().is_empty(),
        ..PowerTurretBuild::TVT
    };

    /// `shouldConsume()`
    pub fn should_consume(this: &dyn Buildingc) -> bool {
        if !Self::of(this).bullets.borrow().is_empty() || TurretBuild::is_active(this) {
            return true;
        }
        TurretBuild::of(this).is_shooting.get()
    }

    /// `placed()`
    pub fn placed(this: &dyn Buildingc) {
        (PowerTurretBuild::VT.placed)(this);
        let t = TurretBuild::of(this);
        t.reload_counter().set(t.outer.reload.get());
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        (PowerTurretBuild::VT.update_tile)(this);
        let me = Self::of(this);
        let t = TurretBuild::of(this);
        let o = t.outer;

        me.bullets.borrow_mut().retain(|b| {
            !(!b.bullet.is_added() || b.bullet.type_opt().is_none() || b.life.get() <= 0.0 || !b.bullet.owner().is_some_and(|ow| std::ptr::addr_eq(Rc::as_ptr(&ow), this as *const dyn Buildingc as *const dyn crate::gen_::Entityc)))
        });

        let entries: Vec<Rc<BulletEntry>> = me.bullets.borrow().clone();
        if !entries.is_empty() {
            for entry in entries.iter() {
                let rotation = t.base_rotation().get();
                let bullet_x = this.x() + Angles::trnsx_xy(rotation - 90.0, o.shoot_x.get() + entry.x, o.shoot_y.get() + entry.y);
                let bullet_y = this.y() + Angles::trnsy_xy(rotation - 90.0, o.shoot_x.get() + entry.x, o.shoot_y.get() + entry.y);
                let angle = rotation + entry.rotation;

                entry.bullet.set_rotation(angle);
                entry.bullet.set(bullet_x, bullet_y);
                entry.bullet.set_time(entry.bullet.type_().lifetime.get() * entry.bullet.type_().optimal_life_fract.get());
                entry.bullet.set_keep_alive(true);
                entry.life.set(entry.life.get() - Time::get().delta * this.time_scale() / this.efficiency().max(0.00001));
            }

            t.was_shooting.set(true);
            t.heat.set(1.0);
            t.cur_recoil.set(1.0);
        } else if t.reload_counter().get() > 0.0 {
            if let Some(coolant) = o.coolant.get() {
                let (liquid, have) = {
                    let l = this.liquids();
                    let l = l.as_ref().unwrap();
                    (l.current(), l.get(l.current()))
                };
                let max_used = coolant.as_liquid_base().expect("ConsumeLiquidBase").liquid_base().amount.get();
                let used = (if this.cheating() { max_used } else { have.min(max_used) }) * this.delta();
                t.reload_counter().set(t.reload_counter().get() - used * liquid.heat_capacity.get() * o.coolant_multiplier.get());
                this.liquids().as_mut().unwrap().remove(liquid, used);

                if Mathf::chance(0.06 * used as f64) {
                    let half = o.size.get() as f32 * crate::vars::Vars::tilesize as f32 / 2.0;
                    o.cool_effect.get().at(this.x() + Mathf::range(half), this.y() + Mathf::range(half));
                }
            } else {
                t.reload_counter().set(t.reload_counter().get() - this.edelta());
            }
        }
    }

    /// `progress()`
    pub fn progress(this: &dyn Buildingc) -> f32 {
        let t = TurretBuild::of(this);
        1.0 - Mathf::clamp01(t.reload_counter().get() / t.outer.reload.get())
    }

    /// `updateShooting()`
    pub fn update_shooting(this: &dyn Buildingc) {
        if !Self::of(this).bullets.borrow().is_empty() {
            return;
        }

        let t = TurretBuild::of(this);
        if t.reload_counter().get() <= 0.0 && this.efficiency() > 0.0 && !TurretBuild::charging(this) && t.shoot_warmup.get() >= t.outer.min_warmup.get() {
            if let Some(ty) = TurretBuild::peek_ammo(this) {
                TurretBuild::shoot(this, ty);
            }
            t.reload_counter().set(t.outer.reload.get());
        }
    }

    /// `turnToTarget(float targetRot)`
    pub fn turn_to_target(this: &dyn Buildingc, target_rot: f32) {
        let me = Self::of(this);
        let t = TurretBuild::of(this);
        let fract = if me.bullets.borrow().is_empty() { 1.0 } else { me.outer.firing_move_fract.get() };
        t.base_rotation().set(Angles::move_toward(t.base_rotation().get(), target_rot, this.efficiency() * t.outer.rotate_speed.get() * this.delta() * fract));
    }

    /// `handleBullet(Bullet bullet, float offsetX, float offsetY, float angleOffset)`
    pub fn handle_bullet(this: &dyn Buildingc, bullet: Option<&Rc<dyn Bulletc>>, offset_x: f32, offset_y: f32, angle_offset: f32) {
        if let Some(bullet) = bullet {
            let me = Self::of(this);
            me.bullets.borrow_mut().push(Rc::new(BulletEntry::new(bullet.clone(), offset_x, offset_y, angle_offset, me.outer.shoot_duration.get())));
        }
    }
}

#[allow(unused_variables)]
impl LaserTurret {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<LaserTurret>().expect("ClassCastException: not a LaserTurret");
        (PowerTurret::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let base = this.find_class::<crate::world::blocks::defense::turrets::base_turret::BaseTurret>().expect("BaseTurret");
        let reload = this.find_class::<crate::world::blocks::defense::turrets::reload_turret::ReloadTurret>().expect("ReloadTurret").reload.get();
        stats.remove(Stat::booster());
        if let Some(coolant) = base.coolant.get() {
            let cb = coolant.as_liquid_base().expect("ConsumeLiquidBase");
            let me: &'static LaserTurret = crate::world::consumers::consume::static_ref(a);
            stats.add(Stat::input(), StatValues::boosters(reload, cb.liquid_base().amount.get(), base.coolant_multiplier.get(), false, std::rc::Rc::new(move |l| me.consumes_liquid(l))));
        }
    }

}
