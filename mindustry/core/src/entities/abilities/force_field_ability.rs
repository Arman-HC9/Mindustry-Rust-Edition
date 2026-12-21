// port of: Mindustry-160.8/core/src/mindustry/entities/abilities/ForceFieldAbility.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::graphics::color::Color;
#[allow(unused_imports)]
use arc_core::math::angles::Angles;
#[allow(unused_imports)]
use arc_core::math::geom::vec2::Vec2;
#[allow(unused_imports)]
use arc_core::util::time::Time;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::vars::Vars;
use std::rc::Rc;
use crate::gen_::*;
use arc_core::math::geom::intersector::Intersector;
use arc_core::math::mathf::{java_fmax, Mathf};
use crate::content::fx::Fx;
use crate::entities::bullet::bullet_type::BulletType;
use std::cell::{Cell, RefCell};

use crate::entities::abilities::ability::{leak, Ability, AbilityT, AbilityVt};

/// `ForceFieldAbility`
#[derive(Clone)]
pub struct ForceFieldAbility {
    pub ability: Ability,
    /// Shield radius.
    pub radius: Cell<f32>,
    /// Shield regen speed in damage/tick.
    pub regen: Cell<f32>,
    /// Maximum shield.
    pub max: Cell<f32>,
    /// Cooldown after the shield is broken, in ticks.
    pub cooldown: Cell<f32>,
    /// Sides of shield polygon.
    pub sides: Cell<i32>,
    /// Rotation of shield.
    pub rotation: Cell<f32>,
    pub break_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub hit_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub hit_sound_volume: Cell<f32>,
    /// State.
    pub radius_scale: Cell<f32>,
    /// State.
    pub alpha: Cell<f32>,
    pub was_broken: Cell<bool>,
}

impl std::ops::Deref for ForceFieldAbility {
    type Target = Ability;

    fn deref(&self) -> &Ability {
        &self.ability
    }
}

crate::impl_ability!(ForceFieldAbility, ability);

impl ForceFieldAbility {
    /// The class table of the ability behavior.
    pub const AVT: AbilityVt = AbilityVt {
        add_stats: Self::add_stats_vt,
        display_bars: Self::display_bars_vt,
 update: Self::update, death: Self::death, created: Self::created, draw: Self::draw, ..Ability::AVT };

    /// `draw(Unit unit)`
    pub fn draw(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<ForceFieldAbility>();
        let real_rad = me.check_radius(unit);

        if unit.shield() > 0.0 {
            Draw::color_lerp(&unit.type_().shield_color(&**unit), &Color::white, Mathf::clamp01(me.alpha.get()));

            if Vars::renderer().animate_shields.get() {
                Draw::z(Layer::shields + 0.001 * me.alpha.get());
                Fill::poly_rot(unit.x(), unit.y(), me.sides.get(), real_rad, me.rotation.get());
            } else {
                Draw::z(Layer::shields);
                Lines::stroke(1.5);
                Draw::alpha(0.09);
                Fill::poly_rot(unit.x(), unit.y(), me.sides.get(), me.radius.get(), me.rotation.get());
                Draw::alpha(1.0);
                Lines::poly_rot(unit.x(), unit.y(), me.sides.get(), me.radius.get(), me.rotation.get());
            }
        }
    }


    /// The fields and the constructor body of `ForceFieldAbility(float radius, float regen, float max, float cooldown)`.
    pub fn new_part(radius: f32, regen: f32, max: f32, cooldown: f32) -> ForceFieldAbility {
        let this = ForceFieldAbility {
            ability: Ability::new_part(),
            radius: Cell::new(60.0),
            regen: Cell::new(0.1),
            max: Cell::new(200.0),
            cooldown: Cell::new(60.0 * 5.0),
            sides: Cell::new(6),
            rotation: Cell::new(0.0),
            break_sound: RefCell::new(crate::gen_::Sounds::shieldBreakSmall()),
            hit_sound: RefCell::new(crate::gen_::Sounds::shieldHit()),
            hit_sound_volume: Cell::new(0.12),
            radius_scale: Cell::new(0.0),
            alpha: Cell::new(0.0),
            was_broken: Cell::new(true),
        };
        this.radius.set(radius);
        this.regen.set(regen);
        this.max.set(max);
        this.cooldown.set(cooldown);
        this
    }

    /// `ForceFieldAbility()`: the default values of the fields (JSON content).
    pub fn new_default() -> &'static ForceFieldAbility {
        Self::new(60.0, 0.1, 200.0, 60.0 * 5.0)
    }

    /// `ForceFieldAbility(float radius, float regen, float max, float cooldown)`
    pub fn new(radius: f32, regen: f32, max: f32, cooldown: f32) -> &'static ForceFieldAbility {
        leak(Self::new_part(radius, regen, max, cooldown))
    }

    /// The fields and the constructor body of `ForceFieldAbility(float radius, float regen, float max, float cooldown, int sides, float rotation)`.
    pub fn new_part_sides_rotation(radius: f32, regen: f32, max: f32, cooldown: f32, sides: i32, rotation: f32) -> ForceFieldAbility {
        let this = ForceFieldAbility {
            ability: Ability::new_part(),
            radius: Cell::new(60.0),
            regen: Cell::new(0.1),
            max: Cell::new(200.0),
            cooldown: Cell::new(60.0 * 5.0),
            sides: Cell::new(6),
            rotation: Cell::new(0.0),
            break_sound: RefCell::new(crate::gen_::Sounds::shieldBreakSmall()),
            hit_sound: RefCell::new(crate::gen_::Sounds::shieldHit()),
            hit_sound_volume: Cell::new(0.12),
            radius_scale: Cell::new(0.0),
            alpha: Cell::new(0.0),
            was_broken: Cell::new(true),
        };
        this.radius.set(radius);
        this.regen.set(regen);
        this.max.set(max);
        this.cooldown.set(cooldown);
        this.sides.set(sides);
        this.rotation.set(rotation);
        this
    }

    /// `ForceFieldAbility(float radius, float regen, float max, float cooldown, int sides, float rotation)`
    pub fn new_sides_rotation(radius: f32, regen: f32, max: f32, cooldown: f32, sides: i32, rotation: f32) -> &'static ForceFieldAbility {
        leak(Self::new_part_sides_rotation(radius, regen, max, cooldown, sides, rotation))
    }
}

impl ForceFieldAbility {
    /// `scaledMax(Unit unit)`
    pub fn scaled_max(&self, unit: &Rc<dyn Unitc>) -> f32 {
        self.max.get() * Vars::state().rules.unit_health(unit.team())
    }

    /// `checkRadius(Unit unit)`: `realRad = radiusScale * radius` (returned instead of stored in a static)
    pub fn check_radius(&self, _unit: &Rc<dyn Unitc>) -> f32 {
        // timer2 is used to store radius scale as an effect
        self.radius_scale.get() * self.radius.get()
    }

    /// `update(Unit unit)`
    pub fn update(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<ForceFieldAbility>();
        let delta = Time::get().delta;
        if unit.shield() <= 0.0 && !me.was_broken.get() {
            unit.set_shield(unit.shield() - me.cooldown.get() * me.regen.get());

            Fx::shield_break().at_full(unit.x(), unit.y(), me.radius.get(), unit.type_().shield_color(&**unit), Some(Rc::new(crate::content::fx::ShieldBreakData { sides: me.sides.get(), rotation: me.rotation.get() }) as arc_core::rt::java::AnyObj));
            me.break_sound.borrow().at(unit.x(), unit.y());
        }

        if unit.shield() < me.scaled_max(unit) {
            unit.set_shield(unit.shield() + delta * me.regen.get());
        }

        me.was_broken.set(unit.shield() <= 0.0);

        me.alpha.set(java_fmax(me.alpha.get() - delta / 10.0, 0.0));

        if unit.shield() > 0.0 {
            me.radius_scale.set(Mathf::lerp_delta(me.radius_scale.get(), 1.0, 0.06));
            let real_rad = me.check_radius(unit);

            let found: Vec<Rc<dyn Bulletc>> = Groups::bullet().intersect(unit.x() - real_rad, unit.y() - real_rad, real_rad * 2.0, real_rad * 2.0).iter().cloned().collect();
            for b in found {
                // `shieldConsumer`
                if !std::ptr::eq(b.team(), unit.team())
                    && b.type_().absorbable.get()
                    && Intersector::is_in_regular_polygon(me.sides.get(), unit.x(), unit.y(), real_rad, me.rotation.get(), b.x(), b.y())
                    && unit.shield() > 0.0
                {
                    b.absorb();
                    Fx::absorb().at_pos(&*b);
                    me.hit_sound.borrow().at_volume(b.x(), b.y(), 1.0 + Mathf::range(0.1), me.hit_sound_volume.get());

                    unit.set_shield(unit.shield() - BulletType::shield_damage(b.type_(), &*b));
                    me.alpha.set(1.0);
                }
            }
        } else {
            me.radius_scale.set(0.0);
        }
    }

    /// `death(Unit unit)`
    pub fn death(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<ForceFieldAbility>();
        // self-destructing units can have a shield on death
        if unit.shield() > 0.0 && !me.was_broken.get() {
            Fx::shield_break().at_full(unit.x(), unit.y(), me.radius.get(), unit.type_().shield_color(&**unit), None);
            me.break_sound.borrow().at(unit.x(), unit.y());
        }
    }

    /// `created(Unit unit)`
    pub fn created(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        unit.set_shield(this.part::<ForceFieldAbility>().scaled_max(unit));
    }
}

#[allow(unused_variables)]
impl ForceFieldAbility {
    fn add_stats_vt(this: &dyn AbilityT, t: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::util::strings::Strings;
        use arc_core::rt::message_format::FmtArg;
        let a = this.part::<ForceFieldAbility>();
        let fx = |v: f32, n: i32| FmtArg::Str(Strings::auto_fixed(v, n));
        (Ability::AVT.add_stats)(this, t);
        t.add_str(&arc_core::core::Core::bundle().format("bullet.range", &[fx(a.radius.get() / crate::vars::Vars::tilesize as f32, 2)]));
        t.row();
        t.add_str(&this.ability_stat("shield", &[fx(a.max.get(), 2)]));
        t.row();
        t.add_str(&this.ability_stat("repairspeed", &[fx(a.regen.get() * 60.0, 2)]));
        t.row();
        t.add_str(&this.ability_stat("cooldown", &[fx(a.cooldown.get() / 60.0, 2)]));
    }

    fn display_bars_vt(this: &dyn AbilityT, unit: &std::rc::Rc<dyn crate::gen_::Unitc>, bars: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        let a = this.part::<ForceFieldAbility>();
        let weak = std::rc::Rc::downgrade(unit);
        let ab = this.copy();
        bars.add(crate::ui::bar::Bar::new("stat.shieldhealth", &crate::graphics::pal::Pal::accent, std::rc::Rc::new(move || { let _ = &ab; weak.upgrade().map_or(0.0, |u| { let a = ab.part::<ForceFieldAbility>(); u.shield() / a.scaled_max(&u) }) }))).row();
    }
}
