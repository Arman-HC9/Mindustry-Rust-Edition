// port of: Mindustry-160.8/core/src/mindustry/type/weather/SolarFlare.java

use crate::ctype::content::{leak, ContentVt};
use crate::type_::weather_class::Weather;

/// `SolarFlare`
pub struct SolarFlare {
    pub weather: Weather,

}

impl std::ops::Deref for SolarFlare {
    type Target = Weather;

    fn deref(&self) -> &Weather {
        &self.weather
    }
}

crate::impl_content!(SolarFlare, weather, SolarFlare::VT, unlockable);
crate::impl_weather!(SolarFlare);

impl SolarFlare {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.type.weather.SolarFlare", ..Weather::VT };

    /// The fields and the constructor body of `SolarFlare(String name)`.
    pub fn new_part(name: &str) -> SolarFlare {
        SolarFlare {
            weather: Weather::new_part(name),
        }
    }

    /// `SolarFlare(String name)`
    pub fn new(name: &str) -> &'static SolarFlare {
        let b = leak(Self::new_part(name));
        Weather::init(b);
        b
    }
}
