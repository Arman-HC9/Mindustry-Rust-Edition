//! Oracle for the widget helpers of Table (button with image, buttonCenter, buttonRow, colored/scaled labels, check, slider,
//! pane, stack, rect, image, labelWrap): golden oracle/golden/HelperOracle.txt.
use std::cell::RefCell;
use std::rc::Rc;

use arc_core::application::{AppPoster, Application, ApplicationType};
use arc_core::application_listener::ListenerRef;
use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::batch::{Batch, BatchBase};
use arc_core::graphics::g2d::font::{Font, FontData};
use arc_core::graphics::g2d::texture_atlas::TextureAtlas;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::gl::gl_version::{GLVersion, GlType};
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::texture::Texture;
use arc_core::graphics_class::Graphics;
use arc_core::input::key_code::KeyCode;
use arc_core::math::geom::vec2::Vec2;
use arc_core::mock::mock_gl20::MockGL20;
use arc_core::mock::mock_input::MockInput;
use arc_core::rt::java::float_to_string as f;
use arc_core::scene::element::{Element, ElementExt, ElementRef};
use arc_core::scene::scene::Scene;
use arc_core::scene::style::drawable::{Drawable, DrawableRef};
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::button::ButtonStyle;
use arc_core::scene::ui::check_box::CheckBoxStyle;
use arc_core::scene::ui::image_button::ImageButtonStyle;
use arc_core::scene::ui::label::{Label, LabelStyle};
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::text_button::TextButtonStyle;
use arc_core::struct_::seq::Seq;

use arc_core::scene::ui::scroll_pane::ScrollPaneStyle;
use arc_core::scene::ui::slider::SliderStyle;
use arc_core::scene::ui::progress_bar::ProgressBarStyle;

const GOLDEN: &str = include_str!("../../../oracle/golden/HelperOracle.txt");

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
        let mut b = format!("V {count}:");
        for x in &v[offset as usize..(offset + count.min(10)) as usize] {
            b.push(' ');
            b.push_str(&f(*x));
        }
        p(b);
    }

    fn draw_region(&self, _region: &TextureRegion, x: f32, y: f32, _ox: f32, _oy: f32, width: f32, height: f32, _rotation: f32) {
        p(format!("R {} {} {} {} c={}", f(x), f(y), f(width), f(height), f(self.base.color_packed.get())));
    }

    fn flush(&self) {}
}

fn drawable(name: &str, w: f32, h: f32, pad: f32) -> DrawableRef {
    let d = TextureRegionDrawable::new_region(&Core::atlas().find("white"));
    d.base().set_name(Some(name));
    d.set_min_width(w);
    d.set_min_height(h);
    d.set_left_width(pad);
    d.set_right_width(pad);
    d.set_top_height(pad);
    d.set_bottom_height(pad);
    Rc::new(d)
}

fn bounds(name: &str, e: &dyn Element) {
    p(format!(
        "{name} {},{} {}x{} pref {}x{} min {}x{}",
        f(e.x()),
        f(e.y()),
        f(e.get_width()),
        f(e.get_height()),
        f(e.get_pref_width()),
        f(e.get_pref_height()),
        f(e.get_min_width()),
        f(e.get_min_height())
    ));
}

#[derive(Default)]
struct NullBatch {
    base: BatchBase,
}

impl Batch for NullBatch {
    fn base(&self) -> &BatchBase {
        &self.base
    }

    fn draw_vertices(&self, _texture: &Rc<Texture>, _spr: &[f32], _offset: i32, _count: i32) {}

    fn draw_region(&self, _region: &TextureRegion, _x: f32, _y: f32, _ox: f32, _oy: f32, _w: f32, _h: f32, _rotation: f32) {}

    fn flush(&self) {}
}

#[test]
fn oracle_helper() {
    Core::set_app(Box::new(DesktopApp::default()));
    Core::set_gl(Box::new(MockGL20));
    Core::set_graphics(Box::new(MockGraphics { gl_version: GLVersion::new_for_type(GlType::NONE, "", "", "") }));
    Core::set_input(Box::new(MockInput::new()));
    Core::set_batch(Rc::new(RecBatch::default()));
    let tex = Rc::new(Texture::new_pixmap(&Pixmap::new(128, 64)));
    let atlas = TextureAtlas::new();
    atlas.add_region("white", &tex, 1, 1, 1, 1);
    Core::set_atlas(Rc::new(atlas));

    let dir = std::env::temp_dir().join(format!("oracle-helper-{}", std::process::id())).join("oracle/data");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("test.fnt"), include_str!("../../../oracle/data/test.fnt")).unwrap();
    std::env::set_current_dir(dir.parent().unwrap().parent().unwrap()).unwrap();
    let data = FontData::new_file(&Fi::new("oracle/data/test.fnt"), false).into_ref();
    let font = Font::new_data_regions(
        data,
        Some(Seq::with([TextureRegion::new_texture_xywh(&tex, 0, 0, 64, 64), TextureRegion::new_texture_xywh(&tex, 64, 0, 64, 64)])),
        true,
    );

    let scene = Scene::new();
    Core::set_scene(scene.clone());
    scene.get_camera().borrow_mut().update();
    scene.add_style(Rc::new(LabelStyle::new_font(Some(font.clone()), Some(Color::white))));
    let mut bs = ButtonStyle::new_drawables(Some(drawable("up", 20.0, 10.0, 2.0)), Some(drawable("down", 22.0, 11.0, 3.0)), None);
    bs.pressed_offset_x = 1.0;
    scene.add_style(Rc::new(bs));
    let mut tbs = TextButtonStyle::new_drawables(Some(drawable("tup", 10.0, 10.0, 4.0)), None, Some(drawable("tchecked", 12.0, 12.0, 4.0)), Some(font.clone()));
    tbs.font_color = Some(Color::red);
    tbs.over_font_color = Some(Color::blue);
    scene.add_style(Rc::new(tbs));
    let mut cbs = CheckBoxStyle::default();
    cbs.text.font = Some(font.clone());
    cbs.checkbox_off = Some(drawable("off", 8.0, 8.0, 0.0));
    cbs.checkbox_on = Some(drawable("on", 9.0, 9.0, 0.0));
    scene.add_style(Rc::new(cbs));
    let ibs = Rc::new(ImageButtonStyle::new_drawables(Some(drawable("iup", 30.0, 30.0, 5.0)), None, None, None, None, None));
    scene.add_style(ibs.clone());

    let sps = ScrollPaneStyle { v_scroll_knob: Some(drawable("knob", 4.0, 8.0, 0.0)), ..ScrollPaneStyle::default() };
    scene.add_style(Rc::new(sps));
    let ss = SliderStyle { bar: ProgressBarStyle { background: Some(drawable("sbg", 10.0, 4.0, 1.0)), knob: Some(drawable("sknob", 6.0, 6.0, 0.0)), ..ProgressBarStyle::default() }, ..SliderStyle::default() };
    scene.add_style(Rc::new(ss));

    let root = Table::create();
    root.set_bounds(0.0, 0.0, 400.0, 300.0);
    scene.add(root.clone());
    let img_button = root.button_image("ab", drawable("icon", 7.0, 7.0, 0.0), Rc::new(|| p("img clicked"))).get();
    let center_button = root.button_center_size("AB", drawable("icon2", 6.0, 6.0, 0.0), 9.0, Rc::new(|| {})).get();
    root.row();
    let row_button = root.button_row("lab", Some(drawable("icon3", 5.0, 5.0, 0.0)), Rc::new(|| {})).get();
    let colored = root.add_str_color("Ba", Color::green).get();
    let scaled = root.add_str_scl("ab", 2.0).get();
    root.row();
    let check = root.check_size("ax", 14.0, true, Some(Rc::new(|b| p(format!("checked {b}"))))).get();
    let slider = root.slider_def(0.0, 10.0, 0.5, 3.2, Some(Rc::new(|v| p(format!("moved {}", f(v)))))).width(80.0).get();
    root.row();
    let pane = root
        .pane_cons(|t| {
            for i in 0..6 {
                t.add_str(&format!("ab{i}"));
                t.row();
            }
        })
        .height(30.0)
        .scroll_x(false)
        .get();
    let stack = root.stack(vec![Label::new("x") as ElementRef, Label::new("AB")]).get();
    let rect = root.rect(Rc::new(|x, y, w, h| p(format!("rect {},{} {}x{}", f(x), f(y), f(w), f(h))))).size_wh(12.0, 7.0).element().unwrap();
    root.row();
    let image = root.image_color(Some(drawable("img", 11.0, 5.0, 0.0)), Color::blue).get();
    let wrapped = root.label_wrap("ab ab ab ab").width(25.0).get();
    root.layout();
    bounds("imgButton", &*img_button);
    {
        let cells = img_button.get_cells();
        p(format!("imgButton cells {} first {}", cells.size(), cells.first().element().unwrap().to_java_string()));
    }
    bounds("centerButton", &*center_button);
    bounds("rowButton", &*row_button);
    p(format!("rowButton cells {}", row_button.get_cells().size()));
    bounds("colored", &*colored);
    p(format!("colored color {}", colored.get_style().unwrap().font_color.unwrap()));
    bounds("scaled", &*scaled);
    bounds("check", &*check);
    p(format!("check {}", check.is_checked()));
    bounds("slider", &*slider);
    p(format!("slider {}", f(slider.get_value())));
    bounds("pane", &*pane);
    p(format!("pane disabledX {} scrollY {}", pane.is_scrolling_disabled_x(), pane.is_scroll_y()));
    bounds("stack", &*stack);
    bounds("rect", &*rect);
    bounds("image", &*image);
    p(format!("image color {}", image.base().color.get()));
    bounds("wrapped", &*wrapped);
    p("# draw");
    Core::set_batch(Rc::new(NullBatch::default()));
    scene.draw();
    let mut v = Vec2::new(2.0, 2.0);
    check.local_to_stage_coordinates(&mut v);
    let (a, b) = (scene.touch_down(v.x as i32, v.y as i32, 0, KeyCode::mouseLeft), scene.touch_up(v.x as i32, v.y as i32, 0, KeyCode::mouseLeft));
    p(format!("click check {a} {b}"));
    let mut v = Vec2::new(3.0, 3.0);
    img_button.local_to_stage_coordinates(&mut v);
    let (a, b) = (scene.touch_down(v.x as i32, v.y as i32, 0, KeyCode::mouseLeft), scene.touch_up(v.x as i32, v.y as i32, 0, KeyCode::mouseLeft));
    p(format!("click img {a} {b}"));

    let out = OUT.with(|o| o.borrow().join("\n"));
    let out: Vec<&str> = out.lines().collect();
    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
}
