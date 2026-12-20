// port of: Mindustry-160.8/core/src/mindustry/content/StatusEffects.java


use arc_core::graphics::color::Color;

use crate::content::fx::Fx;
use crate::game::team::Team;
use crate::graphics::pal::Pal;
use std::rc::Rc;

use arc_core::events::Events;
use arc_core::math::mathf::{java_fmin, Mathf};

use crate::entities::units::status_entry::StatusEntry;
use crate::game::event_type::Trigger;
use crate::gen_::Unitc;
use crate::type_::status_effect::StatusEffect;
use crate::vars::Vars;

/// `StatusEffects`
pub struct StatusEffects;

crate::content_statics! {
    StatusEffects {
        none none_opt set_none: &'static StatusEffect,
        burning burning_opt set_burning: &'static StatusEffect,
        freezing freezing_opt set_freezing: &'static StatusEffect,
        unmoving unmoving_opt set_unmoving: &'static StatusEffect,
        slow slow_opt set_slow: &'static StatusEffect,
        fast fast_opt set_fast: &'static StatusEffect,
        wet wet_opt set_wet: &'static StatusEffect,
        muddy muddy_opt set_muddy: &'static StatusEffect,
        melting melting_opt set_melting: &'static StatusEffect,
        sapped sapped_opt set_sapped: &'static StatusEffect,
        electrified electrified_opt set_electrified: &'static StatusEffect,
        spore_slowed spore_slowed_opt set_spore_slowed: &'static StatusEffect,
        tarred tarred_opt set_tarred: &'static StatusEffect,
        overdrive overdrive_opt set_overdrive: &'static StatusEffect,
        overclock overclock_opt set_overclock: &'static StatusEffect,
        shielded shielded_opt set_shielded: &'static StatusEffect,
        boss boss_opt set_boss: &'static StatusEffect,
        shocked shocked_opt set_shocked: &'static StatusEffect,
        blasted blasted_opt set_blasted: &'static StatusEffect,
        corroded corroded_opt set_corroded: &'static StatusEffect,
        disarmed disarmed_opt set_disarmed: &'static StatusEffect,
        invincible invincible_opt set_invincible: &'static StatusEffect,
        dynamic dynamic_opt set_dynamic: &'static StatusEffect,
    }
}

impl StatusEffects {
    /// `load()`
    pub fn load() {
        let none = StatusEffect::new("none");
        StatusEffects::set_none(none);

        let burning = StatusEffect::new("burning");
        burning.color.set(Color::value_of("ffc455"));
        burning.damage.set(0.167);
        burning.effect.set(Fx::burning());
        burning.transition_damage.set(8.0);
        burning.init_run(|| {
            let this = StatusEffects::burning();
            this.opposite(&[StatusEffects::wet(), StatusEffects::freezing()]);
            this.affinity(StatusEffects::tarred(), Rc::new(move |unit: &dyn Unitc, result: &mut StatusEntry, time: f32| {
                unit.damage_pierce(this.transition_damage.get());
                Fx::burning().at(unit.x() + Mathf::range(unit.bounds() / 2.0), unit.y() + Mathf::range(unit.bounds() / 2.0));
                result.set(StatusEffects::burning(), java_fmin(time + result.time, 300.0));
            }));
        });
        StatusEffects::set_burning(burning);

        let freezing = StatusEffect::new("freezing");
        freezing.color.set(Color::value_of("6ecdec"));
        freezing.speed_multiplier.set(0.6);
        freezing.health_multiplier.set(0.8);
        freezing.effect.set(Fx::freezing());
        freezing.transition_damage.set(18.0);
        freezing.init_run(|| {
            let this = StatusEffects::freezing();
            this.opposite(&[StatusEffects::melting(), StatusEffects::burning()]);
            this.affinity(StatusEffects::blasted(), Rc::new(move |unit: &dyn Unitc, _result: &mut StatusEntry, _time: f32| {
                unit.damage_pierce(this.transition_damage.get());
                if std::ptr::eq(unit.team(), Vars::state().rules.wave_team) {
                    Events::fire_enum(Trigger::blastFreeze);
                }
            }));
        });
        StatusEffects::set_freezing(freezing);

        let unmoving = StatusEffect::new("unmoving");
        unmoving.color.set(Pal::gray);
        unmoving.speed_multiplier.set(0.0);
        StatusEffects::set_unmoving(unmoving);

        let slow = StatusEffect::new("slow");
        slow.color.set(Pal::lightishGray);
        slow.speed_multiplier.set(0.4);
        slow.show.set(false);
        slow.init_run(|| StatusEffects::slow().opposite(&[StatusEffects::fast()]));
        StatusEffects::set_slow(slow);

        let fast = StatusEffect::new("fast");
        fast.color.set(Pal::boostTo);
        fast.speed_multiplier.set(1.6);
        fast.init_run(|| StatusEffects::fast().opposite(&[StatusEffects::slow()]));
        StatusEffects::set_fast(fast);

        let wet = StatusEffect::new("wet");
        wet.color.set(Color::royal);
        wet.speed_multiplier.set(0.94);
        wet.effect.set(Fx::wet());
        wet.effect_chance.set(0.09);
        wet.transition_damage.set(14.0);
        wet.init_run(|| {
            let this = StatusEffects::wet();
            this.affinity(StatusEffects::shocked(), Rc::new(move |unit: &dyn Unitc, _result: &mut StatusEntry, _time: f32| {
                unit.damage(this.transition_damage.get());
                if std::ptr::eq(unit.team(), Vars::state().rules.wave_team) {
                    Events::fire_enum(Trigger::shock);
                }
            }));
            this.opposite(&[StatusEffects::burning(), StatusEffects::melting()]);
        });
        StatusEffects::set_wet(wet);

        let muddy = StatusEffect::new("muddy");
        muddy.color.set(Color::value_of("46382a"));
        muddy.speed_multiplier.set(0.94);
        muddy.effect.set(Fx::muddy());
        muddy.effect_chance.set(0.09);
        muddy.show.set(false);
        StatusEffects::set_muddy(muddy);

        let melting = StatusEffect::new("melting");
        melting.color.set(Color::value_of("ffa166"));
        melting.speed_multiplier.set(0.8);
        melting.health_multiplier.set(0.8);
        melting.damage.set(0.3);
        melting.effect.set(Fx::melting());
        melting.init_run(|| {
            let this = StatusEffects::melting();
            this.opposite(&[StatusEffects::wet(), StatusEffects::freezing()]);
            this.affinity(StatusEffects::tarred(), Rc::new(move |unit: &dyn Unitc, result: &mut StatusEntry, time: f32| {
                unit.damage_pierce(8.0);
                Fx::burning().at(unit.x() + Mathf::range(unit.bounds() / 2.0), unit.y() + Mathf::range(unit.bounds() / 2.0));
                result.set(StatusEffects::melting(), java_fmin(time + result.time, 200.0));
            }));
        });
        StatusEffects::set_melting(melting);

        let sapped = StatusEffect::new("sapped");
        sapped.color.set(Pal::sap);
        sapped.speed_multiplier.set(0.7);
        sapped.health_multiplier.set(0.8);
        sapped.effect.set(Fx::sapped());
        sapped.effect_chance.set(0.1);
        StatusEffects::set_sapped(sapped);

        let electrified = StatusEffect::new("electrified");
        electrified.color.set(Pal::heal);
        electrified.speed_multiplier.set(0.7);
        electrified.reload_multiplier.set(0.6);
        electrified.effect.set(Fx::electrified());
        electrified.effect_chance.set(0.1);
        StatusEffects::set_electrified(electrified);

        let spore_slowed = StatusEffect::new("spore-slowed");
        spore_slowed.color.set(Pal::spore);
        spore_slowed.speed_multiplier.set(0.8);
        spore_slowed.effect.set(Fx::sapped());
        spore_slowed.effect_chance.set(0.04);
        StatusEffects::set_spore_slowed(spore_slowed);

        let tarred = StatusEffect::new("tarred");
        tarred.color.set(Color::value_of("313131"));
        tarred.speed_multiplier.set(0.6);
        tarred.effect.set(Fx::oily());
        tarred.init_run(|| {
            let this = StatusEffects::tarred();
            this.affinity(StatusEffects::melting(), Rc::new(|_unit: &dyn Unitc, result: &mut StatusEntry, time: f32| {
                let t = result.time;
                result.set(StatusEffects::melting(), t + time);
            }));
            this.affinity(StatusEffects::burning(), Rc::new(|_unit: &dyn Unitc, result: &mut StatusEntry, time: f32| {
                let t = result.time;
                result.set(StatusEffects::burning(), t + time);
            }));
        });
        StatusEffects::set_tarred(tarred);

        let overdrive = StatusEffect::new("overdrive");
        overdrive.color.set(Pal::accent);
        overdrive.health_multiplier.set(0.95);
        overdrive.speed_multiplier.set(1.15);
        overdrive.damage_multiplier.set(1.4);
        overdrive.damage.set(-0.01);
        overdrive.effect.set(Fx::overdriven());
        overdrive.permanent.set(true);
        StatusEffects::set_overdrive(overdrive);

        let overclock = StatusEffect::new("overclock");
        overclock.color.set(Pal::accent);
        overclock.speed_multiplier.set(1.15);
        overclock.damage_multiplier.set(1.15);
        overclock.reload_multiplier.set(1.25);
        overclock.effect_chance.set(0.07);
        overclock.effect.set(Fx::overclocked());
        StatusEffects::set_overclock(overclock);

        let shielded = StatusEffect::new("shielded");
        shielded.color.set(Pal::accent);
        shielded.health_multiplier.set(3.0);
        shielded.show.set(false);
        StatusEffects::set_shielded(shielded);

        let boss = StatusEffect::new("boss");
        boss.color.set(Team::crux().color.get());
        boss.permanent.set(true);
        boss.damage_multiplier.set(1.3);
        boss.health_multiplier.set(1.5);
        StatusEffects::set_boss(boss);

        let shocked = StatusEffect::new("shocked");
        shocked.color.set(Pal::lancerLaser);
        shocked.reactive.set(true);
        StatusEffects::set_shocked(shocked);

        let blasted = StatusEffect::new("blasted");
        blasted.color.set(Color::value_of("ff795e"));
        blasted.reactive.set(true);
        StatusEffects::set_blasted(blasted);

        let corroded = StatusEffect::new("corroded");
        corroded.color.set(Color::value_of("e4ffd6"));
        corroded.interval_damage.set(20.0);
        corroded.interval_damage_time.set(15.0);
        corroded.effect_chance.set(0.1);
        corroded.effect.set(Fx::corrosion_vapor());
        StatusEffects::set_corroded(corroded);

        let disarmed = StatusEffect::new("disarmed");
        disarmed.color.set(Color::value_of("e9ead3"));
        disarmed.disarm.set(true);
        disarmed.show.set(false);
        StatusEffects::set_disarmed(disarmed);

        let invincible = StatusEffect::new("invincible");
        invincible.health_multiplier.set(f32::INFINITY);
        invincible.show.set(false);
        StatusEffects::set_invincible(invincible);

        let dynamic = StatusEffect::new("dynamic");
        dynamic.show.set(false);
        dynamic.dynamic.set(true);
        dynamic.permanent.set(true);
        StatusEffects::set_dynamic(dynamic);
    }
}
