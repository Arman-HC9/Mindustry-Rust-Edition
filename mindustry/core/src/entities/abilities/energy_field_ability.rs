// port of: Mindustry-160.8/core/src/mindustry/entities/abilities/EnergyFieldAbility.java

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
use crate::gen_::*;
use arc_core::math::geom::vector::Vector;
use arc_core::rt::java::float_compare;
use crate::content::fx::Fx;
use crate::entities::damage::Damage;
use crate::entities::units_class::Units;
use crate::game::team::Team;
use crate::type_::unit_type::UnitTypeT;
use std::cell::{Cell, RefCell};


use crate::entities::abilities::ability::{leak, Ability, AbilityT, AbilityVt};

/// `EnergyFieldAbility`
#[derive(Clone)]
pub struct EnergyFieldAbility {
    pub ability: Ability,
    pub damage: Cell<f32>,
    pub reload: Cell<f32>,
    pub range: Cell<f32>,
    pub heal_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub hit_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub damage_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub status: Cell<Option<&'static crate::type_::status_effect::StatusEffect>>,
    pub shoot_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub status_duration: Cell<f32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub target_ground: Cell<bool>,
    pub target_air: Cell<bool>,
    pub hit_buildings: Cell<bool>,
    pub hit_units: Cell<bool>,
    pub max_targets: Cell<i32>,
    pub heal_percent: Cell<f32>,
    /// Multiplies healing to units of the same type by this amount.
    pub same_type_heal_mult: Cell<f32>,
    pub display_heal: Cell<bool>,
    pub layer: Cell<f32>,
    pub blink_scl: Cell<f32>,
    pub blink_size: Cell<f32>,
    pub effect_radius: Cell<f32>,
    pub sector_rad: Cell<f32>,
    pub rotate_speed: Cell<f32>,
    pub sectors: Cell<i32>,
    pub color: Cell<Color>,
    pub use_ammo: Cell<bool>,
    pub timer: Cell<f32>,
    pub cur_stroke: Cell<f32>,
    pub any_nearby: Cell<bool>,
}

impl std::ops::Deref for EnergyFieldAbility {
    type Target = Ability;

    fn deref(&self) -> &Ability {
        &self.ability
    }
}

crate::impl_ability!(EnergyFieldAbility, ability);

impl EnergyFieldAbility {
    /// The class table of the ability behavior.
    pub const AVT: AbilityVt = AbilityVt {
        add_stats: Self::add_stats_vt,
 update: Self::update, draw: Self::draw, ..Ability::AVT };

    /// `draw(Unit unit)`
    pub fn draw(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<EnergyFieldAbility>();
        Draw::z(me.layer.get());
        Draw::color_c(&me.color.get());
        let mut v1 = Vec2::default();
        v1.trns_xy(unit.rotation() - 90.0, me.x.get(), me.y.get());
        v1.add_xy(unit.x(), unit.y());
        let (rx, ry) = (v1.x, v1.y);
        let orb_radius = me.effect_radius.get() * (1.0 + Mathf::absin_time(me.blink_scl.get(), me.blink_size.get()));

        Fill::circle(rx, ry, orb_radius);
        Draw::color();
        Fill::circle(rx, ry, orb_radius / 2.0);

        Lines::stroke_color(0.7 + Mathf::absin_time(me.blink_scl.get(), 0.7), &me.color.get());

        for i in 0..me.sectors.get() {
            let rot = unit.rotation() + i as f32 * 360.0 / me.sectors.get() as f32 - Time::get().time * me.rotate_speed.get();
            Lines::arc_rot(rx, ry, orb_radius + 3.0, me.sector_rad.get(), rot);
        }

        Lines::stroke(Lines::get_stroke() * me.cur_stroke.get());

        if me.cur_stroke.get() > 0.0 {
            for i in 0..me.sectors.get() {
                let rot = unit.rotation() + i as f32 * 360.0 / me.sectors.get() as f32 + Time::get().time * me.rotate_speed.get();
                Lines::arc_rot(rx, ry, me.range.get(), me.sector_rad.get(), rot);
            }
        }

        Drawf::light(rx, ry, me.range.get() * 1.5, &me.color.get(), me.cur_stroke.get() * 0.8);

        Draw::reset();
    }


    /// The fields and the constructor body of `EnergyFieldAbility(float damage, float reload, float range)`.
    pub fn new_part(damage: f32, reload: f32, range: f32) -> EnergyFieldAbility {
        let this = EnergyFieldAbility {
            ability: Ability::new_part(),
            damage: Cell::new(1.0),
            reload: Cell::new(100.0),
            range: Cell::new(60.0),
            heal_effect: Cell::new(crate::content::fx::Fx::heal().this()),
            hit_effect: Cell::new(crate::content::fx::Fx::hit_laser_blast().this()),
            damage_effect: Cell::new(crate::content::fx::Fx::chain_lightning().this()),
            status: Cell::new(crate::content::status_effects::StatusEffects::electrified_opt()),
            shoot_sound: RefCell::new(crate::gen_::Sounds::shootEnergyField()),
            status_duration: Cell::new(60.0 * 6.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            target_ground: Cell::new(true),
            target_air: Cell::new(true),
            hit_buildings: Cell::new(true),
            hit_units: Cell::new(true),
            max_targets: Cell::new(25),
            heal_percent: Cell::new(3.0),
            same_type_heal_mult: Cell::new(1.0),
            display_heal: Cell::new(true),
            layer: Cell::new(crate::graphics::layer::Layer::bullet - 0.001),
            blink_scl: Cell::new(20.0),
            blink_size: Cell::new(0.1),
            effect_radius: Cell::new(5.0),
            sector_rad: Cell::new(0.14),
            rotate_speed: Cell::new(0.5),
            sectors: Cell::new(5),
            color: Cell::new(crate::graphics::pal::Pal::heal),
            use_ammo: Cell::new(true),
            timer: Cell::new(0.0),
            cur_stroke: Cell::new(0.0),
            any_nearby: Cell::new(false),
        };
        this.damage.set(damage);
        this.reload.set(reload);
        this.range.set(range);
        this
    }

    /// `EnergyFieldAbility()`: the default values of the fields (JSON content).
    pub fn new_default() -> &'static EnergyFieldAbility {
        Self::new(1.0, 100.0, 60.0)
    }

    /// `EnergyFieldAbility(float damage, float reload, float range)`
    pub fn new(damage: f32, reload: f32, range: f32) -> &'static EnergyFieldAbility {
        leak(Self::new_part(damage, reload, range))
    }
}

impl EnergyFieldAbility {
    /// `update(Unit unit)`
    pub fn update(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<EnergyFieldAbility>();
        let delta = Time::get().delta;
        me.cur_stroke.set(Mathf::lerp_delta(me.cur_stroke.get(), if me.any_nearby.get() { 1.0 } else { 0.0 }, 0.09));

        me.timer.set(me.timer.get() + delta);
        if me.timer.get() >= me.reload.get() {
            let mut v1 = Vec2::default();
            v1.trns_xy(unit.rotation() - 90.0, me.x.get(), me.y.get()).add(&Vec2::new(unit.x(), unit.y()));
            let (rx, ry) = (v1.x, v1.y);

            me.any_nearby.set(false);

            let mut all: Vec<Rc<dyn Healthc>> = Vec::new();
            let team = unit.team();

            if me.hit_units.get() {
                let unit_ptr = Rc::as_ptr(unit) as *const ();
                Units::nearby_team(None, rx, ry, me.range.get(), &mut |other| {
                    if Rc::as_ptr(other) as *const () != unit_ptr
                        && other.check_target(me.target_air.get(), me.target_ground.get())
                        && other.targetable(team)
                        && (!std::ptr::eq(other.team(), team) || other.damaged())
                    {
                        all.push(other.clone() as Rc<dyn Healthc>);
                    }
                });
            }

            if me.hit_buildings.get() && me.target_ground.get() {
                Units::nearby_buildings(rx, ry, me.range.get(), |b| {
                    if (!std::ptr::eq(b.team(), Team::derelict()) || Vars::state().rules.core_capture)
                        && ((!std::ptr::eq(b.team(), team) && b.block().targetable.get()) || b.damaged())
                        && !b.block().privileged.get()
                    {
                        all.push(b.clone() as Rc<dyn Healthc>);
                    }
                });
            }

            // `Seq.sort(Floatf)`: stable
            all.sort_by(|a, b| float_compare(Mathf::dst2(a.x(), a.y(), rx, ry), Mathf::dst2(b.x(), b.y(), rx, ry)).cmp(&0));

            let len = std::cmp::min(all.len() as i32, me.max_targets.get());
            let scaled_damage = me.damage.get() * Vars::state().rules.unit_damage(team) * unit.damage_multiplier();

            for i in 0..len as usize {
                let mut other = all[i].clone();

                // lightning gets absorbed by plastanium
                if let Some(absorber) = Damage::find_absorber(team, rx, ry, other.x(), other.y()) {
                    other = absorber as Rc<dyn Healthc>;
                }

                if std::ptr::eq(other.rc_teamc().expect("teamc").team(), team) {
                    if other.damaged() {
                        me.any_nearby.set(true);
                        let heal_mult = if other.rc_unitc().is_some_and(|u| std::ptr::addr_eq(u.type_() as *const dyn UnitTypeT, unit.type_() as *const dyn UnitTypeT)) { me.same_type_heal_mult.get() } else { 1.0 };
                        other.heal_amount(me.heal_percent.get() / 100.0 * other.max_health() * heal_mult);
                        me.heal_effect.get().at_pos(&*other);
                        me.damage_effect.get().at_full(rx, ry, 0.0, me.color.get(), Some(crate::entities::effect_class::entity_data(other.clone())));
                        me.hit_effect.get().at_rot_color(rx, ry, Angles::angle(unit.x(), unit.y(), other.x(), other.y()), me.color.get());

                        if let Some(b) = other.rc_buildingc() {
                            Fx::heal_block_full().at_full(b.x(), b.y(), 0.0, me.color.get(), Some(Rc::new(b.block())));
                        }
                    }
                } else {
                    me.any_nearby.set(true);
                    if let Some(b) = other.rc_buildingc() {
                        b.damage_team(Some(team), scaled_damage);
                    } else {
                        other.damage(scaled_damage);
                    }
                    if let Some(s) = other.rc_statusc() {
                        if let Some(status) = me.status.get() {
                            s.apply_duration(status, me.status_duration.get());
                        }
                    }
                    me.hit_effect.get().at_rot_color(other.x(), other.y(), Angles::angle(unit.x(), unit.y(), other.x(), other.y()), me.color.get());
                    me.damage_effect.get().at_full(rx, ry, 0.0, me.color.get(), Some(crate::entities::effect_class::entity_data(other.clone())));
                    me.hit_effect.get().at_rot_color(rx, ry, Angles::angle(unit.x(), unit.y(), other.x(), other.y()), me.color.get());
                }
            }

            if me.any_nearby.get() {
                me.shoot_sound.borrow().at_pos_volume(&**unit, 1.0 + Mathf::range(0.1), 1.0);
            }

            me.timer.set(0.0);
        }
    }
}

#[allow(unused_variables)]
impl EnergyFieldAbility {
    fn add_stats_vt(this: &dyn AbilityT, t: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::util::strings::Strings;
        use arc_core::rt::message_format::FmtArg;
        let a = this.part::<EnergyFieldAbility>();
        let fx = |v: f32, n: i32| FmtArg::Str(Strings::auto_fixed(v, n));
        let bundle = arc_core::core::Core::bundle();
        if a.display_heal.get() {
            t.add_str(&bundle.get(&format!("{}.healdescription", this.get_bundle()))).wrap().width(crate::entities::abilities::ability::Ability::descriptionWidth);
        } else {
            t.add_str(&bundle.get(&format!("{}.description", this.get_bundle()))).wrap().width(crate::entities::abilities::ability::Ability::descriptionWidth);
        }
        t.row();

        t.add_str(&arc_core::core::Core::bundle().format("bullet.range", &[fx(a.range.get() / crate::vars::Vars::tilesize as f32, 2)]));
        t.row();
        t.add_str(&this.ability_stat("firingrate", &[fx(60.0 / a.reload.get(), 2)]));
        t.row();
        t.add_str(&this.ability_stat("maxtargets", &[FmtArg::Long(a.max_targets.get() as i64)]));
        t.row();
        t.add_str(&bundle.format("bullet.damage", &[FmtArg::Float(a.damage.get())]));
        if let Some(status) = a.status.get() {
            if !std::ptr::eq(status, crate::content::status_effects::StatusEffects::none()) {
                use crate::ctype::unlockable_content::UnlockableExt;
                let u: &'static dyn crate::ctype::unlockable_content::UnlockableT = status;
                t.row();
                t.add_str(&format!("{}[stat]{}", if u.has_emoji() { u.emoji() } else { String::new() }, u.unlockable_part().localized_name.borrow()))
                    .with(|l| crate::world::meta::stat_values::StatValues::with_tooltip_default(&(l.clone() as arc_core::scene::element::ElementRef), Some(u)));
            }
        }
        if a.display_heal.get() {
            t.row();
            t.add_str(&bundle.format("bullet.healpercent", &[fx(a.heal_percent.get(), 2)]));
            t.row();
            t.add_str(&this.ability_stat("sametypehealmultiplier", &[FmtArg::Str(format!("{}{}", if a.same_type_heal_mult.get() < 1.0 { "[negstat]" } else { "" }, Strings::auto_fixed(a.same_type_heal_mult.get() * 100.0, 2)))]));
        }
    }
}
