// port of: Mindustry-160.8/core/src/mindustry/type/weapons/RepairBeamWeapon.java

use std::cell::Cell;

use arc_core::graphics::color::Color;

use crate::type_::weapon::{leak, Weapon, WeaponVt};
use std::rc::Rc;
use arc_core::math::angles::Angles;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::core::world::World;
use crate::entities::comp::weapons_comp::MountRef;
use crate::entities::units::weapon_mount::WeaponMount;
use crate::entities::units_class::Units;
use crate::gen_::*;
use crate::type_::weapon::WeaponT;
use crate::vars::Vars;

/// `RepairBeamWeapon`
#[derive(Clone)]
pub struct RepairBeamWeapon {
    pub weapon: Weapon,
    pub laser: std::cell::RefCell<arc_core::graphics::g2d::texture_region::TextureRegion>,
    pub laser_end: std::cell::RefCell<arc_core::graphics::g2d::texture_region::TextureRegion>,
    pub laser_top: std::cell::RefCell<arc_core::graphics::g2d::texture_region::TextureRegion>,
    pub laser_top_end: std::cell::RefCell<arc_core::graphics::g2d::texture_region::TextureRegion>,
    pub target_buildings: Cell<bool>,
    pub target_units: Cell<bool>,
    pub repair_speed: Cell<f32>,
    pub fraction_repair_speed: Cell<f32>,
    pub beam_width: Cell<f32>,
    pub pulse_radius: Cell<f32>,
    pub pulse_stroke: Cell<f32>,
    pub width_sin_mag: Cell<f32>,
    pub width_sin_scl: Cell<f32>,
    pub recent_damage_multiplier: Cell<f32>,
    pub laser_color: Cell<Color>,
    pub laser_top_color: Cell<Color>,
    pub heal_color: Cell<Color>,
    pub heal_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
}

impl std::ops::Deref for RepairBeamWeapon {
    type Target = Weapon;

    fn deref(&self) -> &Weapon {
        &self.weapon
    }
}

crate::impl_weapon!(RepairBeamWeapon, weapon);

impl RepairBeamWeapon {
    /// The class table of the weapon behavior.
    pub const WVT: WeaponVt = WeaponVt { add_stats: Self::add_stats_vt, find_target: Self::find_target, check_target: Self::check_target, shoot: Self::shoot, update: Self::update, dps: Self::dps, init: Self::init, load: Self::load_vt, draw: Self::draw, ..Weapon::WVT };

    /// The fields and the constructor body of `RepairBeamWeapon(String name)`.
    pub fn new_part_name(name: &str) -> RepairBeamWeapon {
        let this = RepairBeamWeapon {
            weapon: Weapon::new_part_name(name),
            laser: Default::default(),
            laser_end: Default::default(),
            laser_top: Default::default(),
            laser_top_end: Default::default(),
            target_buildings: Cell::new(false),
            target_units: Cell::new(true),
            repair_speed: Cell::new(0.3),
            fraction_repair_speed: Cell::new(0.0),
            beam_width: Cell::new(1.0),
            pulse_radius: Cell::new(6.0),
            pulse_stroke: Cell::new(2.0),
            width_sin_mag: Cell::new(0.0),
            width_sin_scl: Cell::new(4.0),
            recent_damage_multiplier: Cell::new(0.1),
            laser_color: Cell::new(Color::value_of("98ffa9")),
            laser_top_color: Cell::new(Color::white),
            heal_color: Cell::new(crate::graphics::pal::Pal::heal),
            heal_effect: Cell::new(crate::content::fx::Fx::heal_block_full().this()),
        };
        this.reload.set(1.0);
        this.predict_target.set(false);
        this.auto_target.set(true);
        this.controllable.set(false);
        this.rotate.set(true);
        this.mount_type.set(HealBeamMount::new);
        this.recoil.set(0.0);
        this.no_attack.set(true);
        this.use_attack_range.set(false);
        *this.active_sound.borrow_mut() = crate::gen_::Sounds::beamHeal();
        this
    }

    /// `RepairBeamWeapon(String name)`
    pub fn new_name(name: &str) -> &'static RepairBeamWeapon {
        leak(Self::new_part_name(name))
    }

    /// The fields and the constructor body of `RepairBeamWeapon()`.
    pub fn new_part() -> RepairBeamWeapon {
        let this = RepairBeamWeapon {
            weapon: Weapon::new_part(),
            laser: Default::default(),
            laser_end: Default::default(),
            laser_top: Default::default(),
            laser_top_end: Default::default(),
            target_buildings: Cell::new(false),
            target_units: Cell::new(true),
            repair_speed: Cell::new(0.3),
            fraction_repair_speed: Cell::new(0.0),
            beam_width: Cell::new(1.0),
            pulse_radius: Cell::new(6.0),
            pulse_stroke: Cell::new(2.0),
            width_sin_mag: Cell::new(0.0),
            width_sin_scl: Cell::new(4.0),
            recent_damage_multiplier: Cell::new(0.1),
            laser_color: Cell::new(Color::value_of("98ffa9")),
            laser_top_color: Cell::new(Color::white),
            heal_color: Cell::new(crate::graphics::pal::Pal::heal),
            heal_effect: Cell::new(crate::content::fx::Fx::heal_block_full().this()),
        };
        this.reload.set(1.0);
        this.predict_target.set(false);
        this.auto_target.set(true);
        this.controllable.set(false);
        this.rotate.set(true);
        this.mount_type.set(HealBeamMount::new);
        this.recoil.set(0.0);
        this.no_attack.set(true);
        this.use_attack_range.set(false);
        *this.active_sound.borrow_mut() = crate::gen_::Sounds::beamHeal();
        this
    }

    /// `RepairBeamWeapon()`
    pub fn new() -> &'static RepairBeamWeapon {
        leak(Self::new_part())
    }
}

/// `RepairBeamWeapon.HealBeamMount`: the extra fields of the mount (`WeaponMount.extra`).
#[derive(Default)]
pub struct HealBeamMount {
    pub offset: Vec2,
    pub last_end: Vec2,
    pub strength: f32,
    pub effect_timer: f32,
}

impl HealBeamMount {
    /// `HealBeamMount(Weapon weapon)`
    #[allow(clippy::new_ret_no_self)]
    pub fn new(weapon: &'static dyn WeaponT) -> WeaponMount {
        let mut m = WeaponMount::new(weapon);
        m.extra = Some(Box::new(HealBeamMount::default()));
        m
    }
}

impl RepairBeamWeapon {
    /// `dps()`
    pub fn dps(_this: &dyn WeaponT) -> f32 {
        0.0
    }

    /// `init()`
    pub fn init(this: &dyn WeaponT) {
        Weapon::init_base(this);
        this.bullet.get().unwrap_or_else(|| panic!("NullPointerException: Weapon.bullet")).heal_percent.set(this.part::<RepairBeamWeapon>().fraction_repair_speed.get());
    }

    /// `findTarget(Unit unit, float x, float y, float range, boolean air, boolean ground)`
    pub fn find_target(this: &dyn WeaponT, unit: &Rc<dyn Unitc>, x: f32, y: f32, range: f32, _air: bool, _ground: bool) -> Option<Rc<dyn Teamc>> {
        let me = this.part::<RepairBeamWeapon>();
        let out = if me.target_units.get() { Units::closest(unit.team(), x, y, range, |u| !Rc::ptr_eq(&(u.clone() as Rc<dyn Entityc>), &(unit.clone() as Rc<dyn Entityc>)) && u.damaged()) } else { None };
        if out.is_some() || !me.target_buildings.get() {
            return out.map(|u| u as Rc<dyn Teamc>);
        }
        Units::find_ally_tile(unit.team(), x, y, range, |b| b.damaged()).map(|b| b as Rc<dyn Teamc>)
    }

    /// `checkTarget(Unit unit, Teamc target, float x, float y, float range)`
    pub fn check_target(_this: &dyn WeaponT, unit: &Rc<dyn Unitc>, target: &Rc<dyn Teamc>, _x: f32, _y: f32, range: f32) -> bool {
        !(target.within_xy(unit.x(), unit.y(), range + unit.hit_size() / 2.0)
            && std::ptr::eq(target.team(), unit.team())
            && target.as_healthc().is_some_and(|u| u.damaged() && u.is_valid()))
    }

    /// `shoot(Unit unit, WeaponMount mount, float shootX, float shootY, float rotation)`
    pub fn shoot(_this: &dyn WeaponT, _unit: &Rc<dyn Unitc>, _mount: &MountRef, _shoot_x: f32, _shoot_y: f32, _rotation: f32) {
        // does nothing, shooting is handled in update()
    }

    /// `update(Unit unit, WeaponMount mount)`
    pub fn update(this: &dyn WeaponT, unit: &Rc<dyn Unitc>, mount: &MountRef) {
        Weapon::update_base(this, unit, mount);
        let me = this.part::<RepairBeamWeapon>();
        let delta = Time::get().delta;

        let weapon_rotation = unit.rotation() - 90.0;
        let wx = unit.x() + Angles::trnsx_xy(weapon_rotation, me.x.get(), me.y.get());
        let wy = unit.y() + Angles::trnsy_xy(weapon_rotation, me.x.get(), me.y.get());

        let mut can_shoot = mount.borrow().shoot;

        if !me.auto_target.get() {
            let mut m = mount.borrow_mut();
            m.target = None;
            let (aim_x, aim_y) = (m.aim_x, m.aim_y);
            let heal = m.extra.as_mut().and_then(|e| e.downcast_mut::<HealBeamMount>()).expect("HealBeamMount");
            if can_shoot {
                heal.last_end.set_xy(aim_x, aim_y);
                if !me.rotate.get() && !Angles::within(Angles::angle(wx, wy, aim_x, aim_y), unit.rotation(), me.shoot_cone.get()) {
                    can_shoot = false;
                }
            }

            // limit range
            heal.last_end.sub_xy(wx, wy).limit(me.weapon.range()).add_xy(wx, wy);
            let last_end = heal.last_end;
            drop(m);

            if me.target_buildings.get() {
                // snap to closest building
                let team = unit.team();
                let mut found: Option<(Rc<dyn Buildingc>, f32, f32)> = None;
                World::raycast_each_world(wx, wy, last_end.x, last_end.y, |x, y| {
                    if let Some(build) = Vars::world().build(x, y) {
                        if std::ptr::eq(build.team(), team) && build.damaged() {
                            found = Some((build, x as f32 * Vars::tilesize as f32, y as f32 * Vars::tilesize as f32));
                            return true;
                        }
                    }
                    false
                });
                if let Some((build, ex, ey)) = found {
                    let mut m = mount.borrow_mut();
                    m.target = Some(build as Rc<dyn Teamc>);
                    m.extra.as_mut().and_then(|e| e.downcast_mut::<HealBeamMount>()).expect("HealBeamMount").last_end.set_xy(ex, ey);
                }
            }

            if me.target_units.get() {
                // TODO does not support healing units manually yet
            }
        }

        let target = mount.borrow().target.clone();
        {
            let mut m = mount.borrow_mut();
            let heal = m.extra.as_mut().and_then(|e| e.downcast_mut::<HealBeamMount>()).expect("HealBeamMount");
            heal.strength = Mathf::lerp_delta(heal.strength, Mathf::num(if me.auto_target.get() { target.is_some() } else { can_shoot }) as f32, 0.2);
        }

        // create heal effect periodically
        if can_shoot {
            if let Some(b) = target.as_ref().and_then(|t| t.rc_buildingc()) {
                if b.damaged() {
                    let fire = {
                        let mut m = mount.borrow_mut();
                        let heal = m.extra.as_mut().and_then(|e| e.downcast_mut::<HealBeamMount>()).expect("HealBeamMount");
                        heal.effect_timer += delta;
                        heal.effect_timer >= me.reload.get()
                    };
                    if fire {
                        me.heal_effect.get().at_full(b.x(), b.y(), 0.0, me.heal_color.get(), Some(Rc::new(b.block())));
                        mount.borrow_mut().extra.as_mut().and_then(|e| e.downcast_mut::<HealBeamMount>()).expect("HealBeamMount").effect_timer = 0.0;
                    }
                }
            }
        }

        if can_shoot {
            if let Some(u) = target.as_ref().and_then(|t| t.as_healthc()) {
                let strength = mount.borrow().extra.as_ref().and_then(|e| e.downcast_ref::<HealBeamMount>()).expect("HealBeamMount").strength;
                let base_amount = me.repair_speed.get() * strength * delta + me.fraction_repair_speed.get() * strength * delta * u.max_health() / 100.0;
                let recent = target.as_ref().and_then(|t| t.as_buildingc()).is_some_and(|b| b.was_recently_damaged());
                u.heal_amount((if recent { me.recent_damage_multiplier.get() } else { 1.0 }) * base_amount);
            }
        }
    }
}

#[allow(unused_variables)]
impl RepairBeamWeapon {
    fn add_stats_vt(this: &dyn WeaponT, u: &'static dyn crate::type_::unit_type::UnitTypeT, t: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit};
        let w = this.part::<RepairBeamWeapon>();
        t.row();
        t.add_str(&format!("[lightgray]{}: {}[white]{} {}", Stat::repairSpeed().localized(), if this.weapon().mirror.get() { "2x " } else { "" }, (w.repair_speed.get() * 60.0) as i32, StatUnit::perSecond().localized()));
    }
}

impl RepairBeamWeapon {
    /// `load()`
    pub fn load_vt(this: &dyn WeaponT) {
        Weapon::load_base(this);
        let w = this.part::<RepairBeamWeapon>();
        let atlas = arc_core::core::Core::atlas();
        *w.laser.borrow_mut() = atlas.find("laser-white");
        *w.laser_end.borrow_mut() = atlas.find("laser-white-end");
        *w.laser_top.borrow_mut() = atlas.find("laser-top");
        *w.laser_top_end.borrow_mut() = atlas.find("laser-top-end");
    }

    /// `draw(Unit unit, WeaponMount mount)`
    pub fn draw(this: &dyn WeaponT, unit: &dyn Unitc, mount: &WeaponMount) {
        use arc_core::graphics::g2d::draw::Draw;
        Weapon::draw_base(this, unit, mount);

        let w = this.part::<RepairBeamWeapon>();
        let heal = mount.extra.as_ref().and_then(|e| e.downcast_ref::<HealBeamMount>()).expect("HealBeamMount");

        if unit.can_shoot() {
            let weapon_rotation = unit.rotation() - 90.0;
            let wx = unit.x() + Angles::trnsx_xy(weapon_rotation, w.x.get(), w.y.get());
            let wy = unit.y() + Angles::trnsy_xy(weapon_rotation, w.x.get(), w.y.get());
            let z = Draw::get_z();
            let mut last_end = heal.last_end;
            let mut offset = heal.offset;
            let target = if w.controllable.get() { None } else { mount.target.as_ref().map(|t| crate::world::blocks::units::repair_turret::BeamTarget {
                x: t.x(),
                y: t.y(),
                hit_size: t.as_hitboxc().map(|h| h.hit_size()).or_else(|| t.as_buildingc().map(|b| b.hit_size())).unwrap_or(0.0),
                rotation: t.as_rotc().map_or(0.0, |r| r.rotation()),
                id: Some(t.id()),
            }) };
            crate::world::blocks::units::repair_turret::RepairTurret::draw_beam(
                wx,
                wy,
                unit.rotation() + mount.rotation,
                w.shoot_y.get(),
                unit.id(),
                target,
                heal.strength,
                w.pulse_stroke.get(),
                w.pulse_radius.get(),
                w.beam_width.get() + Mathf::sin_scl(Time::get().time, w.width_sin_scl.get(), w.width_sin_mag.get()),
                &mut last_end,
                &mut offset,
                &w.laser_color.get(),
                &w.laser_top_color.get(),
                [&w.laser.borrow(), &w.laser_end.borrow(), &w.laser_top.borrow(), &w.laser_top_end.borrow()],
            );
            Draw::z(z);
        }
    }
}
