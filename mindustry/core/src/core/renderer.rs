// port of: Mindustry-160.8/core/src/mindustry/core/Renderer.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::assets::asset_descriptor::AssetType;
use arc_core::assets::loaders::texture_loader::TextureParameter;
use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::bloom::Bloom;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::gl::frame_buffer::FrameBuffer;
use arc_core::graphics::gl_class::Gl;
use arc_core::graphics::texture::{Texture, TextureFilter, TextureWrap};
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::rt::global::Global;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::util::log::Log;
use arc_core::util::time::Time;

use crate::core::perf_counter::PerfCounter;
use crate::game::event_type::{ClientLoadEvent, DisposeEvent, ResetEvent, Trigger, WorldLoadEvent};
use crate::graphics::block_renderer::BlockRenderer;
use crate::graphics::cache_layer::CacheLayer;
use crate::graphics::fog_renderer::FogRenderer;
use crate::graphics::layer::Layer;
use crate::graphics::light_renderer::LightRenderer;
use crate::graphics::lod::Lod;
use crate::graphics::pixelator::Pixelator;
use crate::graphics::shaders::Shaders;
use crate::type_::liquid::Liquid;
use crate::vars::Vars;
use crate::world::blocks::launch_animator::LaunchAnimator;

/// The static fields of `Renderer`: these are global variables, for headless access. Cached.
pub struct RendererStatics {
    pub laser_opacity: f32,
    pub unit_laser_opacity: f32,
    pub bridge_opacity: f32,
}

static STATICS: Global<RendererStatics> = Global::lazy(|| RendererStatics { laser_opacity: 0.5, unit_laser_opacity: 1.0, bridge_opacity: 0.75 });

const MAX_GL_ERRORS: i32 = 5;

/// `Renderer.EnvRenderer`
pub struct EnvRenderer {
    /// Environment bitmask; must match env exactly when and-ed.
    pub env: i32,
    /// Rendering callback.
    pub renderer: Rc<dyn Fn()>,
}

/// `Renderer`
pub struct Renderer {
    pub blocks: BlockRenderer,
    pub fog: FogRenderer,
    pub minimap: crate::graphics::minimap_renderer::MinimapRenderer,
    pub overlays: crate::graphics::overlay_renderer::OverlayRenderer,
    pub lights: LightRenderer,
    pub pixelator: Pixelator,

    pub bloom: RefCell<Option<Bloom>>,
    /// `planets`
    pub planets: RefCell<Option<Rc<crate::graphics::g3d::planet_renderer::PlanetRenderer>>>,
    pub background_buffer: RefCell<Option<FrameBuffer>>,
    pub effect_buffer: RefCell<FrameBuffer>,
    pub animate_shields: Cell<bool>,
    pub animate_water: Cell<bool>,
    pub draw_weather: Cell<bool>,
    pub draw_status: Cell<bool>,
    pub enable_effects: Cell<bool>,
    pub draw_displays: Cell<bool>,
    pub draw_light: Cell<bool>,
    pub pixelate: Cell<bool>,
    pub show_pings: Cell<bool>,
    pub show_other_build_plans: Cell<bool>,
    pub weather_alpha: Cell<f32>,
    /// minZoom = zooming out, maxZoom = zooming in, used by cutscenes
    pub min_zoom: Cell<f32>,
    pub max_zoom: Cell<f32>,

    /// minZoom = zooming out, maxZoom = zooming in, used by actual gameplay zoom and regulated by settings
    pub min_zoom_in_game: Cell<f32>,
    pub max_zoom_in_game: Cell<f32>,
    pub env_renderers: RefCell<Vec<EnvRenderer>>,
    pub custom_backgrounds: RefCell<ObjectMap<String, Rc<dyn Fn()>>>,
    pub bubbles: RefCell<Vec<TextureRegion>>,
    pub splashes: RefCell<Vec<TextureRegion>>,
    pub fluid_frames: RefCell<Vec<Vec<TextureRegion>>>,

    // currently landing core, null if there are no cores or it has finished landing.
    launch_animator: RefCell<Option<Rc<dyn LaunchAnimator>>>,
    clear_color: Color,
    // target camera scale that is lerp-ed to
    pub targetscale: Cell<f32>,
    // current actual camera scale
    pub camerascale: Cell<f32>,
    // starts at coreLandDuration, ends at 0. if positive, core is landing.
    pub land_time: Cell<f32>,
    // intensity for screen shake
    pub shake_intensity: Cell<f32>,
    // reduction rate of screen shake
    pub shake_reduction: Cell<f32>,
    // current duration of screen shake
    pub shake_time: Cell<f32>,
    // for landTime > 0: if true, core is currently *launching*, otherwise landing.
    launching: Cell<bool>,
    cam_shake_offset: Cell<Vec2>,
    gl_errors: Cell<i32>,
}

impl Renderer {
    /// `Renderer.laserOpacity`
    pub fn laser_opacity() -> f32 {
        STATICS.get().laser_opacity
    }

    /// `Renderer.unitLaserOpacity`
    pub fn unit_laser_opacity() -> f32 {
        STATICS.get().unit_laser_opacity
    }

    /// `Renderer.bridgeOpacity`
    pub fn bridge_opacity() -> f32 {
        STATICS.get().bridge_opacity
    }

    /// `Renderer()`
    pub fn new() -> Renderer {
        Core::set_camera(arc_core::graphics::camera::Camera::new());
        Shaders::init();

        Events::on(|_: &ResetEvent| {
            if let Some(r) = Vars::renderer_opt() {
                r.shake_time.set(0.0);
                r.shake_intensity.set(0.0);
                r.shake_reduction.set(0.0);
                r.cam_shake_offset.set(Vec2::default());
            }
        });

        let targetscale = Scl::scl(4.0);
        Renderer {
            blocks: BlockRenderer::new(),
            fog: FogRenderer::new(),
            minimap: crate::graphics::minimap_renderer::MinimapRenderer::new(),
            overlays: crate::graphics::overlay_renderer::OverlayRenderer::new(),
            lights: LightRenderer::new(),
            pixelator: Pixelator::new(),
            bloom: RefCell::new(None),
            planets: RefCell::new(None),
            background_buffer: RefCell::new(None),
            effect_buffer: RefCell::new(FrameBuffer::new()),
            animate_shields: Cell::new(false),
            animate_water: Cell::new(false),
            draw_weather: Cell::new(true),
            draw_status: Cell::new(false),
            enable_effects: Cell::new(false),
            draw_displays: Cell::new(true),
            draw_light: Cell::new(true),
            pixelate: Cell::new(false),
            show_pings: Cell::new(true),
            show_other_build_plans: Cell::new(true),
            weather_alpha: Cell::new(0.0),
            min_zoom: Cell::new(1.5),
            max_zoom: Cell::new(6.0),
            min_zoom_in_game: Cell::new(0.5),
            max_zoom_in_game: Cell::new(6.0),
            env_renderers: RefCell::new(Vec::new()),
            custom_backgrounds: RefCell::new(ObjectMap::new()),
            bubbles: RefCell::new(Vec::new()),
            splashes: RefCell::new(Vec::new()),
            fluid_frames: RefCell::new(Vec::new()),
            launch_animator: RefCell::new(None),
            clear_color: Color::rgbaf(0.0, 0.0, 0.0, 1.0),
            targetscale: Cell::new(targetscale),
            camerascale: Cell::new(targetscale),
            land_time: Cell::new(0.0),
            shake_intensity: Cell::new(0.0),
            shake_reduction: Cell::new(0.0),
            shake_time: Cell::new(0.0),
            launching: Cell::new(false),
            cam_shake_offset: Cell::new(Vec2::default()),
            gl_errors: Cell::new(0),
        }
    }

    /// `shake(float intensity, float duration)`
    pub fn shake(&self, intensity: f32, duration: f32) {
        self.shake_intensity.set(self.shake_intensity.get().max(Mathf::clamp(intensity, 0.0, 100.0)));
        self.shake_time.set(self.shake_time.get().max(duration));
        self.shake_reduction.set(self.shake_intensity.get() / self.shake_time.get());
    }

    /// `addEnvRenderer(int mask, Runnable render)`
    pub fn add_env_renderer(&self, mask: i32, render: Rc<dyn Fn()>) {
        self.env_renderers.borrow_mut().push(EnvRenderer { env: mask, renderer: render });
    }

    /// `addCustomBackground(String name, Runnable render)`
    pub fn add_custom_background(&self, name: &str, render: Rc<dyn Fn()>) {
        self.custom_backgrounds.borrow_mut().put(name.to_string(), render);
    }

    /// `planets`
    pub fn planets(&self) -> Rc<crate::graphics::g3d::planet_renderer::PlanetRenderer> {
        self.planets.borrow().clone().expect("NullPointerException: renderer.planets is null")
    }

    /// `init()`
    pub fn init(&self) {
        *self.planets.borrow_mut() = Some(Rc::new(crate::graphics::g3d::planet_renderer::PlanetRenderer::new()));

        if Core::settings().get_bool_or("bloom", true) {
            self.setup_bloom();
        }

        crate::graphics::env_renderers::EnvRenderers::init();
        let atlas = Core::atlas();
        *self.bubbles.borrow_mut() = (0..16).map(|i| atlas.find(&format!("bubble-{i}"))).collect();
        *self.splashes.borrow_mut() = (0..12).map(|i| atlas.find(&format!("splash-{i}"))).collect();

        self.load_fluid_frames();

        Events::on(|_: &ClientLoadEvent| {
            Vars::renderer().load_fluid_frames();
        });

        let desc = Core::assets().load("sprites/clouds.png", AssetType::of::<Texture>());
        desc.borrow_mut().loaded = Rc::new(|t| {
            if let Ok(t) = t.clone().downcast::<Texture>() {
                t.set_wrap(TextureWrap::repeat);
                t.set_filter(TextureFilter::linear);
            }
        });

        Events::on(|_: &WorldLoadEvent| {
            // reset background buffer on every world load, so it can be re-cached first render
            let r = Vars::renderer();
            if let Some(mut b) = r.background_buffer.borrow_mut().take() {
                b.dispose();
            }
        });
    }

    /// `loadFluidFrames()`
    pub fn load_fluid_frames(&self) {
        let fluid_types = ["liquid", "gas"];
        let atlas = Core::atlas();

        *self.fluid_frames.borrow_mut() = fluid_types
            .iter()
            .map(|t| (0..Liquid::animationFrames).map(|j| atlas.find(&format!("fluid-{t}-{j}"))).collect())
            .collect();
    }

    /// `getFluidFrames()`
    pub fn get_fluid_frames(&self) -> Vec<Vec<TextureRegion>> {
        let stale = {
            let f = self.fluid_frames.borrow();
            f.is_empty() || f[0][0].texture.as_ref().is_none_or(|t| t.is_disposed())
        };
        if stale {
            self.load_fluid_frames();
        }
        self.fluid_frames.borrow().clone()
    }

    /// `update()`
    pub fn update(&self) {
        PerfCounter::render.begin();
        // `Color.white.set(1f, 1f, 1f, 1f)`: the shared constant is immutable here and never modified.

        let mut base_target = self.targetscale.get();

        if Self::logic_cutscene() {
            base_target = Mathf::lerp(self.min_zoom.get(), self.max_zoom.get(), Vars::control().input().logic_cutscene_zoom.get());
        }

        let dest = Mathf::clamp(base_target, self.min_scale(), self.max_scale());
        self.camerascale.set(Mathf::lerp_delta(self.camerascale.get(), dest, 0.1));
        if Mathf::equal_tol(self.camerascale.get(), dest, 0.001) {
            self.camerascale.set(dest);
        }

        let settings = Core::settings();
        let st = STATICS.get();
        st.unit_laser_opacity = settings.get_int("unitlaseropacity") as f32 / 100.0;
        st.laser_opacity = settings.get_int("lasersopacity") as f32 / 100.0;
        st.bridge_opacity = settings.get_int("bridgeopacity") as f32 / 100.0;
        self.animate_water.set(settings.get_bool("animatedwater")); // TODO: rename to animatedSurfaces or something
        self.animate_shields.set(self.animate_water.get()); // vestigial: TODO, remove
        self.draw_status.set(settings.get_bool("blockstatus"));
        self.enable_effects.set(settings.get_bool("effects"));
        self.draw_displays.set(!settings.get_bool("hidedisplays"));
        self.max_zoom_in_game.set(settings.get_float_or("maxzoomingamemultiplier", 1.0) * self.max_zoom.get());
        self.min_zoom_in_game.set(self.min_zoom.get() / settings.get_float_or("minzoomingamemultiplier", 1.0));
        self.draw_light.set(settings.get_bool_or("drawlight", true));
        self.show_pings.set(settings.get_bool_or("showpings", true));
        self.show_other_build_plans.set(settings.get_bool_or("showotherbuildplans", true));
        self.pixelate.set(settings.get_bool("pixelate"));

        // don't bother drawing landing animation if core is null
        if self.launch_animator.borrow().is_none() {
            self.land_time.set(0.0);
        }
        let state = Vars::state();
        if self.land_time.get() > 0.0 {
            let la = self.launch_animator.borrow().clone().unwrap();
            if !state.is_paused() {
                la.update_launch();
            }

            self.weather_alpha.set(0.0);
            self.camerascale.set(la.zoom_launch());

            if !state.is_paused() {
                self.land_time.set(self.land_time.get() - Time::get().delta);
            }
        } else {
            self.weather_alpha.set(Mathf::lerp_delta(self.weather_alpha.get(), 1.0, 0.08));
        }

        if self.land_time.get() <= 0.0 {
            if let Some(la) = self.launch_animator.borrow_mut().take() {
                la.end_launch();
            }
        }

        let camera = Core::camera();
        camera.width = Core::graphics().get_width() as f32 / self.camerascale.get();
        camera.height = Core::graphics().get_height() as f32 / self.camerascale.get();

        Lod::update();

        if state.is_menu() {
            self.land_time.set(0.0);
            Core::graphics().clear_color(&Color::black);
        } else {
            self.minimap.update();

            if self.shake_time.get() > 0.0 {
                let intensity = self.shake_intensity.get() * (settings.get_int_or("screenshake", 4) as f32 / 4.0) * 0.75;
                let mut off = Vec2::default();
                off.set_to_random_direction();
                off.scl(Mathf::random_f(intensity));
                self.cam_shake_offset.set(off);
                camera.position.add(&off);
                self.shake_intensity.set(self.shake_intensity.get() - self.shake_reduction.get() * Time::get().delta);
                self.shake_time.set(self.shake_time.get() - Time::get().delta);
                self.shake_intensity.set(Mathf::clamp(self.shake_intensity.get(), 0.0, 100.0));
            } else {
                self.cam_shake_offset.set(Vec2::default());
                self.shake_intensity.set(0.0);
            }

            if self.pixelate.get() {
                self.pixelator.draw_pixelate();
            } else {
                self.draw();
            }

            camera.position.sub(&self.cam_shake_offset.get());
        }

        // glGetError can be expensive, so only check it periodically
        if self.gl_errors.get() < MAX_GL_ERRORS && Core::graphics().get_frame_id() % 10 == 0 {
            let error = Gl::get_error();
            if error != Gl::noError {
                let message = match error {
                    Gl::invalidValue => "invalid value".to_string(),
                    Gl::invalidOperation => "invalid operation".to_string(),
                    Gl::invalidFramebufferOperation => "invalid framebuffer operation".to_string(),
                    Gl::invalidEnum => "invalid enum".to_string(),
                    Gl::outOfMemory => "out of memory".to_string(),
                    _ => format!("unknown error ({error})"),
                };

                Log::err("[GL] Error: @", &[&message]);
                self.gl_errors.set(self.gl_errors.get() + 1);
            }
        }

        PerfCounter::render.end();
    }

    /// `updateAllDarkness()`
    pub fn update_all_darkness(&self) {
        self.blocks.update_darkness();
        self.minimap.update_all();
    }

    /// @return whether a launch/land cutscene is playing.
    /// `isCutscene()`
    pub fn is_cutscene(&self) -> bool {
        self.land_time.get() > 0.0
    }

    /// `landScale()`
    pub fn land_scale(&self) -> f32 {
        if self.land_time.get() > 0.0 { self.camerascale.get() } else { 1.0 }
    }

    /// `dispose()`
    pub fn dispose(&self) {
        Events::fire(&DisposeEvent);
    }

    /// `resume()`
    pub fn resume(&self) {
        if Core::settings().get_bool("bloom") {
            if let Some(b) = self.bloom.borrow_mut().as_mut() {
                b.resume();
            }
        }
    }

    fn setup_bloom(&self) {
        if let Some(mut b) = self.bloom.borrow_mut().take() {
            b.dispose();
        }
        match std::panic::catch_unwind(|| Bloom::new_blending(true)) {
            Ok(b) => *self.bloom.borrow_mut() = Some(b),
            Err(_) => {
                Core::settings().put("bloom", false);
                Vars::ui().show_error_message("@error.bloom");
            }
        }
    }

    /// `toggleBloom(boolean enabled)`
    pub fn toggle_bloom(&self, enabled: bool) {
        if enabled {
            if self.bloom.borrow().is_none() {
                self.setup_bloom();
            }
        } else if let Some(mut b) = self.bloom.borrow_mut().take() {
            b.dispose();
        }
    }

    /// `takeMapScreenshot()`
    pub fn take_map_screenshot(&self) {
        let ts = Vars::tilesize;
        let (w, h) = (Vars::world().width() * ts, Vars::world().height() * ts);
        let memory = w * h * 4 / 1024 / 1024;

        if Vars::check_screenshot_memory() && memory >= (if Vars::mobile() { 65 } else { 120 }) {
            Vars::ui().show_info("@screenshot.invalid");
            return;
        }

        let result = arc_core::rt::throwable::try_catch(|| {
            Lod::set_disable(true);
            let mut buffer = FrameBuffer::new_size(w, h);

            self.draw_weather.set(false);
            let camera = Core::camera();
            let (vp_w, vp_h, px, py) = (camera.width, camera.height, camera.position.x, camera.position.y);
            Vars::set_disable_ui(true);
            camera.width = w as f32;
            camera.height = h as f32;
            camera.position.x = w as f32 / 2.0 + ts as f32 / 2.0;
            camera.position.y = h as f32 / 2.0 + ts as f32 / 2.0;
            buffer.begin_clear(&Color::clear);
            self.draw();
            Draw::flush();
            let mut lines = arc_core::util::screen_utils::ScreenUtils::get_frame_buffer_pixels_area(0, 0, w, h, true);
            buffer.end();
            Vars::set_disable_ui(false);
            let camera = Core::camera();
            camera.width = vp_w;
            camera.height = vp_h;
            camera.position.set_xy(px, py);
            self.draw_weather.set(true);
            buffer.dispose();

            let directory = Vars::screenshot_directory();
            Core::executor().execute(move || {
                let mut i = 0;
                while i < lines.len() {
                    lines[i + 3] = 255;
                    i += 4;
                }
                let mut full = arc_core::graphics::pixmap::Pixmap::new(w, h);
                arc_core::util::buffers::Buffers::copy_bytes(&lines, 0, &mut full.pixels, lines.len() as i32);
                let file = directory.child(&format!("screenshot-{}.png", Time::millis()));
                arc_core::graphics::pixmap_io::PixmapIO::write_png(&file, &full);
                full.dispose();
                let name = file.to_string();
                Core::app_post(Box::new(move || Vars::ui().show_info_fade(&Core::bundle().format("screenshot", &[arc_core::rt::message_format::FmtArg::Str(name)]))));
            });
        });
        Lod::set_disable(false);
        if let Err(e) = result {
            Log::err("@", &[&e.stack_trace_string()]);
            Vars::ui().show_exception("@screenshot.error", e);
            self.draw_weather.set(true);
            Vars::set_disable_ui(false);
        }
    }

    /// `draw()`
    pub fn draw(&self) {
        Events::fire_enum(Trigger::preDraw);
        crate::maps::map_preview_loader::MapPreviewLoader::check_previews();

        let camera = Core::camera();
        camera.update();

        if camera.position.x.is_nan() || camera.position.y.is_nan() {
            if let Some(p) = Vars::player_opt() {
                camera.position.set_xy(p.x(), p.y());
            }
        }

        Core::graphics().clear_color(&self.clear_color);
        Draw::reset();

        if self.animate_water.get() || self.animate_shields.get() {
            self.effect_buffer.borrow_mut().resize(Core::graphics().get_width(), Core::graphics().get_height());
        }

        Draw::proj_camera(Core::camera());

        self.blocks.check_changes();
        self.blocks.process_blocks();

        Draw::sort(true);

        Events::fire_enum(Trigger::draw);
        crate::maps::map_preview_loader::MapPreviewLoader::check_previews();

        if self.pixelate.get() {
            self.pixelator.register();
        }

        Draw::draw(Layer::background, Rc::new(|| Vars::renderer().draw_background()));
        Draw::draw(Layer::floor, Rc::new(|| Vars::renderer().blocks.floor.draw_floor()));
        Draw::draw(Layer::block - 1.0, Rc::new(|| Vars::renderer().blocks.draw_shadows()));
        Draw::draw(
            Layer::block - 0.09,
            Rc::new(|| {
                let r = Vars::renderer();
                r.blocks.floor.begin_draw();
                r.blocks.floor.draw_layer(CacheLayer::walls());
            }),
        );

        Draw::draw_range(Layer::blockBuilding, Rc::new(|| Draw::shader_apply(Some(Shaders::blockbuild()), true)), Rc::new(Draw::shader_reset));

        // render all matching environments
        let env = Vars::state().rules.env;
        let renderers: Vec<Rc<dyn Fn()>> = self.env_renderers.borrow().iter().filter(|r| (r.env & env) == r.env).map(|r| r.renderer.clone()).collect();
        for r in renderers {
            r();
        }

        // draw objective markers
        let scale_factor = 4.0 / self.get_display_scale();
        for m in crate::game::map_objectives::visible_markers(0) {
            crate::game::map_objectives::draw_marker(&m, scale_factor, false);
        }
        Draw::reset();

        self.lights.add(move || {
            for m in crate::game::map_objectives::visible_markers(2) {
                crate::game::map_objectives::draw_marker(&m, scale_factor, true);
            }
            Draw::reset();
        });

        if Vars::state().rules.lighting && self.draw_light.get() {
            Draw::draw(Layer::light, Rc::new(|| Vars::renderer().lights.draw()));
        }

        if Vars::enable_darkness() {
            Draw::draw(Layer::darkness, Rc::new(|| Vars::renderer().blocks.draw_darkness()));
        }

        if let Some(bloom) = self.bloom.borrow_mut().as_mut() {
            let settings = Core::settings();
            bloom.resize(Core::graphics().get_width(), Core::graphics().get_height());
            bloom.set_bloom_intensity(settings.get_int_or("bloomintensity", 6) as f32 / 4.0 + 1.0);
            bloom.blur_passes = settings.get_int_or("bloomblur", 1);
            Draw::draw(Layer::bullet - 0.02, Rc::new(|| Vars::renderer().bloom.borrow_mut().as_mut().unwrap().capture()));
            Draw::draw(Layer::effect + 0.02, Rc::new(|| Vars::renderer().bloom.borrow_mut().as_mut().unwrap().render()));
        }

        if let Some(input) = Vars::control_opt().and_then(|c| c.input_opt()) {
            crate::input::input_handler::InputHandler::draw_commanded(&input);
        }

        Draw::draw(Layer::plans, Rc::new(|| Vars::renderer().overlays.draw_bottom()));

        if self.animate_shields.get() && Shaders::shield_opt().is_some() {
            // TODO would be nice if there were a way to detect if any shields or build beams actually *exist* before beginning/ending buffers, otherwise you're just blitting and swapping shaders for nothing
            Draw::draw_range_by(
                Layer::shields,
                1.0,
                Rc::new(|| Vars::renderer().effect_buffer.borrow_mut().begin_clear(&Color::clear)),
                Rc::new(|| {
                    let r = Vars::renderer();
                    r.effect_buffer.borrow_mut().end();
                    r.effect_buffer.borrow().blit(&*Shaders::shield_opt().unwrap());
                }),
            );

            Draw::draw_range_by(
                Layer::buildBeam,
                1.0,
                Rc::new(|| Vars::renderer().effect_buffer.borrow_mut().begin_clear(&Color::clear)),
                Rc::new(|| {
                    let r = Vars::renderer();
                    r.effect_buffer.borrow_mut().end();
                    r.effect_buffer.borrow().blit(&*Shaders::buildBeam());
                }),
            );
        }

        Draw::reset();

        Draw::draw(Layer::overlayUI, Rc::new(|| Vars::renderer().overlays.draw_top()));
        if Vars::state().rules.fog {
            Draw::draw(Layer::fogOfWar, Rc::new(|| Vars::renderer().fog.draw_fog()));
        }

        Draw::draw(
            Layer::space,
            Rc::new(|| {
                let r = Vars::renderer();
                if r.land_time.get() <= 0.0 {
                    return;
                }
                let __tmp = r.launch_animator.borrow().clone();
                if let Some(la) = __tmp {
                    la.draw_launch();
                }
            }),
        );
        let __tmp = self.launch_animator.borrow().clone();
        if let Some(la) = __tmp {
            Draw::z(Layer::space);
            la.draw_launch_global_z();
            Draw::reset();
        }

        Events::fire_enum(Trigger::drawOver);
        self.blocks.draw_blocks();

        crate::gen_::Groups::draw().draw(|d| d.draw());

        if Core::settings().get_bool("drawhitboxes") {
            crate::graphics::debug_collision_renderer::DebugCollisionRenderer::draw();
        }

        Draw::reset();
        Draw::flush();
        Draw::sort(false);

        Events::fire_enum(Trigger::postDraw);
    }

    /// `control.input.logicCutscene`
    fn logic_cutscene() -> bool {
        Vars::control_opt().and_then(|c| c.input_opt()).is_some_and(|i| i.logic_cutscene.get())
    }

    /// `drawBackground()`
    fn draw_background(&self) {
        let rules = &mut Vars::state().rules;
        let camera = Core::camera();

        // draw background only if there is no planet background with a skybox
        if let Some(path) = rules.background_texture.as_ref().filter(|_| rules.planet_background.as_ref().is_none_or(|p| !p.draw_skybox)) {
            let assets = Core::assets();
            let type_ = AssetType::of::<Texture>();
            if !assets.is_loaded_type(path, type_) {
                let file = (assets.get_file_handle_resolver())(path);

                // don't draw invalid/non-existent backgrounds.
                if !file.exists() || !file.ext_equals("png") {
                    return;
                }

                let desc = assets.load_params(
                    path,
                    type_,
                    Some(Rc::new(TextureParameter {
                        wrap_u: TextureWrap::mirroredRepeat,
                        wrap_v: TextureWrap::mirroredRepeat,
                        mag_filter: TextureFilter::linear,
                        min_filter: TextureFilter::linear,
                        ..Default::default()
                    })),
                );

                Core::assets().finish_loading_asset_desc(&desc);
            }

            let tex = Core::assets().get(path).downcast::<Texture>().unwrap_or_else(|_| panic!("ClassCastException: {path} is not a Texture"));
            let mut region = TextureRegion::new_texture(&tex);
            region.u = 0.0;
            region.v = 0.0;

            let ratio = camera.width / camera.height;
            let size = rules.background_scl;

            region.u2 = size;
            region.v2 = size / ratio;

            let (mut sx, mut sy) = (0.0, 0.0);

            if !Mathf::zero(rules.background_speed) {
                sx = camera.position.x / rules.background_speed;
                sy = camera.position.y / rules.background_speed;
            }

            region.scroll(sx + rules.background_offset_x, -sy + rules.background_offset_y);

            Draw::rect_wh(&region, camera.position.x, camera.position.y, camera.width, camera.height);
        }

        if let Some(params) = rules.planet_background.as_mut() {
            let size = Core::graphics().get_width().max(Core::graphics().get_height());

            let mut resized = false;
            if self.background_buffer.borrow().is_none() {
                resized = true;
                *self.background_buffer.borrow_mut() = Some(FrameBuffer::new_size(size, size));
            }

            let mut buffer = self.background_buffer.borrow_mut();
            let buffer = buffer.as_mut().unwrap();
            if resized || buffer.resize_check(size, size) {
                buffer.begin_clear(&Color::clear);

                // override some values
                params.view_w = size;
                params.view_h = size;
                params.always_draw_atmosphere = true;
                params.draw_ui = false;

                self.planets().render(params);

                buffer.end();
            }

            let draw_size = camera.width.max(camera.height);
            Draw::rect_wh(&Draw::wrap(buffer.get_texture()), camera.position.x, camera.position.y, draw_size, -draw_size);
        }

        let custom = rules.custom_background_callback.as_ref().and_then(|name| self.custom_backgrounds.borrow().get(name).cloned());
        if let Some(run) = custom {
            run();
        }
    }

    /// `scaleCamera(float amount)`
    pub fn scale_camera(&self, amount: f32) {
        self.targetscale.set(self.targetscale.get() * (amount / 4.0 + 1.0));
        self.clamp_scale();
    }

    /// `clampScale()`
    pub fn clamp_scale(&self) {
        self.targetscale.set(Mathf::clamp(self.targetscale.get(), self.min_scale(), self.max_scale()));
    }

    /// `getDisplayScale()`
    pub fn get_display_scale(&self) -> f32 {
        self.camerascale.get()
    }

    /// `minScale()`
    pub fn min_scale(&self) -> f32 {
        Scl::scl(if Self::logic_cutscene() { self.min_zoom.get() } else { self.min_zoom_in_game.get() })
    }

    /// `maxScale()`
    pub fn max_scale(&self) -> f32 {
        Mathf::round(Scl::scl(if Self::logic_cutscene() { self.max_zoom.get() } else { self.max_zoom_in_game.get() })) as f32
    }

    /// `getScale()`
    pub fn get_scale(&self) -> f32 {
        self.targetscale.get()
    }

    /// `setScale(float scl)`
    pub fn set_scale(&self, scl: f32) {
        self.targetscale.set(scl);
        self.clamp_scale();
    }

    /// `isLaunching()`
    pub fn is_launching(&self) -> bool {
        self.launching.get()
    }

    /// `getLandTime()`
    pub fn get_land_time(&self) -> f32 {
        self.land_time.get()
    }

    /// `getLandTimeIn()`
    pub fn get_land_time_in(&self) -> f32 {
        let la = self.launch_animator.borrow();
        let Some(la) = la.as_ref() else { return 0.0 };
        let mut fin = self.land_time.get() / la.launch_duration();
        if !self.launching.get() {
            fin = 1.0 - fin;
        }
        fin
    }

    /// `showLanding(LaunchAnimator landCore)`
    pub fn show_landing(&self, land_core: Rc<dyn LaunchAnimator>) {
        self.launching.set(false);
        self.land_time.set(land_core.launch_duration());

        land_core.begin_launch(false);
        self.camerascale.set(land_core.zoom_launch());
        *self.launch_animator.borrow_mut() = Some(land_core);
    }

    /// `showLaunch(LaunchAnimator landCore)`
    pub fn show_launch(&self, land_core: Rc<dyn LaunchAnimator>) {
        let input = Vars::control().input();
        input.config.hide_config();
        input.plan_config.hide();
        input.inv.hide();

        self.launching.set(true);
        self.land_time.set(land_core.launch_duration());

        land_core.begin_launch(true);
        *self.launch_animator.borrow_mut() = Some(land_core);
    }
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}
