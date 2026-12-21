// port of: Mindustry-160.8/core/src/mindustry/type/Weapon.java


//! Port notes: weapons are configuration objects of unit types (leaked, `&'static dyn WeaponT`); `copy()` is
//! `Object.clone()` (a shallow copy: the bullet, pattern and parts are shared), every class derives `Clone`.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::math::angles::Angles;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::{java_fmax, java_fmin, Mathf};
use arc_core::util::time::Time;

use crate::entities::bullet::bullet_type::BulletTypeT;
use crate::entities::comp::weapons_comp::MountRef;
use crate::entities::mover::Mover;
use crate::entities::units::weapon_mount::WeaponMount;
use crate::entities::predict::Predict;
use crate::entities::units_class::Units;
use crate::gen_::*;
use crate::vars::Vars;

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

/// A weapon of any class.
pub trait WeaponT: Any {
    /// The `Weapon` part.
    fn weapon(&self) -> &Weapon;

    /// The class table of the class of this object.
    fn wvt(&self) -> &'static WeaponVt;

    fn as_any(&self) -> &dyn Any;

    /// `copy()`
    fn copy(&self) -> &'static dyn WeaponT;
}

impl std::ops::Deref for dyn WeaponT {
    type Target = Weapon;

    fn deref(&self) -> &Weapon {
        self.weapon()
    }
}

/// Leaks a weapon (weapons live as long as their unit type).
pub fn leak<T: WeaponT>(w: T) -> &'static T {
    let r: &'static T = Box::leak(Box::new(w));
    r.weapon().self_ref.set(Some(r));
    r
}

/// The `WeaponT` boilerplate of a subclass whose `Weapon` part is reached through its parent field.
#[macro_export]
macro_rules! impl_weapon {
    ($ty:ty, $parent:ident) => {
        impl $crate::type_::weapon::WeaponT for $ty {
            fn weapon(&self) -> &$crate::type_::weapon::Weapon {
                $crate::type_::weapon::WeaponT::weapon(&self.$parent)
            }

            fn wvt(&self) -> &'static $crate::type_::weapon::WeaponVt {
                &<$ty>::WVT
            }

            fn as_any(&self) -> &dyn std::any::Any {
                self
            }

            fn copy(&self) -> &'static dyn $crate::type_::weapon::WeaponT {
                $crate::type_::weapon::leak(self.clone())
            }
        }
    };
}

/// The methods subclasses override (`const WVT: WeaponVt = WeaponVt { update: Self::update, ..Parent::WVT }`).
pub struct WeaponVt {
    /// `update(Unit unit, WeaponMount mount)`
    pub update: fn(&dyn WeaponT, &Rc<dyn Unitc>, &MountRef),
    /// `findTarget(Unit unit, float x, float y, float range, boolean air, boolean ground)`
    pub find_target: fn(&dyn WeaponT, &Rc<dyn Unitc>, f32, f32, f32, bool, bool) -> Option<Rc<dyn Teamc>>,
    /// `checkTarget(Unit unit, Teamc target, float x, float y, float range)`
    pub check_target: fn(&dyn WeaponT, &Rc<dyn Unitc>, &Rc<dyn Teamc>, f32, f32, f32) -> bool,
    /// `shoot(Unit unit, WeaponMount mount, float shootX, float shootY, float rotation)`
    pub shoot: fn(&dyn WeaponT, &Rc<dyn Unitc>, &MountRef, f32, f32, f32),
    /// `handleBullet(Unit unit, WeaponMount mount, Bullet bullet)`
    pub handle_bullet: fn(&dyn WeaponT, &Rc<dyn Unitc>, &MountRef, &Rc<dyn Bulletc>),
    /// `dps()`
    pub dps: fn(&dyn WeaponT) -> f32,
    /// `init()`
    pub init: fn(&dyn WeaponT),
    /// `draw(Unit unit, WeaponMount mount)`
    pub draw: fn(&dyn WeaponT, &dyn Unitc, &WeaponMount),
    /// `drawOutline(Unit unit, WeaponMount mount)`
    pub draw_outline: fn(&dyn WeaponT, &dyn Unitc, &WeaponMount),
    /// `load()`
    pub load: fn(&dyn WeaponT),
    /// `hasStats(UnitType u)`
    pub has_stats: fn(&dyn WeaponT, &'static dyn crate::type_::unit_type::UnitTypeT) -> bool,
    /// `addStats(UnitType u, Table t)`
    pub add_stats: fn(&dyn WeaponT, &'static dyn crate::type_::unit_type::UnitTypeT, &Rc<arc_core::scene::ui::layout::table::Table>),
}

/// `Weapon`
#[derive(Clone)]
pub struct Weapon {
    /// This weapon as the outer object (set by [`leak`]).
    pub self_ref: Cell<Option<&'static dyn WeaponT>>,
    /// displayed weapon region
    pub name: RefCell<String>,
    /// bullet shot
    pub bullet: Cell<Option<&'static dyn crate::entities::bullet::bullet_type::BulletTypeT>>,
    /// shell ejection effect
    pub eject_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    /// whether weapon should appear in the stats of a unit with this weapon
    pub display: Cell<bool>,
    /// whether to create a flipped copy of this weapon upon initialization. default: true
    pub mirror: Cell<bool>,
    /// whether to flip the weapon's sprite when rendering. internal use only - do not set!
    pub flip_sprite: Cell<bool>,
    /// whether to shoot the weapons in different arms one after another, rather than all at once; only valid when mirror = true
    pub alternate: Cell<bool>,
    /// whether to rotate toward the target independently of unit
    pub rotate: Cell<bool>,
    /// Whether to show the sprite of the weapon in the database.
    pub show_stat_sprite: Cell<bool>,
    /// rotation at which this weapon starts at.
    pub base_rotation: Cell<f32>,
    /// whether to draw the outline on top.
    pub top: Cell<bool>,
    /// whether to hold the bullet in place while firing; it will still require reload.
    pub continuous: Cell<bool>,
    /// whether this weapon uses continuous fire without reloading; implies continuous = true
    pub always_continuous: Cell<bool>,
    /// Speed at which the turret can change its bullet "aim" distance. This is only used for point laser bullets.
    pub aim_change_speed: Cell<f32>,
    /// whether this weapon can be aimed manually by players
    pub controllable: Cell<bool>,
    /// whether this weapon can be automatically aimed by the unit
    pub ai_controllable: Cell<bool>,
    /// whether this weapon is always shooting, regardless of targets ore cone
    pub always_shooting: Cell<bool>,
    /// whether to automatically target relevant units in update(); only works when controllable = false.
    pub auto_target: Cell<bool>,
    /// whether to perform target trajectory prediction
    pub predict_target: Cell<bool>,
    /// if true, this weapon is used for attack range calculations
    pub use_attack_range: Cell<bool>,
    /// ticks to wait in-between targets
    pub target_interval: Cell<f32>,
    /// ticks to wait in-between targets
    pub target_switch_interval: Cell<f32>,
    /// rotation speed of weapon when rotation is enabled, in degrees/t
    pub rotate_speed: Cell<f32>,
    /// weapon reload in frames
    pub reload: Cell<f32>,
    /// inaccuracy of degrees of each shot
    pub inaccuracy: Cell<f32>,
    /// intensity and duration of each shot's screen shake
    pub shake: Cell<f32>,
    /// visual weapon knockback.
    pub recoil: Cell<f32>,
    /// Number of additional counters for recoil.
    pub recoils: Cell<i32>,
    /// time taken for weapon to return to starting position in ticks. uses reload time by default
    pub recoil_time: Cell<f32>,
    /// power curve applied to visual recoil
    pub recoil_pow: Cell<f32>,
    /// ticks to cool down the heat region
    pub cooldown_time: Cell<f32>,
    /// projectile/effect offsets from center of weapon
    pub shoot_x: Cell<f32>,
    /// projectile/effect offsets from center of weapon
    pub shoot_y: Cell<f32>,
    /// offsets of weapon position on unit
    pub x: Cell<f32>,
    /// offsets of weapon position on unit
    pub y: Cell<f32>,
    /// Random spread on the X/Y axis.
    pub x_rand: Cell<f32>,
    /// Random spread on the X/Y axis.
    pub y_rand: Cell<f32>,
    /// pattern used for bullets
    pub shoot: Cell<&'static dyn crate::entities::pattern::shoot_pattern::ShootPatternT>,
    /// radius of shadow drawn under the weapon; <0 to disable
    pub shadow: Cell<f32>,
    /// fraction of velocity that is random
    pub velocity_rnd: Cell<f32>,
    /// extra velocity that is added as a fraction
    pub extra_velocity: Cell<f32>,
    /// fraction of lifetime that is random
    pub life_rnd: Cell<f32>,
    /// extra lifetime that is added as a fraction
    pub extra_life: Cell<f32>,
    /// The half-radius of the cone in which shooting will start.
    pub shoot_cone: Cell<f32>,
    /// Cone in which the weapon can rotate relative to its mount.
    pub rotation_limit: Cell<f32>,
    /// minimum weapon warmup before firing (this is not linear, do NOT use 1!)
    pub min_warmup: Cell<f32>,
    /// lerp speed for shoot warmup, only used for parts
    pub shoot_warmup_speed: Cell<f32>,
    /// lerp speed for shoot warmup, only used for parts
    pub smooth_reload_speed: Cell<f32>,
    /// If true, shoot warmup is linear instead of a curve.
    pub linear_warmup: Cell<bool>,
    /// random sound pitch range
    pub sound_pitch_min: Cell<f32>,
    /// random sound pitch range
    pub sound_pitch_max: Cell<f32>,
    /// whether shooter rotation is ignored when shooting.
    pub ignore_rotation: Cell<bool>,
    /// If true, this weapon cannot be used to attack targets.
    pub no_attack: Cell<bool>,
    /// min velocity required for this weapon to shoot. -1 to disable the limit.
    pub min_shoot_velocity: Cell<f32>,
    /// max velocity at which this weapon to shoot. -1 to disable the limit.
    pub max_shoot_velocity: Cell<f32>,
    /// should the shoot effects follow the unit (effects need followParent set to true for this to work)
    pub parentize_effects: Cell<bool>,
    /// internal value used for alternation - do not change!
    pub other_side: Cell<i32>,
    /// draw Z offset relative to the default value
    pub layer_offset: Cell<f32>,
    /// sound looped when shooting
    pub active_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// volume of active sound
    pub active_sound_volume: Cell<f32>,
    /// sound used for shooting
    pub shoot_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// volume of the shoot sound
    pub shoot_sound_volume: Cell<f32>,
    /// sound used when this weapon first fires; for continuous weapons only
    pub initial_shoot_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// sound used for weapons that have a delay
    pub charge_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// displayed region (autoloaded)
    pub region: RefCell<TextureRegion>,
    /// heat region, must be same size as region (optional)
    pub heat_region: RefCell<TextureRegion>,
    /// cell region, must be same size as region (optional)
    pub cell_region: RefCell<TextureRegion>,
    /// outline region to display if top is false
    pub outline_region: RefCell<TextureRegion>,
    /// heat region tint
    pub heat_color: Cell<Color>,
    /// status effect applied when shooting
    pub shoot_status: Cell<Option<&'static crate::type_::status_effect::StatusEffect>>,
    /// status effect duration when shot
    pub shoot_status_duration: Cell<f32>,
    /// whether this weapon should fire when its owner dies
    pub shoot_on_death: Cell<bool>,
    /// If not null and shootOnDeath == true, overrides the weapon's shoot effect only when its owner dies.
    pub shoot_on_death_effect: Cell<Option<&'static dyn crate::entities::effect_class::EffectT>>,

    pub parts: RefCell<Vec<&'static dyn crate::entities::part::draw_part::DrawPartT>>,
    /// the mount class of this weapon (`Func<Weapon, WeaponMount>`)
    pub mount_type: Cell<fn(&'static dyn WeaponT) -> crate::entities::units::weapon_mount::WeaponMount>,
}

impl WeaponT for Weapon {
    fn weapon(&self) -> &Weapon {
        self
    }

    fn wvt(&self) -> &'static WeaponVt {
        &Weapon::WVT
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn copy(&self) -> &'static dyn WeaponT {
        leak(self.clone())
    }
}

impl Weapon {
    pub const WVT: WeaponVt = WeaponVt {
        update: Weapon::update_base,
        find_target: Weapon::find_target_base,
        check_target: Weapon::check_target_base,
        shoot: Weapon::shoot_base,
        handle_bullet: Weapon::handle_bullet_base,
        dps: Weapon::dps_base,
        init: Weapon::init_base,
        draw: Weapon::draw_base,
        draw_outline: Weapon::draw_outline_base,
        load: Weapon::load_base,
        has_stats: |this, _| this.weapon().display.get(),
        add_stats: Weapon::add_stats_base,
    };

    /// `load()`
    pub fn load_base(this: &dyn WeaponT) {
        use arc_core::core::Core;
        let me = this.weapon();
        let name = me.name.borrow().clone();
        let atlas = Core::atlas();
        *me.region.borrow_mut() = atlas.find(&name);
        *me.heat_region.borrow_mut() = atlas.find(&format!("{name}-heat"));
        *me.cell_region.borrow_mut() = atlas.find(&format!("{name}-cell"));
        *me.outline_region.borrow_mut() = atlas.find(&format!("{name}-outline"));

        for part in me.parts.borrow().iter() {
            part.turret_shading.set(false);
            part.load(&name);
        }
    }

    /// `drawOutline(Unit unit, WeaponMount mount)`
    pub fn draw_outline_base(this: &dyn WeaponT, unit: &dyn Unitc, mount: &WeaponMount) {
        use arc_core::graphics::g2d::draw::Draw;
        let me = this.weapon();
        if !me.outline_region.borrow().found() {
            return;
        }

        let rotation = unit.rotation() - 90.0;
        let real_recoil = Mathf::pow(mount.recoil, me.recoil_pow.get()) * me.recoil.get();
        let weapon_rotation = rotation + if me.rotate.get() { mount.rotation } else { me.base_rotation.get() };
        let wx = unit.x() + Angles::trnsx_xy(rotation, me.x.get(), me.y.get()) + Angles::trnsx_xy(weapon_rotation, 0.0, -real_recoil);
        let wy = unit.y() + Angles::trnsy_xy(rotation, me.x.get(), me.y.get()) + Angles::trnsy_xy(weapon_rotation, 0.0, -real_recoil);

        Draw::set_xscl(-Mathf::sign_bool(me.flip_sprite.get()) as f32);
        Draw::rect_rot(&me.outline_region.borrow(), wx, wy, weapon_rotation);
        Draw::set_xscl(1.0);
    }

    /// `draw(Unit unit, WeaponMount mount)`
    pub fn draw_base(this: &dyn WeaponT, unit: &dyn Unitc, mount: &WeaponMount) {
        use crate::entities::part::draw_part::DrawPart;
        use crate::graphics::drawf::Drawf;
        use arc_core::graphics::blending::Blending;
        use arc_core::graphics::g2d::draw::Draw;
        let me = this.weapon();
        let utype = unit.type_();
        // apply layer offset, roll it back at the end
        let z = Draw::get_z();
        Draw::z(z + me.layer_offset.get());

        let rotation = unit.rotation() - 90.0;
        let real_recoil = Mathf::pow(mount.recoil, me.recoil_pow.get()) * me.recoil.get();
        let weapon_rotation = rotation + if me.rotate.get() { mount.rotation } else { me.base_rotation.get() };
        let wx = unit.x() + Angles::trnsx_xy(rotation, me.x.get(), me.y.get()) + Angles::trnsx_xy(weapon_rotation, 0.0, -real_recoil);
        let wy = unit.y() + Angles::trnsy_xy(rotation, me.x.get(), me.y.get()) + Angles::trnsy_xy(weapon_rotation, 0.0, -real_recoil);

        if me.shadow.get() > 0.0 {
            Drawf::shadow(wx, wy, me.shadow.get());
        }

        if me.top.get() {
            this.draw_outline(unit, mount);
        }

        let parts = me.parts.borrow();
        if !parts.is_empty() {
            DrawPart::with_params(|params| {
                params.set(mount.warmup, mount.reload / me.reload.get(), mount.smooth_reload, mount.heat, mount.recoil, mount.charge, wx, wy, weapon_rotation + 90.0);
                params.side_multiplier = if me.flip_sprite.get() { -1 } else { 1 };

                for part in parts.iter() {
                    let ri = part.recoil_index.get();
                    params.set_recoil(match &mount.recoils { Some(r) if ri >= 0 => r[ri as usize], _ => mount.recoil });
                    if part.under.get() {
                        utype.apply_color(unit);
                        part.draw(params);
                    }
                }
            });
        }

        let prev = Draw::xscl();

        Draw::set_xscl(Draw::xscl() * -Mathf::sign_bool(me.flip_sprite.get()) as f32);

        // fix color
        utype.apply_color(unit);

        if me.region.borrow().found() {
            Draw::rect_rot(&me.region.borrow(), wx, wy, weapon_rotation);
        }

        if me.cell_region.borrow().found() {
            Draw::color_c(&utype.cell_color(unit));
            Draw::rect_rot(&me.cell_region.borrow(), wx, wy, weapon_rotation);
            Draw::color();
        }

        if me.heat_region.borrow().found() && mount.heat > 0.0 {
            Draw::color_ca(&me.heat_color.get(), mount.heat);
            Draw::blend(Blending::additive);
            Draw::rect_rot(&me.heat_region.borrow(), wx, wy, weapon_rotation);
            Draw::blend_reset();
            Draw::color();
        }

        Draw::set_xscl(prev);

        if !parts.is_empty() {
            // TODO does it need an outline?
            DrawPart::with_params(|params| {
                for part in parts.iter() {
                    let ri = part.recoil_index.get();
                    params.set_recoil(match &mount.recoils { Some(r) if ri >= 0 => r[ri as usize], _ => mount.recoil });
                    if !part.under.get() {
                        utype.apply_color(unit);
                        part.draw(params);
                    }
                }
            });
        }

        Draw::set_xscl(1.0);

        Draw::z(z);
    }

    /// `dps()`
    pub fn dps_base(this: &dyn WeaponT) -> f32 {
        let me = this.weapon();
        let bullet = me.bullet.get().unwrap_or_else(|| panic!("NullPointerException: Weapon.bullet"));
        (bullet.estimate_dps() / me.reload.get()) * me.shoot.get().pattern().shots.get() as f32 * 60.0
    }

    /// The fields and the constructor body of `Weapon(String name)`.
    pub fn new_part_name(name: &str) -> Weapon {
        let this = Weapon {
            self_ref: Cell::new(None),
            name: RefCell::new(String::new()),
            bullet: Cell::new(crate::content::bullets::Bullets::placeholder_opt()),
            eject_effect: Cell::new(crate::content::fx::Fx::none().this()),
            display: Cell::new(true),
            mirror: Cell::new(true),
            flip_sprite: Cell::new(false),
            alternate: Cell::new(true),
            rotate: Cell::new(false),
            show_stat_sprite: Cell::new(true),
            base_rotation: Cell::new(0.0),
            top: Cell::new(true),
            continuous: Cell::new(false),
            always_continuous: Cell::new(false),
            aim_change_speed: Cell::new(f32::INFINITY),
            controllable: Cell::new(true),
            ai_controllable: Cell::new(true),
            always_shooting: Cell::new(false),
            auto_target: Cell::new(false),
            predict_target: Cell::new(true),
            use_attack_range: Cell::new(true),
            target_interval: Cell::new(40.0),
            target_switch_interval: Cell::new(70.0),
            rotate_speed: Cell::new(20.0),
            reload: Cell::new(1.0),
            inaccuracy: Cell::new(0.0),
            shake: Cell::new(0.0),
            recoil: Cell::new(1.5),
            recoils: Cell::new(-1),
            recoil_time: Cell::new(-1.0),
            recoil_pow: Cell::new(1.8),
            cooldown_time: Cell::new(20.0),
            shoot_x: Cell::new(0.0),
            shoot_y: Cell::new(3.0),
            x: Cell::new(5.0),
            y: Cell::new(0.0),
            x_rand: Cell::new(0.0),
            y_rand: Cell::new(0.0),
            shoot: Cell::new(crate::entities::pattern::shoot_pattern::ShootPattern::new()),
            shadow: Cell::new(-1.0),
            velocity_rnd: Cell::new(0.0),
            extra_velocity: Cell::new(0.0),
            life_rnd: Cell::new(0.0),
            extra_life: Cell::new(0.0),
            shoot_cone: Cell::new(5.0),
            rotation_limit: Cell::new(361.0),
            min_warmup: Cell::new(0.0),
            shoot_warmup_speed: Cell::new(0.1),
            smooth_reload_speed: Cell::new(0.15),
            linear_warmup: Cell::new(false),
            sound_pitch_min: Cell::new(0.8),
            sound_pitch_max: Cell::new(1.0),
            ignore_rotation: Cell::new(false),
            no_attack: Cell::new(false),
            min_shoot_velocity: Cell::new(-1.0),
            max_shoot_velocity: Cell::new(-1.0),
            parentize_effects: Cell::new(false),
            other_side: Cell::new(-1),
            layer_offset: Cell::new(0.0),
            active_sound: RefCell::new(crate::gen_::Sounds::none()),
            active_sound_volume: Cell::new(1.0),
            shoot_sound: RefCell::new(crate::gen_::Sounds::shoot()),
            shoot_sound_volume: Cell::new(1.0),
            initial_shoot_sound: RefCell::new(crate::gen_::Sounds::none()),
            charge_sound: RefCell::new(crate::gen_::Sounds::none()),
            region: RefCell::new(Default::default()),
            heat_region: RefCell::new(Default::default()),
            cell_region: RefCell::new(Default::default()),
            outline_region: RefCell::new(Default::default()),
            heat_color: Cell::new(crate::graphics::pal::Pal::turretHeat),
            shoot_status: Cell::new(crate::content::status_effects::StatusEffects::none_opt()),
            shoot_status_duration: Cell::new(60.0 * 5.0),
            shoot_on_death: Cell::new(false),
            shoot_on_death_effect: Cell::new(None),
            parts: RefCell::new(Vec::new()),
            mount_type: Cell::new(crate::entities::units::weapon_mount::WeaponMount::new),
        };
        *this.name.borrow_mut() = name.to_string();
        this
    }

    /// `Weapon(String name)`
    pub fn new_name(name: &str) -> &'static Weapon {
        leak(Self::new_part_name(name))
    }

    /// The fields and the constructor body of `Weapon()`.
    pub fn new_part() -> Weapon {
        Self::new_part_name("")
    }

    /// `Weapon()`
    pub fn new() -> &'static Weapon {
        leak(Self::new_part())
    }

    /// `range()`
    pub fn range(&self) -> f32 {
        self.bullet.get().map_or(0.0, |b| b.range.get())
    }
}

impl dyn WeaponT {
    /// `draw(Unit unit, WeaponMount mount)`
    pub fn draw(&self, unit: &dyn Unitc, mount: &WeaponMount) {
        (self.wvt().draw)(self, unit, mount)
    }

    /// `drawOutline(Unit unit, WeaponMount mount)`
    pub fn draw_outline(&self, unit: &dyn Unitc, mount: &WeaponMount) {
        (self.wvt().draw_outline)(self, unit, mount)
    }

    /// `load()`
    pub fn load(&self) {
        (self.wvt().load)(self)
    }

    /// `update(Unit unit, WeaponMount mount)`
    pub fn update(&self, unit: &Rc<dyn Unitc>, mount: &MountRef) {
        (self.wvt().update)(self, unit, mount)
    }

    /// `findTarget(Unit unit, float x, float y, float range, boolean air, boolean ground)`
    pub fn find_target(&self, unit: &Rc<dyn Unitc>, x: f32, y: f32, range: f32, air: bool, ground: bool) -> Option<Rc<dyn Teamc>> {
        (self.wvt().find_target)(self, unit, x, y, range, air, ground)
    }

    /// `checkTarget(Unit unit, Teamc target, float x, float y, float range)`
    pub fn check_target(&self, unit: &Rc<dyn Unitc>, target: &Rc<dyn Teamc>, x: f32, y: f32, range: f32) -> bool {
        (self.wvt().check_target)(self, unit, target, x, y, range)
    }

    /// `shoot(Unit unit, WeaponMount mount, float shootX, float shootY, float rotation)`
    pub fn shoot_at(&self, unit: &Rc<dyn Unitc>, mount: &MountRef, shoot_x: f32, shoot_y: f32, rotation: f32) {
        (self.wvt().shoot)(self, unit, mount, shoot_x, shoot_y, rotation)
    }

    /// `handleBullet(Unit unit, WeaponMount mount, Bullet bullet)`
    pub fn handle_bullet(&self, unit: &Rc<dyn Unitc>, mount: &MountRef, bullet: &Rc<dyn Bulletc>) {
        (self.wvt().handle_bullet)(self, unit, mount, bullet)
    }

    /// `dps()`
    pub fn dps(&self) -> f32 {
        (self.wvt().dps)(self)
    }

    /// `init()`
    pub fn init(&self) {
        (self.wvt().init)(self)
    }

    /// The `T` part of this object (`(T)this`): the object itself or its `Weapon` part.
    pub fn part<T: 'static>(&self) -> &T {
        if let Some(t) = self.as_any().downcast_ref::<T>() {
            return t;
        }
        if let Some(t) = (self.weapon() as &dyn Any).downcast_ref::<T>() {
            return t;
        }
        panic!("ClassCastException: {}", std::any::type_name::<T>());
    }

    /// This weapon as the outer object.
    pub fn this(&self) -> &'static dyn WeaponT {
        self.weapon().self_ref.get().unwrap_or_else(|| panic!("weapon used before leak()"))
    }

    /// `bulletRotation(Unit unit, WeaponMount mount, float bulletX, float bulletY)`
    pub fn bullet_rotation(&self, unit: &Rc<dyn Unitc>, mount: &MountRef, bullet_x: f32, bullet_y: f32) -> f32 {
        let m = mount.borrow();
        if self.rotate.get() {
            unit.rotation() + m.rotation
        } else {
            Angles::angle(bullet_x, bullet_y, m.aim_x, m.aim_y) + (unit.rotation() - Angles::angle(unit.x(), unit.y(), m.aim_x, m.aim_y)) + self.base_rotation.get()
        }
    }
}

impl Weapon {
    /// `init()`
    pub fn init_base(this: &dyn WeaponT) {
        if this.always_continuous.get() {
            this.continuous.set(true);
        }
    }

    /// `findTarget(Unit unit, float x, float y, float range, boolean air, boolean ground)`
    pub fn find_target_base(this: &dyn WeaponT, unit: &Rc<dyn Unitc>, x: f32, y: f32, range: f32, air: bool, ground: bool) -> Option<Rc<dyn Teamc>> {
        let target_under_blocks = unit.type_().target_under_blocks.get();
        Units::closest_target(
            unit.team(),
            x,
            y,
            range + this.shoot_y.get().abs(),
            |u| u.check_target(air, ground),
            |t| ground && (target_under_blocks || !t.block().under_bullets.get()),
        )
    }

    /// `checkTarget(Unit unit, Teamc target, float x, float y, float range)`
    pub fn check_target_base(this: &dyn WeaponT, unit: &Rc<dyn Unitc>, target: &Rc<dyn Teamc>, x: f32, y: f32, range: f32) -> bool {
        Units::invalidate_target(Some(&**target), unit.team(), x, y, range + this.shoot_y.get().abs())
    }

    /// `update(Unit unit, WeaponMount mount)`
    pub fn update_base(this: &dyn WeaponT, unit: &Rc<dyn Unitc>, mount: &MountRef) {
        let delta = Time::get().delta;
        let can = unit.can_shoot();
        let reload_multiplier = unit.reload_multiplier();
        let last_reload;
        {
            let mut m = mount.borrow_mut();
            last_reload = m.reload;
            m.reload = java_fmax(m.reload - delta * reload_multiplier, 0.0);
            m.recoil = Mathf::approach_delta(m.recoil, 0.0, reload_multiplier / this.recoil_time.get());
            if this.recoils.get() > 0 {
                if m.recoils.is_none() {
                    m.recoils = Some(vec![0.0; this.recoils.get() as usize]);
                }
                for i in 0..this.recoils.get() as usize {
                    let v = m.recoils.as_ref().unwrap()[i];
                    m.recoils.as_mut().unwrap()[i] = Mathf::approach_delta(v, 0.0, reload_multiplier / this.recoil_time.get());
                }
            }
            m.smooth_reload = Mathf::lerp_delta(m.smooth_reload, m.reload / this.reload.get(), this.smooth_reload_speed.get());
            let fsd = this.shoot.get().pattern().first_shot_delay.get();
            m.charge = if m.charging && fsd > 0.0 { Mathf::approach_delta(m.charge, 1.0, 1.0 / fsd) } else { 0.0 };

            let warmup_target = if (can && m.shoot) || (this.continuous.get() && m.bullet.is_some()) || m.charging { 1.0 } else { 0.0 };
            if this.linear_warmup.get() {
                m.warmup = Mathf::approach_delta(m.warmup, warmup_target, this.shoot_warmup_speed.get());
            } else {
                m.warmup = Mathf::lerp_delta(m.warmup, warmup_target, this.shoot_warmup_speed.get());
            }
        }

        let bullet = this.bullet.get().unwrap_or_else(|| panic!("NullPointerException: Weapon.bullet"));
        let urot = unit.rotation();
        let mount_x = unit.x() + Angles::trnsx_xy(urot - 90.0, this.x.get(), this.y.get());
        let mount_y = unit.y() + Angles::trnsy_xy(urot - 90.0, this.x.get(), this.y.get());

        // find a new target
        if !this.controllable.get() && this.auto_target.get() {
            let retarget = {
                let mut m = mount.borrow_mut();
                m.retarget -= delta;
                m.retarget <= 0.0
            };
            if retarget {
                let target = this.find_target(unit, mount_x, mount_y, bullet.range.get(), bullet.collides_air.get(), bullet.collides_ground.get());
                let mut m = mount.borrow_mut();
                m.retarget = if target.is_none() { this.target_interval.get() } else { this.target_switch_interval.get() };
                m.target = target;
            }

            let target = mount.borrow().target.clone();
            if let Some(t) = &target {
                if this.check_target(unit, t, mount_x, mount_y, bullet.range.get()) {
                    mount.borrow_mut().target = None;
                }
            }

            let mut shoot = false;
            let target = mount.borrow().target.clone();
            if let Some(t) = target {
                let size = t.as_hitboxc().map(|h| h.hit_size()).or_else(|| t.as_buildingc().map(|b| b.hit_size())).map_or(0.0, |s| s / 2.0);
                shoot = t.within_xy(mount_x, mount_y, bullet.range.get() + this.shoot_y.get().abs() + size) && can;

                let mut m = mount.borrow_mut();
                if this.predict_target.get() {
                    let to: Vec2 = Predict::intercept_bullet(&**unit, &*t, bullet);
                    m.aim_x = to.x;
                    m.aim_y = to.y;
                } else {
                    m.aim_x = t.x();
                    m.aim_y = t.y();
                }
            }

            let mut m = mount.borrow_mut();
            m.shoot = shoot;
            m.rotate = shoot;

            // note that shooting state is not affected, as these cannot be controlled
            // logic will return shooting as false even if these return true, which is fine
        }

        // rotate if applicable
        {
            let mut m = mount.borrow_mut();
            if this.rotate.get() && (m.rotate || m.shoot) && can {
                let axis_x = unit.x() + Angles::trnsx_xy(urot - 90.0, this.x.get(), this.y.get());
                let axis_y = unit.y() + Angles::trnsy_xy(urot - 90.0, this.x.get(), this.y.get());

                m.target_rotation = Angles::angle(axis_x, axis_y, m.aim_x, m.aim_y) - urot;
                m.rotation = Angles::move_toward(m.rotation, m.target_rotation, this.rotate_speed.get() * delta);
                if this.rotation_limit.get() < 360.0 {
                    let dst = Angles::angle_dist(m.rotation, this.base_rotation.get());
                    if dst > this.rotation_limit.get() / 2.0 {
                        m.rotation = Angles::move_toward(m.rotation, this.base_rotation.get(), dst - this.rotation_limit.get() / 2.0);
                    }
                }
            } else if !this.rotate.get() {
                m.rotation = this.base_rotation.get();
                m.target_rotation = Angles::angle(unit.x(), unit.y(), m.aim_x, m.aim_y);
            }
        }

        let weapon_rotation = urot - 90.0 + if this.rotate.get() { mount.borrow().rotation } else { this.base_rotation.get() };
        let bullet_x = mount_x + Angles::trnsx_xy(weapon_rotation, this.shoot_x.get(), this.shoot_y.get());
        let bullet_y = mount_y + Angles::trnsy_xy(weapon_rotation, this.shoot_x.get(), this.shoot_y.get());
        let shoot_angle = this.bullet_rotation(unit, mount, bullet_x, bullet_y);

        if this.always_shooting.get() {
            mount.borrow_mut().shoot = true;
        }

        // update continuous state
        let mount_bullet = mount.borrow().bullet.clone();
        if let (true, Some(mb)) = (this.continuous.get(), mount_bullet) {
            let same_type = mb.type_opt().is_some_and(|t| std::ptr::addr_eq(t as *const dyn BulletTypeT, bullet as *const dyn BulletTypeT));
            if !mb.is_added() || mb.time() >= mb.lifetime() || !same_type {
                mount.borrow_mut().bullet = None;
            } else {
                mb.set_rotation_angle(weapon_rotation + 90.0);
                mb.set(bullet_x, bullet_y);
                {
                    let mut m = mount.borrow_mut();
                    m.reload = this.reload.get();
                    m.recoil = 1.0;
                }
                let mut v = Vec2::default();
                v.trns(mb.rotation() + 180.0, mb.type_().recoil.get() * delta);
                unit.vel().add(&v);

                if !Vars::headless() && !std::sync::Arc::ptr_eq(&this.shoot_sound.borrow(), &crate::gen_::Sounds::none()) {
                    let mut m = mount.borrow_mut();
                    m.sound
                        .get_or_insert_with(|| crate::audio::sound_loop::SoundLoop::new(this.shoot_sound.borrow().clone(), 1.0))
                        .update(bullet_x, bullet_y, true);
                }

                let (aim_x, aim_y) = {
                    let m = mount.borrow();
                    (m.aim_x, m.aim_y)
                };
                // target length of laser
                let shoot_length = java_fmin(Mathf::dst(bullet_x, bullet_y, aim_x, aim_y), this.weapon().range());
                // current length of laser
                let cur_length = Mathf::dst(bullet_x, bullet_y, mb.aim_x(), mb.aim_y());
                // resulting length of the bullet (smoothed)
                let result_length = Mathf::approach_delta(cur_length, shoot_length, this.aim_change_speed.get());

                // actual aim end point based on length
                mount.borrow_mut().last_length = result_length;
                let mut v = Vec2::default();
                v.trns(shoot_angle, result_length).add(&Vec2::new(bullet_x, bullet_y));
                mb.set_aim_x(v.x);
                mb.set_aim_y(v.y);

                if this.always_continuous.get() && mount.borrow().shoot {
                    mb.set_time(mb.lifetime() * mb.type_().optimal_life_fract.get() * mount.borrow().warmup);
                    mb.set_keep_alive(true);
                    if let Some(status) = this.shoot_status.get() {
                        unit.apply_duration(status, this.shoot_status_duration.get());
                    }
                }
            }
        } else {
            // heat decreases when not firing
            let mut m = mount.borrow_mut();
            m.heat = java_fmax(m.heat - delta * reload_multiplier / this.cooldown_time.get(), 0.0);

            if let Some(sound) = &mut m.sound {
                sound.update(bullet_x, bullet_y, false);
            }
        }

        // flip weapon shoot side for alternating weapons
        let was_flipped = mount.borrow().side;
        {
            let (side, reload) = {
                let m = mount.borrow();
                (m.side, m.reload)
            };
            let mounts = unit.mounts().clone();
            let other = this.other_side.get();
            if other >= 0 && this.alternate.get() && side == this.flip_sprite.get() && (other as usize) < mounts.len() && reload <= this.reload.get() / 2.0 && last_reload > this.reload.get() / 2.0 {
                let mut o = mounts[other as usize].borrow_mut();
                o.side = !o.side;
                drop(o);
                let mut m = mount.borrow_mut();
                m.side = !m.side;
            }
        }

        if !Vars::headless() && !std::sync::Arc::ptr_eq(&this.active_sound.borrow(), &crate::gen_::Sounds::none()) {
            let (shoot, warmup) = {
                let m = mount.borrow();
                (m.shoot, m.warmup)
            };
            if shoot && can && warmup >= this.min_warmup.get() {
                let u: Rc<dyn crate::gen_::Unitc> = unit.clone();
                Vars::control().sound.loop_pos(&this.active_sound.borrow(), &*u, this.active_sound_volume.get());
            }
        }

        let vel_len = if unit.is_remote() { unit.vel().len() } else { unit.delta_len() / delta };

        // shoot if applicable
        let (m_shoot, m_total_shots, m_warmup, m_reload, m_rotation, m_target_rotation, m_bullet_none) = {
            let m = mount.borrow();
            (m.shoot, m.total_shots, m.warmup, m.reload, m.rotation, m.target_rotation, m.bullet.is_none())
        };
        if m_shoot // must be shooting
            && can // must be able to shoot
            && !(bullet.kill_shooter.get() && m_total_shots > 0) // if the bullet kills the shooter, you should only ever be able to shoot once
            && (!this.alternate.get() || was_flipped == this.flip_sprite.get())
            && m_warmup >= this.min_warmup.get() // must be warmed up
            && vel_len >= this.min_shoot_velocity.get()
            && (this.max_shoot_velocity.get() == -1.0 || vel_len <= this.max_shoot_velocity.get()) // check velocity requirements
            && (m_reload <= 0.0001 || (this.always_continuous.get() && m_bullet_none)) // reload has to be 0, or it has to be an always-continuous weapon
            && (this.always_shooting.get() || Angles::within(if this.rotate.get() { m_rotation } else { unit.rotation() + this.base_rotation.get() }, m_target_rotation, this.shoot_cone.get()))
        // has to be within the cone
        {
            this.shoot_at(unit, mount, bullet_x, bullet_y, shoot_angle);
            mount.borrow_mut().reload = this.reload.get();
        }
    }

    /// `shoot(Unit unit, WeaponMount mount, float shootX, float shootY, float rotation)`
    pub fn shoot_base(this: &dyn WeaponT, unit: &Rc<dyn Unitc>, mount: &MountRef, shoot_x: f32, shoot_y: f32, rotation: f32) {
        if let Some(status) = this.shoot_status.get() {
            unit.apply_duration(status, this.shoot_status_duration.get());
        }
        let bullet = this.bullet.get().unwrap_or_else(|| panic!("NullPointerException: Weapon.bullet"));
        let pattern = this.shoot.get();
        if pattern.pattern().first_shot_delay.get() > 0.0 {
            mount.borrow_mut().charging = true;
            this.charge_sound.borrow().at_pitch(shoot_x, shoot_y, Mathf::random_range(this.sound_pitch_min.get(), this.sound_pitch_max.get()));
            let parent = if bullet.keep_velocity.get() || this.parentize_effects.get() { Some(crate::entities::effect_class::entity_data(unit.clone())) } else { None };
            bullet.charge_effect.get().at_rot_data(shoot_x, shoot_y, rotation, parent);
        }

        let me = this.this();
        let unit2 = unit.clone();
        let mount2 = mount.clone();
        let mut handler = move |x_offset: f32, y_offset: f32, angle: f32, delay: f32, mover: Option<Mover>| {
            // this is incremented immediately, as it is used for total bullet creation amount detection
            mount2.borrow_mut().total_shots += 1;
            let barrel = mount2.borrow().barrel_counter;
            if delay > 0.0 {
                let unit3 = unit2.clone();
                let mount3 = mount2.clone();
                Time::run(delay, move || {
                    // hack: make sure the barrel is the same as what it was when the bullet was queued to fire
                    let prev = mount3.borrow().barrel_counter;
                    mount3.borrow_mut().barrel_counter = barrel;
                    Weapon::bullet(me, &unit3, &mount3, x_offset, y_offset, angle, mover.clone());
                    mount3.borrow_mut().barrel_counter = prev;
                });
            } else {
                Weapon::bullet(me, &unit2, &mount2, x_offset, y_offset, angle, mover);
            }
        };
        let mount4 = mount.clone();
        let total = mount.borrow().barrel_counter;
        pattern.shoot_barrel(total, &mut handler, Some(&mut || mount4.borrow_mut().barrel_counter += 1));
    }

    /// `bullet(Unit unit, WeaponMount mount, float xOffset, float yOffset, float angleOffset, Mover mover)`
    pub fn bullet(this: &dyn WeaponT, unit: &Rc<dyn Unitc>, mount: &MountRef, x_offset: f32, y_offset: f32, angle_offset: f32, mover: Option<Mover>) {
        if !unit.is_added() {
            return;
        }

        mount.borrow_mut().charging = false;
        let bullet = this.bullet.get().unwrap_or_else(|| panic!("NullPointerException: Weapon.bullet"));
        let x_spread = Mathf::range(this.x_rand.get());
        let y_spread = Mathf::range(this.y_rand.get());
        let urot = unit.rotation();
        let weapon_rotation = urot - 90.0 + if this.rotate.get() { mount.borrow().rotation } else { this.base_rotation.get() };
        let mount_x = unit.x() + Angles::trnsx_xy(urot - 90.0, this.x.get(), this.y.get());
        let mount_y = unit.y() + Angles::trnsy_xy(urot - 90.0, this.x.get(), this.y.get());
        let bullet_x = mount_x + Angles::trnsx_xy(weapon_rotation, this.shoot_x.get() + x_offset + x_spread, this.shoot_y.get() + y_offset + y_spread);
        let bullet_y = mount_y + Angles::trnsy_xy(weapon_rotation, this.shoot_x.get() + x_offset + x_spread, this.shoot_y.get() + y_offset + y_spread);
        let shoot_angle = this.bullet_rotation(unit, mount, bullet_x, bullet_y) + angle_offset;
        let base_life = (1.0 - this.life_rnd.get()) + Mathf::random_f(this.life_rnd.get()) + this.extra_life.get();
        let (aim_x, aim_y, target) = {
            let m = mount.borrow();
            (m.aim_x, m.aim_y, m.target.clone())
        };
        let life_scl = if bullet.scale_life.get() { base_life * Mathf::clamp(Mathf::dst(bullet_x, bullet_y, aim_x, aim_y) / bullet.range.get(), 0.0, 1.0) } else { base_life };
        let angle = shoot_angle + Mathf::range(this.inaccuracy.get() + bullet.inaccuracy.get());
        let ctrl = unit.controller();
        let shooter: Rc<dyn Entityc> = match (*ctrl).controller_any().downcast_ref::<crate::ai::types::missile_ai::MissileAI>().and_then(|ai| ai.shooter.borrow().clone()) {
            Some(s) => s, // Pass the missile's shooter down to its bullets
            None => unit.clone(),
        };
        let b = bullet.create_full(crate::entities::bullet::bullet_type::CreateArgs {
            owner: Some(unit.clone()),
            shooter: Some(shooter),
            team: unit.team(),
            x: bullet_x,
            y: bullet_y,
            angle,
            damage: -1.0,
            velocity_scl: (1.0 - this.velocity_rnd.get()) + Mathf::random_f(this.velocity_rnd.get()) + this.extra_velocity.get(),
            lifetime_scl: life_scl,
            data: None,
            mover,
            aim_x,
            aim_y,
            target,
        });
        mount.borrow_mut().bullet = b.clone();
        if let Some(b) = &b {
            this.handle_bullet(unit, mount, b);
        }

        if !this.continuous.get() {
            this.shoot_sound.borrow().at_volume(bullet_x, bullet_y, Mathf::random_range(this.sound_pitch_min.get(), this.sound_pitch_max.get()), this.shoot_sound_volume.get());
        } else {
            this.initial_shoot_sound.borrow().at_volume(bullet_x, bullet_y, Mathf::random_range(this.sound_pitch_min.get(), this.sound_pitch_max.get()), this.shoot_sound_volume.get());
        }

        if mount.borrow().allow_shoot_effects {
            this.eject_effect.get().at_rot(mount_x, mount_y, angle * Mathf::sign(this.x.get()) as f32);
            bullet.shoot_effect.get().at_full(bullet_x, bullet_y, angle, bullet.hit_color.get(), Some(crate::entities::effect_class::entity_data(unit.clone())));
            bullet.smoke_effect.get().at_full(bullet_x, bullet_y, angle, bullet.hit_color.get(), Some(crate::entities::effect_class::entity_data(unit.clone())));
        }

        let mut v = Vec2::default();
        v.trns(shoot_angle + 180.0, bullet.recoil.get());
        unit.vel().add(&v);
        crate::entities::effect_class::Effect::shake_xy(this.shake.get(), this.shake.get(), bullet_x, bullet_y);
        let mut m = mount.borrow_mut();
        m.recoil = 1.0;
        if this.recoils.get() > 0 {
            let n = this.recoils.get();
            let idx = (m.barrel_counter % n) as usize;
            if m.recoils.is_none() {
                m.recoils = Some(vec![0.0; n as usize]);
            }
            m.recoils.as_mut().unwrap()[idx] = 1.0;
        }
        m.heat = 1.0;
    }

    /// override to do special things to a bullet after spawning
    /// `handleBullet(Unit unit, WeaponMount mount, Bullet bullet)`
    pub fn handle_bullet_base(this: &dyn WeaponT, unit: &Rc<dyn Unitc>, mount: &MountRef, bullet: &Rc<dyn Bulletc>) {
        if this.continuous.get() {
            let urot = unit.rotation();
            let weapon_rotation = urot - 90.0 + if this.rotate.get() { mount.borrow().rotation } else { this.base_rotation.get() };
            let mount_x = unit.x() + Angles::trnsx_xy(urot - 90.0, this.x.get(), this.y.get());
            let mount_y = unit.y() + Angles::trnsy_xy(urot - 90.0, this.x.get(), this.y.get());
            let bullet_x = mount_x + Angles::trnsx_xy(weapon_rotation, this.shoot_x.get(), this.shoot_y.get());
            let bullet_y = mount_y + Angles::trnsy_xy(weapon_rotation, this.shoot_x.get(), this.shoot_y.get());

            // make sure the length updates to the last set value
            let mut v = Vec2::default();
            v.trns(this.bullet_rotation(unit, mount, bullet_x, bullet_y), this.shoot_y.get() + mount.borrow().last_length).add(&Vec2::new(bullet_x, bullet_y));
            bullet.set_aim_x(v.x);
            bullet.set_aim_y(v.y);
        }
    }

    /// `flip()`
    pub fn flip(&self) {
        self.x.set(-self.x.get());
        self.shoot_x.set(-self.shoot_x.get());
        self.base_rotation.set(-self.base_rotation.get());
        self.flip_sprite.set(!self.flip_sprite.get());
        let s = self.shoot.get().copy();
        s.flip();
        self.shoot.set(s);
    }
}

impl dyn WeaponT {
    /// `hasStats(UnitType u)`
    pub fn has_stats(&self, u: &'static dyn crate::type_::unit_type::UnitTypeT) -> bool {
        (self.wvt().has_stats)(self, u)
    }

    /// `addStats(UnitType u, Table t)`
    pub fn add_stats(&self, u: &'static dyn crate::type_::unit_type::UnitTypeT, t: &Rc<arc_core::scene::ui::layout::table::Table>) {
        (self.wvt().add_stats)(self, u, t)
    }
}

impl Weapon {
    /// `addStats(UnitType u, Table t)` of `Weapon`
    pub fn add_stats_base(this: &dyn WeaponT, u: &'static dyn crate::type_::unit_type::UnitTypeT, t: &Rc<arc_core::scene::ui::layout::table::Table>) {
        use crate::world::meta::stat::Stat;
        use crate::world::meta::stat_unit::StatUnit;
        use crate::world::meta::stat_values::StatValues;
        use arc_core::util::strings::Strings;
        let w = this.weapon();
        let bullet = w.bullet.get().expect("NullPointerException: bullet");
        if w.inaccuracy.get() > 0.0 {
            t.row();
            t.add_str(&format!("[lightgray]{}: [white]{} {}", Stat::inaccuracy().localized(), w.inaccuracy.get() as i32, StatUnit::degrees().localized()));
        }
        if !w.always_continuous.get() && w.reload.get() > 0.0 && !bullet.bullet_type().kill_shooter.get() {
            t.row();
            t.add_str(&format!(
                "[lightgray]{}: {}[white]{} {}",
                Stat::reload().localized(),
                if w.mirror.get() { "2x " } else { "" },
                Strings::auto_fixed(60.0 / w.reload.get() * w.shoot.get().pattern().shots.get() as f32, 2),
                StatUnit::perSecond().localized()
            ));
        }

        StatValues::ammo(vec![(u as &'static dyn crate::ctype::unlockable_content::UnlockableT, bullet)], false, false, None).display(t);
    }
}
