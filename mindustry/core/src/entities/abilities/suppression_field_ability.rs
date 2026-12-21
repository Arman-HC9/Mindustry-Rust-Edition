// port of: Mindustry-160.8/core/src/mindustry/entities/abilities/SuppressionFieldAbility.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
#[allow(unused_imports)]
use arc_core::math::angles::Angles;
#[allow(unused_imports)]
use arc_core::math::geom::vec2::Vec2;
#[allow(unused_imports)]
use arc_core::util::time::Time;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use crate::vars::Vars;
use std::rc::Rc;
use crate::gen_::*;
use arc_core::math::geom::vector::Vector;
use crate::entities::damage::Damage;
use crate::type_::unit_type::UnitTypeT;
use std::cell::Cell;

use arc_core::graphics::color::Color;

use crate::entities::abilities::ability::{leak, Ability, AbilityT, AbilityVt};

/// `SuppressionFieldAbility`
#[derive(Clone)]
pub struct SuppressionFieldAbility {
    pub ability: Ability,
    pub reload: Cell<f32>,
    pub max_delay: Cell<f32>,
    pub range: Cell<f32>,
    pub orb_radius: Cell<f32>,
    pub orb_mid_scl: Cell<f32>,
    pub orb_sin_scl: Cell<f32>,
    pub orb_sin_mag: Cell<f32>,
    pub color: Cell<Color>,
    pub layer: Cell<f32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub particles: Cell<i32>,
    pub particle_size: Cell<f32>,
    pub particle_len: Cell<f32>,
    pub rotate_scl: Cell<f32>,
    pub particle_life: Cell<f32>,
    pub active: Cell<bool>,
    pub particle_interp: Cell<&'static dyn arc_core::math::interp::Interp>,
    pub particle_color: Cell<Color>,
    pub effect_color: Cell<Color>,
    pub apply_particle_chance: Cell<f32>,
    pub timer: Cell<f32>,
}

impl std::ops::Deref for SuppressionFieldAbility {
    type Target = Ability;

    fn deref(&self) -> &Ability {
        &self.ability
    }
}

crate::impl_ability!(SuppressionFieldAbility, ability);

impl SuppressionFieldAbility {
    /// The class table of the ability behavior.
    pub const AVT: AbilityVt = AbilityVt {
        add_stats: Self::add_stats_vt,
 update: Self::update, init: Self::init, draw: Self::draw, ..Ability::AVT };

    /// `draw(Unit unit)`
    pub fn draw(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        use arc_core::math::rand::Rand;
        let me = this.part::<SuppressionFieldAbility>();
        Draw::z(me.layer.get());

        let rad = me.orb_radius.get() + Mathf::absin_time(me.orb_sin_scl.get(), me.orb_sin_mag.get());
        let mut v1 = Vec2::new(me.x.get(), me.y.get());
        v1.rotate(unit.rotation() - 90.0).add_xy(unit.x(), unit.y());
        let (rx, ry) = (v1.x, v1.y);

        let base = Time::get().time / me.particle_life.get();
        let mut rand = Rand::new();
        // `unit.id + hashCode()`: the Java identity hash code is replaced by the address of the ability
        rand.set_seed(unit.id() as i64 + (me as *const SuppressionFieldAbility as usize as i64 & 0x7fffffff));
        Draw::color_c(&me.particle_color.get());
        for _ in 0..me.particles.get() {
            let fin = (rand.random(1.0) + base) % 1.0;
            let fout = 1.0 - fin;
            let angle = rand.random(360.0) + (Time::get().time / me.rotate_scl.get() + unit.rotation()) % 360.0;
            let len = me.particle_len.get() * me.particle_interp.get().apply(fout);
            Fill::circle(rx + Angles::trnsx(angle, len), ry + Angles::trnsy(angle, len), me.particle_size.get() * Mathf::slope(fin));
        }

        Lines::stroke(2.0);

        Draw::color_c(&me.color.get());
        Lines::circle(rx, ry, rad);

        Draw::color_c(&me.color.get());
        Fill::circle(rx, ry, rad * me.orb_mid_scl.get());

        Draw::reset();
    }


    /// The fields and the constructor body of `SuppressionFieldAbility()`.
    pub fn new_part() -> SuppressionFieldAbility {
        SuppressionFieldAbility {
            ability: Ability::new_part(),
            reload: Cell::new(60.0 * 1.5),
            max_delay: Cell::new(60.0 * 1.5),
            range: Cell::new(200.0),
            orb_radius: Cell::new(4.1),
            orb_mid_scl: Cell::new(0.33),
            orb_sin_scl: Cell::new(8.0),
            orb_sin_mag: Cell::new(1.0),
            color: Cell::new(crate::graphics::pal::Pal::suppress),
            layer: Cell::new(crate::graphics::layer::Layer::effect),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            particles: Cell::new(15),
            particle_size: Cell::new(4.0),
            particle_len: Cell::new(7.0),
            rotate_scl: Cell::new(3.0),
            particle_life: Cell::new(110.0),
            active: Cell::new(true),
            particle_interp: Cell::new(&arc_core::math::interp::InterpFn(|f| {
                use arc_core::math::interp::{circleOut, slope, Interp};
                circleOut.apply(slope.apply(f))
            })),
            particle_color: Cell::new(crate::graphics::pal::Pal::sap),
            effect_color: Cell::new(crate::graphics::pal::Pal::sapBullet),
            apply_particle_chance: Cell::new(13.0),
            timer: Cell::new(0.0),
        }
    }

    /// `SuppressionFieldAbility()`
    pub fn new() -> &'static SuppressionFieldAbility {
        leak(Self::new_part())
    }
}

impl SuppressionFieldAbility {
    /// `init(UnitType type)`
    pub fn init(this: &dyn AbilityT, _type: &'static dyn UnitTypeT) {
        let me = this.part::<SuppressionFieldAbility>();
        if !me.active.get() {
            me.display.set(false);
        }
    }

    /// `update(Unit unit)`
    pub fn update(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<SuppressionFieldAbility>();
        if !me.active.get() {
            return;
        }

        me.timer.set(me.timer.get() + Time::get().delta);
        if me.timer.get() >= me.max_delay.get() {
            let mut v1 = Vec2::new(me.x.get(), me.y.get());
            v1.rotate(unit.rotation() - 90.0).add(&Vec2::new(unit.x(), unit.y()));
            Damage::apply_suppression(unit.team(), v1.x, v1.y, me.range.get(), me.reload.get(), me.max_delay.get(), me.apply_particle_chance.get(), Some(Rc::new(unit.clone())), me.effect_color.get());
            me.timer.set(0.0);
        }
    }
}

#[allow(unused_variables)]
impl SuppressionFieldAbility {
    fn add_stats_vt(this: &dyn AbilityT, t: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::util::strings::Strings;
        use arc_core::rt::message_format::FmtArg;
        let a = this.part::<SuppressionFieldAbility>();
        let fx = |v: f32, n: i32| FmtArg::Str(Strings::auto_fixed(v, n));
        (Ability::AVT.add_stats)(this, t);
        t.add_str(&arc_core::core::Core::bundle().format("bullet.range", &[fx(a.range.get() / crate::vars::Vars::tilesize as f32, 2)]));
        t.row();
        t.add_str(&this.ability_stat("duration", &[fx(a.reload.get() / 60.0, 2)]));
    }
}
