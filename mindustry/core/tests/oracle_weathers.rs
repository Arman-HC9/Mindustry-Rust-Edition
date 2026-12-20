//! Oracle for Weathers.load() (golden: oracle/golden/WeathersOracle.txt; field lists generated from it).
use arc_core::graphics::color::Color;
use arc_core::rt::java::float_to_string;
use mindustry::content::items::Items;
use mindustry::content::liquids::Liquids;
use mindustry::content::status_effects::StatusEffects;
use mindustry::content::weathers::Weathers;
use mindustry::core::content_loader::ContentLoader;
use mindustry::ctype::content::ContentT;
use mindustry::ctype::content_type::ContentType;
use mindustry::type_::weather_class::Weather;
use mindustry::vars::Vars;
use mindustry::world::meta::attribute::Attribute;

const GOLDEN: &str = include_str!("../../../oracle/golden/WeathersOracle.txt");

trait JStr {
    fn js(&self) -> String;
}
impl JStr for f32 {
    fn js(&self) -> String {
        float_to_string(*self)
    }
}
impl JStr for i32 {
    fn js(&self) -> String {
        self.to_string()
    }
}
impl JStr for bool {
    fn js(&self) -> String {
        self.to_string()
    }
}
impl JStr for Color {
    fn js(&self) -> String {
        self.to_string()
    }
}

#[allow(non_snake_case)]
fn dump_ParticleWeather(cc: &dyn ContentT, out: &mut Vec<String>) {
    out.push(format!("Weather.duration {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().duration.get().js()));
    out.push(format!("Weather.opacityMultiplier {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().opacity_multiplier.get().js()));
    out.push(format!("Weather.soundVol {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().sound_vol.get().js()));
    out.push(format!("Weather.soundVolMin {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().sound_vol_min.get().js()));
    out.push(format!("Weather.soundVolOscMag {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().sound_vol_osc_mag.get().js()));
    out.push(format!("Weather.soundVolOscScl {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().sound_vol_osc_scl.get().js()));
    out.push(format!("Weather.hidden {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().hidden.get().js()));
    out.push(format!("Weather.statusDuration {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().status_duration.get().js()));
    out.push(format!("Weather.statusAir {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().status_air.get().js()));
    out.push(format!("Weather.statusGround {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().status_ground.get().js()));
    out.push(format!("ParticleWeather.color {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().color.get().js()));
    out.push(format!("ParticleWeather.yspeed {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().yspeed.get().js()));
    out.push(format!("ParticleWeather.xspeed {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().xspeed.get().js()));
    out.push(format!("ParticleWeather.padding {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().padding.get().js()));
    out.push(format!("ParticleWeather.sizeMin {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().size_min.get().js()));
    out.push(format!("ParticleWeather.sizeMax {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().size_max.get().js()));
    out.push(format!("ParticleWeather.density {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().density.get().js()));
    out.push(format!("ParticleWeather.minAlpha {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().min_alpha.get().js()));
    out.push(format!("ParticleWeather.maxAlpha {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().max_alpha.get().js()));
    out.push(format!("ParticleWeather.force {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().force.get().js()));
    out.push(format!("ParticleWeather.noiseScale {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().noise_scale.get().js()));
    out.push(format!("ParticleWeather.baseSpeed {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().base_speed.get().js()));
    out.push(format!("ParticleWeather.sinSclMin {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().sin_scl_min.get().js()));
    out.push(format!("ParticleWeather.sinSclMax {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().sin_scl_max.get().js()));
    out.push(format!("ParticleWeather.sinMagMin {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().sin_mag_min.get().js()));
    out.push(format!("ParticleWeather.sinMagMax {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().sin_mag_max.get().js()));
    out.push(format!("ParticleWeather.noiseColor {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().noise_color.get().js()));
    out.push(format!("ParticleWeather.drawNoise {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().draw_noise.get().js()));
    out.push(format!("ParticleWeather.drawParticles {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().draw_particles.get().js()));
    out.push(format!("ParticleWeather.useWindVector {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().use_wind_vector.get().js()));
    out.push(format!("ParticleWeather.randomParticleRotation {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().random_particle_rotation.get().js()));
    out.push(format!("ParticleWeather.noiseLayers {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().noise_layers.get().js()));
    out.push(format!("ParticleWeather.noiseLayerSpeedM {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().noise_layer_speed_m.get().js()));
    out.push(format!("ParticleWeather.noiseLayerAlphaM {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().noise_layer_alpha_m.get().js()));
    out.push(format!("ParticleWeather.noiseLayerSclM {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().noise_layer_scl_m.get().js()));
    out.push(format!("ParticleWeather.noiseLayerColorM {}", cc.find_class::<mindustry::type_::weather::particle_weather::ParticleWeather>().unwrap().noise_layer_color_m.get().js()));
}

#[allow(non_snake_case)]
fn dump_RainWeather(cc: &dyn ContentT, out: &mut Vec<String>) {
    out.push(format!("Weather.duration {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().duration.get().js()));
    out.push(format!("Weather.opacityMultiplier {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().opacity_multiplier.get().js()));
    out.push(format!("Weather.soundVol {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().sound_vol.get().js()));
    out.push(format!("Weather.soundVolMin {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().sound_vol_min.get().js()));
    out.push(format!("Weather.soundVolOscMag {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().sound_vol_osc_mag.get().js()));
    out.push(format!("Weather.soundVolOscScl {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().sound_vol_osc_scl.get().js()));
    out.push(format!("Weather.hidden {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().hidden.get().js()));
    out.push(format!("Weather.statusDuration {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().status_duration.get().js()));
    out.push(format!("Weather.statusAir {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().status_air.get().js()));
    out.push(format!("Weather.statusGround {}", cc.find_class::<mindustry::type_::weather_class::Weather>().unwrap().status_ground.get().js()));
    out.push(format!("RainWeather.yspeed {}", cc.find_class::<mindustry::type_::weather::rain_weather::RainWeather>().unwrap().yspeed.get().js()));
    out.push(format!("RainWeather.xspeed {}", cc.find_class::<mindustry::type_::weather::rain_weather::RainWeather>().unwrap().xspeed.get().js()));
    out.push(format!("RainWeather.padding {}", cc.find_class::<mindustry::type_::weather::rain_weather::RainWeather>().unwrap().padding.get().js()));
    out.push(format!("RainWeather.density {}", cc.find_class::<mindustry::type_::weather::rain_weather::RainWeather>().unwrap().density.get().js()));
    out.push(format!("RainWeather.stroke {}", cc.find_class::<mindustry::type_::weather::rain_weather::RainWeather>().unwrap().stroke.get().js()));
    out.push(format!("RainWeather.sizeMin {}", cc.find_class::<mindustry::type_::weather::rain_weather::RainWeather>().unwrap().size_min.get().js()));
    out.push(format!("RainWeather.sizeMax {}", cc.find_class::<mindustry::type_::weather::rain_weather::RainWeather>().unwrap().size_max.get().js()));
    out.push(format!("RainWeather.splashTimeScale {}", cc.find_class::<mindustry::type_::weather::rain_weather::RainWeather>().unwrap().splash_time_scale.get().js()));
    out.push(format!("RainWeather.color {}", cc.find_class::<mindustry::type_::weather::rain_weather::RainWeather>().unwrap().color.get().js()));
}

fn dump(cc: &dyn ContentT, out: &mut Vec<String>) -> &'static str {
    if cc.as_any().downcast_ref::<mindustry::type_::weather::particle_weather::ParticleWeather>().is_some() {
        dump_ParticleWeather(cc, out);
        return "ParticleWeather";
    }
    if cc.as_any().downcast_ref::<mindustry::type_::weather::rain_weather::RainWeather>().is_some() {
        dump_RainWeather(cc, out);
        return "RainWeather";
    }
    panic!("unknown class");
}

#[test]
fn oracle_weathers() {
    Vars::set_content(ContentLoader::new());
    Items::load();
    StatusEffects::load();
    Liquids::load();
    Weathers::load();
    let mut out = Vec::new();
    let all: Vec<&'static dyn ContentT> = Vars::content().get_by(ContentType::weather).clone();
    for c in all {
        let w = Weather::of(c);
        let mut fields = Vec::new();
        let cls = dump(c, &mut fields);
        out.push(format!("# {} {} {} status={}", c.id.get(), w.name, cls, w.status.get().map_or("null".to_string(), |s| s.name.clone())));
        out.extend(fields);
        let mut at = String::from("attrs");
        for a in Attribute::all().iter() {
            at.push(' ');
            at.push_str(&float_to_string(w.attrs.borrow_mut().get(a)));
        }
        out.push(at);
    }
    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
