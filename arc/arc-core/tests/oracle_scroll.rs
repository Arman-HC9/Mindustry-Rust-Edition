//! Oracle for ScrollPane (layout, mouse wheel, knob drag, scrollTo, fling, overscroll, drawing):
//! golden oracle/golden/ScrollOracle.txt.
use std::cell::RefCell;
use std::rc::Rc;

use arc_core::application::{AppPoster, Application, ApplicationType};
use arc_core::application_listener::ListenerRef;
use arc_core::core::Core;
use arc_core::graphics::g2d::batch::{Batch, BatchBase};
use arc_core::graphics::g2d::texture_atlas::TextureAtlas;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::gl::gl_version::{GLVersion, GlType};
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::texture::Texture;
use arc_core::graphics_class::Graphics;
use arc_core::input::key_code::KeyCode;
use arc_core::mock::mock_gl20::MockGL20;
use arc_core::mock::mock_input::MockInput;
use arc_core::rt::java::float_to_string as f;
use arc_core::scene::element::{ElementExt, ElementRef};
use arc_core::scene::scene::Scene;
use arc_core::scene::style::drawable::{Drawable, DrawableRef};
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::layout::spacer::Spacer;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::{ScrollPane, ScrollPaneStyle};
use arc_core::struct_::seq::Seq;

const GOLDEN: &str = include_str!("../../../oracle/golden/ScrollOracle.txt");

thread_local! {
    static OUT: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn p(s: impl Into<String>) {
    OUT.with(|o| o.borrow_mut().push(s.into()));
}

#[derive(Default)]
struct DesktopApp {
    listeners: Seq<ListenerRef>,
}

impl Application for DesktopApp {
    fn get_listeners(&mut self) -> &mut Seq<ListenerRef> {
        &mut self.listeners
    }

    fn get_type(&self) -> ApplicationType {
        ApplicationType::desktop
    }

    fn get_clipboard_text(&mut self) -> Option<String> {
        None
    }

    fn set_clipboard_text(&mut self, _text: &str) {}

    fn post(&mut self, runnable: Box<dyn FnOnce() + Send>) {
        runnable();
    }

    fn poster(&self) -> AppPoster {
        std::sync::Arc::new(|runnable| runnable())
    }

    fn exit(&mut self) {}
}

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


#[derive(Default)]
struct RecBatch {
    base: BatchBase,
}

impl Batch for RecBatch {
    fn base(&self) -> &BatchBase {
        &self.base
    }

    fn draw_vertices(&self, _texture: &Rc<Texture>, v: &[f32], offset: i32, count: i32) {
        p(format!("V {count} {} {}", f(v[offset as usize]), f(v[offset as usize + 1])));
    }

    fn draw_region(&self, _region: &TextureRegion, x: f32, y: f32, _ox: f32, _oy: f32, width: f32, height: f32, _rotation: f32) {
        p(format!("R {} {} {} {} c={}", f(x), f(y), f(width), f(height), f(self.base.color_packed.get())));
    }

    fn flush(&self) {}
}

fn drawable(w: f32, h: f32, pad: f32) -> Option<DrawableRef> {
    let d = TextureRegionDrawable::new_region(&Core::atlas().find("white"));
    d.set_min_width(w);
    d.set_min_height(h);
    d.set_left_width(pad);
    d.set_right_width(pad);
    d.set_top_height(pad);
    d.set_bottom_height(pad);
    Some(Rc::new(d))
}

fn state(label: &str, pane: &Rc<ScrollPane>) {
    let w = pane.get_widget().unwrap();
    p(format!(
        "{label} scroll {},{} amount {},{} visual {},{} max {},{} area {}x{} pct {},{} widget {},{} {}x{} pref {}x{}",
        pane.is_scroll_x(),
        pane.is_scroll_y(),
        f(pane.get_scroll_x()),
        f(pane.get_scroll_y()),
        f(pane.get_visual_scroll_x()),
        f(pane.get_visual_scroll_y()),
        f(pane.get_max_x()),
        f(pane.get_max_y()),
        f(pane.get_scroll_width()),
        f(pane.get_scroll_height()),
        f(pane.get_scroll_percent_x()),
        f(pane.get_scroll_percent_y()),
        f(w.x()),
        f(w.y()),
        f(w.get_width()),
        f(w.get_height()),
        f(pane.get_pref_width()),
        f(pane.get_pref_height())
    ));
}

fn hit(scene: &Scene, x: f32, y: f32) -> String {
    scene.hit(x, y, true).map_or("null".into(), |e| e.to_java_string())
}

#[test]
fn oracle_scroll() {
    Core::set_app(Box::new(DesktopApp::default()));
    Core::set_gl(Box::new(MockGL20));
    Core::set_graphics(Box::new(MockGraphics { gl_version: GLVersion::new_for_type(GlType::NONE, "", "", "") }));
    Core::set_input(Box::new(MockInput::new()));
    Core::set_batch(Rc::new(RecBatch::default()));
    let tex = Rc::new(Texture::new_pixmap(&Pixmap::new(16, 16)));
    let atlas = TextureAtlas::new();
    atlas.add_region("white", &tex, 1, 1, 1, 1);
    Core::set_atlas(Rc::new(atlas));

    let scene = Scene::new();
    Core::set_scene(scene.clone());
    scene.get_camera().borrow_mut().update();
    let style = ScrollPaneStyle {
        background: drawable(10.0, 10.0, 2.0),
        v_scroll: drawable(6.0, 6.0, 0.0),
        v_scroll_knob: drawable(6.0, 12.0, 0.0),
        h_scroll: drawable(5.0, 5.0, 0.0),
        h_scroll_knob: drawable(10.0, 5.0, 0.0),
        corner: None,
    };
    scene.add_style(Rc::new(style));

    let content = Table::create();
    for _ in 0..20 {
        content.add(Spacer::new(Rc::new(|| 120.0), Rc::new(|| 18.0))).pad(1.0);
        content.row();
    }
    let pane = ScrollPane::new(Some(content.clone() as ElementRef));
    pane.set_bounds(100.0, 100.0, 100.0, 150.0);
    scene.add(pane.clone());
    scene.act(0.0);
    pane.validate();
    state("init", &pane);

    p(format!("wheel {}", scene.mouse_moved(150, 170)));
    scene.act(0.016);
    p(format!("scrolled {}", scene.scrolled(0.0, 2.0)));
    state("wheel", &pane);
    for i in 0..5 {
        scene.act(0.05);
        state(&format!("smooth{i}"), &pane);
    }

    pane.layout();
    p(format!("knob drag {}", scene.touch_down(196, 240, 0, KeyCode::mouseLeft)));
    p(format!("drag {}", scene.touch_dragged(196, 200, 0)));
    p(format!("up {}", scene.touch_up(196, 200, 0, KeyCode::mouseLeft)));
    state("knob", &pane);

    pane.scroll_to(0.0, 10.0, 50.0, 20.0);
    state("scrollTo", &pane);
    pane.scroll_to_center(0.0, 300.0, 50.0, 20.0, true, true);
    state("scrollToCenter", &pane);
    pane.fling(1.0, 0.0, -300.0);
    for i in 0..4 {
        scene.act(0.1);
        state(&format!("fling{i}"), &pane);
    }
    pane.set_scroll_y_force(-30.0);
    scene.act(0.1);
    state("overscroll", &pane);

    pane.set_scrolling_disabled(true, false);
    pane.invalidate();
    pane.validate();
    state("disabledX", &pane);
    pane.set_fade_scroll_bars(true);
    pane.validate();
    state("fade", &pane);
    scene.act(0.5);
    scene.act(0.7);

    p("# draw");
    scene.draw();
    p(format!("hit {} {}", hit(&scene, 195.0, 150.0), hit(&scene, 150.0, 150.0)));

    let out = OUT.with(|o| o.borrow().join("\n"));
    let out: Vec<&str> = out.lines().collect();
    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
}
