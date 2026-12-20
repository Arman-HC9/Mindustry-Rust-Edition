// port of: Arc-160.8/extensions/flabel/src/arc/flabel/FConfig.java

//! Configuration class that easily allows the user to fine tune the library's functionality.
//!
//! Port notes: the static fields are per-thread state (UI thread), accessed through [`FConfig::with`].

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::struct_::object_float_map::ObjectFloatMap;
use arc_core::struct_::object_map::ObjectMap;

use super::effects::{
    blink_effect::BlinkEffect, ease_effect::EaseEffect, fade_effect::FadeEffect, gradient_effect::GradientEffect, jump_effect::JumpEffect,
    rainbow_effect::RainbowEffect, shake_effect::ShakeEffect, sick_effect::SickEffect, wave_effect::WaveEffect, wind_effect::WindEffect,
};
use super::f_effect::FEffectRef;

/// `Prov<FEffect>`
pub type EffectProv = Rc<dyn Fn() -> FEffectRef>;

pub struct FConfig {
    /// Whether or not LibGDX's Color Markup Language should be enabled when parsing a `FLabel`. Note that this library
    /// doesn't truly handle colors, but simply convert them to the markup format. If markup is disabled, color tokens will be
    /// ignored.
    pub force_color_markup_by_default: bool,
    /// Default time in seconds that an empty `WAIT` token should wait for. Default value is `0.250`.
    pub default_wait_value: f32,
    /// Time in seconds that takes for each char to appear in the default speed. Default value is `0.035`.
    pub default_speed_per_char: f32,
    /// Defines how many chars can appear per frame. Use a value less than `1` to disable this limit. Default value is `-1`.
    pub char_limit_per_frame: i32,
    /// Default color for the `CLEARCOLOR` token. Can be overriden by `FLabel#getClearColor()`.
    pub default_clear_color: Color,
    /// Returns a map of characters and their respective interval multipliers, of which the interval to the next char should
    /// be multiplied for.
    pub interval_multipliers_by_char: ObjectFloatMap<u16>,
    /// Map of global variables that affect all `FLabel` instances at once.
    pub global_vars: ObjectMap<String, String>,
    /// Map of start tokens and their effect classes. Internal use only.
    pub(crate) effects: ObjectMap<String, EffectProv>,
    /// Whether or not effect tokens are dirty and need to be recalculated.
    pub(crate) dirty_effect_maps: bool,
}

fn prov<T: super::f_effect::FEffect + Default + 'static>() -> EffectProv {
    Rc::new(|| Rc::new(RefCell::new(T::default())) as FEffectRef)
}

impl FConfig {
    fn create() -> FConfig {
        let mut config = FConfig {
            force_color_markup_by_default: true,
            default_wait_value: 0.250,
            default_speed_per_char: 0.035,
            char_limit_per_frame: -1,
            default_clear_color: Color::white,
            interval_multipliers_by_char: ObjectFloatMap::new(),
            global_vars: ObjectMap::new(),
            effects: ObjectMap::new(),
            dirty_effect_maps: true,
        };

        // Generate default char intervals
        let m = &mut config.interval_multipliers_by_char;
        m.put(' ' as u16, 0.0);
        m.put(':' as u16, 1.5);
        m.put(',' as u16, 2.5);
        m.put('.' as u16, 2.5);
        m.put('!' as u16, 5.0);
        m.put('?' as u16, 5.0);
        m.put('\n' as u16, 20.0);

        // Register default tokens
        config.register_effect("ease", prov::<EaseEffect>());
        config.register_effect("jump", prov::<JumpEffect>());
        config.register_effect("shake", prov::<ShakeEffect>());
        config.register_effect("sick", prov::<SickEffect>());
        config.register_effect("wave", prov::<WaveEffect>());
        config.register_effect("wind", prov::<WindEffect>());
        config.register_effect("rainbow", prov::<RainbowEffect>());
        config.register_effect("gradient", prov::<GradientEffect>());
        config.register_effect("fade", prov::<FadeEffect>());
        config.register_effect("blink", prov::<BlinkEffect>());
        config
    }

    /// Runs `f` with the configuration (do not call back into `with` from `f`).
    pub fn with<R>(f: impl FnOnce(&mut FConfig) -> R) -> R {
        thread_local! {
            static CONFIG: RefCell<FConfig> = RefCell::new(FConfig::create());
        }
        CONFIG.with(|c| f(&mut c.borrow_mut()))
    }

    /// Registers a new effect to FLabel.
    ///
    /// @param tokenName Name of the token that starts the effect, such as WAVE.
    pub fn register_effect(&mut self, token_name: &str, effect: EffectProv) {
        self.effects.put(token_name.to_string(), effect);
        self.dirty_effect_maps = true;
    }

    /// Unregisters an effect from FLabel.
    ///
    /// @param tokenName Name of the token that starts the effect, such as WAVE.
    pub fn unregister_effect(&mut self, token_name: &str) {
        self.effects.remove(&token_name.to_string());
        self.dirty_effect_maps = true;
    }
}
