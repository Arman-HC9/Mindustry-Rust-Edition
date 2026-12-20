// port of: Mindustry-160.8/core/src/mindustry/entities/effect/NoiseEffect.java

#[allow(unused_imports)]
use arc_core::core::Core;
#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::util::time::Time;
#[allow(unused_imports)]
use crate::entities::effect_class::{EffectContainer, EffectT};
#[allow(unused_imports)]
use arc_core::math::scaled::Scaled;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;

use crate::entities::effect_class::{leak, Effect, EffectVt};

/// `NoiseEffect`
pub struct NoiseEffect {
    pub effect: Effect,
    pub noise_path: RefCell<String>,
    pub color: Cell<Option<Color>>,
    pub noise_scl: Cell<f32>,
    pub opacity: Cell<f32>,
    pub base_speed: Cell<f32>,
    pub intensity: Cell<f32>,
    pub wind_x: Cell<f32>,
    pub wind_y: Cell<f32>,
    pub layers: Cell<i32>,
    pub layer_speed_mul: Cell<f32>,
    pub layer_alpha_mul: Cell<f32>,
    pub layer_scl_mul: Cell<f32>,
    pub layer_color_mul: Cell<f32>,
    pub tex: RefCell<Option<std::rc::Rc<arc_core::graphics::texture::Texture>>>,
}

impl std::ops::Deref for NoiseEffect {
    type Target = Effect;

    fn deref(&self) -> &Effect {
        &self.effect
    }
}

crate::impl_effect!(NoiseEffect, effect, NoiseEffect::VT);

impl NoiseEffect {
    pub const VT: EffectVt = EffectVt { class_name: "mindustry.entities.effect.NoiseEffect", render: Self::render_impl, ..Effect::VT };

    /// `render(EffectContainer e)`
    pub fn render_impl(this: &dyn EffectT, e: &mut EffectContainer) {
        use arc_core::assets::asset_descriptor::AssetType;
        use arc_core::graphics::texture::Texture;
        let me = this.find_class::<NoiseEffect>().expect("NoiseEffect");
        if me.tex.borrow().is_none() {
            *me.tex.borrow_mut() = Core::assets().get_or_null(&me.noise_path.borrow(), AssetType::of::<Texture>()).and_then(|a| a.downcast::<Texture>().ok());
        }
        let Some(tex) = me.tex.borrow().clone() else { return };

        let mut col = me.color.get().unwrap_or(e.color);
        col.mul_rgba(1.0, 1.0, 1.0, e.fout());
        Self::draw_noise_layers(&tex, col, me.noise_scl.get(), me.opacity.get(), me.base_speed.get(), me.intensity.get(), me.wind_x.get(), me.wind_y.get(), me.layers.get(), me.layer_speed_mul.get(), me.layer_alpha_mul.get(), me.layer_scl_mul.get(), me.layer_color_mul.get());
        Draw::reset();
    }

    /// `drawNoiseLayers(Texture noise, Color color, float noisescl, float opacity, float baseSpeed, float intensity, float vwindx, float vwindy, int layers, float layerSpeedM, float layerAlphaM, float layerSclM, float layerColorM)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw_noise_layers(noise: &std::rc::Rc<arc_core::graphics::texture::Texture>, color: Color, noisescl: f32, opacity: f32, base_speed: f32, intensity: f32, vwindx: f32, vwindy: f32, layers: i32, layer_speed_m: f32, layer_alpha_m: f32, layer_scl_m: f32, layer_color_m: f32) {
        let (mut sspeed, mut sscl, mut salpha, mut offset) = (1.0, 1.0, 1.0, 0.0);
        let mut col = color;
        for _ in 0..layers {
            Self::draw_noise(noise, &col, noisescl * sscl, salpha * opacity, sspeed * base_speed, intensity, vwindx, vwindy, offset);
            sspeed *= layer_speed_m;
            salpha *= layer_alpha_m;
            sscl *= layer_scl_m;
            offset += 0.29;
            col.mul_f(layer_color_m);
        }
    }

    /// `drawNoise(Texture noise, Color color, float noisescl, float opacity, float baseSpeed, float intensity, float vwindx, float vwindy, float offset)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw_noise(noise: &std::rc::Rc<arc_core::graphics::texture::Texture>, color: &Color, noisescl: f32, opacity: f32, base_speed: f32, intensity: f32, vwindx: f32, vwindy: f32, offset: f32) {
        use arc_core::graphics::g2d::texture_region::TextureRegion;
        use arc_core::math::geom::rect::Rect;
        Draw::alpha(opacity);
        Draw::tint(color);

        let speed = base_speed * intensity;
        let (windx, windy) = (vwindx * speed, vwindy * speed);

        let scale = 1.0 / noisescl;
        let scroll = Time::get().time * scale + offset;
        let mut tr1 = TextureRegion { texture: Some(noise.clone()), ..Default::default() };
        let mut r1 = Rect::default();
        let camera = Core::camera();
        camera.bounds(&mut r1);
        tr1.set_uv(r1.x * scale, r1.y * scale, (r1.x + r1.width) * scale, (r1.y + r1.height) * scale);
        tr1.scroll(-windx * scroll, -windy * scroll);
        Draw::rect_rot_wh(&tr1, camera.position.x, camera.position.y, camera.width, -camera.height, 0.0);
    }


    /// The fields and the constructor body of `NoiseEffect()`.
    pub fn new_part() -> NoiseEffect {
        let this = NoiseEffect {
            effect: Effect::new_part(),
            noise_path: RefCell::new(String::from("sprites/distortAlpha.png")),
            color: Cell::new(None),
            noise_scl: Cell::new(1000.0),
            opacity: Cell::new(0.3),
            base_speed: Cell::new(0.4),
            intensity: Cell::new(1.0),
            wind_x: Cell::new(1.0),
            wind_y: Cell::new(0.0),
            layers: Cell::new(4),
            layer_speed_mul: Cell::new(-1.3),
            layer_alpha_mul: Cell::new(0.7),
            layer_scl_mul: Cell::new(0.8),
            layer_color_mul: Cell::new(0.9),
            tex: RefCell::new(None),
        };
        this.clip.set(f32::MAX);
        this
    }

    /// `NoiseEffect()`
    pub fn new() -> &'static NoiseEffect {
        let b = leak(Self::new_part());
        Effect::init_part(b);
        b
    }
}
