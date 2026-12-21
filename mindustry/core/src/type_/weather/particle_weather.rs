// port of: Mindustry-160.8/core/src/mindustry/type/weather/ParticleWeather.java

use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use arc_core::util::time::Time;

use crate::gen_::{Groups, WeatherStatec};
use crate::type_::weather_class::{Weather, WeatherT};

/// `ParticleWeather`
pub struct ParticleWeather {
    pub weather: Weather,
    pub particle_region: RefCell<String>,
    pub color: Cell<Color>,
    pub region: RefCell<TextureRegion>,
    pub yspeed: Cell<f32>,
    pub xspeed: Cell<f32>,
    pub padding: Cell<f32>,
    pub size_min: Cell<f32>,
    pub size_max: Cell<f32>,
    pub density: Cell<f32>,
    pub min_alpha: Cell<f32>,
    pub max_alpha: Cell<f32>,
    pub force: Cell<f32>,
    pub noise_scale: Cell<f32>,
    pub base_speed: Cell<f32>,
    pub sin_scl_min: Cell<f32>,
    pub sin_scl_max: Cell<f32>,
    pub sin_mag_min: Cell<f32>,
    pub sin_mag_max: Cell<f32>,
    pub noise_color: Cell<Color>,
    pub draw_noise: Cell<bool>,
    pub draw_particles: Cell<bool>,
    pub use_wind_vector: Cell<bool>,
    pub random_particle_rotation: Cell<bool>,
    pub noise_layers: Cell<i32>,
    pub noise_layer_speed_m: Cell<f32>,
    pub noise_layer_alpha_m: Cell<f32>,
    pub noise_layer_scl_m: Cell<f32>,
    pub noise_layer_color_m: Cell<f32>,
    pub noise_path: RefCell<String>,
    pub noise: RefCell<Option<std::rc::Rc<arc_core::graphics::texture::Texture>>>,
}

impl std::ops::Deref for ParticleWeather {
    type Target = Weather;

    fn deref(&self) -> &Weather {
        &self.weather
    }
}

crate::impl_content!(ParticleWeather, weather, ParticleWeather::VT, unlockable);
crate::impl_weather!(ParticleWeather);

impl ParticleWeather {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.type.weather.ParticleWeather", load: Self::load_impl, ..Weather::VT };

    /// The fields and the constructor body of `ParticleWeather(String name)`.
    pub fn new_part(name: &str) -> ParticleWeather {
        let this = ParticleWeather {
            weather: Weather::new_part(name),
            particle_region: RefCell::new(String::from("circle-shadow")),
            color: Cell::new(Color::white),
            region: RefCell::new(Default::default()),
            yspeed: Cell::new(-2.0),
            xspeed: Cell::new(0.25),
            padding: Cell::new(16.0),
            size_min: Cell::new(2.4),
            size_max: Cell::new(12.0),
            density: Cell::new(1200.0),
            min_alpha: Cell::new(1.0),
            max_alpha: Cell::new(1.0),
            force: Cell::new(0.0),
            noise_scale: Cell::new(2000.0),
            base_speed: Cell::new(6.1),
            sin_scl_min: Cell::new(30.0),
            sin_scl_max: Cell::new(80.0),
            sin_mag_min: Cell::new(1.0),
            sin_mag_max: Cell::new(7.0),
            noise_color: Cell::new(Default::default()),
            draw_noise: Cell::new(false),
            draw_particles: Cell::new(true),
            use_wind_vector: Cell::new(false),
            random_particle_rotation: Cell::new(false),
            noise_layers: Cell::new(1),
            noise_layer_speed_m: Cell::new(1.1),
            noise_layer_alpha_m: Cell::new(0.8),
            noise_layer_scl_m: Cell::new(0.99),
            noise_layer_color_m: Cell::new(1.0),
            noise_path: RefCell::new(String::from("noiseAlpha")),
            noise: RefCell::new(None),
        };
        this.noise_color.set(this.color.get());
        this.weather.update_fn.set(Self::update);
        this.weather.draw_over_fn.set(Self::draw_over);
        this
    }

    /// `update(WeatherState state)`
    pub fn update(this: &dyn WeatherT, state: &dyn WeatherStatec) {
        let me = (this as &dyn crate::ctype::content::ContentT).find_class::<ParticleWeather>().expect("ParticleWeather");
        let speed = me.force.get() * state.intensity() * Time::get().delta;
        if speed > 0.001 {
            let wind = *state.wind_vector();
            let (windx, windy) = (wind.x * speed, wind.y * speed);

            for unit in Groups::unit().iter() {
                unit.impulse(windx, windy);
            }
        }
    }

    /// `load()`
    pub fn load_impl(c: &dyn crate::ctype::content::ContentT) {
        use arc_core::assets::asset_descriptor::AssetType;
        use arc_core::core::Core;
        (Weather::VT.load)(c);
        let me = c.find_class::<ParticleWeather>().expect("ParticleWeather");

        *me.region.borrow_mut() = Core::atlas().find(&me.particle_region.borrow());

        // load noise texture
        if me.draw_noise.get() && Core::has_assets() {
            Core::assets().load(&format!("sprites/{}.png", me.noise_path.borrow()), AssetType::of::<arc_core::graphics::texture::Texture>());
        }
    }

    /// `drawOver(WeatherState state)`
    pub fn draw_over(this: &dyn WeatherT, state: &dyn WeatherStatec) {
        use arc_core::core::Core;
        use arc_core::graphics::texture::{TextureFilter, TextureWrap};
        let me = (this as &dyn crate::ctype::content::ContentT).find_class::<ParticleWeather>().expect("ParticleWeather");

        let (windx, windy);
        if me.use_wind_vector.get() {
            let speed = me.base_speed.get() * state.intensity();
            windx = state.wind_vector().x * speed;
            windy = state.wind_vector().y * speed;
        } else {
            windx = me.xspeed.get();
            windy = me.yspeed.get();
        }

        if me.draw_noise.get() {
            if me.noise.borrow().is_none() {
                let tex = Core::assets().get_typed::<arc_core::graphics::texture::Texture>(&format!("sprites/{}.png", me.noise_path.borrow()));
                tex.set_wrap(TextureWrap::repeat);
                tex.set_filter(TextureFilter::linear);
                *me.noise.borrow_mut() = Some(tex);
            }
            let noise = me.noise.borrow().clone().unwrap();

            let (mut sspeed, mut sscl, mut salpha, mut offset) = (1.0, 1.0, 1.0, 0.0);
            let mut col = me.noise_color.get();
            for _ in 0..me.noise_layers.get() {
                Weather::draw_noise(&noise, &me.noise_color.get(), me.noise_scale.get() * sscl, state.opacity() * salpha * me.opacity_multiplier.get(), sspeed * if me.use_wind_vector.get() { 1.0 } else { me.base_speed.get() }, state.intensity(), windx, windy, offset);
                sspeed *= me.noise_layer_speed_m.get();
                salpha *= me.noise_layer_alpha_m.get();
                sscl *= me.noise_layer_scl_m.get();
                offset += 0.29;
                col.mul_f(me.noise_layer_color_m.get());
            }
        }

        if me.draw_particles.get() {
            Weather::draw_particles(&me.region.borrow(), &me.color.get(), me.size_min.get(), me.size_max.get(), me.density.get(), state.intensity(), state.opacity(), windx, windy, me.min_alpha.get(), me.max_alpha.get(), me.sin_scl_min.get(), me.sin_scl_max.get(), me.sin_mag_min.get(), me.sin_mag_max.get(), me.random_particle_rotation.get());
        }
    }

    /// `ParticleWeather(String name)`
    pub fn new(name: &str) -> &'static ParticleWeather {
        let b = leak(Self::new_part(name));
        Weather::init(b);
        b
    }
}
