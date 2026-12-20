//! Oracle for the Table layout (golden: oracle/golden/TableOracle.txt).
use std::cell::RefCell;
use std::rc::Rc;

use arc_core::application::{AppPoster, Application, ApplicationType};
use arc_core::application_listener::ListenerRef;
use arc_core::core::Core;
use arc_core::mock::mock_graphics::MockGraphics;
use arc_core::rt::java::float_to_string as f;
use arc_core::scene::element::ElementExt;
use arc_core::scene::style::base_drawable::BaseDrawable;
use arc_core::scene::style::drawable::Drawable;
use arc_core::scene::ui::layout::spacer::Spacer;
use arc_core::scene::ui::layout::table::Table;
use arc_core::struct_::seq::Seq;
use arc_core::util::align::Align;

const GOLDEN: &str = include_str!("../../../oracle/golden/TableOracle.txt");

thread_local! {
    static OUT: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn p(s: String) {
    OUT.with(|o| o.borrow_mut().push(s));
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

fn sp(w: f32, h: f32) -> Rc<Spacer> {
    Spacer::new(Rc::new(move || w), Rc::new(move || h))
}

fn dump(label: &str, t: &Rc<Table>) {
    t.validate();
    p(format!(
        "{label} table {}x{} min {}x{} pref {}x{} rows {} cols {}",
        f(t.get_width()),
        f(t.get_height()),
        f(t.get_min_width()),
        f(t.get_min_height()),
        f(t.get_pref_width()),
        f(t.get_pref_height()),
        t.get_rows(),
        t.get_columns()
    ));
    let cells: Vec<_> = t.get_cells().iter().cloned().collect();
    for (i, c) in cells.iter().enumerate() {
        let desc = match c.element() {
            None => "empty".to_string(),
            Some(e) => format!("{},{} {}x{}", f(e.x()), f(e.y()), f(e.get_width()), f(e.get_height())),
        };
        p(format!("  cell{i} {desc} end={}", c.is_end_row()));
    }
}

#[test]
fn oracle_table() {
    Core::set_app(Box::new(DesktopApp::default()));
    Core::set_graphics(Box::new(MockGraphics::new()));

    let t = Table::create();
    t.add(sp(30.0, 20.0)).pad(5.0);
    t.add(sp(10.0, 10.0)).expand_x().fill_x();
    t.row();
    t.add(sp(50.0, 5.0)).colspan(2).left();
    t.row();
    t.add(sp(15.0, 15.0)).uniform();
    t.add(sp(25.0, 5.0)).uniform().grow_y();
    t.set_size(200.0, 150.0);
    dump("basic", &t);
    t.set_size(40.0, 30.0);
    dump("small", &t);

    let m = Table::create();
    let bg = Rc::new(BaseDrawable::new());
    bg.set_left_width(3.0);
    bg.set_right_width(4.0);
    bg.set_top_height(5.0);
    bg.set_bottom_height(6.0);
    bg.set_min_width(120.0);
    bg.set_min_height(10.0);
    m.background(Some(bg));
    m.add(sp(20.0, 20.0)).size_wh(33.0, 11.0).bottom().right();
    m.add(sp(7.0, 9.0)).min_width(40.0).max_height(4.0);
    m.add_empty().grow_x();
    m.row();
    m.add(sp(1.0, 1.0)).colspan(3).fill_xy(0.5, 1.0).expand_y();
    m.set_size(300.0, 100.0);
    m.align(Align::bottomRight);
    dump("margin", &m);
    m.margin_left(10.0).margin_top(2.0);
    m.invalidate();
    dump("margin2", &m);
    m.set_round(false);
    m.align(Align::center);
    m.set_size(301.0, 101.0);
    dump("noround", &m);
    p(format!("row at 20 {} at 80 {}", m.get_row(20.0), m.get_row(80.0)));

    let n = Table::create();
    n.defaults().pad(2.0).left();
    let inner = Table::create();
    inner.add(sp(10.0, 10.0)).pad(1.0);
    inner.add(sp(12.0, 3.0));
    n.add(inner.clone()).grow_x();
    n.add(sp(5.0, 50.0)).colspan(1);
    n.row();
    n.add(sp(70.0, 3.0)).colspan(2).expand_x();
    n.pack();
    dump("nested", &n);
    dump("inner", &inner);

    let u = Table::create();
    for i in 0..7 {
        u.add(sp((i * 3 + 1) as f32, (10 - i) as f32)).uniform_x().fill_x();
        if i % 3 == 2 {
            u.row();
        }
    }
    u.set_size(90.0, 70.0);
    dump("uniform", &u);
    u.clear_children();
    dump("cleared", &u);
    u.add(sp(4.0, 4.0));
    u.reset();
    u.add(sp(6.0, 6.0)).pad_left(3.0);
    u.set_size(20.0, 20.0);
    dump("reset", &u);

    let out = OUT.with(|o| o.borrow().clone());
    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
}
