// port of: Mindustry-160.8/core/src/mindustry/entities/comp/StatusComp.java


//! Port notes: the entries are values in a list; around the calls into a status effect (which may re-enter the unit),
//! the entry is copied out, then written back. Entries come from and go back to `Pools` like Java (an obtained entry
//! keeps the multipliers of its previous use: observable on the dynamic effect, as in Java).

use arc_core::graphics::color::Color;
use arc_core::math::mathf::java_fmax;
use arc_core::struct_::bits::Bits;
use arc_core::util::pooling::pools::Pools;
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::content::status_effects::StatusEffects;
use crate::ctype::content_type::ContentType;
use crate::entities::units::status_entry::StatusEntry;
use crate::gen_::*;
use crate::type_::status_effect::StatusEffect;
use crate::vars::Vars;

fn obtain() -> StatusEntry {
    Pools::obtain(StatusEntry::new)
}

fn self_unit<E: Unitc + ?Sized>(this: &E) -> &dyn Unitc {
    this.as_unitc().unwrap_or_else(|| panic!("ClassCastException: not a Unit"))
}

#[implements(Posc)]
#[component]
pub struct StatusComp {
    #[init(Vec::with_capacity(4))]
    statuses: Vec<StatusEntry>,
    #[transient]
    #[init(Bits::with_bits(Vars::content().get_by(ContentType::status).len() as i32))]
    applied: Bits,

    // these are considered read-only
    // note: armor is a special case; it is an override when >= 0, otherwise ignored
    #[transient]
    #[init(1.0)]
    speed_multiplier: f32,
    #[transient]
    #[init(1.0)]
    damage_multiplier: f32,
    #[transient]
    #[init(1.0)]
    health_multiplier: f32,
    #[transient]
    #[init(1.0)]
    reload_multiplier: f32,
    #[transient]
    #[init(1.0)]
    build_speed_multiplier: f32,
    #[transient]
    #[init(1.0)]
    drag_multiplier: f32,
    #[transient]
    #[init(-1.0)]
    armor_override: f32,
    #[transient]
    disarmed: bool,
}

impl StatusComp {
    /// Apply a status effect for 1 tick (for permanent effects)
    /// `apply(StatusEffect effect)`
    pub fn apply<E: Unitc + ?Sized>(this: &E, effect: &'static StatusEffect) {
        this.apply_duration(effect, 1.0);
    }

    /// Adds a status effect to this unit.
    /// `apply(StatusEffect effect, float duration)`
    pub fn apply_duration<E: Unitc + ?Sized>(this: &E, effect: &'static StatusEffect, duration: f32) {
        Self::apply_status(this, Some(effect), duration, false);
    }

    /// `getDuration(StatusEffect effect)`
    pub fn get_duration<E: Unitc + ?Sized>(this: &E, effect: &'static StatusEffect) -> f32 {
        this.statuses().iter().find(|e| e.effect.is_some_and(|x| std::ptr::eq(x, effect))).map_or(0.0, |e| e.time)
    }

    /// `setDuration(StatusEffect effect, float duration)`
    pub fn set_duration<E: Unitc + ?Sized>(this: &E, effect: &'static StatusEffect, duration: f32) {
        Self::apply_status(this, Some(effect), duration, true);
    }

    /// `applyStatus(StatusEffect effect, float duration, boolean shorten)` (private)
    fn apply_status<E: Unitc + ?Sized>(this: &E, effect: Option<&'static StatusEffect>, duration: f32, shorten: bool) {
        // don't apply empty or immune effects
        let Some(effect) = effect else { return };
        if std::ptr::eq(effect, StatusEffects::none()) || this.is_immune(effect) {
            return;
        }

        if shorten && duration == 0.0 {
            if this.has_effect(effect) {
                this.unapply(effect);
            }
            return;
        }

        if Vars::state().is_campaign() {
            crate::ctype::unlockable_content::UnlockableExt::unlock(effect);
        }

        let size = this.statuses().len();
        if size > 0 {
            // check for opposite effects
            let mut i = 0;
            while i < this.statuses().len() {
                let mut entry = this.statuses()[i].clone();
                let entry_effect = entry.effect.unwrap_or_else(|| panic!("NullPointerException: StatusEntry.effect is null"));
                // extend or shorten effect
                if std::ptr::eq(entry_effect, effect) {
                    entry.time = if shorten { duration } else { java_fmax(entry.time, duration) };
                    let time = entry.time;
                    this.statuses()[i] = entry;
                    effect.applied(self_unit(this), time, true);
                    return;
                }
                let reacted = entry_effect.apply_transition(self_unit(this), effect, &mut entry, duration);
                if let Some(slot) = this.statuses().get_mut(i) {
                    *slot = entry;
                }
                if reacted {
                    // find reaction
                    // TODO effect may react with multiple other effects
                    // stop looking when one is found
                    return;
                }
                i += 1;
            }
        }

        if !effect.reactive.get() {
            // otherwise, no opposites found, add direct effect
            let mut entry = obtain();
            entry.damage_time = 0.0;
            entry.set(effect, duration);
            this.applied().set(effect.id.get() as i32);
            this.statuses().push(entry);
            effect.applied(self_unit(this), duration, false);
        }
    }

    /// `clearStatuses()`
    pub fn clear_statuses<E: Unitc + ?Sized>(this: &E) {
        let effects: Vec<_> = this.statuses().iter().filter_map(|e| e.effect).collect();
        for e in effects {
            e.on_removed(self_unit(this));
        }
        this.statuses().clear();
    }

    /// Removes a status effect.
    /// `unapply(StatusEffect effect)`
    pub fn unapply<E: Unitc + ?Sized>(this: &E, effect: &'static StatusEffect) {
        // `Seq.remove(Boolf)`: removes the first match
        let index = this.statuses().iter().position(|e| e.effect.is_some_and(|x| std::ptr::eq(x, effect)));
        if let Some(index) = index {
            effect.on_removed(self_unit(this));
            let e = this.statuses().remove(index);
            Pools::free(e);
        }
    }

    /// `isBoss()`
    pub fn is_boss<E: Unitc + ?Sized>(this: &E) -> bool {
        this.has_effect(StatusEffects::boss())
    }

    /// `isImmune(StatusEffect effect)`
    pub fn is_immune<E: Unitc + ?Sized>(this: &E, effect: &'static StatusEffect) -> bool {
        this.type_().immunities.borrow().contains(&effect)
    }

    /// `statusColor()`
    pub fn status_color<E: Unitc + ?Sized>(this: &E) -> Color {
        let statuses = this.statuses();
        if statuses.is_empty() {
            return Color::white;
        }

        let (mut r, mut g, mut b, mut total) = (1.0f32, 1.0f32, 1.0f32, 0.0f32);
        for entry in statuses.iter() {
            let intensity = if entry.time < 10.0 { entry.time / 10.0 } else { 1.0 };
            let c = entry.effect.unwrap_or_else(|| panic!("NullPointerException")).color.get();
            r += c.r * intensity;
            g += c.g * intensity;
            b += c.b * intensity;
            total += intensity;
        }
        let count = statuses.len() as f32 + total;
        Color::rgbaf(r / count, g / count, b / count, 1.0)
    }

    /// Applies a dynamic status effect, with stat multipliers that can be customized.
    /// @return the index of the entry to write multipliers to (`statuses()[i]`). If the dynamic status was already
    /// applied, returns the previous entry.
    /// `applyDynamicStatus()`
    pub fn apply_dynamic_status<E: Unitc + ?Sized>(this: &E) -> usize {
        if this.has_effect(StatusEffects::dynamic()) {
            if let Some(i) = this.statuses().iter().position(|s| s.effect.is_some_and(|e| e.dynamic.get())) {
                return i;
            }
        }

        let mut entry = obtain();
        entry.set(StatusEffects::dynamic(), f32::INFINITY);
        let index = {
            let mut statuses = this.statuses();
            statuses.push(entry);
            statuses.len() - 1
        };
        this.applied().set(StatusEffects::dynamic().id.get() as i32);
        StatusEffects::dynamic().applied(self_unit(this), f32::INFINITY, false);
        index
    }

    /// Uses a dynamic status effect to override speed (in tiles/second).
    /// `statusSpeed(float speed)`
    pub fn status_speed<E: Unitc + ?Sized>(this: &E, speed: f32) {
        // type.speed should never be 0
        let i = this.apply_dynamic_status();
        let v = speed / (this.type_().speed.get() * 60.0 / Vars::tilesize as f32);
        this.statuses()[i].speed_multiplier = v;
    }

    /// Uses a dynamic status effect to change damage.
    /// `statusDamageMultiplier(float damageMultiplier)`
    pub fn status_damage_multiplier<E: Unitc + ?Sized>(this: &E, damage_multiplier: f32) {
        let i = this.apply_dynamic_status();
        this.statuses()[i].damage_multiplier = damage_multiplier;
    }

    /// Uses a dynamic status effect to change reload.
    /// `statusReloadMultiplier(float reloadMultiplier)`
    pub fn status_reload_multiplier<E: Unitc + ?Sized>(this: &E, reload_multiplier: f32) {
        let i = this.apply_dynamic_status();
        this.statuses()[i].reload_multiplier = reload_multiplier;
    }

    /// Uses a dynamic status effect to override max health.
    /// `statusMaxHealth(float health)`
    pub fn status_max_health<E: Unitc + ?Sized>(this: &E, health: f32) {
        // maxHealth should never be zero
        let i = this.apply_dynamic_status();
        let v = health / this.max_health();
        this.statuses()[i].health_multiplier = v;
    }

    /// Uses a dynamic status effect to override build speed.
    /// `statusBuildSpeed(float buildSpeed)`
    pub fn status_build_speed<E: Unitc + ?Sized>(this: &E, build_speed: f32) {
        // build speed should never be zero
        let i = this.apply_dynamic_status();
        let v = build_speed / this.type_().build_speed.get();
        this.statuses()[i].build_speed_multiplier = v;
    }

    /// Uses a dynamic status effect to override drag.
    /// `statusDrag(float drag)`
    pub fn status_drag<E: Unitc + ?Sized>(this: &E, drag: f32) {
        // prevent divide by 0 (drag can be zero, if someone makes a broken unit)
        let i = this.apply_dynamic_status();
        let td = this.type_().drag.get();
        let v = if td == 0.0 { 0.0 } else { drag / td };
        this.statuses()[i].drag_multiplier = v;
    }

    /// Uses a dynamic status effect to override armor.
    /// `statusArmor(float armor)`
    pub fn status_armor<E: Unitc + ?Sized>(this: &E, armor: f32) {
        let i = this.apply_dynamic_status();
        this.statuses()[i].armor_override = armor;
    }

    /// `isGrounded()`
    #[abstract_]
    pub fn is_grounded<E: Statusc + ?Sized>(_this: &E) -> bool {
        unreachable!("abstract")
    }

    /// `update()`
    pub fn update<E: Unitc + ?Sized>(this: &E) {
        let floor = this.floor_on();
        if this.is_grounded() && !this.type_().hovering.get() {
            // apply effect
            Self::apply_status(this, floor.status.get(), floor.status_duration.get(), false);
        }

        this.applied().clear();
        this.set_armor_override(-1.0);
        this.set_speed_multiplier(1.0);
        this.set_damage_multiplier(1.0);
        this.set_health_multiplier(1.0);
        this.set_reload_multiplier(1.0);
        this.set_build_speed_multiplier(1.0);
        this.set_drag_multiplier(1.0);
        this.set_disarmed(false);

        if this.statuses().is_empty() {
            return;
        }

        let mut index = 0;

        while index < this.statuses().len() {
            let mut entry = this.statuses()[index].clone();
            index += 1;

            entry.time = java_fmax(entry.time - Time::get().delta, 0.0);

            if entry.effect.is_none() || (entry.time <= 0.0 && !entry.effect.unwrap().permanent.get()) {
                if let Some(e) = entry.effect {
                    e.on_removed(self_unit(this));
                }

                index -= 1;
                let removed = this.statuses().remove(index);
                Pools::free(removed);
            } else {
                let effect = entry.effect.unwrap();
                this.applied().set(effect.id.get() as i32);

                // TODO this is very ugly...
                if effect.dynamic.get() {
                    this.set_speed_multiplier(this.speed_multiplier() * entry.speed_multiplier);
                    this.set_health_multiplier(this.health_multiplier() * entry.health_multiplier);
                    this.set_damage_multiplier(this.damage_multiplier() * entry.damage_multiplier);
                    this.set_reload_multiplier(this.reload_multiplier() * entry.reload_multiplier);
                    this.set_build_speed_multiplier(this.build_speed_multiplier() * entry.build_speed_multiplier);
                    this.set_drag_multiplier(this.drag_multiplier() * entry.drag_multiplier);
                    // armor is a special case; many units have it set it to 0, so an override at values >= 0 is used
                    if entry.armor_override >= 0.0 {
                        this.set_armor_override(entry.armor_override);
                    }
                } else {
                    this.set_speed_multiplier(this.speed_multiplier() * effect.speed_multiplier.get());
                    this.set_health_multiplier(this.health_multiplier() * effect.health_multiplier.get());
                    this.set_damage_multiplier(this.damage_multiplier() * effect.damage_multiplier.get());
                    this.set_reload_multiplier(this.reload_multiplier() * effect.reload_multiplier.get());
                    this.set_build_speed_multiplier(this.build_speed_multiplier() * effect.build_speed_multiplier.get());
                    this.set_drag_multiplier(this.drag_multiplier() * effect.drag_multiplier.get());
                }

                this.set_disarmed(this.disarmed() | effect.disarm.get());

                this.statuses()[index - 1] = entry.clone();
                effect.update(self_unit(this), &mut entry);
                if let Some(slot) = this.statuses().get_mut(index - 1) {
                    *slot = entry;
                }
            }
        }
    }

    /// `statusBits()`
    pub fn status_bits<E: Statusc + ?Sized>(this: &E) -> Bits {
        this.applied().clone()
    }

    /// `draw()`
    pub fn draw<E: Unitc + ?Sized>(this: &E) {
        let entries: Vec<StatusEntry> = this.statuses().clone();
        for e in entries {
            if let Some(effect) = e.effect {
                effect.draw_time(self_unit(this), e.time);
            }
        }
    }

    /// `hasEffect(StatusEffect effect)`
    pub fn has_effect<E: Statusc + ?Sized>(this: &E, effect: &'static StatusEffect) -> bool {
        this.applied().get(effect.id.get() as i32)
    }
}
