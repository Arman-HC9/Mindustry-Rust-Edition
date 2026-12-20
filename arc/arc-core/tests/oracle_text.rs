//! Oracle for TextField and TextArea (typing, deleting, selection, cursor keys, paste, max length, filter, clicks,
//! password, message text, focus traversal, line breaking, drawing): golden oracle/golden/TextOracle.txt.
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
use arc_core::scene::element::{same, ElementExt, ElementRef};
use arc_core::scene::scene::Scene;
use arc_core::scene::style::drawable::{Drawable, DrawableRef};
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::text_area::TextArea;
use arc_core::scene::ui::text_field::{digits_only, TextField, TextFieldStyle};
use arc_core::struct_::seq::Seq;
use arc_core::util::align::Align;

const GOLDEN: &str = include_str!("../../../oracle/golden/TextOracle.txt");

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

fn state(label: &str, t: &TextField) {
    let e = t.self_ref();
    p(format!(
        "{label} text='{}' cursor {} sel {} '{}' pref {}x{} valid {}",
        t.get_text(),
        t.get_cursor_position(),
        t.get_selection_start(),
        t.get_selection(),
        f(e.get_pref_width()),
        f(e.get_pref_height()),
        t.is_valid()
    ));
}

fn area_state(label: &str, t: &TextArea) {
    p(format!(
        "{label} text='{}' cursor {} sel '{}' lines {} line {} first {} showing {} cx {} cy {}",
        t.get_text().replace('\n', "\\n"),
        t.get_cursor_position(),
        t.get_selection().replace('\n', "\\n"),
        t.get_lines(),
        t.get_cursor_line(),
        t.get_first_line_showing(),
        t.get_lines_showing(),
        f(t.get_cursor_x()),
        f(t.get_cursor_y())
    ));
}

fn c(ch: char) -> u16 {
    ch as u16
}

#[test]
fn oracle_text() {
    Core::set_app(Box::new(DesktopApp::default()));
    Core::set_gl(Box::new(MockGL20));
    Core::set_graphics(Box::new(MockGraphics { gl_version: GLVersion::new_for_type(GlType::NONE, "", "", "") }));
    Core::set_input(Box::new(MockInput::new()));
    Core::set_batch(Rc::new(RecBatch::default()));
    let tex = Rc::new(Texture::new_pixmap(&Pixmap::new(128, 64)));
    let atlas = TextureAtlas::new();
    atlas.add_region("white", &tex, 1, 1, 1, 1);
    Core::set_atlas(Rc::new(atlas));

    let dir = std::env::temp_dir().join(format!("oracle-text-{}", std::process::id())).join("oracle/data");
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

    let style = TextFieldStyle {
        font: Some(font.clone()),
        font_color: Some(Color::white),
        focused_font_color: Some(Color::green),
        background: Some(drawable("bg", 10.0, 10.0, 3.0)),
        cursor: Some(drawable("cursor", 2.0, 2.0, 0.0)),
        selection: Some(drawable("sel", 1.0, 1.0, 0.0)),
        message_font_color: Some(Color::gray),
        ..TextFieldStyle::default()
    };
    scene.add_style(Rc::new(style));

    let field = TextField::new(Some("abAB"));
    field.set_position(50.0, 50.0);
    scene.add(field.clone());
    {
        let w = Rc::downgrade(&field);
        field.changed(Rc::new(move || p(format!("changed {}", w.upgrade().unwrap().get_text()))));
    }
    field.set_text_field_listener(Some(Rc::new(|_tf, ch| p(format!("typed {}", ch)))));
    state("init", &field);
    p(format!("focus {}", scene.set_keyboard_focus(Some(field.clone()))));
    field.set_cursor_position(2);
    p(format!("type {} {} {} {}", scene.key_typed(c('x')), scene.key_typed(c('l')), scene.key_typed(c(' ')), scene.key_typed(7)));
    state("typed", &field);
    p(format!("bs {}", scene.key_typed(8)));
    state("backspace", &field);
    p(format!("left {} {}", scene.key_down(KeyCode::left), scene.key_up(KeyCode::left)));
    p(format!("del {}", scene.key_typed(127)));
    state("delete", &field);
    p(format!("home {} end {}", scene.key_down(KeyCode::home), scene.key_down(KeyCode::end)));
    state("homeEnd", &field);
    field.set_selection(1, 3);
    state("selection", &field);
    p(format!("typeOverSel {}", scene.key_typed(c('M'))));
    state("replaced", &field);
    field.select_all();
    state("all", &field);
    field.paste(Some("ba\nbi\rA"), true);
    state("paste", &field);
    field.append_text(Some("xx"));
    state("append", &field);
    field.set_max_length(8);
    p(format!("max {} {}", scene.key_typed(c('i')), scene.key_typed(c('i'))));
    state("maxLength", &field);
    field.set_max_length(0);
    field.set_filter(Some(digits_only()));
    p(format!("filter {}", scene.key_typed(c('a'))));
    state("filtered", &field);
    field.set_filter(None);
    field.set_text(Some("abba lAB Mia"));
    field.set_width(60.0);
    field.layout();
    field.set_cursor_position(12);
    state("long", &field);

    p("# draw focused");
    field.set_selection(2, 6);
    scene.draw();
    p("# click");
    let mut v = Vec2::new(20.0, 5.0);
    field.local_to_stage_coordinates(&mut v);
    let (vx, vy) = (v.x as i32, v.y as i32);
    p(format!("down {} up {}", scene.touch_down(vx, vy, 0, KeyCode::mouseLeft), scene.touch_up(vx, vy, 0, KeyCode::mouseLeft)));
    state("clicked", &field);
    p(format!(
        "dragsel {} {} {}",
        scene.touch_down(vx, vy, 0, KeyCode::mouseLeft),
        scene.touch_dragged(vx + 25, vy, 0),
        scene.touch_up(vx + 25, vy, 0, KeyCode::mouseLeft)
    ));
    state("dragged", &field);

    field.set_password_mode(true);
    field.set_password_character(c('x'));
    p("# draw password");
    scene.set_keyboard_focus(None);
    scene.draw();
    field.set_password_mode(false);
    field.set_text(Some(""));
    field.set_message_text(Some("ABba"));
    p(format!("# draw message {}", field.get_message_text().unwrap()));
    scene.draw();
    field.set_alignment(Align::right);
    field.set_text(Some("ab"));
    p("# draw right");
    scene.draw();

    let second = TextField::new(Some("b"));
    second.set_position(50.0, 10.0);
    scene.add(second.clone());
    field.set_text(Some("aa"));
    p(format!("focus2 {}", scene.set_keyboard_focus(Some(field.clone()))));
    p(format!("tab {}", scene.key_typed(c('\t'))));
    p(format!("focused {}", scene.get_keyboard_focus().is_some_and(|f| same(&*f, &*second))));

    let area = TextArea::new(Some("ab\nAB"));
    area.set_bounds(200.0, 200.0, 40.0, 60.0);
    scene.add(area.clone());
    area.layout();
    p(format!("area lines {} showing {} pref {}x{}", area.get_lines(), area.get_lines_showing(), f(area.get_pref_width()), f(area.get_pref_height())));
    p(format!("focus3 {}", scene.set_keyboard_focus(Some(area.clone() as ElementRef))));
    area.set_cursor_position(6);
    p(format!(
        "type {} {} {} {} {} {} {}",
        scene.key_typed(c('\n')),
        scene.key_typed(c('a')),
        scene.key_typed(c('b')),
        scene.key_typed(c('l')),
        scene.key_typed(c('M')),
        scene.key_typed(c('M')),
        scene.key_typed(c('a'))
    ));
    p("# draw area typed");
    scene.draw();
    area_state("typed", &area);
    p(format!("up {} {}", scene.key_down(KeyCode::up), scene.key_up(KeyCode::up)));
    scene.draw();
    area_state("up", &area);
    p(format!("up {} {}", scene.key_down(KeyCode::up), scene.key_up(KeyCode::up)));
    scene.draw();
    area_state("up2", &area);
    p(format!("down {} {}", scene.key_down(KeyCode::down), scene.key_up(KeyCode::down)));
    scene.draw();
    area_state("down", &area);
    p(format!("end {} home {}", scene.key_down(KeyCode::end), scene.key_down(KeyCode::home)));
    scene.draw();
    area_state("homeEnd", &area);
    p(format!("right {} {}", scene.key_down(KeyCode::right), scene.key_up(KeyCode::right)));
    area_state("right", &area);
    area.set_pref_rows(3.0);
    p(format!("prefRows {}", f(area.get_pref_height())));
    area.set_text(Some("aaaa bbbb aaaa bbbb aaaa bbbb"));
    area.set_cursor_position(29);
    area.set_selection(3, 20);
    p("# draw area");
    scene.draw();
    area_state("wrapped", &area);
    let mut av = Vec2::new(12.0, 30.0);
    area.local_to_stage_coordinates(&mut av);
    let (ax, ay) = (av.x as i32, av.y as i32);
    p(format!("click {} {}", scene.touch_down(ax, ay, 0, KeyCode::mouseLeft), scene.touch_up(ax, ay, 0, KeyCode::mouseLeft)));
    area_state("clicked", &area);

    let out = OUT.with(|o| o.borrow().join("\n"));
    let out: Vec<&str> = out.lines().collect();
    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
}
