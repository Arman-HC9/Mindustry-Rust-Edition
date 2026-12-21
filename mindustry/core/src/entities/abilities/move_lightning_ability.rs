// port of: Mindustry-160.8/core/src/mindustry/entities/abilities/MoveLightningAbility.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::graphics::color::Color;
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
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::vars::Vars;
use std::rc::Rc;
use arc_core::math::geom::vector::Vector;
use crate::gen_::*;
use crate::entities::lightning::Lightning;
use std::cell::{Cell, RefCell};


use crate::entities::abilities::ability::{leak, Ability, AbilityT, AbilityVt};

/// `MoveLightningAbility`
#[derive(Clone)]
pub struct MoveLightningAbility {
    pub ability: Ability,
    /// Lightning damage
    pub damage: Cell<f32>,
    /// Chance of firing every tick. Set >= 1 to always fire lightning every tick at max speed
    pub chance: Cell<f32>,
    /// Length of the lightning. <= 0 to disable
    pub length: Cell<i32>,
    /// Speeds for when to start lightninging and when to stop getting faster
    pub min_speed: Cell<f32>,
    /// Speeds for when to start lightninging and when to stop getting faster
    pub max_speed: Cell<f32>,
    /// Lightning color
    pub color: Cell<Color>,
    /// Shifts where the lightning spawns along the Y axis
    pub y: Cell<f32>,
    /// Offset along the X axis
    pub x: Cell<f32>,
    /// Whether the spawn side alternates
    pub alternate: Cell<bool>,
    /// Jittering heat sprite like the shield on v5 Javelin
    pub heat_region: RefCell<String>,
    /// Bullet type that is fired. Can be null
    pub bullet: Cell<Option<&'static dyn crate::entities::bullet::bullet_type::BulletTypeT>>,
    /// Bullet angle parameters
    pub bullet_angle: Cell<f32>,
    /// Bullet angle parameters
    pub bullet_spread: Cell<f32>,
    pub shoot_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub parentize_effects: Cell<bool>,
    pub shoot_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub side: Cell<f32>,
}

impl std::ops::Deref for MoveLightningAbility {
    type Target = Ability;

    fn deref(&self) -> &Ability {
        &self.ability
    }
}

crate::impl_ability!(MoveLightningAbility, ability);

impl MoveLightningAbility {
    /// The class table of the ability behavior.
    pub const AVT: AbilityVt = AbilityVt {
        add_stats: Self::add_stats_vt,
 update: Self::update, draw: Self::draw, ..Ability::AVT };

    /// `draw(Unit unit)`
    pub fn draw(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        use arc_core::core::Core;
        let me = this.part::<MoveLightningAbility>();
        let scl = Mathf::clamp01((unit.vel().len() - me.min_speed.get()) / (me.max_speed.get() - me.min_speed.get()));
        let atlas = Core::atlas();
        let region = atlas.find(&me.heat_region.borrow());
        if atlas.is_found(&region) && scl > 0.00001 {
            Draw::color_c(&me.color.get());
            Draw::alpha(scl / 2.0);
            Draw::blend(arc_core::graphics::blending::Blending::additive);
            Draw::rect_rot(&region, unit.x() + Mathf::range(scl / 2.0), unit.y() + Mathf::range(scl / 2.0), unit.rotation() - 90.0);
            Draw::blend_reset();
        }
    }


    /// The fields and the constructor body of `MoveLightningAbility(float damage, int length, float chance, float y, float minSpeed, float maxSpeed, Color color, String heatRegion)`.
    pub fn new_part_heat_region(damage: f32, length: i32, chance: f32, y: f32, min_speed: f32, max_speed: f32, color: Color, heat_region: &str) -> MoveLightningAbility {
        let this = MoveLightningAbility {
            ability: Ability::new_part(),
            damage: Cell::new(35.0),
            chance: Cell::new(0.15),
            length: Cell::new(12),
            min_speed: Cell::new(0.8),
            max_speed: Cell::new(1.2),
            color: Cell::new(Color::value_of("a9d8ff")),
            y: Cell::new(0.0),
            x: Cell::new(0.0),
            alternate: Cell::new(true),
            heat_region: RefCell::new(String::from("error")),
            bullet: Cell::new(None),
            bullet_angle: Cell::new(0.0),
            bullet_spread: Cell::new(0.0),
            shoot_effect: Cell::new(crate::content::fx::Fx::spark_shoot().this()),
            parentize_effects: Cell::new(false),
            shoot_sound: RefCell::new(crate::gen_::Sounds::shootArc()),
            side: Cell::new(1.0),
        };
        this.damage.set(damage);
        this.length.set(length);
        this.chance.set(chance);
        this.y.set(y);
        this.min_speed.set(min_speed);
        this.max_speed.set(max_speed);
        this.color.set(color);
        *this.heat_region.borrow_mut() = heat_region.to_string();
        this
    }

    /// `MoveLightningAbility()`: the default values of the fields (JSON content).
    pub fn new_default() -> &'static MoveLightningAbility {
        Self::new_heat_region(35.0, 12, 0.15, 0.0, 0.8, 1.2, Color::value_of("a9d8ff"), "error")
    }

    /// `MoveLightningAbility(float damage, int length, float chance, float y, float minSpeed, float maxSpeed, Color color, String heatRegion)`
    pub fn new_heat_region(damage: f32, length: i32, chance: f32, y: f32, min_speed: f32, max_speed: f32, color: Color, heat_region: &str) -> &'static MoveLightningAbility {
        leak(Self::new_part_heat_region(damage, length, chance, y, min_speed, max_speed, color, heat_region))
    }

    /// The fields and the constructor body of `MoveLightningAbility(float damage, int length, float chance, float y, float minSpeed, float maxSpeed, Color color)`.
    pub fn new_part(damage: f32, length: i32, chance: f32, y: f32, min_speed: f32, max_speed: f32, color: Color) -> MoveLightningAbility {
        let this = MoveLightningAbility {
            ability: Ability::new_part(),
            damage: Cell::new(35.0),
            chance: Cell::new(0.15),
            length: Cell::new(12),
            min_speed: Cell::new(0.8),
            max_speed: Cell::new(1.2),
            color: Cell::new(Color::value_of("a9d8ff")),
            y: Cell::new(0.0),
            x: Cell::new(0.0),
            alternate: Cell::new(true),
            heat_region: RefCell::new(String::from("error")),
            bullet: Cell::new(None),
            bullet_angle: Cell::new(0.0),
            bullet_spread: Cell::new(0.0),
            shoot_effect: Cell::new(crate::content::fx::Fx::spark_shoot().this()),
            parentize_effects: Cell::new(false),
            shoot_sound: RefCell::new(crate::gen_::Sounds::shootArc()),
            side: Cell::new(1.0),
        };
        this.damage.set(damage);
        this.length.set(length);
        this.chance.set(chance);
        this.y.set(y);
        this.min_speed.set(min_speed);
        this.max_speed.set(max_speed);
        this.color.set(color);
        this
    }

    /// `MoveLightningAbility(float damage, int length, float chance, float y, float minSpeed, float maxSpeed, Color color)`
    pub fn new(damage: f32, length: i32, chance: f32, y: f32, min_speed: f32, max_speed: f32, color: Color) -> &'static MoveLightningAbility {
        leak(Self::new_part(damage, length, chance, y, min_speed, max_speed, color))
    }
}

impl MoveLightningAbility {
    /// `update(Unit unit)`
    pub fn update(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<MoveLightningAbility>();
        let vel_len = { let v = *unit.vel(); v.len() };
        let scl = Mathf::clamp((vel_len - me.min_speed.get()) / (me.max_speed.get() - me.min_speed.get()), 0.0, 1.0);
        if Mathf::chance((Time::get().delta * me.chance.get() * scl) as f64) {
            let side = me.side.get();
            let x = unit.x() + Angles::trnsx_xy(unit.rotation(), me.y.get(), me.x.get() * side);
            let y = unit.y() + Angles::trnsy_xy(unit.rotation(), me.y.get(), me.x.get() * side);

            me.shoot_effect.get().at_full(x, y, unit.rotation(), me.color.get(), if me.parentize_effects.get() { Some(crate::entities::effect_class::entity_data(unit.clone())) } else { None });
            me.shoot_sound.borrow().at(x, y);

            if me.length.get() > 0 {
                let vel = *unit.vel();
                Lightning::create(unit.team(), me.color.get(), me.damage.get(), x + vel.x, y + vel.y, unit.rotation(), me.length.get());
            }

            if let Some(bullet) = me.bullet.get() {
                bullet.create_angle(Some(unit.clone()), unit.team(), x, y, unit.rotation() + me.bullet_angle.get() + Mathf::range(me.bullet_spread.get()));
            }

            if me.alternate.get() {
                me.side.set(-me.side.get());
            }
        }
    }
}

#[allow(unused_variables)]
impl MoveLightningAbility {
    fn add_stats_vt(this: &dyn AbilityT, t: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::util::strings::Strings;
        use arc_core::rt::message_format::FmtArg;
        let a = this.part::<MoveLightningAbility>();
        let fx = |v: f32, n: i32| FmtArg::Str(Strings::auto_fixed(v, n));
        (Ability::AVT.add_stats)(this, t);
        t.add_str(&this.ability_stat("minspeed", &[fx(a.min_speed.get() * 60.0 / crate::vars::Vars::tilesize as f32, 2)]));
        t.row();
        t.add_str(&arc_core::core::Core::bundle().format("bullet.damage", &[FmtArg::Float(a.damage.get())]));
    }
}
