// port of: Mindustry-160.8/core/src/mindustry/entities/abilities/ShieldArcAbility.java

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
use arc_core::math::geom::position::Position;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::{java_fmax, Mathf};
use crate::content::fx::Fx;
use crate::entities::bullet::bullet_type::BulletType;
use crate::entities::units_class::Units;
use std::cell::{Cell, RefCell};


use crate::entities::abilities::ability::{leak, Ability, AbilityT, AbilityVt};

/// `ShieldArcAbility`
#[derive(Clone)]
pub struct ShieldArcAbility {
    pub ability: Ability,
    /// Shield radius.
    pub radius: Cell<f32>,
    /// Shield regen speed in damage/tick.
    pub regen: Cell<f32>,
    /// Maximum shield.
    pub max: Cell<f32>,
    /// Cooldown after the shield is broken, in ticks.
    pub cooldown: Cell<f32>,
    /// Angle of shield arc.
    pub angle: Cell<f32>,
    /// Offset parameters for shield.
    pub angle_offset: Cell<f32>,
    /// Offset parameters for shield.
    pub x: Cell<f32>,
    /// Offset parameters for shield.
    pub y: Cell<f32>,
    /// If true, only activates when shooting.
    pub when_shooting: Cell<bool>,
    /// Width of shield line.
    pub width: Cell<f32>,
    /// Bullet deflection chance. -1 to disable
    pub chance_deflect: Cell<f32>,
    /// Multiplier for reflected bullet building damage. -1 to disable
    pub reflect_building_damage: Cell<f32>,
    /// Velocity multiplier for reflected bullets on the opposite axis. Negative values = concave, positive values = convex
    pub reflect_vel: Cell<f32>,
    /// Time multiplier for reflected bullets.
    pub reflect_time: Cell<f32>,
    /// Deflection sound.
    pub deflect_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub break_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub hit_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub hit_sound_volume: Cell<f32>,
    /// Multiplier for shield damage taken from missile units.
    pub missile_unit_multiplier: Cell<f32>,
    /// Whether to draw the arc line.
    pub draw_arc: Cell<bool>,
    /// If not null, will be drawn on top.
    pub region: RefCell<Option<String>>,
    /// Color override of the shield. Uses unit shield colour by default.
    pub color: Cell<Option<Color>>,
    /// If true, sprite position will be influenced by x/y.
    pub offset_region: Cell<bool>,
    /// If true, enemy units are pushed out.
    pub push_units: Cell<bool>,
    /// If pushUnits is true, allow ground units to push air or air units to push ground
    pub push_diff_layer: Cell<bool>,
    pub push_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    /// State.
    pub width_scale: Cell<f32>,
    /// State.
    pub alpha: Cell<f32>,
}

impl std::ops::Deref for ShieldArcAbility {
    type Target = Ability;

    fn deref(&self) -> &Ability {
        &self.ability
    }
}

crate::impl_ability!(ShieldArcAbility, ability);

impl ShieldArcAbility {
    /// The class table of the ability behavior.
    pub const AVT: AbilityVt = AbilityVt {
        add_stats: Self::add_stats_vt,
        display_bars: Self::display_bars_vt,
 update: Self::update, created: Self::created, draw: Self::draw, ..Ability::AVT };

    /// `draw(Unit unit)`
    pub fn draw(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<ShieldArcAbility>();
        if me.width_scale.get() > 0.001 {
            Draw::z(Layer::shields);

            Draw::color_lerp(&me.color.get().unwrap_or_else(|| unit.type_().shield_color(&**unit)), &Color::white, Mathf::clamp01(me.alpha.get()));
            let mut pos = Vec2::new(me.x.get(), me.y.get());
            pos.rotate(unit.rotation() - 90.0).add_xy(unit.x(), unit.y());

            if !Vars::renderer().animate_shields.get() {
                Draw::alpha(0.4);
            }

            if let Some(region) = me.region.borrow().as_ref() {
                let rp = if me.offset_region.get() { pos } else { Vec2::new(unit.x(), unit.y()) };
                Draw::set_yscl(me.width_scale.get());
                Draw::rect_name_rot(region, rp.x, rp.y, unit.rotation() - 90.0);
                Draw::set_yscl(1.0);
            }

            if me.draw_arc.get() {
                Lines::stroke(me.width.get() * me.width_scale.get());
                Lines::arc_rot(pos.x, pos.y, me.radius.get(), me.angle.get() / 360.0, unit.rotation() + me.angle_offset.get() - me.angle.get() / 2.0);
            }
            Draw::reset();
        }
    }


    /// The fields and the constructor body of `ShieldArcAbility()`.
    pub fn new_part() -> ShieldArcAbility {
        ShieldArcAbility {
            ability: Ability::new_part(),
            radius: Cell::new(60.0),
            regen: Cell::new(0.1),
            max: Cell::new(200.0),
            cooldown: Cell::new(60.0 * 5.0),
            angle: Cell::new(80.0),
            angle_offset: Cell::new(0.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            when_shooting: Cell::new(true),
            width: Cell::new(6.0),
            chance_deflect: Cell::new(-1.0),
            reflect_building_damage: Cell::new(1.0),
            reflect_vel: Cell::new(1.0),
            reflect_time: Cell::new(1.0 - 0.5),
            deflect_sound: RefCell::new(crate::gen_::Sounds::none()),
            break_sound: RefCell::new(crate::gen_::Sounds::shieldBreakSmall()),
            hit_sound: RefCell::new(crate::gen_::Sounds::shieldHit()),
            hit_sound_volume: Cell::new(0.12),
            missile_unit_multiplier: Cell::new(2.0),
            draw_arc: Cell::new(true),
            region: RefCell::new(None),
            color: Cell::new(None),
            offset_region: Cell::new(false),
            push_units: Cell::new(true),
            push_diff_layer: Cell::new(true),
            push_effect: Cell::new(crate::content::fx::Fx::circle_color_spark().this()),
            width_scale: Cell::new(0.0),
            alpha: Cell::new(0.0),
        }
    }

    /// `ShieldArcAbility()`
    pub fn new() -> &'static ShieldArcAbility {
        leak(Self::new_part())
    }
}

impl ShieldArcAbility {
    /// `scaledMax(Unit unit)`
    pub fn scaled_max(&self, unit: &Rc<dyn Unitc>) -> f32 {
        self.max.get() * Vars::state().rules.unit_health(unit.team())
    }

    /// `created(Unit unit)`
    pub fn created(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<ShieldArcAbility>();
        me.data.set(me.scaled_max(unit));
    }

    /// The `shieldConsumer` of Java (`Cons<Bullet>` over the static `paramUnit`/`paramField`/`paramPos`).
    fn shield_consumer(me: &ShieldArcAbility, unit: &Rc<dyn Unitc>, param_pos: &Vec2, b: &Rc<dyn Bulletc>) {
        let half = me.angle.get() / 2.0;
        let rot = unit.rotation() + me.angle_offset.get();
        let (bdx, bdy) = (b.delta_x(), b.delta_y());
        let bpos = Vec2::new(b.x(), b.y());
        let inner = me.radius.get() - me.width.get();
        let outer = me.radius.get() + me.width.get();
        if !std::ptr::eq(b.team(), unit.team())
            && b.type_().absorbable.get()
            && me.data.get() > 0.0
            && !(bpos.within_pos(param_pos, inner) && param_pos.within_xy(b.x() - bdx, b.y() - bdy, inner))
            && (Vec2::new(b.x() + bdx, b.y() + bdy).within_pos(param_pos, outer) || bpos.within_pos(param_pos, outer))
            && (Angles::within(param_pos.angle_to(&bpos), rot, half) || Angles::within(param_pos.angle_to_xy(b.x() + bdx, b.y() + bdy), rot, half))
        {
            if me.chance_deflect.get() > 0.0 && { let v = *b.vel(); v.len() } >= 0.1 && b.type_().reflectable.get() && Mathf::chance(me.chance_deflect.get() as f64) {
                // make sound
                me.deflect_sound.borrow().at_pitch(param_pos.x, param_pos.y, Mathf::random_range(0.9, 1.1));

                // translate bullet back to where it was upon collision
                let vel = *b.vel();
                b.trns(-vel.x, -vel.y);

                let mut nx = b.x() - param_pos.x;
                let mut ny = b.y() - param_pos.y;
                let nlen = Mathf::len(nx, ny);
                if nlen > 0.0001 {
                    nx /= nlen;
                    ny /= nlen;
                }

                let vel = *b.vel();
                let dot = vel.x * nx + vel.y * ny;
                let rx = vel.x - 2.0 * dot * nx;
                let ry = vel.y - 2.0 * dot * ny;

                let out_dot = rx * nx + ry * ny;
                let normal_x = out_dot * nx;
                let normal_y = out_dot * ny;
                let tang_x = rx - normal_x;
                let tang_y = ry - normal_y;

                b.vel().set_xy(normal_x + tang_x * me.reflect_vel.get(), normal_y + tang_y * me.reflect_vel.get());
                b.set_owner(Some(unit.clone()));
                b.set_team(unit.team());
                b.set_time(b.lifetime() * me.reflect_time.get());
                if me.reflect_building_damage.get() > 0.0 {
                    b.set_building_damage_multiplier(me.reflect_building_damage.get());
                }
            } else {
                b.absorb();
                Fx::absorb().at_pos(&**b);
                me.hit_sound.borrow().at_volume(b.x(), b.y(), 1.0 + Mathf::range(0.1), me.hit_sound_volume.get());
            }

            // break shield
            if me.data.get() <= b.damage() {
                me.data.set(me.data.get() - me.cooldown.get() * me.regen.get());

                Fx::arc_shield_break().at_full(param_pos.x, param_pos.y, 0.0, me.color.get().unwrap_or_else(|| unit.type_().shield_color(&**unit)), Some(crate::entities::effect_class::entity_data(unit.clone())));
                me.break_sound.borrow().at(param_pos.x, param_pos.y);
            }

            // shieldDamage for consistency
            me.data.set(me.data.get() - BulletType::shield_damage(b.type_(), &**b));
            me.alpha.set(1.0);
        }
    }

    /// The `unitConsumer` of Java.
    fn unit_consumer(me: &ShieldArcAbility, unit: &Rc<dyn Unitc>, param_pos: &Vec2, other: &Rc<dyn Unitc>) {
        let half = me.angle.get() / 2.0;
        let rot = unit.rotation() + me.angle_offset.get();
        let (udx, udy) = (other.delta_x(), other.delta_y());
        let upos = Vec2::new(other.x(), other.y());
        let inner = me.radius.get() - me.width.get();
        let outer = me.radius.get() + me.width.get();
        // ignore core units
        if me.data.get() > 0.0
            && other.targetable(unit.team())
            && !(upos.within_pos(param_pos, inner) && param_pos.within_xy(other.x() - udx, other.y() - udy, inner))
            && (Vec2::new(other.x() + udx, other.y() + udy).within_pos(param_pos, outer) || upos.within_pos(param_pos, outer))
            && (Angles::within(param_pos.angle_to(&upos), rot, half) || Angles::within(param_pos.angle_to_xy(other.x() + udx, other.y() + udy), rot, half))
        {
            if other.is_missile() && me.missile_unit_multiplier.get() >= 0.0 {
                crate::gen_::call::Call::unit_safe_death(Some(other.clone()));
                Fx::absorb().at_pos(&**other);
                me.push_effect.get().at_color(other.x(), other.y(), unit.team().color.get());

                // consider missile hp and gamerule to damage the shield
                me.data.set(me.data.get() - other.health() * me.missile_unit_multiplier.get() * Vars::state().rules.unit_damage(other.team()));
                me.alpha.set(1.0);
            } else if me.push_units.get() && (me.push_diff_layer.get() || unit.is_flying() == other.is_flying()) {
                let reach = me.radius.get() + me.width.get();
                let overlap_dst = reach - Mathf::dst(other.x(), other.y(), param_pos.x, param_pos.y);

                if overlap_dst > 0.0 {
                    // only nullify velocity if it's heading towards the shield
                    let ovel_angle = other.vel().angle();
                    if Angles::angle_dist(Angles::angle(other.x(), other.y(), param_pos.x, param_pos.y), ovel_angle) < 90.0 {
                        other.vel().set_zero();
                    }

                    // get out
                    let mut v1 = Vec2::new(other.x(), other.y());
                    v1.sub(param_pos).set_length(overlap_dst + 0.01);
                    other.move_vec(v1);

                    if Mathf::chance_delta(0.3 * Time::get().delta as f64) {
                        me.push_effect.get().at_color(other.x(), other.y(), unit.team().color.get());
                    }
                }
            }
        }
    }

    /// `update(Unit unit)`
    pub fn update(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<ShieldArcAbility>();
        let delta = Time::get().delta;
        if me.data.get() < me.scaled_max(unit) {
            me.data.set(me.data.get() + delta * me.regen.get());
        }

        let active = me.data.get() > 0.0 && (unit.is_shooting() || !me.when_shooting.get());

        me.alpha.set(java_fmax(me.alpha.get() - delta / 10.0, 0.0));

        if active {
            me.width_scale.set(Mathf::lerp_delta(me.width_scale.get(), 1.0, 0.06));
            let mut param_pos = Vec2::new(me.x.get(), me.y.get());
            param_pos.rotate(unit.rotation() - 90.0).add(&Vec2::new(unit.x(), unit.y()));

            let reach = me.radius.get() + me.width.get();
            let found: Vec<Rc<dyn Bulletc>> = Groups::bullet().intersect(param_pos.x - reach, param_pos.y - reach, reach * 2.0, reach * 2.0).iter().cloned().collect();
            for b in found {
                Self::shield_consumer(me, unit, &param_pos, &b);
            }

            Units::nearby_enemies_rect(unit.team(), param_pos.x - reach, param_pos.y - reach, reach * 2.0, reach * 2.0, &mut |u| Self::unit_consumer(me, unit, &param_pos, u));
        } else {
            me.width_scale.set(Mathf::lerp_delta(me.width_scale.get(), 0.0, 0.11));
        }
    }
}

#[allow(unused_variables)]
impl ShieldArcAbility {
    fn add_stats_vt(this: &dyn AbilityT, t: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::util::strings::Strings;
        use arc_core::rt::message_format::FmtArg;
        let a = this.part::<ShieldArcAbility>();
        let fx = |v: f32, n: i32| FmtArg::Str(Strings::auto_fixed(v, n));
        (Ability::AVT.add_stats)(this, t);
        t.add_str(&this.ability_stat("shield", &[fx(a.max.get(), 2)]));
        t.row();
        t.add_str(&this.ability_stat("repairspeed", &[fx(a.regen.get() * 60.0, 2)]));
        t.row();
        t.add_str(&this.ability_stat("cooldown", &[fx(a.cooldown.get() / 60.0, 2)]));
        if a.chance_deflect.get() > 0.0 {
            t.row();
            t.add_str(&this.ability_stat("deflectchance", &[fx(a.chance_deflect.get() * 100.0, 2)]));
        }
    }

    fn display_bars_vt(this: &dyn AbilityT, unit: &std::rc::Rc<dyn crate::gen_::Unitc>, bars: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        let a = this.part::<ShieldArcAbility>();
        let ab = this.copy();
        let weak = std::rc::Rc::downgrade(unit);
        bars.add(crate::ui::bar::Bar::new("stat.shieldhealth", &crate::graphics::pal::Pal::accent, std::rc::Rc::new(move || { weak.upgrade().map_or(0.0, |u| { let a = ab.part::<ShieldArcAbility>(); a.ability.data.get() / a.scaled_max(&u) }) }))).row();
    }
}
