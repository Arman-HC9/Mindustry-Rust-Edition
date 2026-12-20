//! Oracle for arc.scene core (hit, coordinates, event propagation, click, focus, enter/exit, actions, groups):
//! golden oracle/golden/SceneOracle.txt.
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::application::{AppPoster, Application, ApplicationType};
use arc_core::application_listener::ListenerRef;
use arc_core::core::Core;
use arc_core::graphics::gl::gl_version::{GLVersion, GlType};
use arc_core::graphics_class::Graphics;
use arc_core::input::key_code::KeyCode;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::interp;
use arc_core::mock::mock_gl20::MockGL20;
use arc_core::mock::mock_input::MockInput;
use arc_core::rt::java::float_to_string as f;
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::element::{BaseElement, Element, ElementExt, ElementRef};
use arc_core::scene::event::change_listener::{ChangeEvent, ChangeListener};
use arc_core::scene::event::event_listener::EventListener;
use arc_core::scene::event::focus_listener::{FocusEvent, FocusListener};
use arc_core::scene::event::input_event::InputEvent;
use arc_core::scene::event::scene_event::SceneEvent;
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::group::Group;
use arc_core::scene::scene::Scene;
use arc_core::struct_::seq::Seq;
use arc_core::util::align::Align;

const GOLDEN: &str = include_str!("../../../oracle/golden/SceneOracle.txt");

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


fn s(e: &Option<ElementRef>) -> String {
    match e {
        Some(e) => e.to_java_string(),
        None => "null".into(),
    }
}

fn named(name: &str, x: f32, y: f32, w: f32, h: f32) -> ElementRef {
    let e = BaseElement::create();
    e.set_name(Some(name));
    let e: ElementRef = e;
    e.set_bounds(x, y, w, h);
    e
}

struct Printer {
    e: std::rc::Weak<dyn Element>,
    capture: bool,
}

fn event_name(ev: &dyn SceneEvent) -> &'static str {
    let a = ev.as_any();
    if a.is::<InputEvent>() {
        "InputEvent"
    } else if a.is::<FocusEvent>() {
        "FocusEvent"
    } else if a.is::<ChangeEvent>() {
        "ChangeEvent"
    } else {
        "SceneEvent"
    }
}

impl EventListener for Printer {
    fn handle(&self, ev: &dyn SceneEvent) -> bool {
        let e = self.e.upgrade().unwrap();
        let name = e.name().unwrap_or_else(|| "null".into());
        let target = s(&ev.base().target());
        if self.capture {
            let input = if ev.as_any().is::<InputEvent>() { format!(" {}", ev.to_java_string()) } else { String::new() };
            p(format!("capture {name} {}{input} target={target}", event_name(ev)));
        } else if let Some(ie) = ev.as_any().downcast_ref::<InputEvent>() {
            let mut c = Vec2::new(0.0, 0.0);
            ie.to_coordinates(&*e, &mut c);
            p(format!("listen {name} {} target={target} local={},{} related={}", ie.to_java_string(), f(c.x), f(c.y), s(&ie.related())));
        } else {
            p(format!("listen {name} {} target={target}", event_name(ev)));
        }
        false
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

fn listen(e: &ElementRef) {
    e.add_capture_listener(Rc::new(Printer { e: Rc::downgrade(e), capture: true }));
    e.add_listener(Rc::new(Printer { e: Rc::downgrade(e), capture: false }));
}

fn hit(scene: &Scene, x: f32, y: f32) -> String {
    s(&scene.hit(x, y, true))
}

#[test]
fn oracle_scene() {
    Core::set_app(Box::new(DesktopApp::default()));
    Core::set_graphics(Box::new(MockGraphics { gl_version: GLVersion::new_for_type(GlType::NONE, "", "", "") }));
    Core::set_input(Box::new(MockInput::new()));
    Core::set_gl(Box::new(MockGL20));
    let scene = Scene::new();
    Core::set_scene(scene.clone());
    {
        let cam = scene.get_camera();
        let vp = scene.get_viewport();
        let v = vp.viewport();
        p(format!("viewport {} {} {} {} cam {},{}", v.get_screen_x(), v.get_screen_y(), v.get_screen_width(), v.get_screen_height(), f(cam.borrow().position.x), f(cam.borrow().position.y)));
    }
    scene.get_camera().borrow_mut().update();
    scene.act(0.0);
    let root = scene.root();
    p(format!("size {} {} root {} {}", f(scene.get_width()), f(scene.get_height()), f(root.get_width()), f(root.get_height())));

    let g: ElementRef = Group::create();
    g.set_name(Some("g"));
    g.set_bounds(100.0, 100.0, 200.0, 200.0);
    let a = named("a", 10.0, 10.0, 50.0, 50.0);
    let b = named("b", 40.0, 40.0, 50.0, 50.0);
    g.add_child(a.clone());
    g.add_child(b.clone());
    scene.add(g.clone());
    let c = named("c", 500.0, 300.0, 100.0, 100.0);
    c.set_origin_align(Align::center);
    c.set_rotation(30.0);
    c.set_scale1(2.0);
    scene.add(c.clone());
    let d = named("d", 0.0, 0.0, 10.0, 10.0);
    d.set_touchable(Touchable::disabled);
    scene.add(d.clone());
    p(root.to_java_string());
    p(format!("z {} {} {}", a.get_z_index(), b.get_z_index(), c.get_z_index()));

    for pt in [[115.0, 115.0], [145.0, 145.0], [170.0, 170.0], [305.0, 305.0], [550.0, 350.0], [560.0, 260.0], [600.0, 400.0], [5.0, 5.0], [455.0, 300.0]] {
        p(format!("hit {},{} -> {}", f(pt[0]), f(pt[1]), hit(&scene, pt[0], pt[1])));
    }
    let mut v = Vec2::new(10.0, 20.0);
    c.local_to_stage_coordinates(&mut v);
    p(format!("c local->stage {},{}", f(v.x), f(v.y)));
    let mut back = v;
    c.stage_to_local_coordinates(&mut back);
    p(format!("c stage->local {},{}", f(back.x), f(back.y)));
    let mut v2 = Vec2::new(1.0, 2.0);
    b.local_to_stage_coordinates(&mut v2);
    p(format!("b local->stage {},{}", f(v2.x), f(v2.y)));

    listen(&root);
    listen(&g);
    listen(&b);
    let clicks = Rc::new(Cell::new(0));
    let cl = clicks.clone();
    b.clicked(Rc::new(move || {
        cl.set(cl.get() + 1);
        p("clicked b");
    }));
    b.add_listener(Rc::new(ChangeListener::new(|_e, actor| p(format!("changed {}", actor.to_java_string())))));

    p("# touch on b");
    p(format!("handled {}", scene.touch_down(145, 145, 0, KeyCode::mouseLeft)));
    p(format!("handled {}", scene.touch_up(146, 146, 0, KeyCode::mouseLeft)));
    p(format!("clicks {}", clicks.get()));
    p("# touch drag out");
    p(format!("handled {}", scene.touch_down(145, 145, 0, KeyCode::mouseLeft)));
    p(format!("handled {}", scene.touch_dragged(400, 400, 0)));
    p(format!("handled {}", scene.touch_up(400, 400, 0, KeyCode::mouseLeft)));
    p(format!("clicks {}", clicks.get()));
    p("# touch empty");
    p(format!("handled {}", scene.touch_down(700, 550, 0, KeyCode::mouseLeft)));
    p(format!("handled {}", scene.touch_up(700, 550, 0, KeyCode::mouseLeft)));
    p("# change");
    b.change();
    p("# mouse");
    p(format!("handled {}", scene.mouse_moved(145, 145)));
    scene.act(0.0);
    p(format!("hover {}", s(&scene.get_hover_element())));
    scene.mouse_moved(115, 115);
    scene.act(0.0);
    p(format!("hover {}", s(&scene.get_hover_element())));
    scene.mouse_moved(700, 550);
    scene.act(0.0);
    p(format!("hover {}", s(&scene.get_hover_element())));
    p("# keyboard");
    a.add_listener(Rc::new(FocusListener {
        on_keyboard_focus_changed: Some(Box::new(|event, element, focused| {
            p(format!("focus {} {focused} related={}", element.to_java_string(), s(&event.related())));
        })),
        on_scroll_focus_changed: None,
    }));
    b.add_listener(Rc::new(FocusListener {
        on_keyboard_focus_changed: Some(Box::new(|event, element, focused| {
            p(format!("focus {} {focused} related={}", element.to_java_string(), s(&event.related())));
            if focused {
                event.base.cancel();
            }
        })),
        on_scroll_focus_changed: None,
    }));
    p(format!("set a {}", scene.set_keyboard_focus(Some(a.clone()))));
    p(format!("set b {}", scene.set_keyboard_focus(Some(b.clone()))));
    p(format!("focus {}", s(&scene.get_keyboard_focus())));
    p(format!("key {}", scene.key_down(KeyCode::a)));
    p(format!("typed {}", scene.key_typed('x' as u16)));
    p(format!("scroll {}", scene.scrolled(0.0, 2.0)));

    p("# actions");
    let ran: arc_core::graphics::g2d::batch::Runnable = Rc::new(|| p("ran"));
    a.add_action(Actions::sequence(vec![
        Actions::move_by_duration(10.0, 4.0, 1.0),
        Actions::parallel(vec![Actions::alpha_duration(0.5, 0.5), Actions::rotate_to_interp(90.0, 0.5, Some(&interp::smooth))]),
        Actions::run(ran),
        Actions::delay_action(0.3, Actions::size_to_duration(5.0, 6.0, 0.1)),
    ]));
    p(a.get_actions().first().to_java_string());
    for i in 0..12 {
        scene.act(0.25);
        p(format!(
            "t{i} {},{} a={} rot={} size={}x{} actions={}",
            f(a.x()),
            f(a.y()),
            f(a.color().a),
            f(a.base().rotation.get()),
            f(a.get_width()),
            f(a.get_height()),
            a.get_actions().size()
        ));
    }
    c.add_action(Actions::forever(Actions::sequence(vec![Actions::scale_by_duration(1.0, 1.0, 0.5), Actions::scale_to(2.0, 2.0)])));
    for _ in 0..5 {
        scene.act(0.3);
        p(format!("c {} {}", f(c.base().scale_x.get()), f(c.base().scale_y.get())));
    }
    c.clear_actions();
    b.add_action(Actions::sequence(vec![Actions::fade_out(0.2), Actions::remove()]));
    scene.act(0.1);
    scene.act(0.1);
    scene.act(0.1);
    p(format!("b parent {} {}", s(&b.parent()), g.get_children().len()));

    p("# remove");
    let removed = a.remove();
    p(format!("remove a {removed} {} {}", s(&a.parent()), g.get_children().len()));
    g.add_child_at(0, a.clone());
    g.add_child_before(&a, b.clone());
    p(g.to_java_string());
    g.clear_children();
    p(format!("cleared {} {}", g.get_children().len(), if a.get_scene().is_some() { "scene" } else { "null" }));

    let out = OUT.with(|o| o.borrow().join("\n"));
    let golden: Vec<&str> = GOLDEN.lines().collect();
    let out: Vec<&str> = out.lines().collect();
    for (i, (x, y)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(x, y, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
}
