// port of: Mindustry-160.8/core/src/mindustry/type/weather/MagneticStorm.java

use crate::ctype::content::{leak, ContentVt};
use crate::type_::weather_class::Weather;

/// `MagneticStorm`
pub struct MagneticStorm {
    pub weather: Weather,

}

impl std::ops::Deref for MagneticStorm {
    type Target = Weather;

    fn deref(&self) -> &Weather {
        &self.weather
    }
}

crate::impl_content!(MagneticStorm, weather, MagneticStorm::VT, unlockable);
crate::impl_weather!(MagneticStorm);

impl MagneticStorm {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.type.weather.MagneticStorm", ..Weather::VT };

    /// The fields and the constructor body of `MagneticStorm(String name)`.
    pub fn new_part(name: &str) -> MagneticStorm {
        MagneticStorm {
            weather: Weather::new_part(name),
        }
    }

    /// `MagneticStorm(String name)`
    pub fn new(name: &str) -> &'static MagneticStorm {
        let b = leak(Self::new_part(name));
        Weather::init(b);
        b
    }
}
