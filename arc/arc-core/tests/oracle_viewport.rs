//! Differential test against Java (golden: oracle/golden/ViewportOracle.txt): Scaling, Math.round, Camera and the viewports.
use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::camera::Camera;
use arc_core::graphics_class::Graphics;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mat::Mat;
use arc_core::rt::java::{float_to_int_bits as fb, math_round_f};
use arc_core::util::scaling::Scaling;
use arc_core::util::viewport::extend_viewport::ExtendViewport;
use arc_core::util::viewport::fill_viewport::FillViewport;
use arc_core::graphics::gl::gl_version::{GLVersion, GlType};
use arc_core::util::viewport::fit_viewport::FitViewport;
use arc_core::util::viewport::scaling_viewport::ScalingViewport;
use arc_core::util::viewport::screen_viewport::ScreenViewport;
use arc_core::util::viewport::stretch_viewport::StretchViewport;
use arc_core::util::viewport::viewport::{Viewport, ViewportImpl};

struct MockGraphics {
    gl_version: GLVersion,
}

impl Graphics for MockGraphics {
    fn is_gl30_available(&self) -> bool {
        false
    }
    fn get_gl_version(&self) -> &GLVersion {
        &self.gl_version
    }
    fn get_buffer_format(&self) -> Option<arc_core::graphics_class::BufferFormat> {
        None
    }
    fn get_width(&self) -> i32 {
        800
    }
    fn get_height(&self) -> i32 {
        600
    }
    fn get_back_buffer_width(&self) -> i32 {
        800
    }
    fn get_back_buffer_height(&self) -> i32 {
        600
    }
    fn get_frame_id(&self) -> i64 {
        0
    }
    fn get_delta_time(&self) -> f32 {
        0.0
    }
    fn get_frames_per_second(&self) -> i32 {
        0
    }
    fn get_ppi_x(&self) -> f32 {
        0.0
    }
    fn get_ppi_y(&self) -> f32 {
        0.0
    }
    fn get_ppc_x(&self) -> f32 {
        0.0
    }
    fn get_ppc_y(&self) -> f32 {
        0.0
    }
    fn get_density(&self) -> f32 {
        0.0
    }
    fn set_title(&mut self, _title: &str) {}
    fn set_vsync(&mut self, _vsync: bool) {}
    fn supports_extension(&self, _extension: &str) -> bool {
        false
    }
    fn is_continuous_rendering(&self) -> bool {
        false
    }
    fn set_continuous_rendering(&mut self, _is_continuous: bool) {}
    fn request_rendering(&mut self) {}
    fn is_fullscreen(&self) -> bool {
        false
    }

    fn new_cursor(&mut self, _p: &arc_core::graphics::pixmap::Pixmap, _x: i32, _y: i32) -> Option<std::rc::Rc<dyn arc_core::graphics_class::Cursor>> {
        None
    }

    fn set_cursor(&mut self, _cursor: &std::rc::Rc<dyn arc_core::graphics_class::Cursor>) {}

    fn set_system_cursor(&mut self, _c: arc_core::graphics_class::SystemCursor) {}
}

fn v(v: &Vec2) -> String {
    format!("{},{}", fb(v.x), fb(v.y))
}

fn m(m: &Mat) -> String {
    m.val.iter().map(|f| fb(*f).to_string()).collect::<Vec<_>>().join(" ")
}

fn dump(out: &mut Vec<String>, name: &str, vp: &Viewport) {
    let c = vp.get_camera();
    let c = c.borrow();
    out.push(format!(
        "{name} world {} {} screen {} {} {} {} gutters {} {} {} {} {} {}",
        fb(vp.get_world_width()),
        fb(vp.get_world_height()),
        vp.get_screen_x(),
        vp.get_screen_y(),
        vp.get_screen_width(),
        vp.get_screen_height(),
        vp.get_left_gutter_width(),
        vp.get_right_gutter_x(),
        vp.get_right_gutter_width(),
        vp.get_bottom_gutter_height(),
        vp.get_top_gutter_y(),
        vp.get_top_gutter_height()
    ));
    out.push(format!("{name} cam {} {} {} mat {} inv {}", v(&c.position), fb(c.width), fb(c.height), m(&c.mat), m(&c.inv)));
    drop(c);
    let mut tr = Mat::new();
    tr.set_to_translation(3.0, -2.0);
    out.push(format!(
        "{name} proj {} unproj {} screen {}",
        v(vp.project(&mut Vec2::new(10.0, 20.0))),
        v(vp.unproject(&mut Vec2::new(123.0, 456.0))),
        v(vp.to_screen_coordinates(&mut Vec2::new(5.0, 7.0), &tr))
    ));
}

fn run() -> Vec<String> {
    Core::set_gl(Box::new(arc_core::mock::mock_gl20::MockGL20));
    Core::set_graphics(Box::new(MockGraphics { gl_version: GLVersion::new_for_type(GlType::NONE, "", "", "") }));
    let mut out = Vec::new();
    let sizes: [[f32; 4]; 7] = [
        [100.0, 50.0, 800.0, 600.0],
        [640.0, 480.0, 800.0, 600.0],
        [3.0, 7.0, 10.0, 10.0],
        [1000.0, 10.0, 200.0, 300.0],
        [0.5, 0.25, 1.0, 3.0],
        [100.0, 100.0, 100.0, 100.0],
        [33.3, 77.7, 12.1, 9.9],
    ];
    for s in Scaling::values() {
        for sz in sizes {
            out.push(format!("scaling {} {}", s, v(&s.apply(sz[0], sz[1], sz[2], sz[3]))));
        }
    }

    let rounds = [0.5f32, -0.5, 1.5, -1.5, 2.5, 0.49999997, -0.49999997, 1e10, -1e10, f32::NAN, 8388609.5, 123.4999];
    out.push(format!("round {}", rounds.iter().map(|r| math_round_f(*r).to_string()).collect::<Vec<_>>().join(" ")));

    let mut cam = Camera::new();
    cam.position.set_xy(12.5, -7.25);
    cam.resize(320.0, 240.0);
    out.push(format!("camera {} | {}", m(&cam.mat), m(&cam.inv)));
    out.push(format!(
        "camera proj {} {} {}",
        v(cam.project(&mut Vec2::new(1.0, 2.0))),
        v(&cam.project_xy(3.0, 4.0)),
        v(cam.project_viewport(&mut Vec2::new(-5.0, 6.0), 10.0, 20.0, 300.0, 200.0))
    ));
    out.push(format!(
        "camera unproj {} {} {}",
        v(cam.unproject(&mut Vec2::new(400.0, 300.0))),
        v(&cam.unproject_xy(17.0, 23.0)),
        v(cam.unproject_viewport(&mut Vec2::new(50.0, 60.0), 10.0, 20.0, 300.0, 200.0))
    ));
    let mut r = Rect::default();
    cam.bounds(&mut r);
    out.push(format!("camera bounds {} {} {} {}", fb(r.x), fb(r.y), fb(r.width), fb(r.height)));

    let screens = [[800, 600], [1920, 1080], [601, 799], [333, 333], [1, 2]];
    for sc in screens {
        let suffix = format!("{}x{}", sc[0], sc[1]);
        let mut screen = ScreenViewport::new();
        if sc[0] == 333 {
            screen.set_units_per_pixel(2.5);
        }
        let mut vps: Vec<(&str, Box<dyn ViewportImpl>)> = vec![
            ("fit", Box::new(FitViewport::new(640.0, 480.0))),
            ("fill", Box::new(FillViewport::new(640.0, 480.0))),
            ("stretch", Box::new(StretchViewport::new(300.0, 200.0))),
            ("none", Box::new(ScalingViewport::new(Scaling::none, 500.0, 400.0))),
            ("bounded", Box::new(ScalingViewport::new(Scaling::bounded, 900.0, 300.0))),
            ("screen", Box::new(screen)),
            ("extend", Box::new(ExtendViewport::new(400.0, 300.0))),
            ("extendmax", Box::new(ExtendViewport::with_max(400.0, 300.0, 450.0, 320.0))),
            ("extendmaxh", Box::new(ExtendViewport::with_max(300.0, 400.0, 0.0, 500.0))),
        ];
        for (i, (name, vp)) in vps.iter_mut().enumerate() {
            vp.update(sc[0], sc[1], i % 2 == 0);
            dump(&mut out, &format!("{name} {suffix}"), vp.viewport());
        }
    }
    // the shared camera is a reference, as in Java
    let shared = Rc::new(RefCell::new(Camera::new()));
    let mut a = FitViewport::with_camera(10.0, 10.0, shared.clone());
    a.update(20, 20, true);
    assert_eq!(shared.borrow().width, 10.0);
    out
}

#[test]
fn viewport_matches_java() {
    let out = run();
    let golden: Vec<&str> = include_str!("../../../oracle/golden/ViewportOracle.txt").lines().collect();
    let mut failures = Vec::new();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        if a != b {
            failures.push(format!("line {}:\n rust: {}\n java: {}", i + 1, a, b));
        }
    }
    assert!(failures.is_empty(), "{} mismatches:\n{}", failures.len(), failures.join("\n"));
    assert_eq!(out.len(), golden.len());
}
