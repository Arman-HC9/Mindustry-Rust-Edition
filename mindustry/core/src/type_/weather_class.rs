// port of: Mindustry-160.8/core/src/mindustry/type/Weather.java


//! Port notes: a content family like UnitType: classes embed `Weather` and are reached as `&'static dyn WeatherT`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::gen_::*;
use crate::vars::Vars;

use crate::ctype::content::{leak, ContentT, ContentVt};
use crate::ctype::content_type::ContentType;
use crate::ctype::unlockable_content::{UnlockableContent, UnlockableT};
use crate::world::blocks::attributes::Attributes;

/// A `Weather` of any class.
pub trait WeatherT: UnlockableT {
    /// The `Weather` part.
    fn weather(&self) -> &Weather;
}

impl std::ops::Deref for dyn WeatherT {
    type Target = Weather;

    fn deref(&self) -> &Weather {
        self.weather()
    }
}

/// Implements [`WeatherT`] for a class embedding `Weather`.
#[macro_export]
macro_rules! impl_weather {
    ($ty:ty) => {
        impl $crate::type_::weather_class::WeatherT for $ty {
            fn weather(&self) -> &$crate::type_::weather_class::Weather {
                (self as &dyn $crate::ctype::content::ContentT).find_class::<$crate::type_::weather_class::Weather>().unwrap()
            }
        }
    };
}

/// `Weather`
pub struct Weather {
    pub unlockable: UnlockableContent,
    /// Default duration of this weather event in ticks.
    pub duration: Cell<f32>,
    pub opacity_multiplier: Cell<f32>,
    pub attrs: RefCell<Attributes>,
    pub sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub sound_vol: Cell<f32>,
    pub sound_vol_min: Cell<f32>,
    pub sound_vol_osc_mag: Cell<f32>,
    pub sound_vol_osc_scl: Cell<f32>,
    pub hidden: Cell<bool>,
    /// `type`: creates the state entity of this weather
    pub type_: RefCell<Rc<dyn Fn() -> Rc<dyn WeatherStatec>>>,
    pub status: Cell<Option<&'static crate::type_::status_effect::StatusEffect>>,
    pub status_duration: Cell<f32>,
    pub status_air: Cell<bool>,
    pub status_ground: Cell<bool>,
    /// `update(WeatherState state)`: overridden by subclasses (set by their constructors)
    pub update_fn: Cell<fn(&dyn WeatherT, &dyn WeatherStatec)>,
    /// `drawOver(WeatherState state)`: overridden by subclasses (set by their constructors)
    pub draw_over_fn: Cell<fn(&dyn WeatherT, &dyn WeatherStatec)>,
    /// `drawUnder(WeatherState state)`: overridden by subclasses (set by their constructors)
    pub draw_under_fn: Cell<fn(&dyn WeatherT, &dyn WeatherStatec)>,
    self_weather: Cell<Option<&'static dyn WeatherT>>,
}

impl std::ops::Deref for Weather {
    type Target = UnlockableContent;

    fn deref(&self) -> &UnlockableContent {
        &self.unlockable
    }
}

crate::impl_content!(Weather, unlockable, Weather::VT, unlockable);
crate::impl_weather!(Weather);

impl Weather {
    pub const VT: ContentVt = ContentVt {
        class_name: "mindustry.type.Weather",
        is_hidden: |_| true,
        get_content_type: |_| ContentType::weather,
        ..UnlockableContent::VT
    };

    /// Global random variable used for rendering. (`rand`, a thread_local)
    pub fn with_rand<R>(f: impl FnOnce(&mut arc_core::math::rand::Rand) -> R) -> R {
        thread_local! {
            static RAND: RefCell<arc_core::math::rand::Rand> = RefCell::new(arc_core::math::rand::Rand::new());
        }
        RAND.with(|r| f(&mut r.borrow_mut()))
    }

    const BOUND_MAX: f32 = 10000.0 * 8.0;

    /// The fields and the constructor body of `Weather(String name)`.
    pub fn new_part(name: &str) -> Weather {
        Weather {
            unlockable: UnlockableContent::new_part(name),
            duration: Cell::new(10.0 * arc_core::util::time::toMinutes),
            opacity_multiplier: Cell::new(1.0),
            attrs: RefCell::new(Attributes::new()),
            sound: RefCell::new(crate::gen_::Sounds::none()),
            sound_vol: Cell::new(0.1),
            sound_vol_min: Cell::new(0.0),
            sound_vol_osc_mag: Cell::new(0.0),
            sound_vol_osc_scl: Cell::new(20.0),
            hidden: Cell::new(false),
            type_: RefCell::new(Rc::new(|| crate::gen_::WeatherState::create())),
            status: Cell::new(crate::content::status_effects::StatusEffects::none_opt()),
            status_duration: Cell::new(60.0 * 2.0),
            status_air: Cell::new(true),
            status_ground: Cell::new(true),
            update_fn: Cell::new(|_, _| {}),
            draw_over_fn: Cell::new(|_, _| {}),
            draw_under_fn: Cell::new(|_, _| {}),
            self_weather: Cell::new(None),
        }
    }

    /// The constructor part that needs the outer object.
    pub fn init(this: &'static dyn WeatherT) {
        UnlockableContent::init(this);
        this.weather().self_weather.set(Some(this));
    }

    /// `Weather(String name)`
    pub fn new(name: &str) -> &'static Weather {
        let t = leak(Self::new_part(name));
        Self::init(t);
        t
    }

    /// `Weather(String name, Prov<WeatherState> type)`
    pub fn new_type(name: &str, type_: Rc<dyn Fn() -> Rc<dyn WeatherStatec>>) -> &'static Weather {
        let w = Self::new(name);
        *w.type_.borrow_mut() = type_;
        w
    }

    /// `create()`
    pub fn create(&self) -> Rc<dyn WeatherStatec> {
        self.create_intensity(1.0)
    }

    /// `create(float intensity)`
    pub fn create_intensity(&self, intensity: f32) -> Rc<dyn WeatherStatec> {
        self.create_full(intensity, self.duration.get())
    }

    /// `create(float intensity, float duration)`
    pub fn create_full(&self, intensity: f32, duration: f32) -> Rc<dyn WeatherStatec> {
        let prov = self.type_.borrow().clone();
        let entity = prov();
        entity.set_intensity(Mathf::clamp01(intensity));
        entity.init(self.this());
        entity.set_life(duration);
        entity.add();
        entity
    }

    /// `instance()`
    pub fn instance(&self) -> Option<Rc<dyn WeatherStatec>> {
        let me = self.this();
        crate::gen_::Groups::weather().find(|w| w.weather().is_some_and(|x| std::ptr::addr_eq(x as *const dyn WeatherT, me as *const dyn WeatherT)))
    }

    /// `isActive()`
    pub fn is_active(&self) -> bool {
        self.instance().is_some()
    }

    /// `remove()`
    pub fn remove(&self) {
        if let Some(e) = self.instance() {
            e.remove();
        }
    }

    /// `update(WeatherState state)`
    pub fn update(&self, state: &dyn WeatherStatec) {
        (self.update_fn.get())(self.this(), state);
    }

    /// `drawOver(WeatherState state)`
    pub fn draw_over(&self, state: &dyn WeatherStatec) {
        (self.draw_over_fn.get())(self.this(), state);
    }

    /// `drawUnder(WeatherState state)`
    pub fn draw_under(&self, state: &dyn WeatherStatec) {
        (self.draw_under_fn.get())(self.this(), state);
    }

    /// `drawParticles(TextureRegion region, Color color, float sizeMin, float sizeMax, float density, float intensity, float opacity, float windx, float windy, float minAlpha, float maxAlpha, float sinSclMin, float sinSclMax, float sinMagMin, float sinMagMax, boolean randomParticleRotation)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw_particles(
        region: &arc_core::graphics::g2d::texture_region::TextureRegion,
        color: &arc_core::graphics::color::Color,
        size_min: f32,
        size_max: f32,
        density: f32,
        intensity: f32,
        opacity: f32,
        windx: f32,
        windy: f32,
        min_alpha: f32,
        max_alpha: f32,
        sin_scl_min: f32,
        sin_scl_max: f32,
        sin_mag_min: f32,
        sin_mag_max: f32,
        random_particle_rotation: bool,
    ) {
        use arc_core::core::Core;
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::geom::rect::Rect;
        Self::with_rand(|rand| {
            rand.set_seed(0);
            let camera = Core::camera();
            let min_scale = Vars::renderer().min_scale();
            let mut r1 = Rect::default();
            r1.set_centered_wh(camera.position.x, camera.position.y, Core::graphics().get_width() as f32 / min_scale, Core::graphics().get_height() as f32 / min_scale);
            r1.grow(size_max * 1.5);
            let mut r2 = Rect::default();
            camera.bounds(&mut r2);
            let total = (r1.area() / density * intensity) as i32;
            Draw::color_ca(color, opacity);

            let mut r3 = Rect::default();
            for _ in 0..total {
                let scl = rand.random_range(0.5, 1.0);
                let scl2 = rand.random_range(0.5, 1.0);
                let size = rand.random_range(size_min, size_max);
                let mut x = rand.random_range(0.0, Self::BOUND_MAX) + Time::get().time * windx * scl2;
                let mut y = rand.random_range(0.0, Self::BOUND_MAX) + Time::get().time * windy * scl;
                let alpha = rand.random_range(min_alpha, max_alpha);
                let rotation = if random_particle_rotation { rand.random_range(0.0, 360.0) } else { 0.0 };

                x += Mathf::sin_scl(y, rand.random_range(sin_scl_min, sin_scl_max), rand.random_range(sin_mag_min, sin_mag_max));

                x -= r1.x;
                y -= r1.y;
                x = Mathf::mod_(x, r1.width);
                y = Mathf::mod_(y, r1.height);
                x += r1.x;
                y += r1.y;

                if r3.set_centered(x, y, size).overlaps(&r2) {
                    Draw::alpha(alpha * opacity);
                    Draw::rect_rot_wh(region, x, y, size, size, rotation);
                }
            }

            Draw::reset();
        });
    }

    /// `drawRain(float sizeMin, float sizeMax, float xspeed, float yspeed, float density, float intensity, float stroke, Color color)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw_rain(size_min: f32, size_max: f32, xspeed: f32, yspeed: f32, density: f32, intensity: f32, stroke: f32, color: &arc_core::graphics::color::Color) {
        use arc_core::core::Core;
        use arc_core::graphics::g2d::{draw::Draw, lines::Lines};
        use arc_core::math::angles::Angles;
        use arc_core::math::geom::rect::Rect;
        Self::with_rand(|rand| {
            rand.set_seed(0);
            let padding = size_max * 0.9;

            let camera = Core::camera();
            let min_scale = Vars::renderer().min_scale();
            let mut r1 = Rect::default();
            r1.set_centered_wh(camera.position.x, camera.position.y, Core::graphics().get_width() as f32 / min_scale, Core::graphics().get_height() as f32 / min_scale);
            r1.grow(padding);
            let mut r2 = Rect::default();
            camera.bounds(&mut r2);
            let total = (r1.area() / density * intensity) as i32;
            Lines::stroke(stroke);
            let alpha = Draw::get_color_alpha();
            Draw::color_c(color);

            let mut r3 = Rect::default();
            for _ in 0..total {
                let scl = rand.random_range(0.5, 1.0);
                let scl2 = rand.random_range(0.5, 1.0);
                let size = rand.random_range(size_min, size_max);
                let mut x = rand.random_range(0.0, Self::BOUND_MAX) + Time::get().time * xspeed * scl2;
                let mut y = rand.random_range(0.0, Self::BOUND_MAX) - Time::get().time * yspeed * scl;
                let tint = rand.random(1.0) * alpha;

                x -= r1.x;
                y -= r1.y;
                x = Mathf::mod_(x, r1.width);
                y = Mathf::mod_(y, r1.height);
                x += r1.x;
                y += r1.y;

                if r3.set_centered(x, y, size).overlaps(&r2) {
                    Draw::alpha(tint);
                    Lines::line_angle(x, y, Angles::angle_origin(xspeed * scl2, -yspeed * scl), size / 2.0);
                }
            }
        });
    }

    /// `drawSplashes(TextureRegion[] splashes, float padding, float density, float intensity, float opacity, float timeScale, float stroke, Color color, Liquid splasher)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw_splashes(
        splashes: &[arc_core::graphics::g2d::texture_region::TextureRegion],
        padding: f32,
        density: f32,
        intensity: f32,
        opacity: f32,
        time_scale: f32,
        stroke: f32,
        color: &arc_core::graphics::color::Color,
        splasher: Option<&'static dyn crate::type_::liquid::LiquidT>,
    ) {
        use arc_core::core::Core;
        use arc_core::graphics::g2d::{draw::Draw, lines::Lines};
        use arc_core::math::geom::rect::Rect;
        Self::with_rand(|rand| {
            let camera = Core::camera();
            let min_scale = Vars::renderer().min_scale();
            let mut r1 = Rect::default();
            r1.set_centered_wh(camera.position.x, camera.position.y, Core::graphics().get_width() as f32 / min_scale, Core::graphics().get_height() as f32 / min_scale);
            r1.grow(padding);
            let mut r2 = Rect::default();
            camera.bounds(&mut r2);
            let total = (r1.area() / density * intensity) as i32 / 2;
            Lines::stroke(stroke);
            rand.set_seed(0);

            let t = Time::get().time / time_scale;

            let mut r3 = Rect::default();
            for _ in 0..total {
                let offset = rand.random_range(0.0, 1.0);
                let time = t + offset;

                let pos = time as i32;
                let life = time % 1.0;
                let mut x = rand.random_range(0.0, Self::BOUND_MAX) + (pos as f32) * 953.0;
                let mut y = rand.random_range(0.0, Self::BOUND_MAX) - (pos as f32) * 453.0;

                x -= r1.x;
                y -= r1.y;
                x = Mathf::mod_(x, r1.width);
                y = Mathf::mod_(y, r1.height);
                x += r1.x;
                y += r1.y;

                if r3.set_centered(x, y, life * 4.0).overlaps(&r2) {
                    let tile = Vars::world().tile_world(x, y);

                    // only create splashes on specific liquid.
                    if let Some(tile) = tile {
                        let floor = tile.floor();
                        let drop = floor.liquid_drop.get();
                        let same = match (drop, splasher) {
                            (Some(a), Some(b)) => std::ptr::addr_eq(a as *const dyn crate::type_::liquid::LiquidT, b as *const dyn crate::type_::liquid::LiquidT),
                            (None, None) => true,
                            _ => false,
                        };
                        if same {
                            let mut c = floor.map_color.get();
                            c.mul_f(1.5);
                            c.set_a(opacity);
                            Draw::color_c(&c);
                            Draw::rect_region(&splashes[(life * (splashes.len() as f32 - 1.0)) as usize], x, y);
                        } else if drop.is_none() && !floor.solid.get() {
                            Draw::color_c(color);
                            Draw::alpha(Mathf::slope(life) * opacity);

                            let space = 45.0;
                            for j in Mathf::signs {
                                let mut v1 = arc_core::math::geom::vec2::Vec2::default();
                                v1.trns(90.0 + j as f32 * space, 1.0 + 5.0 * life);
                                Lines::line_angle(x + v1.x, y + v1.y, 90.0 + j as f32 * space, 3.0 * (1.0 - life));
                            }
                        }
                    }
                }
            }
        });
    }

    /// `drawNoiseLayers(...)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw_noise_layers(noise: &Rc<arc_core::graphics::texture::Texture>, color: arc_core::graphics::color::Color, noisescl: f32, opacity: f32, base_speed: f32, intensity: f32, vwindx: f32, vwindy: f32, layers: i32, layer_speed_m: f32, layer_alpha_m: f32, layer_scl_m: f32, layer_color_m: f32) {
        crate::entities::effect::noise_effect::NoiseEffect::draw_noise_layers(noise, color, noisescl, opacity, base_speed, intensity, vwindx, vwindy, layers, layer_speed_m, layer_alpha_m, layer_scl_m, layer_color_m);
    }

    /// `drawNoise(...)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw_noise(noise: &Rc<arc_core::graphics::texture::Texture>, color: &arc_core::graphics::color::Color, noisescl: f32, opacity: f32, base_speed: f32, intensity: f32, vwindx: f32, vwindy: f32, offset: f32) {
        crate::entities::effect::noise_effect::NoiseEffect::draw_noise(noise, color, noisescl, opacity, base_speed, intensity, vwindx, vwindy, offset);
    }

    /// `updateEffect(WeatherState state)`
    pub fn update_effect(&self, state: &dyn WeatherStatec) {
        if let Some(status) = self.status.get() {
            if !std::ptr::eq(status, crate::content::status_effects::StatusEffects::none()) {
                if state.effect_timer() <= 0.0 {
                    state.set_effect_timer(self.status_duration.get() - 5.0);
                    let units: Vec<Rc<dyn Unitc>> = crate::gen_::Groups::unit().iter().collect();
                    for u in units {
                        if u.check_target(self.status_air.get(), self.status_ground.get()) {
                            u.apply_duration(status, self.status_duration.get());
                        }
                    }
                } else {
                    state.set_effect_timer(state.effect_timer() - Time::get().delta);
                }
            }
        }
        if !Vars::headless() && !std::sync::Arc::ptr_eq(&self.sound.borrow(), &crate::gen_::Sounds::none()) {
            let noise = if self.sound_vol_osc_mag.get() > 0.0 { (arc_core::util::noise::noise::Noise::raw_noise((Time::get().time / self.sound_vol_osc_scl.get()) as f64).abs() as f32) * self.sound_vol_osc_mag.get() } else { 0.0 };
            Vars::control().sound.loop_(&self.sound.borrow(), ((self.sound_vol.get() + noise) * state.opacity()).max(self.sound_vol_min.get()));
        }
    }

    /// `createWeather(Weather weather, float intensity, float duration, float windX, float windY)`
    #[remote(called = server, packet = "CreateWeatherCallPacket")]
    pub fn create_weather(weather: Option<&'static dyn WeatherT>, intensity: f32, duration: f32, wind_x: f32, wind_y: f32) {
        let Some(weather) = weather else { return };
        let _ = Vars::net();
        let entity = weather.create_full(intensity, duration);
        entity.wind_vector().set_xy(wind_x, wind_y);
    }

    /// This weather as the outer object (`this`).
    pub fn this(&self) -> &'static dyn WeatherT {
        self.self_weather.get().unwrap_or_else(|| panic!("weather used before its constructor ran"))
    }

    /// `(Weather)content`
    pub fn of(this: &dyn ContentT) -> &Weather {
        this.find_class::<Weather>().unwrap()
    }
}

/// `mindustry.type.Weather` for reflection.
pub static WEATHER_CLASS: arc_core::rt::reflect::Class =
    arc_core::rt::reflect::Class::plain("mindustry.type.Weather", Some(&crate::ctype::content::UNLOCKABLE_CONTENT_CLASS));

impl arc_core::rt::reflect::ClassOf for &'static dyn WeatherT {
    const CLASS: &'static arc_core::rt::reflect::Class = &WEATHER_CLASS;
}

impl arc_core::rt::reflect::HasClass for &'static dyn WeatherT {
    fn class() -> &'static arc_core::rt::reflect::Class {
        &WEATHER_CLASS
    }
}

impl arc_core::rt::reflect::ToValue for &'static dyn WeatherT {
    fn to_value(&self) -> arc_core::rt::reflect::Value {
        arc_core::rt::reflect::Value::obj(crate::ctype::content::ContentRef { class: &WEATHER_CLASS, content: *self as &dyn ContentT })
    }
}

impl arc_core::rt::reflect::FromValue for &'static dyn WeatherT {
    fn from_value(v: &arc_core::rt::reflect::Value) -> Self {
        Weather::of(crate::ctype::content::ContentRef::get(v)).this()
    }
}

/// `Weather.WeatherEntry`
#[derive(Clone, mindustry_attrs::Reflect)]
#[java(class = "mindustry.type.Weather$WeatherEntry")]
pub struct WeatherEntry {
    /// The type of weather used.
    pub weather: Option<&'static dyn WeatherT>,
    /// Minimum and maximum spacing between weather events. Does not include the time of the event itself.
    pub min_frequency: f32,
    pub max_frequency: f32,
    pub min_duration: f32,
    pub max_duration: f32,
    /// Cooldown time before the next weather event takes place This is *state*, not configuration.
    pub cooldown: f32,
    /// Intensity of the weather produced.
    pub intensity: f32,
    /// If true, this weather is always active.
    pub always: bool,
}

impl Default for WeatherEntry {
    fn default() -> Self {
        Self::new_empty()
    }
}

impl WeatherEntry {
    /// Creates a weather entry with some approximate weather values.
    /// `WeatherEntry(Weather weather)`
    pub fn new(weather: &'static dyn WeatherT) -> WeatherEntry {
        let d = weather.duration.get();
        Self::new_full(weather, d * 2.0, d * 6.0, d / 2.0, d * 1.5)
    }

    /// `WeatherEntry(Weather weather, float minFrequency, float maxFrequency, float minDuration, float maxDuration)`
    pub fn new_full(weather: &'static dyn WeatherT, min_frequency: f32, max_frequency: f32, min_duration: f32, max_duration: f32) -> WeatherEntry {
        WeatherEntry {
            weather: Some(weather),
            min_frequency,
            max_frequency,
            min_duration,
            max_duration,
            // specifies cooldown to something random
            cooldown: arc_core::math::mathf::Mathf::random_range(min_frequency, max_frequency),
            intensity: 1.0,
            always: false,
        }
    }

    /// `WeatherEntry()` (mods)
    pub fn new_empty() -> WeatherEntry {
        WeatherEntry {
            weather: crate::content::weathers::Weathers::rain_opt(),
            min_frequency: 0.0,
            max_frequency: 0.0,
            min_duration: 0.0,
            max_duration: 0.0,
            cooldown: 0.0,
            intensity: 1.0,
            always: false,
        }
    }
}


/// `Weather.WeatherStateComp`
#[implements(Drawc, Syncc)]
#[entity_def(WeatherStatec; pooled = true)]
#[component(base = true)]
pub struct WeatherStateComp {
    weather: Option<&'static dyn WeatherT>,
    #[init(1.0)]
    intensity: f32,
    opacity: f32,
    life: f32,
    effect_timer: f32,
    #[init({ use arc_core::math::geom::vector::Vector; let mut v = Vec2::default(); v.set_to_random_direction(); v })]
    wind_vector: Vec2,
}

impl WeatherStateComp {
    pub const fadeTime: f32 = 60.0 * 4.0;

    /// `init(Weather weather)`
    pub fn init<E: WeatherStatec + ?Sized>(this: &E, weather: &'static dyn WeatherT) {
        this.set_weather(Some(weather));
    }

    /// `update()`
    pub fn update<E: WeatherStatec + ?Sized>(this: &E) {
        if this.life() < Self::fadeTime {
            this.set_opacity(this.opacity().min(this.life() / Self::fadeTime));
        } else {
            this.set_opacity(Mathf::lerp_delta(this.opacity(), 1.0, 0.004));
        }

        this.set_life(this.life() - Time::get().delta);

        if let Some(weather) = this.weather() {
            if let Some(state) = this.as_weather_statec() {
                weather.update(state);
                weather.update_effect(state);
            }
        }

        if this.life() < 0.0 {
            this.remove();
        }
    }

    /// `draw()`
    pub fn draw<E: WeatherStatec + ?Sized>(this: &E) {
        use arc_core::graphics::g2d::draw::Draw;
        let renderer = Vars::renderer();
        if renderer.weather_alpha.get() > 0.0001 && renderer.draw_weather.get() && arc_core::core::Core::settings().get_bool("showweather") {
            let Some(weather) = this.weather() else { return };
            let Some(state) = this.rc_weather_statec() else { return };
            let s1 = state.clone();
            Draw::draw(crate::graphics::layer::Layer::weather, Rc::new(move || {
                let renderer = Vars::renderer();
                let weather = s1.weather().expect("weather");
                Draw::alpha(renderer.weather_alpha.get() * s1.opacity() * weather.opacity_multiplier.get());
                weather.draw_over(&*s1);
                Draw::reset();
            }));

            let s2 = state;
            let _ = weather;
            Draw::draw(crate::graphics::layer::Layer::debris, Rc::new(move || {
                let renderer = Vars::renderer();
                let weather = s2.weather().expect("weather");
                Draw::alpha(renderer.weather_alpha.get() * s2.opacity() * weather.opacity_multiplier.get());
                weather.draw_under(&*s2);
                Draw::reset();
            }));
        }
    }
}
