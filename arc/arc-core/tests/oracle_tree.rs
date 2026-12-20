//! Oracle for TreeElement and Selection (layout, expansion, lazy children, node lookup, click selection, expand toggle,
//! hover, drawing, removal): golden oracle/golden/TreeOracle.txt.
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
use arc_core::mock::mock_gl20::MockGL20;
use arc_core::mock::mock_input::MockInput;
use arc_core::rt::java::float_to_string as f;
use arc_core::scene::element::{Element, ElementExt};
use arc_core::scene::scene::Scene;
use arc_core::scene::style::drawable::{Drawable, DrawableRef};
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::label::{Label, LabelStyle};
use arc_core::struct_::seq::Seq;

use arc_core::scene::ui::tree_element::{TreeElement, TreeElementNode, TreeStyle};


const GOLDEN: &str = include_str!("../../../oracle/golden/TreeOracle.txt");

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

fn dump(els: &[&Rc<Label>], nodes: &[&TreeElementNode]) {
    let mut s = String::from("nodes");
    for (e, n) in els.iter().zip(nodes) {
        s.push_str(&format!(" {},{}:{}{}{}", f(e.x()), f(e.y()), f(n.get_height()), if n.is_expanded() { "+" } else { "" }, if n.get_tree().is_none() { "!" } else { "" }));
    }
    p(s);
}

fn click(scene: &Scene, tree: &TreeElement, n: &Rc<Label>) {
    let (x, y) = ((tree.x() + n.x() + 2.0) as i32, (tree.y() + n.y() + 2.0) as i32);
    let a = scene.touch_down(x, y, 0, KeyCode::mouseLeft);
    let b = scene.touch_up(x, y, 0, KeyCode::mouseLeft);
    p(format!("click {a} {b}"));
}

#[test]
fn oracle_tree() {
    Core::set_app(Box::new(DesktopApp::default()));
    Core::set_gl(Box::new(MockGL20));
    Core::set_graphics(Box::new(MockGraphics { gl_version: GLVersion::new_for_type(GlType::NONE, "", "", "") }));
    Core::set_input(Box::new(MockInput::new()));
    Core::set_batch(Rc::new(RecBatch::default()));
    let tex = Rc::new(Texture::new_pixmap(&Pixmap::new(128, 64)));
    let atlas = TextureAtlas::new();
    atlas.add_region("white", &tex, 1, 1, 1, 1);
    Core::set_atlas(Rc::new(atlas));

    let dir = std::env::temp_dir().join(format!("oracle-tree-{}", std::process::id())).join("oracle/data");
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
    let mut style = TreeStyle::new_drawables(Some(drawable("plus", 6.0, 6.0, 0.0)), Some(drawable("minus", 8.0, 4.0, 0.0)), Some(drawable("sel", 1.0, 1.0, 0.0)));
    style.over = Some(drawable("over", 1.0, 1.0, 0.0));

    let tree = TreeElement::new_style(Rc::new(style));
    {
        let w = Rc::downgrade(&tree);
        tree.changed(Rc::new(move || p(format!("changed {}", w.upgrade().unwrap().get_selection().size()))));
    }
    let (la, lb, lb1, lb2, lc) = (Label::new("aa"), Label::new("bAB"), Label::new("ab"), Label::new("x"), Label::new("ll"));
    let a = TreeElementNode::new(la.clone());
    let b = TreeElementNode::new(lb.clone());
    let b1 = TreeElementNode::new(lb1.clone());
    let b2 = TreeElementNode::new(lb2.clone());
    b2.set_icon(Some(drawable("icon", 5.0, 12.0, 0.0)));
    b.add(b1.clone()).add(b2.clone());
    let c = TreeElementNode::new(lc.clone());
    c.children(Rc::new(|add: &dyn Fn(TreeElementNode)| add(TreeElementNode::new(Label::new("lazy")))));
    tree.add(a.clone());
    tree.add(b.clone());
    tree.add(c.clone());
    tree.set_bounds(10.0, 10.0, 100.0, 120.0);
    scene.add(tree.clone());
    p(format!("pref {}x{} indent {} children {}", f(tree.get_pref_width()), f(tree.get_pref_height()), f(tree.get_indent_spacing()), tree.get_children().len()));
    tree.layout();
    dump(&[&la, &lb, &lb1, &lb2, &lc], &[&a, &b, &b1, &b2, &c]);
    b.set_expanded(true);
    c.expand_all();
    tree.invalidate();
    tree.layout();
    p(format!("pref {}x{} children {} level {} {}", f(tree.get_pref_width()), f(tree.get_pref_height()), tree.get_children().len(), b2.get_level(), c.get_children().size()));
    dump(&[&la, &lb, &lb1, &lb2, &lc], &[&a, &b, &b1, &b2, &c]);
    let mut y = 0;
    while y < 120 {
        let n = tree.get_node_at(y as f32);
        let name = match &n {
            None => "null",
            Some(n) if *n == a => "a",
            Some(n) if *n == b => "b",
            Some(n) if *n == b1 => "b1",
            Some(n) if *n == b2 => "b2",
            Some(n) if *n == c => "c",
            Some(_) => "lazy",
        };
        p(format!("at {y} {name}"));
        y += 13;
    }
    click(&scene, &tree, &lb1);
    p(format!("sel {} {}", tree.get_selection().size(), tree.get_selection().contains(Some(&b1))));
    click(&scene, &tree, &la);
    p(format!("sel {} {} {}", tree.get_selection().size(), tree.get_selection().contains(Some(&a)), tree.get_selection().contains(Some(&b1))));
    let (ex, ey) = ((tree.x() + lb.x() - 3.0) as i32, (tree.y() + lb.y() + 2.0) as i32);
    let t1 = scene.touch_down(ex, ey, 0, KeyCode::mouseLeft);
    let t2 = scene.touch_up(ex, ey, 0, KeyCode::mouseLeft);
    p(format!("toggle {t1} {t2} {}", b.is_expanded()));
    tree.layout();
    dump(&[&la, &lb, &lb1, &lb2, &lc], &[&a, &b, &b1, &b2, &c]);
    let m = scene.mouse_moved((tree.x() + 50.0) as i32, (tree.y() + lc.y() + 2.0) as i32);
    p(format!("mouse {m} over {}", tree.get_over_node().as_ref() == Some(&c)));
    p("# draw");
    scene.draw();
    b.set_expanded(true);
    b.remove(&b1);
    tree.remove(&a);
    tree.invalidate();
    tree.layout();
    p(format!("removed children {} roots {}", tree.get_children().len(), tree.get_root_nodes().size()));
    dump(&[&lb, &lb2, &lc], &[&b, &b2, &c]);

    let out = OUT.with(|o| o.borrow().join("\n"));
    let out: Vec<&str> = out.lines().collect();
    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
}
