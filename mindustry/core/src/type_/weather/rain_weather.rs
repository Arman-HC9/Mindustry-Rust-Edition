// port of: Mindustry-160.8/core/src/mindustry/type/weather/RainWeather.java

use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use crate::type_::weather_class::{Weather, WeatherT};

/// `RainWeather`
pub struct RainWeather {
    pub weather: Weather,
    pub yspeed: Cell<f32>,
    pub xspeed: Cell<f32>,
    pub padding: Cell<f32>,
    pub density: Cell<f32>,
    pub stroke: Cell<f32>,
    pub size_min: Cell<f32>,
    pub size_max: Cell<f32>,
    pub splash_time_scale: Cell<f32>,
    pub liquid: Cell<Option<&'static dyn crate::type_::liquid::LiquidT>>,
    pub splashes: RefCell<Vec<arc_core::graphics::g2d::texture_region::TextureRegion>>,
    pub color: Cell<Color>,
}

impl std::ops::Deref for RainWeather {
    type Target = Weather;

    fn deref(&self) -> &Weather {
        &self.weather
    }
}

crate::impl_content!(RainWeather, weather, RainWeather::VT, unlockable);
crate::impl_weather!(RainWeather);

impl RainWeather {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.type.weather.RainWeather", load: Self::load_impl, ..Weather::VT };

    /// The fields and the constructor body of `RainWeather(String name)`.
    pub fn new_part(name: &str) -> RainWeather {
        let this = RainWeather {
            weather: Weather::new_part(name),
            yspeed: Cell::new(5.0),
            xspeed: Cell::new(1.5),
            padding: Cell::new(16.0),
            density: Cell::new(1200.0),
            stroke: Cell::new(0.75),
            size_min: Cell::new(8.0),
            size_max: Cell::new(40.0),
            splash_time_scale: Cell::new(22.0),
            liquid: Cell::new(crate::content::liquids::Liquids::water_opt()),
            splashes: RefCell::new(vec![Default::default(); 12]),
            color: Cell::new(Color::value_of("7a95eaff")),
        };
        this.weather.draw_over_fn.set(Self::draw_over);
        this.weather.draw_under_fn.set(Self::draw_under);
        this
    }

    /// `load()`
    pub fn load_impl(c: &dyn crate::ctype::content::ContentT) {
        (Weather::VT.load)(c);
        let me = c.find_class::<RainWeather>().expect("RainWeather");
        let atlas = arc_core::core::Core::atlas();
        for (i, s) in me.splashes.borrow_mut().iter_mut().enumerate() {
            *s = atlas.find(&format!("splash-{}", i));
        }
    }

    /// `drawOver(WeatherState state)`
    pub fn draw_over(this: &dyn WeatherT, state: &dyn crate::gen_::WeatherStatec) {
        let me = (this as &dyn crate::ctype::content::ContentT).find_class::<RainWeather>().expect("RainWeather");
        Weather::draw_rain(me.size_min.get(), me.size_max.get(), me.xspeed.get(), me.yspeed.get(), me.density.get(), state.intensity(), me.stroke.get(), &me.color.get());
    }

    /// `drawUnder(WeatherState state)`
    pub fn draw_under(this: &dyn WeatherT, state: &dyn crate::gen_::WeatherStatec) {
        let me = (this as &dyn crate::ctype::content::ContentT).find_class::<RainWeather>().expect("RainWeather");
        Weather::draw_splashes(&me.splashes.borrow(), me.size_max.get(), me.density.get(), state.intensity(), state.opacity(), me.splash_time_scale.get(), me.stroke.get(), &me.color.get(), me.liquid.get());
    }

    /// `RainWeather(String name)`
    pub fn new(name: &str) -> &'static RainWeather {
        let b = leak(Self::new_part(name));
        Weather::init(b);
        b
    }
}
