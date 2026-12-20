// port of: Mindustry-160.8/core/src/mindustry/graphics/EnvRenderers.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::assets::asset_descriptor::AssetType;
use arc_core::core::Core;
use arc_core::graphics::blending::Blending;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::texture::{Texture, TextureFilter, TextureWrap};
use arc_core::math::mathf::Mathf;
use arc_core::math::rand::Rand;
use arc_core::util::time::Time;

use crate::graphics::layer::Layer;
use crate::graphics::shaders::Shaders;
use crate::type_::weather_class::Weather;
use crate::vars::Vars;
use crate::world::meta::env::Env;

/// `EnvRenderers`
pub struct EnvRenderers;

impl EnvRenderers {
    /// `init()`
    pub fn init() {
        let water_color = Color::value_of("353982");
        let rand = Rc::new(RefCell::new(Rand::new()));

        let desc = Core::assets().load("sprites/rays.png", AssetType::of::<Texture>());
        desc.borrow_mut().loaded = Rc::new(|t| {
            if let Ok(t) = t.clone().downcast::<Texture>() {
                t.set_filter(TextureFilter::linear);
            }
        });

        let particle_color = Color::value_of("a7c1fa");
        let (wind_speed, wind_angle) = (0.03f32, 45.0f32);
        let windx = Mathf::cos_deg(wind_angle) * wind_speed;
        let windy = Mathf::sin_deg(wind_angle) * wind_speed;

        Vars::renderer().add_env_renderer(
            Env::underwater,
            Rc::new(move || {
                Draw::draw(
                    Layer::light + 1.0,
                    Rc::new(move || {
                        Draw::color_ca(&water_color, 0.4);
                        let camera = Core::camera();
                        Fill::rect(camera.position.x, camera.position.y, camera.width, camera.height);
                        Draw::reset();

                        Blending::additive.apply();
                        Draw::blit(&*Shaders::caustics());
                        Blending::normal.apply();
                    }),
                );

                Draw::z(Layer::light + 2.0);

                let rays = 50;
                let time_scale = 2000.0f32;
                let mut rand = rand.borrow_mut();
                rand.set_seed(0);

                Draw::blend(Blending::additive);

                let t = Time::get().time / time_scale;
                let tex = Core::assets().get_typed::<Texture>("sprites/rays.png");
                let camera = Core::camera();
                let world = Vars::world();

                for _ in 0..rays {
                    let offset = rand.random_range(0.0, 1.0);
                    let time = t + offset;

                    let pos = time as i32;
                    let life = time % 1.0;
                    let mut opacity = rand.random_range(0.2, 0.7) * Mathf::slope(life) * 0.7;
                    let x = (rand.random_range(0.0, world.unit_width() as f32) + (pos % 100) as f32 * 753.0) % world.unit_width() as f32;
                    let y = (rand.random_range(0.0, world.unit_height() as f32) + (pos % 120) as f32 * 453.0) % world.unit_height() as f32;
                    let rot = rand.range(7.0);
                    let size_scale = 1.0 + rand.range(0.3);

                    let (tw, th) = (tex.width() as f32, tex.height() as f32);
                    let top_dst = (camera.position.y + camera.height / 2.0) - (y + th / 2.0 + th * 1.9 * size_scale / 2.0);
                    let inv_dst = top_dst / 1000.0;
                    opacity = opacity.min(-inv_dst);

                    if opacity > 0.01 {
                        Draw::alpha(opacity);
                        Draw::rect_rot_wh(&Draw::wrap(&tex), x, y + th / 2.0, tw * 2.0 * size_scale, th * 2.0 * size_scale, rot);
                        Draw::color();
                    }
                }

                // suspended particles
                Draw::draw(
                    Layer::weather,
                    Rc::new(move || {
                        Weather::draw_particles(
                            &Core::atlas().find("particle"),
                            &particle_color,
                            1.4,
                            4.0, // minmax size
                            10000.0,
                            1.0,
                            1.0, // density
                            windx,
                            windy, // wind vectors
                            0.5,
                            1.0, // minmax alpha
                            30.0,
                            80.0, // sinscl
                            1.0,
                            7.0, // sinmag
                            false,
                        );
                    }),
                );

                Draw::blend_reset();
            }),
        );

        let params = arc_core::assets::loaders::texture_loader::TextureParameter {
            mag_filter: TextureFilter::linear,
            min_filter: TextureFilter::mipMapLinearLinear,
            wrap_u: TextureWrap::repeat,
            wrap_v: TextureWrap::repeat,
            gen_mip_maps: true,
            ..Default::default()
        };
        Core::assets().load_params("sprites/distortAlpha.png", AssetType::of::<Texture>(), Some(Rc::new(params)));

        Vars::renderer().add_env_renderer(
            Env::scorching,
            Rc::new(|| {
                let tex = Core::assets().get_typed::<Texture>("sprites/distortAlpha.png");

                // TODO layer looks better? should not be conditional
                Draw::z(if Vars::state().rules.fog { Layer::fogOfWar + 1.0 } else { Layer::weather - 1.0 });
                Weather::draw_noise_layers(&tex, Color::scarlet, 1000.0, 0.24, 0.4, 1.0, 1.0, 0.0, 4, -1.3, 0.7, 0.8, 0.9);
                Draw::reset();
            }),
        );
    }
}
