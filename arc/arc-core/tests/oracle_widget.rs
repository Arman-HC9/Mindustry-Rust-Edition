//! Oracle for the scene widgets (Label, TextButton, CheckBox, ImageButton, Image, Stack, Button, ButtonGroup, drawing):
//! golden oracle/golden/WidgetOracle.txt.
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
use arc_core::scene::ui::button::{Button, ButtonStyle};
use arc_core::scene::ui::button_group::ButtonGroup;
use arc_core::scene::ui::check_box::{CheckBox, CheckBoxStyle};
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::image_button::{ImageButton, ImageButtonStyle};
use arc_core::scene::ui::label::{Label, LabelStyle};
use arc_core::scene::ui::layout::stack::Stack;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::text_button::{TextButton, TextButtonStyle};
use arc_core::struct_::seq::Seq;
use arc_core::util::align::Align;
use arc_core::util::scaling::Scaling;

const GOLDEN: &str = include_str!("../../../oracle/golden/WidgetOracle.txt");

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

fn click(scene: &Scene, e: &dyn Element) {
    let mut v = Vec2::new(e.get_width() / 2.0, e.get_height() / 2.0);
    e.local_to_stage_coordinates(&mut v);
    let down = scene.touch_down(v.x as i32, v.y as i32, 0, KeyCode::mouseLeft);
    let up = scene.touch_up(v.x as i32, v.y as i32, 0, KeyCode::mouseLeft);
    p(format!("click {} at {},{} {down} {up}", e.to_java_string(), f(v.x), f(v.y)));
}

#[test]
fn oracle_widget() {
    Core::set_app(Box::new(DesktopApp::default()));
    Core::set_gl(Box::new(MockGL20));
    Core::set_graphics(Box::new(MockGraphics { gl_version: GLVersion::new_for_type(GlType::NONE, "", "", "") }));
    Core::set_input(Box::new(MockInput::new()));
    Core::set_batch(Rc::new(RecBatch::default()));
    let tex = Rc::new(Texture::new_pixmap(&Pixmap::new(128, 64)));
    let atlas = TextureAtlas::new();
    atlas.add_region("white", &tex, 1, 1, 1, 1);
    Core::set_atlas(Rc::new(atlas));

    let dir = std::env::temp_dir().join(format!("oracle-widget-{}", std::process::id())).join("oracle/data");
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

    let label = Label::new("AB ab");
    bounds("label", &*label);
    let wrap = Label::new("ab ab ab ab ab ab ab");
    wrap.set_wrap(true);
    let big = Label::new("lix\nAB");
    big.set_font_scale(2.0);
    big.set_alignment(Align::right);
    let tb = TextButton::new("Click");
    bounds("textbutton", &*tb);
    let cb = CheckBox::new("chk");
    bounds("checkbox", &*cb);
    let ib = ImageButton::new_icon_style(Some(drawable("icon", 12.0, 14.0, 0.0)), ibs.clone());
    bounds("imagebutton", &*ib);
    let img = Image::new_scaling(Some(drawable("img", 16.0, 8.0, 0.0)), Scaling::fit);
    let stack = Stack::new(vec![Image::new() as ElementRef, Label::new("st") as ElementRef]);
    bounds("stack", &*stack);
    let plain = Button::new();
    bounds("button", &*plain);

    let root = Table::create();
    root.set_fill_parent(true);
    root.top().left();
    root.add(label.clone()).pad(3.0);
    root.add(wrap.clone()).width(30.0);
    root.row();
    root.add(big.clone()).colspan(2).grow_x();
    root.row();
    root.add(tb.clone()).size_wh(60.0, 20.0);
    root.add(cb.clone());
    root.row();
    root.add(ib.clone());
    root.add(img.clone()).size_wh(40.0, 30.0);
    root.row();
    root.add(stack.clone()).size(25.0);
    root.add(plain.clone());
    scene.add(root.clone());
    scene.act(0.0);
    root.validate();
    let list: Vec<ElementRef> = vec![
        label.clone(),
        wrap.clone(),
        big.clone(),
        tb.clone(),
        cb.clone(),
        ib.clone(),
        img.clone(),
        stack.clone(),
        plain.clone(),
        tb.get_label(),
        cb.get_image(),
        ib.get_image(),
    ];
    for e in &list {
        bounds(&e.to_java_string(), &**e);
    }
    {
        let l = wrap.get_glyph_layout();
        p(format!("wrap layout {}x{}", f(l.width), f(l.height)));
    }
    p(format!("img image {},{} {}x{}", f(img.get_image_x()), f(img.get_image_y()), f(img.get_image_width()), f(img.get_image_height())));

    let tbw = Rc::downgrade(&tb);
    tb.changed(Rc::new(move || p(format!("changed tb checked={}", tbw.upgrade().unwrap().is_checked()))));
    let cbw = Rc::downgrade(&cb);
    cb.changed(Rc::new(move || p(format!("changed cb checked={}", cbw.upgrade().unwrap().is_checked()))));
    click(&scene, &*tb);
    click(&scene, &*cb);
    click(&scene, &*cb);
    plain.set_disabled(true);
    plain.changed(Rc::new(|| p("changed plain")));
    click(&scene, &*plain);
    p(format!("plain checked {}", plain.is_checked()));

    let (r1, r2, r3) = (TextButton::new("r1"), TextButton::new("r2"), TextButton::new("r3"));
    let group = ButtonGroup::with(vec![r1.clone(), r2.clone(), r3.clone()]);
    let state = |g: &ButtonGroup<TextButton>| format!("group {} {} {} idx {}", r1.is_checked(), r2.is_checked(), r3.is_checked(), g.get_checked_index());
    p(state(&group));
    r2.set_checked(true);
    p(state(&group));
    r2.set_checked(false);
    p(state(&group));
    group.set_checked("r3");
    p(state(&group));
    group.uncheck_all();
    p(state(&group));

    label.set_text("@missing.key");
    p(format!("label text {}", label.get_text()));
    p(root.to_java_string());

    p("# draw");
    scene.mouse_moved(5, 5);
    scene.act(0.0);
    scene.draw();

    let out = OUT.with(|o| o.borrow().join("\n"));
    let out: Vec<&str> = out.lines().collect();
    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
}
