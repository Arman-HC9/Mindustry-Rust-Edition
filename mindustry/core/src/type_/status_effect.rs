// port of: Mindustry-160.8/core/src/mindustry/type/StatusEffect.java


//! Port notes: `affinities`/`opposites` are Java `ObjectSet<StatusEffect>` hashed by identity (an order that changes
//! with every run in Java too); they are kept as lists without duplicates, only ever read sorted or by membership.
//! `transitions` (an `ObjectMap` only read by key) is a list of (effect, handler) pairs.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;

use crate::entities::units::status_entry::StatusEntry;
use crate::gen_::Unitc;
use crate::vars::Vars;

use arc_core::graphics::color::Color;

use crate::content::fx::Fx;
use crate::ctype::content::{leak, ContentT, ContentVt};
use crate::ctype::content_type::ContentType;
use crate::ctype::unlockable_content::{UnlockableContent, UnlockableExt};
use crate::entities::effect_class::{Effect, EffectT};
use crate::world::meta::stat::Stat;
use crate::world::meta::stat_unit::StatUnit;

/// `StatusEffect`
pub struct StatusEffect {
    pub unlockable: UnlockableContent,
    /// Damage dealt by the unit with the effect.
    pub damage_multiplier: Cell<f32>,
    /// Unit health multiplier.
    pub health_multiplier: Cell<f32>,
    /// Unit speed multiplier.
    pub speed_multiplier: Cell<f32>,
    /// Unit reload multiplier.
    pub reload_multiplier: Cell<f32>,
    /// Unit build speed multiplier.
    pub build_speed_multiplier: Cell<f32>,
    /// Unit drag multiplier.
    pub drag_multiplier: Cell<f32>,
    /// Damage dealt upon transition to an affinity.
    pub transition_damage: Cell<f32>,
    /// Unit weapon(s) disabled.
    pub disarm: Cell<bool>,
    /// Damage per frame.
    pub damage: Cell<f32>,
    /// Spacing (in ticks) between interval damage. <=0 to disable.
    pub interval_damage_time: Cell<f32>,
    /// Damage dealt by interval damage.
    pub interval_damage: Cell<f32>,
    /// If true, interval damage is armor piercing.
    pub interval_damage_pierce: Cell<bool>,
    /// Chance of visual effect(s) appearing.
    pub effect_chance: Cell<f32>,
    /// Should the effect be given a parent.
    pub parentize_effect: Cell<bool>,
    /// If true, the effect never disappears.
    pub permanent: Cell<bool>,
    /// If true, this effect will only react with other effects and cannot be applied.
    pub reactive: Cell<bool>,
    /// Special flag for the dynamic effect type with custom stats - do not use.
    pub dynamic: Cell<bool>,
    /// Whether to show this effect in the database.
    pub show: Cell<bool>,
    /// Tint color of effect.
    pub color: Cell<Color>,
    /// Effect that happens randomly on top of the affected unit.
    pub effect: Cell<&'static dyn EffectT>,
    /// Effect that is displayed once when applied to a unit.
    pub apply_effect: Cell<&'static dyn EffectT>,
    /// Whether the apply effect should display even if effect is already on the unit.
    pub apply_extend: Cell<bool>,
    /// Tint color of apply effect.
    pub apply_color: Cell<Color>,
    /// Should the apply effect be given a parent.
    pub parentize_apply_effect: Cell<bool>,
    /// Affinity & opposite values for stat displays.
    pub affinities: RefCell<Vec<&'static StatusEffect>>,
    pub opposites: RefCell<Vec<&'static StatusEffect>>,
    /// Transition handlers (`transitions`).
    pub transitions: RefCell<Vec<(&'static StatusEffect, TransitionHandler)>>,
    /// Set to false to disable outline generation.
    pub outline: Cell<bool>,
    /// Called on init.
    initblock: RefCell<Option<Rc<dyn Fn()>>>,
}

impl std::ops::Deref for StatusEffect {
    type Target = UnlockableContent;

    fn deref(&self) -> &UnlockableContent {
        &self.unlockable
    }
}

crate::impl_content!(StatusEffect, unlockable, StatusEffect::VT, unlockable);

fn none() -> &'static dyn EffectT {
    let e: &'static Effect = Fx::none();
    e.this()
}

fn add_unique(list: &RefCell<Vec<&'static StatusEffect>>, e: &'static StatusEffect) {
    let mut l = list.borrow_mut();
    if !l.iter().any(|x| std::ptr::eq(*x, e)) {
        l.push(e);
    }
}

impl StatusEffect {
    pub const VT: ContentVt = ContentVt {
        class_name: "mindustry.type.StatusEffect",
        create_icons: |this, packer| {
            let s = this.find_class::<StatusEffect>().expect("ClassCastException: not a StatusEffect");
            if s.outline.get() {
                let ui = this.find_class::<crate::ctype::unlockable_content::UnlockableContent>().unwrap().ui_icon.borrow().clone();
                if let Some(ui) = ui {
                    crate::ctype::unlockable_content::make_outline(crate::graphics::multi_packer::PageType::ui, packer, &ui, false, &crate::graphics::pal::Pal::gray, 3, 0);
                }
            }
        },
        init: Self::init_vt,
        is_hidden: Self::is_hidden,
        set_stats: Self::set_stats,
        show_unlock: |_| false,
        to_string: Self::to_string,
        get_content_type: |_| ContentType::status,
        ..UnlockableContent::VT
    };

    pub fn new_part(name: &str) -> StatusEffect {
        let unlockable = UnlockableContent::new_part(name);
        unlockable.all_database_tabs.set(true);
        StatusEffect {
            unlockable,
            damage_multiplier: Cell::new(1.0),
            health_multiplier: Cell::new(1.0),
            speed_multiplier: Cell::new(1.0),
            reload_multiplier: Cell::new(1.0),
            build_speed_multiplier: Cell::new(1.0),
            drag_multiplier: Cell::new(1.0),
            transition_damage: Cell::new(0.0),
            disarm: Cell::new(false),
            damage: Cell::new(0.0),
            interval_damage_time: Cell::new(0.0),
            interval_damage: Cell::new(0.0),
            interval_damage_pierce: Cell::new(false),
            effect_chance: Cell::new(0.15),
            parentize_effect: Cell::new(false),
            permanent: Cell::new(false),
            reactive: Cell::new(false),
            dynamic: Cell::new(false),
            show: Cell::new(true),
            color: Cell::new(Color::white),
            effect: Cell::new(none()),
            apply_effect: Cell::new(none()),
            apply_extend: Cell::new(false),
            apply_color: Cell::new(Color::white),
            parentize_apply_effect: Cell::new(false),
            affinities: RefCell::new(Vec::new()),
            opposites: RefCell::new(Vec::new()),
            transitions: RefCell::new(Vec::new()),
            outline: Cell::new(true),
            initblock: RefCell::new(Some(Rc::new(|| {}))),
        }
    }

    /// `StatusEffect(String name)`
    pub fn new(name: &str) -> &'static StatusEffect {
        let e = leak(StatusEffect::new_part(name));
        UnlockableContent::init(e);
        e
    }

    fn of(this: &dyn ContentT) -> &StatusEffect {
        this.find_class::<StatusEffect>().unwrap()
    }

    fn init_vt(this: &dyn ContentT) {
        (UnlockableContent::VT.init)(this);
        let block = Self::of(this).initblock.borrow().clone();
        if let Some(run) = block {
            run();
        }
    }

    /// `init(Runnable run)`
    pub fn init_run(&self, run: impl Fn() + 'static) {
        *self.initblock.borrow_mut() = Some(Rc::new(run));
    }

    fn is_hidden(this: &dyn ContentT) -> bool {
        let s = Self::of(this);
        *s.localized_name.borrow() == s.name || !s.show.get()
    }

    fn set_stats(this: &dyn ContentT) {
        let s = Self::of(this);
        let mut stats = s.stats.borrow_mut();
        if s.damage_multiplier.get() != 1.0 {
            stats.add_mult_modifier(Stat::damageMultiplier(), s.damage_multiplier.get());
        }
        if s.health_multiplier.get() != 1.0 {
            stats.add_mult_modifier(Stat::healthMultiplier(), s.health_multiplier.get());
        }
        if s.speed_multiplier.get() != 1.0 {
            stats.add_mult_modifier(Stat::speedMultiplier(), s.speed_multiplier.get());
        }
        if s.reload_multiplier.get() != 1.0 {
            stats.add_mult_modifier(Stat::reloadMultiplier(), s.reload_multiplier.get());
        }
        if s.build_speed_multiplier.get() != 1.0 {
            stats.add_mult_modifier(Stat::buildSpeedMultiplier(), s.build_speed_multiplier.get());
        }
        if s.damage.get() > 0.0 {
            stats.add_float_unit(Stat::damage(), s.damage.get() * 60.0, StatUnit::perSecond());
        }
        if s.damage.get() < 0.0 {
            stats.add_float_unit(Stat::healing(), -s.damage.get() * 60.0, StatUnit::perSecond());
        }

        if s.interval_damage_time.get() > 0.0 && s.interval_damage.get() > 0.0 {
            stats.add_float(Stat::damage(), s.interval_damage.get());
            stats.add_float_unit(Stat::frequency(), 60.0 / s.interval_damage_time.get(), StatUnit::perSecond());
        }

        let mut reacts = false;
        let sorted = |list: &RefCell<Vec<&'static StatusEffect>>| {
            let mut l = list.borrow().clone();
            l.sort_by_key(|e| e.id.get());
            l
        };
        let name = |e: &StatusEffect| format!("{}{}", e.emoji(), e.localized_name.borrow());

        for e in sorted(&s.opposites) {
            stats.add_string(Stat::opposites(), &name(e), &[]);
        }

        if s.reactive.get() {
            let other = Vars::content().status_effects().into_iter().find(|f| f.affinities.borrow().iter().any(|a| std::ptr::eq(*a, s)));
            if let Some(other) = other.filter(|o| o.transition_damage.get() > 0.0) {
                stats.add_string(Stat::reactive(), &format!("{} / [accent]{}[lightgray] {}", name(other), other.transition_damage.get() as i32, Stat::damage().localized()), &[]);
                reacts = true;
            }
        }

        // don't list affinities *and* reactions, as that would be redundant
        if !reacts {
            for e in sorted(&s.affinities) {
                stats.add_string(Stat::affinities(), &name(e), &[]);
            }

            if !s.affinities.borrow().is_empty() && s.transition_damage.get() != 0.0 {
                stats.add_string(Stat::affinities(), &format!("/ [accent]{} {}", s.transition_damage.get() as i32, Stat::damage().localized()), &[]);
            }
        }
    }

    fn to_string(this: &dyn ContentT) -> String {
        Self::of(this).localized_name.borrow().clone()
    }

    /// `trans(StatusEffect effect, TransitionHandler handler)`
    pub fn trans(&self, effect: &'static StatusEffect, handler: TransitionHandler) {
        let mut t = self.transitions.borrow_mut();
        match t.iter_mut().find(|(e, _)| std::ptr::eq(*e, effect)) {
            Some(entry) => entry.1 = handler,
            None => t.push((effect, handler)),
        }
    }

    /// `affinity(StatusEffect effect, TransitionHandler handler)`
    pub fn affinity(&'static self, effect: &'static StatusEffect, handler: TransitionHandler) {
        add_unique(&self.affinities, effect);
        add_unique(&effect.affinities, self);
        self.trans(effect, handler);
    }

    /// `opposite(StatusEffect... effect)`
    pub fn opposite(&'static self, effect: &[&'static StatusEffect]) {
        for other in effect {
            self.handle_opposite(other);
            other.handle_opposite(self);
        }
    }

    /// `handleOpposite(StatusEffect other)`
    fn handle_opposite(&self, other: &'static StatusEffect) {
        add_unique(&self.opposites, other);
        self.trans(
            other,
            Rc::new(move |_unit, result, time| {
                result.time -= time * 0.5;
                if result.time <= 0.0 {
                    result.time = time;
                    result.effect = Some(other);
                }
            }),
        );
    }

    /// `update(Unit unit, StatusEntry entry)`
    pub fn update(&self, unit: &dyn Unitc, entry: &mut StatusEntry) {
        if self.damage.get() > 0.0 {
            unit.damage_continuous_pierce(self.damage.get());
        } else if self.damage.get() < 0.0 {
            // heal unit
            unit.heal_amount(-self.damage.get() * Time::get().delta);
        }

        if self.interval_damage_time.get() > 0.0 {
            entry.damage_time += Time::get().delta;
            if entry.damage_time >= self.interval_damage_time.get() {
                entry.damage_time %= self.interval_damage_time.get();
                if self.interval_damage_pierce.get() {
                    unit.damage_pierce(self.interval_damage.get());
                } else {
                    unit.damage(self.interval_damage.get());
                }
            }
        }

        let effect = self.effect.get();
        if !Vars::headless() && !std::ptr::addr_eq(effect as *const dyn EffectT, Fx::none().this() as *const dyn EffectT) && Mathf::chance_delta(self.effect_chance.get() as f64) && !unit.in_fog_to(Vars::player().team()) {
            let mut v = Vec2::default();
            v.rnd(Mathf::range(unit.type_().hit_size.get() / 2.0));
            let data = if self.parentize_effect.get() { unit.rc_entityc().map(crate::entities::effect_class::entity_data) } else { None };
            effect.at_full(unit.x() + v.x, unit.y() + v.y, 0.0, self.color.get(), data);
        }
    }

    /// `onRemoved(Unit unit)`
    pub fn on_removed(&self, _unit: &dyn Unitc) {}

    /// `draw(Unit unit, float time)`
    pub fn draw_time(&self, unit: &dyn Unitc, _time: f32) {
        // Backwards compatibility
        self.draw(unit);
    }

    /// `draw(Unit unit)`
    pub fn draw(&self, _unit: &dyn Unitc) {}

    /// `reactsWith(StatusEffect effect)`
    pub fn reacts_with(&self, effect: &'static StatusEffect) -> bool {
        self.transitions.borrow().iter().any(|(e, _)| std::ptr::eq(*e, effect))
    }

    /// Called when transitioning between two status effects.
    /// `applyTransition(Unit unit, StatusEffect to, StatusEntry entry, float time)`
    pub fn apply_transition(&self, unit: &dyn Unitc, to: &'static StatusEffect, entry: &mut StatusEntry, time: f32) -> bool {
        let trans = self.transitions.borrow().iter().find(|(e, _)| std::ptr::eq(*e, to)).map(|(_, h)| h.clone());
        match trans {
            Some(trans) => {
                trans(unit, entry, time);
                true
            }
            None => false,
        }
    }

    /// `applied(Unit unit, float time, boolean extend)`
    pub fn applied(&self, unit: &dyn Unitc, _time: f32, extend: bool) {
        if !extend || self.apply_extend.get() {
            let data = if self.parentize_apply_effect.get() { unit.rc_entityc().map(crate::entities::effect_class::entity_data) } else { None };
            self.apply_effect.get().at_full(unit.x(), unit.y(), 0.0, self.apply_color.get(), data);
        }
    }
}

/// `TransitionHandler`: `void handle(Unit unit, StatusEntry current, float time)`
pub type TransitionHandler = Rc<dyn Fn(&dyn Unitc, &mut StatusEntry, f32)>;

/// `mindustry.type.StatusEffect` for reflection.
pub static STATUS_EFFECT_CLASS: arc_core::rt::reflect::Class =
    arc_core::rt::reflect::Class::plain("mindustry.type.StatusEffect", Some(&crate::ctype::content::UNLOCKABLE_CONTENT_CLASS));
crate::content_value!(StatusEffect, &STATUS_EFFECT_CLASS);

impl PartialEq for StatusEffect {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

impl Eq for StatusEffect {}

/// `Content` does not override `hashCode`: an identity hash (Java's differs on every run; only lookups use it).
impl arc_core::rt::java::JavaHash for &'static StatusEffect {
    fn java_hash(&self) -> i32 {
        *self as *const StatusEffect as usize as i32
    }
}
