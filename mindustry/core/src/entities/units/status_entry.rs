// port of: Mindustry-160.8/core/src/mindustry/entities/units/StatusEntry.java

use crate::type_::status_effect::StatusEffect;

/// `StatusEntry`
#[derive(Clone)]
pub struct StatusEntry {
    pub effect: Option<&'static StatusEffect>,
    pub time: f32,
    /// for interval damage
    pub damage_time: f32,
    // all of these are for the dynamic effect only!
    pub damage_multiplier: f32,
    pub health_multiplier: f32,
    pub speed_multiplier: f32,
    pub reload_multiplier: f32,
    pub build_speed_multiplier: f32,
    pub drag_multiplier: f32,
    pub armor_override: f32,
}

impl Default for StatusEntry {
    fn default() -> Self {
        StatusEntry {
            effect: None,
            time: 0.0,
            damage_time: 0.0,
            damage_multiplier: 1.0,
            health_multiplier: 1.0,
            speed_multiplier: 1.0,
            reload_multiplier: 1.0,
            build_speed_multiplier: 1.0,
            drag_multiplier: 1.0,
            armor_override: -1.0,
        }
    }
}

impl StatusEntry {
    /// `StatusEntry()`
    pub fn new() -> StatusEntry {
        Self::default()
    }

    /// `set(StatusEffect effect, float time)`
    pub fn set(&mut self, effect: &'static StatusEffect, time: f32) -> &mut Self {
        self.effect = Some(effect);
        self.time = time;
        self
    }
}
