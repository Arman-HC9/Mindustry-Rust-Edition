// port of: Mindustry-160.8/core/src/mindustry/graphics/LoadRenderer.java

//! The loading screen drawn while the assets load: a vignette of squares, the list of loaded assets, the system "bars", the frame
//! time graph, a wireframe planet and the central progress strip, all rendered through a bloom filter.
//!
//! Port notes: the Java anonymous `Bar` suppliers are closures; `Core.app.getJavaHeap()` is the process memory of the system.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::font::Font;
use arc_core::graphics::g2d::glyph_layout::GlyphLayout;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::graphics::gl::gl_version::GlType;
use arc_core::graphics::gl_class::Gl;
use arc_core::graphics::mesh::Mesh;
use arc_core::graphics::pixmap::Format;
use arc_core::math::angles::Angles;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::math::windowed_mean::WindowedMean;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::util::align::Align;
use arc_core::util::disposable::Disposable;
use arc_core::util::os::OS;
use arc_core::util::pack::Pack;
use arc_core::util::scaling::Scaling;
use arc_core::util::time::Time;
use arc_ext_fx::fx::filters::bloom_filter::BloomFilter;
use arc_ext_fx::fx::fx_filter::FxFilter;
use arc_ext_fx::fx::fx_processor::FxProcessor;
use arc_ext_g3d::graphics::g3d::camera3_d::Camera3D;

use crate::core::version::Version;
use crate::graphics::g3d::mesh_builder::MeshBuilder;
use crate::graphics::g3d::planet_grid::PlanetGrid;
use crate::graphics::pal::Pal;
use crate::graphics::shaders::Shaders;
use crate::vars::Vars;

/// `LoadRenderer.Bar`
struct Bar {
    value: Box<dyn Fn() -> f32>,
    red: Box<dyn Fn() -> bool>,
    valid: Box<dyn Fn() -> bool>,
    text: &'static str,
}

impl Bar {
    /// `Bar(String text, float value, boolean red)`
    fn constant(text: &'static str, value: f32, red: bool) -> Bar {
        Bar { value: Box::new(move || value), red: Box::new(move || red), valid: Box::new(|| true), text }
    }

    /// `Bar(String text, Boolp valid, Floatp value, Boolp red)`
    fn dynamic(text: &'static str, valid: impl Fn() -> bool + 'static, value: impl Fn() -> f32 + 'static, red: impl Fn() -> bool + 'static) -> Bar {
        Bar { value: Box::new(value), red: Box::new(red), valid: Box::new(valid), text }
    }

    fn valid(&self) -> bool {
        (self.valid)()
    }

    fn red(&self) -> bool {
        (self.red)()
    }

    fn value(&self) -> f32 {
        Mathf::clamp01((self.value)())
    }
}

/// `LoadRenderer`
pub struct LoadRenderer {
    color: Color,
    color_red: Color,
    red: String,
    orange: String,
    preview: bool,
    testprogress: Cell<f32>,
    asset_text: RefCell<String>,
    bars: Vec<Bar>,
    mesh: RefCell<Mesh>,
    cam: RefCell<Camera3D>,
    last_length: Cell<i32>,
    fx: RefCell<FxProcessor>,
    render_times: RefCell<WindowedMean>,
    bloom: Rc<RefCell<BloomFilter>>,
    render_stencil: bool,
    last_frame_time: Cell<i64>,
}

impl LoadRenderer {
    /// `LoadRenderer()`: the instance initializer of the Java class.
    pub fn new() -> LoadRenderer {
        let mut color = Pal::accent.cpy();
        color.lerp(&Color::black, 0.5);
        let mut color_red = Pal::breakInvalid.cpy();
        color_red.lerp(&Color::black, 0.3);
        let red = format!("[#{color_red}]");
        let orange = format!("[#{color}]");

        //some systems don't support rgba8888 w/ a stencil buffer
        let mut render_stencil = true;
        let fx = arc_core::rt::throwable::try_catch(|| FxProcessor::new_full(Format::rgba8888, 2, 2, false, true))
            .or_else(|_| arc_core::rt::throwable::try_catch(|| FxProcessor::new_full(Format::rgb565, 2, 2, false, true)))
            .unwrap_or_else(|_| {
                render_stencil = false;
                FxProcessor::new_full(Format::rgba8888, 2, 2, false, false)
            });
        let mut fx = fx;

        //vignetting is probably too much
        let bloom = Rc::new(RefCell::new(BloomFilter::new()));
        fx.add_effect(bloom.clone());

        let gl = Core::graphics().get_gl_version();
        let gles = gl.type_ == GlType::GLES;
        let (gl_major, gl_minor) = (gl.major_version, gl.minor_version);
        let at_least_3_2 = gl_major > 3 || (gl_major == 3 && gl_minor >= 2);
        let cores = OS::get().cores as f32;

        let bars = vec![
            Bar::constant("s_proc#", cores / 16.0, OS::get().cores < 4),
            Bar::dynamic("c_aprog", || true, || Core::assets().get_progress(), || false),
            Bar::constant("g_vtype", if gles { 0.5 } else { 1.0 }, gles),
            Bar::dynamic("s_mem#", || true, || Core::app().get_java_heap() as f32 / 1024.0 / 1024.0 / 200.0, || Core::app().get_java_heap() > 1024 * 1024 * 110),
            Bar::dynamic(
                "v_ver#",
                || Version::get().build != 0,
                || if Version::get().build == -1 { 0.3 } else { (Version::get().build as f32 - 103.0) / 10.0 },
                || Version::get().modifier != "release",
            ),
            Bar::constant("s_osv", if OS::get().is_windows { 0.35 } else if OS::get().is_linux { 0.9 } else if OS::get().is_mac { 0.5 } else { 0.2 }, OS::get().is_mac),
            Bar::dynamic(
                "v_worlds#",
                || Vars::control_opt().is_some(),
                || crate::game::saves::Saves::instance().get_save_slots().len() as f32 / 30.0,
                || crate::game::saves::Saves::instance().get_save_slots().len() > 30,
            ),
            Bar::dynamic("c_datas#", || Core::settings().key_size() > 0, || Core::settings().key_size() as f32 / 50.0, || Core::settings().key_size() > 20),
            Bar::dynamic(
                "v_alterc",
                || Vars::mods_opt().is_some(),
                || (Vars::mods().list().len() as f32 + 1.0) / 6.0,
                || !Vars::mods().list().is_empty(),
            ),
            Bar::constant("g_vcomp#", (gl_major as f32 + gl_minor as f32 / 10.0) / 4.6, !at_least_3_2),
        ];

        LoadRenderer {
            color,
            color_red,
            red,
            orange,
            preview: false,
            testprogress: Cell::new(0.0),
            asset_text: RefCell::new(String::new()),
            bars,
            mesh: RefCell::new(MeshBuilder::build_planet_grid(&PlanetGrid::create(2), &color_red, 1.0)),
            cam: RefCell::new(Camera3D::new()),
            last_length: Cell::new(-1),
            fx: RefCell::new(fx),
            render_times: RefCell::new(WindowedMean::new(20)),
            bloom,
            render_stencil,
            last_frame_time: Cell::new(0),
        }
    }

    /// `dispose()`
    pub fn dispose(&self) {
        self.mesh.borrow_mut().dispose();
        self.fx.borrow_mut().dispose();
        self.bloom.borrow_mut().dispose();
    }

    /// `draw()`
    pub fn draw(&self) {
        let graphics = Core::graphics();
        let assets = Core::assets();

        if !self.preview {
            if self.last_frame_time.get() == 0 {
                self.last_frame_time.set(Time::millis());
            }

            let timespace = Time::time_since_millis(self.last_frame_time.get()) as f32 / 1000.0;
            self.render_times.borrow_mut().add(timespace);
            self.last_frame_time.set(Time::millis());
        }

        {
            let mut fx = self.fx.borrow_mut();
            if fx.get_width() != graphics.get_width() || fx.get_height() != graphics.get_height() {
                fx.resize(graphics.get_width(), graphics.get_height());
            }

            fx.begin();
        }

        if assets.get_loaded_assets() != self.last_length.get() {
            let mut text = self.asset_text.borrow_mut();
            text.clear();
            for name in assets.get_asset_names().iter() {
                let type_name = assets.get_asset_type(name).map(|t| t.simple_name.to_string()).unwrap_or_default();
                let is_red = name.to_lowercase().contains("mod") || type_name.to_lowercase().contains("mod") || name.contains("preview");
                text.push_str(if is_red { &self.red } else { &self.orange });
                text.push_str(&name.replace(&OS::get().username.clone().unwrap_or_default(), "<<host>>").replace('/', "::"));
                text.push_str(&self.red);
                text.push_str("::[]");
                text.push_str(&type_name);
                text.push('\n');
            }

            self.last_length.set(assets.get_loaded_assets());
        }

        graphics.clear(0.0, 0.0, 0.0, 1.0);

        let (mut w, mut h, s) = (graphics.get_width() as f32, graphics.get_height() as f32, Scl::scl1());

        Draw::proj_ortho(0.0, 0.0, graphics.get_width() as f32, graphics.get_height() as f32);

        let light_verts = 20;
        let light_rad = w.max(h) * 0.6;
        let stroke = 5.0 * s;

        //light
        let mut c1 = self.color;
        c1.a = 0.15;
        Fill::light(w / 2.0, h / 2.0, light_verts, light_rad, &c1, &Color::clear);

        let space = s * 60.0;
        let mut progress = assets.get_progress();
        let dotw = (w / space) as i32 / 2 + 1;
        let doth = (h / space) as i32 / 2 + 1;

        //preview : no frametime
        if self.preview {
            self.testprogress.set(self.testprogress.get() + Time::get().delta / (60.0 * 3.0));
            progress = self.testprogress.get();
            if Core::input().key_tap(arc_core::input::key_code::KeyCode::space) {
                self.testprogress.set(0.0);
            }
        }

        //square matrix
        Draw::color_lerp(&Pal::accent, &Color::black, 0.9);

        Lines::stroke(stroke);

        for cx in -dotw..=dotw {
            for cy in -doth..=doth {
                let (dx, dy) = (cx as f32 * space + w / 2.0, cy as f32 * space + h / 2.0);

                Lines::poly(dx, dy, 4, space / 2.0);
            }
        }

        Draw::flush();

        let aspect = 1.94;

        let size: Vec2 = Scaling::fit.apply(graphics.get_width() as f32, graphics.get_width() as f32 / aspect, graphics.get_width() as f32, graphics.get_height() as f32);

        let mut viewport_width = size.x as i32;
        let mut viewport_height = size.y as i32;
        let mut viewport_x = (graphics.get_width() as f32 / 2.0 - size.x / 2.0) as i32;
        let mut viewport_y = (graphics.get_height() as f32 / 2.0 - size.y / 2.0) as i32;

        //portrait? no viewport
        if graphics.get_height() > graphics.get_width() {
            viewport_height = graphics.get_height();
            viewport_width = graphics.get_width();
            viewport_x = 0;
            viewport_y = 0;
        }

        w = viewport_width as f32;
        h = viewport_height as f32;

        Gl::viewport(viewport_x, viewport_y, viewport_width, viewport_height);
        Draw::proj_ortho(0.0, 0.0, viewport_width as f32, viewport_height as f32);

        //background text and indicator
        let rads = 110.0 * s;
        let rad = (w.min(h) / 3.1).min(w.min(h) / 2.0 - rads);
        let rad2 = rad + rads;
        let epad = 60.0 * s;
        let mpad = 100.0 * s;

        Draw::color_c(&self.color);
        Lines::stroke(stroke);

        Lines::poly(w / 2.0, h / 2.0, 4, rad);
        Lines::poly(w / 2.0, h / 2.0, 4, rad2);

        if assets.is_loaded(Some("tech")) && self.render_stencil {
            let font: Rc<Font> = assets.get("tech").downcast::<Font>().unwrap_or_else(|_| panic!("ClassCastException: not a Font"));
            font.get_data().markup_enabled = true;

            let mut panei = 0;
            let mut floats: Vec<f32> = Vec::new();

            for sx in Mathf::signs {
                for sy in Mathf::signs {
                    let (sxf, syf) = (sx as f32, sy as f32);
                    let y1 = h / 2.0 + syf * rad2;
                    let y2 = h / 2.0 + syf * 120.0;
                    floats.clear();

                    if w > h {
                        //non-portrait
                        floats.extend_from_slice(&[w / 2.0 + sxf * mpad, y1]);
                        floats.extend_from_slice(&[w / 2.0 + (w / 2.0 - epad) * sxf, y1]);
                        floats.extend_from_slice(&[w / 2.0 + (w / 2.0 - epad) * sxf, y2]);
                        floats.extend_from_slice(&[w / 2.0 + sxf * mpad + sxf * (y2 - y1).abs(), y2]);
                    } else {
                        //portrait
                        let py2 = h / 2.0 + (h / 2.0 - epad) * syf;
                        let testval = if sy < 0 { y2.min(y1) } else { y2.max(y1) };

                        if py2 * syf < testval * syf {
                            continue;
                        }

                        floats.extend_from_slice(&[w / 2.0 + sxf * mpad, y1]);
                        floats.extend_from_slice(&[w / 2.0 + sxf * mpad, py2]);
                        floats.extend_from_slice(&[Mathf::clamp(w / 2.0 + sxf * (mpad + (y2 - y1).abs()), stroke / 2.0, w - stroke / 2.0), py2]);
                        floats.extend_from_slice(&[Mathf::clamp(w / 2.0 + sxf * (mpad + (y2 - y1).abs()), stroke / 2.0, w - stroke / 2.0), y2]);
                    }

                    let (mut minx, mut miny, mut maxx, mut maxy) = (f32::MAX, f32::MAX, 0.0f32, 0.0f32);
                    for i in (0..floats.len()).step_by(2) {
                        let (x, y) = (floats[i], floats[i + 1]);
                        minx = x.min(minx);
                        miny = y.min(miny);

                        maxx = x.max(maxx);
                        maxy = y.max(maxy);
                    }

                    Draw::flush();
                    Gl::clear(Gl::stencilBufferBit);
                    Draw::begin_stencil();

                    Fill::poly_array(&floats, floats.len() as i32);

                    Draw::begin_stenciled();

                    let mut layout = GlyphLayout::obtain();
                    let pad = 4.0;

                    if panei == 0 {
                        let text = self.asset_text.borrow();
                        layout.set_text(&font, &text);
                        font.draw(&text, minx + pad, maxy - pad + 0.0f32.max(layout.height - (maxy - miny)));
                    } else if panei == 1 {
                        let height = maxy - miny;
                        let barpad = s * 8.0;

                        let bars_used = (((height - barpad) / (font.get_line_height() * 1.4)) as i32).min(self.bars.len() as i32);

                        let barspace = (height - barpad) / bars_used as f32;
                        let barheight = barspace * 0.8;

                        for i in 0..bars_used {
                            let bar = &self.bars[i as usize];
                            if bar.valid() {
                                Draw::color_c(if bar.red() { &self.color_red } else { &self.color });
                                let y = maxy - i as f32 * barspace - barpad - barheight;
                                let width = Mathf::clamp01(bar.value());
                                let base_width = if graphics.is_portrait() { maxx - minx } else { (maxx - minx) - (maxy - y) - barpad * 2.0 - s * 4.0 };
                                let (cx, cy, top_y, bot_y) = (minx + barpad, y, y + barheight, y);

                                Lines::square(cx + barheight / 2.0, bot_y + barheight / 2.0, barheight / 2.0);

                                Fill::quad(cx + barheight, cy, cx + barheight, top_y, cx + width * base_width + barheight, top_y, cx + width * base_width, bot_y);

                                Draw::color_c(&Color::black);

                                Fill::quad(cx + width * base_width + barheight, top_y, cx + width * base_width, bot_y, cx + base_width, bot_y, cx + base_width + barheight, top_y);

                                font.set_color(&Color::black);
                                layout.set_text(&font, bar.text);
                                font.draw(bar.text, cx + barheight * 1.5, bot_y + barheight / 2.0 + layout.height / 2.0);
                            }
                        }

                        Draw::color_c(&self.color);
                    } else if panei == 2 {
                        let barw = 30.0 * s;
                        let barspace = 40.0 * s;
                        let barpad = 10.0 * s;
                        let bars = (maxx - minx / barspace) as i32 + 1;
                        let barmax = ((maxy - miny) / barspace) as i32;

                        let mut times = self.render_times.borrow_mut();
                        for i in 0..bars {
                            let index = i % times.get_window_size();
                            let val = times.get(index);
                            let scale = Mathf::clamp01(if !times.has_enough_data() { Mathf::random_seed(i as i64) } else { val / times.mean() - 0.5 });

                            let dst = if scale > 0.8 { self.color_red } else { self.color };
                            Draw::color_c(&dst);
                            let height = ((scale * barmax as f32) as i32).max(1);
                            let cx = maxx - barw / 2.0 - barpad - i as f32 * barspace;
                            for j in 0..barmax {
                                if j >= height {
                                    Draw::color_lerp(&self.color, &Color::black, 0.7);
                                } else {
                                    Draw::color_c(&dst);
                                }
                                Fill::square(cx, miny + j as f32 * barspace + barw / 2.0 + barpad, barw / 2.0);
                            }
                        }
                        Draw::color_c(&self.color);
                    } else if panei == 3 {
                        Draw::flush();

                        let (vx, vy) = (floats[6], floats[7]);
                        let (vw, vh) = (maxx - vx, maxy - vy);
                        let (cx, cy) = (vx + vw / 2.0, vy + vh / 2.0);
                        let vpad = 30.0 * s;
                        let vcont = vw.min(vh);
                        let vsize = vcont - vpad * 2.0;
                        let (rx, ry, rw, rh) = ((vx + vw / 2.0 - vsize / 2.0) as i32, (vy + vh / 2.0 - vsize / 2.0) as i32, vsize as i32, vsize as i32);

                        let vrad = vsize / 2.0 + vpad;

                        //planet + bars
                        if !graphics.is_portrait() {
                            let text = "<<ready>>";
                            layout.set_text(&font, text);

                            //draw only when text fits
                            if layout.width * 1.5 < vw {
                                Lines::circle(cx, cy, vsize / 2.0);

                                if rw > 0 && rh > 0 {
                                    Gl::viewport(viewport_x + rx, viewport_y + ry, rw, rh);

                                    {
                                        let mut cam = self.cam.borrow_mut();
                                        cam.position.set_xyz(2.0, 0.0, 2.0);
                                        cam.resize(rw as f32, rh as f32);
                                        cam.look_at_xyz(0.0, 0.0, 0.0);
                                        cam.fov = 42.0;
                                        cam.update();
                                        let shader = Shaders::mesh();
                                        shader.bind();
                                        shader.set_uniform_matrix4_values("u_proj", &cam.combined.val);
                                    }
                                    self.mesh.borrow_mut().render(&Shaders::mesh(), Gl::lines);

                                    //restore viewport
                                    Gl::viewport(viewport_x, viewport_y, viewport_width, viewport_height);
                                }

                                let points = 4;
                                for i in 0..points {
                                    let ang = i as f32 * 360.0 / points as f32 + 45.0;
                                    Fill::poly_rot(cx + Angles::trnsx(ang, vrad), cy + Angles::trnsy(ang, vrad), 3, 20.0 * s, ang);
                                }

                                Draw::color_c(&Color::black);
                                Fill::rect(cx, cy, layout.width + 14.0 * s, layout.height + 14.0 * s);

                                font.set_color(&self.color);
                                font.draw(text, cx - layout.width / 2.0, cy + layout.height / 2.0);

                                Draw::color_c(&self.color);

                                Lines::square(cx, cy, vcont / 2.0);

                                Lines::line(vx, vy, vx, vy + vh);

                                let pspace = 70.0 * s;
                                let pcount = (vh / pspace / 2.0) as i32 + 2;
                                let pw = (vw - vcont) / 2.0;
                                let slope = pw / 2.0;

                                //side bars for planet
                                for i in Mathf::signs {
                                    let px = cx + i as f32 * (vcont / 2.0 + pw / 2.0);
                                    let (xleft, xright) = (px - pw / 2.0, px + pw / 2.0);

                                    for j in -2..pcount * 2 {
                                        let py = vy + j as f32 * pspace * 2.0;
                                        let (ybot, ytop) = (py - slope, py + slope);
                                        Fill::quad(xleft, ybot, xleft, ybot + pspace, xright, ytop + pspace, xright, ytop);
                                    }
                                }
                            } else {
                                //X
                                Lines::line(vx, vy, vx + vw, vy + vh);
                                Lines::line(vx, vy + vh, vx + vw, vy);
                            }
                        }

                        //fill the triangle with some stuff
                        let (trispace, tpad) = (70.0 * s, 5.0 * s);
                        let tris = (vh / trispace) as i32 + 1;
                        for tx in 0..tris {
                            for ty in 0..tris {
                                let trix = vx - trispace / 2.0 - trispace * tx as f32 - tpad;
                                let triy = vy + vh - trispace / 2.0 - trispace * ty as f32 - tpad;

                                let threshold = 0.5 * (if self.preview { 1.0 } else { 1.0 - progress });
                                Draw::color_c(if (Mathf::random_seed(Pack::long_int(tx + 91, ty + 55)) as f64) < threshold as f64 { &self.color_red } else { &self.color });
                                Fill::square_rot(trix, triy, trispace / 2.5, 0.0);
                                Draw::color_c(&Color::black);
                                Fill::square_rot(trix, triy, trispace / 2.5 / arc_core::math::mathf::sqrt2, 0.0);
                            }
                        }
                        Draw::color_c(&self.color);
                    }

                    layout.free();

                    Draw::end_stencil();

                    Lines::polyline(&floats, floats.len() as i32, true);

                    panei += 1;
                }
            }
        }

        //middle display always has correct ratio, ignores viewport
        Draw::flush();
        Gl::viewport(0, 0, graphics.get_width(), graphics.get_height());
        Draw::proj_ortho(0.0, 0.0, graphics.get_width() as f32, graphics.get_height() as f32);
        w = graphics.get_width() as f32;
        h = graphics.get_height() as f32;

        //middle display

        let bspace = s * 100.0;
        let bsize = s * 80.0;
        let bars = (w / bspace / 2.0) as i32 + 1;
        let pscale = 1.0 / bars as f32;
        let bar_scale = 1.5;

        Draw::color_c(&Color::black);
        Fill::rect(w / 2.0, h / 2.0, w, bsize * bar_scale);
        Lines::stroke(stroke);
        Draw::color_c(&self.color);
        Lines::rect_space_xy(0.0, h / 2.0 - bsize * bar_scale / 2.0, w, bsize * bar_scale, 10.0, 0.0);

        for i in 1..bars {
            let cx = i as f32 * bspace;
            let fract = 1.0 - (i - 1) as f32 / (bars - 1) as f32;
            let alpha = if progress >= fract { 1.0 } else { Mathf::clamp01((pscale - (fract - progress)) / pscale) };
            Draw::color_lerp(&Color::black, &self.color, alpha);

            for dir in Mathf::signs {
                let dirf = dir as f32;
                let width = bsize / 1.7;
                let skew = bsize / 2.0;

                let v = w / 2.0 + cx * dirf - width / 2.0;
                Fill::rects(v + dirf * skew, h / 2.0, width, bsize / 2.0, -dirf * skew);
                Fill::rects(v, h / 2.0 - bsize / 2.0, width, bsize / 2.0, dirf * skew);
            }
        }

        //centerpiece has different rendering
        let fract = 1.0 - (-1) as f32 / (bars - 1) as f32;
        let alpha = if progress >= fract { 1.0 } else { Mathf::clamp01((pscale - (fract - progress)) / pscale) };
        Draw::color_lerp(&Color::black, &self.color, alpha);
        Fill::square_rot(w / 2.0, h / 2.0, bsize / 3.0, 45.0);

        //note for translators: this text is unreadable and for debugging/show anyway, so it's not translated
        if assets.is_loaded(Some("tech")) {
            let name = assets.get_current_loading().map_or("system".to_string(), |d| d.borrow().file_name.to_lowercase());

            let key = if name.contains("script") {
                "scripts"
            } else if name.contains("content") {
                "content"
            } else if name.contains("mod") {
                "mods"
            } else if name.contains("msav") || name.contains("maps") {
                "map"
            } else if name.contains("ogg") || name.contains("mp3") {
                "sound"
            } else if name.contains("png") {
                "image"
            } else {
                "system"
            };

            let font: Rc<Font> = assets.get("tech").downcast::<Font>().unwrap_or_else(|_| panic!("ClassCastException: not a Font"));
            font.get_data().markup_enabled = true;
            font.set_color(&Pal::accent);
            Draw::color_c(&Color::black);
            let version = Version::get();
            let build = if version.build == 0 { "[init]".to_string() } else { Version::build_string() };
            font.draw_align(&format!("{}[[[[ {} ]]\n{}<{}  {}>", self.red, key, self.orange, version.modifier, build), w / 2.0, h / 2.0 + 110.0 * s, Align::center);
        }

        Draw::flush();

        let mut fx = self.fx.borrow_mut();
        fx.end();

        fx.apply_effects();
        fx.render();
    }
}

impl Default for LoadRenderer {
    fn default() -> Self {
        Self::new()
    }
}
