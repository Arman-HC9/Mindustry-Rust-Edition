// port of: Mindustry-160.8/core/src/mindustry/entities/abilities/RepairFieldAbility.java

use std::rc::Rc;
use crate::gen_::*;
use arc_core::graphics::color::Color;
use arc_core::math::mathf::Mathf;
use arc_core::rt::java::float_compare;
use arc_core::util::time::Time;
use crate::entities::units_class::Units;
use crate::type_::unit_type::UnitTypeT;
use std::cell::{Cell, RefCell};

use crate::entities::abilities::ability::{leak, Ability, AbilityT, AbilityVt};

/// `RepairFieldAbility`
#[derive(Clone)]
pub struct RepairFieldAbility {
    pub ability: Ability,
    pub amount: Cell<f32>,
    pub reload: Cell<f32>,
    pub range: Cell<f32>,
    pub heal_percent: Cell<f32>,
    pub heal_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub active_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub sound_volume: Cell<f32>,
    pub parentize_effects: Cell<bool>,
    /// Multiplies healing to units of the same type by this amount.
    pub same_type_heal_mult: Cell<f32>,
    /// Maximum number of units healed.
    pub max_targets: Cell<i32>,
    /// If true, this ability will consider missing hp, number of targets, cooldowns...etc.
    pub smart_heal: Cell<bool>,
    /// If a damaged unit health % is lower than this heal it as soon as possible. Values close to 1f will likely waste healing potential.
    pub smart_heal_percent: Cell<f32>,
    /// A multiplier on potential healing efficiency. High values -> efficient aoe healing. Low values -> efficient single target healing.
    pub smart_heal_strength: Cell<f32>,
    /// If all damaged units havent been hurt for at least this amount of time, force healing them, regardless of thresholds.
    pub smart_downtime: Cell<f32>,
    /// How often to check for healing when at least 1 damaged unit is found.
    pub smart_interval: Cell<f32>,
    /// Random initial reload multiplier to check for damaged units. Useful for desyncing healer timers once.
    pub rand_desync: Cell<f32>,
    pub heal_timer: Cell<f32>,
    pub down_timer: Cell<f32>,
    pub health_missing: Cell<f32>,
    pub sum_max_health: Cell<f32>,
    pub sum_type_mult: Cell<f32>,
    pub health_change: Cell<f32>,
    pub has_healed: Cell<bool>,
    pub heal_now: Cell<bool>,
}

impl std::ops::Deref for RepairFieldAbility {
    type Target = Ability;

    fn deref(&self) -> &Ability {
        &self.ability
    }
}

crate::impl_ability!(RepairFieldAbility, ability);

impl RepairFieldAbility {
    /// The class table of the ability behavior.
    pub const AVT: AbilityVt = AbilityVt {
        add_stats: Self::add_stats_vt,
 update: Self::update, ..Ability::AVT };

    /// The fields and the constructor body of `RepairFieldAbility()`.
    pub fn new_part() -> RepairFieldAbility {
        RepairFieldAbility {
            ability: Ability::new_part(),
            amount: Cell::new(1.0),
            reload: Cell::new(100.0),
            range: Cell::new(60.0),
            heal_percent: Cell::new(0.0),
            heal_effect: Cell::new(crate::content::fx::Fx::heal().this()),
            active_effect: Cell::new(crate::content::fx::Fx::heal_wave_dynamic().this()),
            sound: RefCell::new(crate::gen_::Sounds::healWave()),
            sound_volume: Cell::new(0.5),
            parentize_effects: Cell::new(false),
            same_type_heal_mult: Cell::new(1.0),
            max_targets: Cell::new(-1),
            smart_heal: Cell::new(false),
            smart_heal_percent: Cell::new(0.0),
            smart_heal_strength: Cell::new(1.0),
            smart_downtime: Cell::new(60.0 * 8.0),
            smart_interval: Cell::new(20.0),
            rand_desync: Cell::new(-1.0),
            heal_timer: Cell::new(0.0),
            down_timer: Cell::new(0.0),
            health_missing: Cell::new(0.0),
            sum_max_health: Cell::new(0.0),
            sum_type_mult: Cell::new(0.0),
            health_change: Cell::new(0.0),
            has_healed: Cell::new(false),
            heal_now: Cell::new(false),
        }
    }

    /// `RepairFieldAbility()`
    pub fn new() -> &'static RepairFieldAbility {
        leak(Self::new_part())
    }

    /// The fields and the constructor body of `RepairFieldAbility(float amount, float reload, float range)`.
    pub fn new_part_amount_reload_range(amount: f32, reload: f32, range: f32) -> RepairFieldAbility {
        let this = RepairFieldAbility {
            ability: Ability::new_part(),
            amount: Cell::new(1.0),
            reload: Cell::new(100.0),
            range: Cell::new(60.0),
            heal_percent: Cell::new(0.0),
            heal_effect: Cell::new(crate::content::fx::Fx::heal().this()),
            active_effect: Cell::new(crate::content::fx::Fx::heal_wave_dynamic().this()),
            sound: RefCell::new(crate::gen_::Sounds::healWave()),
            sound_volume: Cell::new(0.5),
            parentize_effects: Cell::new(false),
            same_type_heal_mult: Cell::new(1.0),
            max_targets: Cell::new(-1),
            smart_heal: Cell::new(false),
            smart_heal_percent: Cell::new(0.0),
            smart_heal_strength: Cell::new(1.0),
            smart_downtime: Cell::new(60.0 * 8.0),
            smart_interval: Cell::new(20.0),
            rand_desync: Cell::new(-1.0),
            heal_timer: Cell::new(0.0),
            down_timer: Cell::new(0.0),
            health_missing: Cell::new(0.0),
            sum_max_health: Cell::new(0.0),
            sum_type_mult: Cell::new(0.0),
            health_change: Cell::new(0.0),
            has_healed: Cell::new(false),
            heal_now: Cell::new(false),
        };
        this.amount.set(amount);
        this.reload.set(reload);
        this.range.set(range);
        this
    }

    /// `RepairFieldAbility(float amount, float reload, float range)`
    pub fn new_amount_reload_range(amount: f32, reload: f32, range: f32) -> &'static RepairFieldAbility {
        leak(Self::new_part_amount_reload_range(amount, reload, range))
    }

    /// The fields and the constructor body of `RepairFieldAbility(float amount, float reload, float range, float healPercent)`.
    pub fn new_part_amount_reload_range_heal_percent(amount: f32, reload: f32, range: f32, heal_percent: f32) -> RepairFieldAbility {
        let this = RepairFieldAbility {
            ability: Ability::new_part(),
            amount: Cell::new(1.0),
            reload: Cell::new(100.0),
            range: Cell::new(60.0),
            heal_percent: Cell::new(0.0),
            heal_effect: Cell::new(crate::content::fx::Fx::heal().this()),
            active_effect: Cell::new(crate::content::fx::Fx::heal_wave_dynamic().this()),
            sound: RefCell::new(crate::gen_::Sounds::healWave()),
            sound_volume: Cell::new(0.5),
            parentize_effects: Cell::new(false),
            same_type_heal_mult: Cell::new(1.0),
            max_targets: Cell::new(-1),
            smart_heal: Cell::new(false),
            smart_heal_percent: Cell::new(0.0),
            smart_heal_strength: Cell::new(1.0),
            smart_downtime: Cell::new(60.0 * 8.0),
            smart_interval: Cell::new(20.0),
            rand_desync: Cell::new(-1.0),
            heal_timer: Cell::new(0.0),
            down_timer: Cell::new(0.0),
            health_missing: Cell::new(0.0),
            sum_max_health: Cell::new(0.0),
            sum_type_mult: Cell::new(0.0),
            health_change: Cell::new(0.0),
            has_healed: Cell::new(false),
            heal_now: Cell::new(false),
        };
        this.amount.set(amount);
        this.reload.set(reload);
        this.range.set(range);
        this.heal_percent.set(heal_percent);
        this
    }

    /// `RepairFieldAbility(float amount, float reload, float range, float healPercent)`
    pub fn new_amount_reload_range_heal_percent(amount: f32, reload: f32, range: f32, heal_percent: f32) -> &'static RepairFieldAbility {
        leak(Self::new_part_amount_reload_range_heal_percent(amount, reload, range, heal_percent))
    }
}

impl RepairFieldAbility {
    /// `update(Unit unit)`
    pub fn update(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<RepairFieldAbility>();
        let delta = Time::get().delta;
        me.heal_timer.set(me.heal_timer.get() + delta);
        me.down_timer.set(if me.smart_heal.get() && me.health_change.get() >= me.health_missing.get() && me.health_missing.get() > 0.0 { me.down_timer.get() + delta } else { 0.0 });

        if me.heal_timer.get() >= me.reload.get() {
            let mut targets: Vec<Rc<dyn Unitc>> = Vec::with_capacity(50);
            me.has_healed.set(false);
            me.heal_now.set(false);
            me.health_change.set(me.health_missing.get());
            me.health_missing.set(0.0);
            me.sum_max_health.set(0.0);
            me.sum_type_mult.set(0.0);
            let limit_targets = me.max_targets.get() >= 0;
            let heal_percent_mult = me.heal_percent.get() / 100.0;
            let same = |a: &dyn UnitTypeT, b: &dyn UnitTypeT| std::ptr::addr_eq(a as *const dyn UnitTypeT, b as *const dyn UnitTypeT);

            Units::nearby_team(Some(unit.team()), unit.x(), unit.y(), me.range.get(), &mut |other| {
                // check for 2 more targets just in case
                if limit_targets && targets.len() as i32 >= me.max_targets.get() + 2 {
                    return;
                }

                if other.damaged() {
                    targets.push(other.clone());
                    if me.smart_heal.get() {
                        let max_health = other.max_health();
                        me.health_missing.set(me.health_missing.get() + max_health - other.health());
                        me.sum_max_health.set(me.sum_max_health.get() + max_health);
                        me.sum_type_mult.set(me.sum_type_mult.get() + if same(unit.type_(), other.type_()) { me.same_type_heal_mult.get() } else { 1.0 });
                        if other.healthf() < me.smart_heal_percent.get() {
                            me.heal_now.set(true);
                        }
                    }
                }
            });

            let target_count = targets.len() as i32;

            // mixed approach, care both about groups and single low hp units
            let ratio = me.amount.get() + heal_percent_mult * me.sum_max_health.get() * (me.sum_type_mult.get() / target_count as f32);
            let required_heals = (me.health_missing.get() * 0.7 + me.health_missing.get() / (if limit_targets { me.max_targets.get() } else { target_count }) as f32 * 0.3) / me.smart_heal_strength.get() / ratio;

            if required_heals >= 1.0 || !me.smart_heal.get() || me.heal_now.get() || me.down_timer.get() >= me.smart_downtime.get() {
                // sort closest if number of targets is limited
                if limit_targets {
                    let is_same_type = me.same_type_heal_mult.get() < 1.0;
                    let key = |u: &Rc<dyn Unitc>| Mathf::dst2(u.x(), u.y(), unit.x(), unit.y()) + if is_same_type && same(u.type_(), unit.type_()) { 6400.0 } else { 0.0 };
                    targets.sort_by(|a, b| float_compare(key(a), key(b)).cmp(&0));
                }

                let len = if limit_targets { std::cmp::min(target_count, me.max_targets.get()) } else { target_count };

                for other in targets.iter().take(len as usize) {
                    if other.damaged() {
                        let max_health = other.max_health();
                        let heal_mult = if same(unit.type_(), other.type_()) { me.same_type_heal_mult.get() } else { 1.0 };
                        other.heal_amount((me.amount.get() + heal_percent_mult * max_health) * heal_mult);
                        me.heal_effect.get().at_full(other.x(), other.y(), 0.0, Color::white, if me.parentize_effects.get() { Some(crate::entities::effect_class::entity_data(other.clone())) } else { None });
                        me.has_healed.set(true);
                    }
                }

                if me.has_healed.get() {
                    me.heal_timer.set(0.0);
                    me.active_effect.get().at_rot(unit.x(), unit.y(), me.range.get());
                    me.sound.borrow().at_pos_volume(&**unit, 1.0 + Mathf::range(0.1), me.sound_volume.get());
                }
            // increase how often this checks if there are damaged units but still below the healing threshold
            } else if me.smart_heal.get() && target_count > 0 {
                me.heal_timer.set(if me.reload.get() >= (2.0 * me.smart_interval.get()) { me.reload.get() - me.smart_interval.get() } else { me.smart_interval.get() });
            } else if me.rand_desync.get() > 0.0 {
                me.heal_timer.set(Mathf::random_f(me.rand_desync.get()) * me.reload.get());
            } else {
                me.heal_timer.set(0.0);
            }
        }
    }
}

#[allow(unused_variables)]
impl RepairFieldAbility {
    fn add_stats_vt(this: &dyn AbilityT, t: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::util::strings::Strings;
        use arc_core::rt::message_format::FmtArg;
        let a = this.part::<RepairFieldAbility>();
        let fx = |v: f32, n: i32| FmtArg::Str(Strings::auto_fixed(v, n));
        (Ability::AVT.add_stats)(this, t);
        t.add_str(&arc_core::core::Core::bundle().format("bullet.range", &[fx(a.range.get() / crate::vars::Vars::tilesize as f32, 2)]));
        t.row();
        t.add_str(&this.ability_stat("firingrate", &[fx(60.0 / a.reload.get(), 2)]));
        t.row();
        let bundle = arc_core::core::Core::bundle();
        if a.amount.get() > 0.0 {
            t.add_str(&format!("{}[lightgray] ~ []{}", bundle.format("bullet.healamount", &[fx(a.amount.get(), 2)]), this.ability_stat("repairspeed", &[fx(a.amount.get() * 60.0 / a.reload.get(), 2)])));
            t.row();
        }
        if a.heal_percent.get() > 0.0 {
            t.row();
            t.add_str(&format!("{}[lightgray] ~ []{}", bundle.format("bullet.healpercent", &[fx(a.heal_percent.get(), 2)]), this.ability_stat("repairspeed", &[FmtArg::Str(format!("{}%", Strings::auto_fixed(a.heal_percent.get() * 60.0 / a.reload.get(), 2)))])));
        }
        if a.same_type_heal_mult.get() != 1.0 {
            t.row();
            t.add_str(&this.ability_stat("sametypehealmultiplier", &[FmtArg::Str(format!("{}{}", if a.same_type_heal_mult.get() < 1.0 { "[negstat]" } else { "" }, Strings::auto_fixed(a.same_type_heal_mult.get() * 100.0, 2)))]));
        }
        if a.max_targets.get() > 0 {
            t.row();
            t.add_str(&this.ability_stat("maxtargets", &[FmtArg::Long(a.max_targets.get() as i64)]));
        }
    }
}
