// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/turrets/ContinuousTurret.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::world::blocks::defense::turrets::turret::{BulletEntry, TurretBuild, TurretBuildVt};
use crate::world::blocks::defense::turrets::reload_turret::ReloadTurretBuildVt;
use crate::gen_::Bulletc;
use arc_core::math::angles::Angles;
use arc_core::math::mathf::Mathf;
use arc_core::math::geom::vec2::Vec2;
use std::cell::RefCell;
use crate::entities::bullet::continuous_bullet_type::ContinuousBulletType;
use crate::world::consumers::consume_liquid::ConsumeLiquid;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::defense::turrets::turret::Turret;

/// `ContinuousTurret`
pub struct ContinuousTurret {
    pub turret: Turret,
    pub shoot_type: Cell<Option<&'static dyn crate::entities::bullet::bullet_type::BulletTypeT>>,
    /// Speed at which the turret can change its bullet "aim" distance. This is only used for point laser bullets.
    pub aim_change_speed: Cell<f32>,
    pub scale_damage_efficiency: Cell<bool>,
}

impl std::ops::Deref for ContinuousTurret {
    type Target = Turret;

    fn deref(&self) -> &Turret {
        &self.turret
    }
}

crate::impl_content!(ContinuousTurret, turret, ContinuousTurret::VT, unlockable);
crate::impl_block!(ContinuousTurret, ContinuousTurret::BVT);

impl ContinuousTurret {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.turrets.ContinuousTurret", ..Turret::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(ContinuousTurretBuild::create), ..Turret::BVT };

    /// The fields and the constructor body of `ContinuousTurret(String name)`.
    pub fn new_part(name: &str) -> ContinuousTurret {
        let this = ContinuousTurret {
            turret: Turret::new_part(name),
            shoot_type: Cell::new(crate::content::bullets::Bullets::placeholder_opt()),
            aim_change_speed: Cell::new(f32::INFINITY),
            scale_damage_efficiency: Cell::new(false),
        };
        this.coolant_multiplier.set(1.0);
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space);
        this.display_ammo_multiplier.set(false);
        this
    }

    /// `ContinuousTurret(String name)`
    pub fn new(name: &str) -> &'static ContinuousTurret {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `ContinuousTurret.ContinuousTurretBuild`
pub struct ContinuousTurretBuild {
    pub turret_build: TurretBuild,
    /// the outer block (`ContinuousTurret.this`)
    pub outer: &'static ContinuousTurret,
    pub bullets: RefCell<Vec<Rc<BulletEntry>>>,
    pub last_length: Cell<f32>,
}

impl std::ops::Deref for ContinuousTurretBuild {
    type Target = TurretBuild;

    fn deref(&self) -> &TurretBuild {
        &self.turret_build
    }
}

crate::gen_::building::impl_building!(ContinuousTurretBuild, turret_build, ContinuousTurretBuild::VT);

impl ContinuousTurretBuild {
    pub const VT: BuildingVt = BuildingVt {
        should_consume: |this| TurretBuild::of(this).is_shooting.get(),
        update_tile: Self::update_tile,
        version: |_| 3,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "ContinuousTurretBuild".to_string(),
        ..TurretBuild::VT
    };

    /// The fields of a new `ContinuousTurretBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ContinuousTurretBuild {
        let c: &'static dyn ContentT = outer;
        ContinuousTurretBuild {
            turret_build: { let t = TurretBuild::new_part(outer); t.tvt.set(&ContinuousTurretBuild::TVT); t.reload_turret_build.rvt.set(&ContinuousTurretBuild::RVT); t.reload_turret_build.base_turret_build.btvt.set(&ContinuousTurretBuild::BTVT); t },
            outer: c.find_class::<ContinuousTurret>().expect("ClassCastException: not a ContinuousTurret"),
            bullets: RefCell::new(Vec::new()),
            last_length: Cell::new(outer.size.get() as f32 * 4.0),
        }
    }

    /// `new ContinuousTurretBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ContinuousTurretBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ContinuousTurretBuild {
        this.find_class::<ContinuousTurretBuild>().expect("ClassCastException: not a ContinuousTurretBuild")
    }

    pub const RVT: ReloadTurretBuildVt = ReloadTurretBuildVt { update_cooling: |_| {}, ..TurretBuild::RVT };
    pub const BTVT: crate::world::blocks::defense::turrets::base_turret::BaseTurretBuildVt = crate::world::blocks::defense::turrets::base_turret::BaseTurretBuildVt { estimate_dps: Self::estimate_dps };
    pub const TVT: TurretBuildVt = TurretBuildVt {
        use_ammo: |this| Self::of(this).outer.shoot_type.get(),
        has_ammo: |this| this.can_consume(),
        peek_ammo: |this| Self::of(this).outer.shoot_type.get(),
        get_ammo_fraction: Self::get_ammo_fraction,
        update_reload: |_| {},
        update_shooting: Self::update_shooting,
        turn_to_target: |this, target_rot| {
            let t = TurretBuild::of(this);
            t.base_rotation().set(Angles::move_toward(t.base_rotation().get(), target_rot, this.efficiency() * t.outer.rotate_speed.get() * this.delta()));
        },
        handle_bullet: Self::handle_bullet,
        should_active_sound: |this| !Self::of(this).bullets.borrow().is_empty(),
        active_sound_volume: |_| 1.0,
        ..TurretBuild::TVT
    };

    /// `estimateDps()`
    pub fn estimate_dps(this: &dyn Buildingc) -> f32 {
        if !TurretBuild::has_ammo(this) {
            return 0.0;
        }
        let ty = Self::of(this).outer.shoot_type.get().expect("shootType");
        let interval = (ty as &dyn ContentT).find_class::<ContinuousBulletType>().map_or(5.0, |c| c.damage_interval.get());
        ty.damage.get() * 60.0 / interval
    }

    /// `getAmmoFraction()`
    pub fn get_ammo_fraction(this: &dyn Buildingc) -> f32 {
        let mut ammo_fract = this.efficiency();
        if let Some(c) = Self::of(this).outer.find_consumer(|f| f.as_liquid_base().is_some()) {
            if let Some(cons) = c.as_any().downcast_ref::<ConsumeLiquid>() {
                ammo_fract = ammo_fract.min(this.liquids().as_ref().unwrap().get(cons.liquid()) / this.block().liquid_capacity.get());
            }
        }
        ammo_fract
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        (TurretBuild::VT.update_tile)(this);
        let me = Self::of(this);
        let t = TurretBuild::of(this);

        me.bullets.borrow_mut().retain(|b| {
            !(!b.bullet.is_added() || b.bullet.type_opt().is_none() || !b.bullet.owner().is_some_and(|o| std::ptr::addr_eq(Rc::as_ptr(&o), this as *const dyn Buildingc as *const dyn crate::gen_::Entityc)))
        });

        let entries: Vec<Rc<BulletEntry>> = me.bullets.borrow().clone();
        if !entries.is_empty() {
            for entry in entries.iter() {
                Self::update_bullet(this, entry);
            }

            t.was_shooting.set(true);
            t.heat.set(1.0);
            t.cur_recoil.set(t.outer.recoil.get());
        }
    }

    /// `updateBullet(BulletEntry entry)`
    pub fn update_bullet(this: &dyn Buildingc, entry: &BulletEntry) {
        let me = Self::of(this);
        let t = TurretBuild::of(this);
        let o = t.outer;
        let rotation = t.base_rotation().get();
        let bullet_x = this.x() + Angles::trnsx_xy(rotation - 90.0, o.shoot_x.get() + entry.x, o.shoot_y.get() + entry.y);
        let bullet_y = this.y() + Angles::trnsy_xy(rotation - 90.0, o.shoot_x.get() + entry.x, o.shoot_y.get() + entry.y);
        let angle = rotation + entry.rotation;

        entry.bullet.set_rotation(angle);
        entry.bullet.set(bullet_x, bullet_y);

        let tp = *t.target_pos.borrow();
        let shoot_length = Mathf::dst(this.x(), this.y(), tp.x, tp.y).min(TurretBuild::range_of(this));
        let cur_length = Mathf::dst(this.x(), this.y(), entry.bullet.aim_x(), entry.bullet.aim_y());
        let result_length = Mathf::approach_delta(cur_length, shoot_length, me.outer.aim_change_speed.get());
        me.last_length.set(result_length);

        let mut v = Vec2::new(0.0, 0.0);
        v.trns(rotation, result_length).add_xy(this.x(), this.y());
        entry.bullet.set_aim_x(v.x);
        entry.bullet.set_aim_y(v.y);

        if me.outer.scale_damage_efficiency.get() {
            entry.bullet.set_damage(entry.bullet.type_().damage.get() * this.efficiency().min(1.0) * this.time_scale() * entry.bullet.damage_multiplier());
        }

        if t.is_shooting.get() && TurretBuild::has_ammo(this) {
            entry.bullet.set_time(entry.bullet.lifetime() * entry.bullet.type_().optimal_life_fract.get() * t.shoot_warmup.get().min(this.efficiency()));
            entry.bullet.set_keep_alive(true);
        }
    }

    /// `updateShooting()`
    pub fn update_shooting(this: &dyn Buildingc) {
        let me = Self::of(this);
        if !me.bullets.borrow().is_empty() {
            return;
        }

        let t = TurretBuild::of(this);
        if this.can_consume() && !TurretBuild::charging(this) && t.shoot_warmup.get() >= t.outer.min_warmup.get() {
            if let Some(ty) = TurretBuild::peek_ammo(this) {
                TurretBuild::shoot(this, ty);
            }
        }
    }

    /// `handleBullet(Bullet bullet, float offsetX, float offsetY, float angleOffset)`
    pub fn handle_bullet(this: &dyn Buildingc, bullet: Option<&Rc<dyn Bulletc>>, offset_x: f32, offset_y: f32, angle_offset: f32) {
        if let Some(bullet) = bullet {
            let me = Self::of(this);
            let t = TurretBuild::of(this);
            me.bullets.borrow_mut().push(Rc::new(BulletEntry::new(bullet.clone(), offset_x, offset_y, angle_offset, 0.0)));
            let mut v = Vec2::new(0.0, 0.0);
            v.trns(t.base_rotation().get(), t.outer.shoot_y.get() + me.last_length.get()).add_xy(this.x(), this.y());
            bullet.set_aim_x(v.x);
            bullet.set_aim_y(v.y);
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (TurretBuild::VT.write)(this, write);
        write.f(Self::of(this).last_length.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (TurretBuild::VT.read_revision)(this, read, revision);
        if revision >= 3 {
            Self::of(this).last_length.set(read.f());
        }
    }
}

#[allow(unused_variables)]
impl ContinuousTurret {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<ContinuousTurret>().expect("ClassCastException: not a ContinuousTurret");
        (Turret::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add(Stat::ammo(), StatValues::ammo(vec![(a.this() as &'static dyn crate::ctype::unlockable_content::UnlockableT, a.shoot_type.get().expect("shootType"))], false, false, None));
        stats.remove(Stat::reload());
        stats.remove(Stat::inaccuracy());
    }

}
