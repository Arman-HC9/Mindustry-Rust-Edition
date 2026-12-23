// port of: Mindustry-160.8/core/src/mindustry/editor/WaveGraph.java

//! Port notes: the Java fields are in a shared state.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::glyph_layout::GlyphLayout;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::input::key_code::KeyCode;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::scene::element::{new_element, Element, ElementExt, ElementVt};
use arc_core::scene::event::element_gesture_listener::{ElementGestureListener, ElementGestureListenerT};
use arc_core::scene::event::input_event::InputEvent;
use arc_core::scene::event::input_listener::InputListener;
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::ui::button::Button;
use arc_core::scene::ui::button_group::ButtonGroup;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::align::Align;
use arc_core::util::scaling::Scaling;
use arc_core::util::tmp::Tmp;

use crate::ctype::unlockable_content::UnlockableExt;
use crate::game::spawn_group::SpawnGroup;
use crate::gen_::Tex;
use crate::type_::unit_type::UnitTypeT;
use crate::ui::fonts::Fonts;
use crate::ui::styles::Styles;
use crate::vars::Vars;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Counts,
    Totals,
    Health,
}

impl Mode {
    const ALL: [Mode; 3] = [Mode::Counts, Mode::Totals, Mode::Health];

    fn name(self) -> &'static str {
        match self {
            Mode::Counts => "counts",
            Mode::Totals => "totals",
            Mode::Health => "health",
        }
    }
}

struct State {
    groups: RefCell<Vec<SpawnGroup>>,

    mode: Cell<Mode>,
    values: RefCell<Vec<Vec<i32>>>,
    used: RefCell<Vec<&'static dyn UnitTypeT>>,
    max: Cell<i32>,
    max_total: Cell<i32>,
    max_health: Cell<f32>,
    colors: RefCell<Option<Rc<Table>>>,
    hidden: RefCell<Vec<&'static dyn UnitTypeT>>,

    pan: Cell<f32>,
    zoom: Cell<f32>,
    from: Cell<i32>,
    to: Cell<i32>,
    last_from: Cell<i32>,
    last_to: Cell<i32>,
    last_zoom: Cell<f32>,

    default_space: f32,
    points: RefCell<Vec<f32>>,
}

fn same(a: &dyn UnitTypeT, b: &dyn UnitTypeT) -> bool {
    std::ptr::addr_eq(a as *const dyn UnitTypeT, b as *const dyn UnitTypeT)
}

fn contains(list: &[&'static dyn UnitTypeT], t: &dyn UnitTypeT) -> bool {
    list.iter().any(|x| same(*x, t))
}

/// `WaveGraph`
pub struct WaveGraph {
    table: Table,
    s: Rc<State>,
}

arc_core::impl_element!(WaveGraph, table, WaveGraph::VT);

impl WaveGraph {
    const VT: ElementVt = ElementVt { class_name: "mindustry.editor.WaveGraph", ..Table::VT };

    /// `new WaveGraph()`
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> Rc<WaveGraph> {
        let s = Rc::new(State {
            groups: RefCell::new(Vec::new()),
            mode: Cell::new(Mode::Counts),
            values: RefCell::new(Vec::new()),
            used: RefCell::new(Vec::new()),
            max: Cell::new(0),
            max_total: Cell::new(0),
            max_health: Cell::new(0.0),
            colors: RefCell::new(None),
            hidden: RefCell::new(Vec::new()),
            pan: Cell::new(0.0),
            zoom: Cell::new(1.0),
            from: Cell::new(0),
            to: Cell::new(20),
            last_from: Cell::new(-1),
            last_to: Cell::new(-1),
            last_zoom: Cell::new(-1.0),
            default_space: Scl::scl(40.0),
            points: RefCell::new(Vec::with_capacity(40)),
        });
        let this = new_element(WaveGraph { table: Table::new(), s: s.clone() });
        Table::init(&*this);
        let table = &this.table;

        table.set_background(Some(Tex::pane()));

        {
            let s = s.clone();
            table.scrolled(move |scroll| {
                s.zoom.set(s.zoom.get() - scroll * 2.0 / 10.0 * s.zoom.get());
                Self::clamp_zoom(&s);
            });
        }

        table.set_touchable(Touchable::enabled);
        table.add_listener(Rc::new(EnterScroll));

        table.add_listener(Rc::new_cyclic(|w: &Weak<Gestures>| Gestures {
            gesture: ElementGestureListener::new(w.clone() as Weak<dyn ElementGestureListenerT>),
            s: s.clone(),
        }));

        {
            let s = s.clone();
            let this_w = Rc::downgrade(&this);
            table
                .rect(Rc::new(move |x, y, width, height| {
                    if let Some(this) = this_w.upgrade() {
                        Self::draw_graph(&this, &s, x, y, width, height);
                    }
                }))
                .pad(4.0)
                .pad_bottom(10.0)
                .grow();
        }

        table.row();

        {
            let s = s.clone();
            table
                .table_cons(move |t| {
                    *s.colors.borrow_mut() = Some(t.clone());
                })
                .grow_x();
        }

        table.row();

        {
            let s = s.clone();
            table
                .table_cons(move |t| {
                    t.left();
                    let group = ButtonGroup::<Button>::new();

                    for m in Mode::ALL {
                        let (s1, s2) = (s.clone(), s.clone());
                        t.button_style(&format!("@wavemode.{}", m.name()), Styles::full_togglet(), Some(Rc::new(move || s1.mode.set(m))))
                            .group(&group)
                            .height(35.0)
                            .update(move |b| b.set_checked(m == s2.mode.get()))
                            .width(130.0);
                    }
                })
                .grow_x();
        }

        this
    }

    /// `groups`
    pub fn set_groups(&self, groups: Vec<SpawnGroup>) {
        *self.s.groups.borrow_mut() = groups;
    }

    fn clamp_zoom(s: &State) {
        s.zoom.set(Mathf::clamp(s.zoom.get(), 0.5 / Scl::scl(1.0), 40.0 / Scl::scl(1.0)));
    }

    fn line_point(s: &State, x: f32, y: f32) {
        let mut p = s.points.borrow_mut();
        p.push(x);
        p.push(y);
    }

    fn begin_line(s: &State) {
        s.points.borrow_mut().clear();
    }

    fn end_line(s: &State) {
        {
            let items = s.points.borrow();
            let n = items.len();
            if n >= 2 {
                let mut i = 0;
                while i + 2 < n {
                    Lines::line_cap(items[i], items[i + 1], items[i + 2], items[i + 3], false);
                    Fill::circle(items[i], items[i + 1], Lines::get_stroke() / 2.0);
                    i += 2;
                }
                Fill::circle(items[n - 2], items[n - 1], Lines::get_stroke());
            }
        }
        s.points.borrow_mut().clear();
    }

    fn draw_graph(this: &Rc<WaveGraph>, s: &Rc<State>, x: f32, y: f32, width: f32, height: f32) {
        let table = this;
        Lines::stroke(Scl::scl(3.0));
        let mut count_str = String::new();

        let mut mouse = Core::input().mouse();
        table.stage_to_local_coordinates(&mut mouse);

        let mut lay = GlyphLayout::new();
        let font = Fonts::outline();

        let max_y = match s.mode.get() {
            Mode::Counts => Self::next_step(s.max.get() as f32),
            Mode::Health => Self::next_step(s.max_health.get() as i32 as f32),
            Mode::Totals => Self::next_step(s.max_total.get() as f32),
        };

        lay.set_text(&font, "1");

        let zoom = s.zoom.get();
        let spacing = zoom * s.default_space;
        s.pan.set(s.pan.get().max((width / 2.0) / zoom - s.default_space));

        let fh = lay.height;
        let (offset_x, offset_y) = (0.0, Scl::scl(22.0) + fh + Scl::scl(5.0));
        let graph_x = x + offset_x - s.pan.get() * zoom + width / 2.0;
        let graph_y = y + offset_y;
        let graph_w = width - offset_x;
        let graph_h = height - offset_y;

        let left = (x - graph_x) / spacing;
        let right = (x + width - graph_x) / spacing;

        s.from.set(left as i32 - 1);
        s.to.set(right as i32 + 1);

        if s.last_from.get() != s.from.get() || s.last_to.get() != s.to.get() {
            Self::rebuild_state(this, s);
        }

        s.last_from.set(s.from.get());
        s.last_to.set(s.to.get());

        if !table.clip_begin(x + offset_x, y + offset_y, graph_w, graph_h) {
            return;
        }

        let from = s.from.get();
        let mut selcol = if Rect::contains_point_static(x, y, width, height, mouse.x, mouse.y) { Mathf::round((mouse.x - graph_x - (from as f32 * spacing)) / spacing) } else { -1 };
        if selcol + from <= -1 {
            selcol = -1;
        }

        let values = s.values.borrow();
        let used = s.used.borrow().clone();
        let parent_alpha = table.parent_alpha();

        match s.mode.get() {
            Mode::Counts => {
                for ty in used.iter() {
                    Draw::color_c(&Self::color(*ty));
                    Draw::alpha(parent_alpha);

                    Self::begin_line(s);

                    for (i, row) in values.iter().enumerate() {
                        let val = row[ty.id.get() as usize];
                        let cx = graph_x + (i as i32 + from) as f32 * spacing;
                        let cy = graph_y + val as f32 * graph_h / max_y as f32;
                        Self::line_point(s, cx, cy);
                    }

                    Self::end_line(s);
                }
            }
            Mode::Totals => {
                Self::begin_line(s);

                Draw::color_c(&crate::graphics::pal::Pal::accent);
                for (i, row) in values.iter().enumerate() {
                    let sum: i32 = used.iter().map(|ty| row[ty.id.get() as usize]).sum();

                    let cx = graph_x + (i as i32 + from) as f32 * spacing;
                    let cy = graph_y + sum as f32 * graph_h / max_y as f32;
                    Self::line_point(s, cx, cy);
                }

                Self::end_line(s);
            }
            Mode::Health => {
                Self::begin_line(s);

                Draw::color_c(&crate::graphics::pal::Pal::health);
                for (i, row) in values.iter().enumerate() {
                    let mut sum = 0.0;
                    for ty in used.iter() {
                        sum += ty.health.get() * row[ty.id.get() as usize] as f32;
                    }

                    let cx = graph_x + (i as i32 + from) as f32 * spacing;
                    let cy = graph_y + sum * graph_h / max_y as f32;
                    Self::line_point(s, cx, cy);
                }

                Self::end_line(s);
            }
        }

        if selcol >= 0 && (selcol as usize) < values.len() {
            Draw::color_rgba(1.0, 0.0, 0.0, 0.2);
            Fill::crect((selcol + from) as f32 * spacing + graph_x - spacing / 2.0, graph_y, spacing, graph_h);
            Draw::color();
            font.get_data().set_scale(1.5);
            for ty in used.iter() {
                let amount = values[Mathf::clamp_int(selcol, 0, values.len() as i32 - 1) as usize][ty.id.get() as usize];
                if amount > 0 {
                    count_str.push_str(&format!("{} {}\n", ty.emoji(), amount));
                }
            }
            let pad = Scl::scl(5.0);
            font.draw(&count_str, (selcol + from) as f32 * spacing + graph_x - spacing / 2.0 + pad, graph_y + graph_h - pad);
            font.get_data().set_scale(1.0);
        }

        table.clip_end();

        // how many numbers can fit here
        let total_marks = Mathf::clamp(max_y as f32, 1.0, 10.0);

        let mark_space = 1.max(Mathf::ceil(max_y as f32 / total_marks));

        Draw::color_c(&Color::lightGray);
        Draw::alpha(0.1);

        let mut i = 0;
        while i < max_y {
            let cy = graph_y + i as f32 * graph_h / max_y as f32;
            let cx = x;

            Lines::line(cx, cy, cx + graph_w, cy);

            lay.set_text(&font, &i.to_string());

            font.draw_align(&i.to_string(), cx, cy + lay.height / 2.0, Align::left);
            i += mark_space;
        }
        Draw::alpha(1.0);

        let len = Scl::scl(4.0);
        font.set_color(&Color::lightGray);

        for i in 0..values.len() as i32 {
            let cy = y + fh;
            let cx = graph_x + spacing * (i + from) as f32;

            if cx >= x + offset_x && cx <= x + offset_x + graph_w {
                Lines::line(cx, cy, cx, cy + len);
            }
            if i == selcol {
                font.draw_align(&(i + from + 1).to_string(), cx, cy - Scl::scl(2.0), Align::center);
            }
        }
        font.set_color(&Color::white);

        Draw::reset();
    }

    /// `rebuild()`
    pub fn rebuild(this: &Rc<WaveGraph>) {
        Self::rebuild_state(this, &this.s);
    }

    fn rebuild_state(this: &Rc<WaveGraph>, s: &Rc<State>) {
        let units = Vars::content().units();
        let (from, to) = (s.from.get(), s.to.get());
        let mut values = vec![vec![0; units.len()]; (to - from + 1).max(0) as usize];
        let mut used: Vec<&'static dyn UnitTypeT> = Vec::new();
        s.max.set(1);
        s.max_total.set(1);
        s.max_health.set(1.0);

        for i in from..=to {
            let index = (i - from) as usize;
            let mut healthsum = 0.0f32;
            let mut sum = 0;

            for spawn in s.groups.borrow_mut().iter_mut() {
                let spawned = spawn.get_spawned(i);
                let ty = spawn.unit_type();
                values[index][ty.id.get() as usize] += spawned;
                if spawned > 0 && !contains(&used, ty) {
                    used.push(ty);
                }
                s.max.set(s.max.get().max(values[index][ty.id.get() as usize]));
                healthsum += spawned as f32 * ty.health.get();
                sum += spawned;
            }
            s.max_total.set(s.max_total.get().max(sum));
            s.max_health.set(s.max_health.get().max(healthsum));
        }

        *s.values.borrow_mut() = values;

        used.sort_by_key(|t| t.id.get());

        let used_copy = used.clone();
        *s.used.borrow_mut() = used;

        let Some(colors) = s.colors.borrow().clone() else { return };
        colors.clear();
        colors.left();
        {
            let (s1, s2, uc) = (s.clone(), s.clone(), used_copy.clone());
            colors
                .button_style(
                    "@waves.units.hide",
                    Styles::flatt(),
                    Some(Rc::new(move || {
                        if s1.hidden.borrow().len() == uc.len() {
                            s1.hidden.borrow_mut().clear();
                        } else {
                            let mut h = s1.hidden.borrow_mut();
                            for t in uc.iter() {
                                if !contains(&h, *t) {
                                    h.push(*t);
                                }
                            }
                        }

                        Self::refresh_used(&s1, &uc);
                    })),
                )
                .update({
                    let uc = used_copy.clone();
                    move |b| b.set_text(if s2.hidden.borrow().len() == uc.len() { "@waves.units.show" } else { "@waves.units.hide" })
                })
                .height(32.0)
                .width(130.0);
        }
        {
            let (s1, uc) = (s.clone(), used_copy.clone());
            colors
                .pane_cons(move |t| {
                    t.left();
                    for ty in uc.clone() {
                        let (s2, s3, uc2) = (s1.clone(), s1.clone(), uc.clone());
                        t.button_cons_style(
                            move |b| {
                                let tcolor = Self::color(ty).cpy();
                                let bw = Rc::downgrade(b);
                                let bw2 = bw.clone();
                                let img = b.image_empty().size(32.0).update(move |i| {
                                    let checked = bw.upgrade().is_some_and(|b| b.is_checked());
                                    i.set_color(&if checked { let mut c = tcolor; c.mul_f(0.5); c } else { tcolor });
                                });
                                img.get().act(1.0);
                                if let Some(icon) = ty.ui_icon.borrow().clone() {
                                    let im = b
                                        .image_region(&icon)
                                        .size(32.0)
                                        .scaling(Scaling::fit)
                                        .pad_right(20.0)
                                        .update(move |i| i.set_color(&if bw2.upgrade().is_some_and(|b| b.is_checked()) { Color::gray } else { Color::white }));
                                    im.get().act(1.0);
                                }
                                b.margin(0.0);
                            },
                            Rc::new(Styles::full_togglet().button.clone()),
                            Rc::new(move || {
                                {
                                    let mut h = s2.hidden.borrow_mut();
                                    if contains(&h, ty) {
                                        h.retain(|x| !same(*x, ty));
                                    } else {
                                        h.push(ty);
                                    }
                                }
                                Self::refresh_used(&s2, &uc2);
                            }),
                        )
                        .update(move |b| b.set_checked(contains(&s3.hidden.borrow(), ty)));
                    }
                })
                .scroll_y(false);
        }

        colors.act(0.000001);

        let hidden = s.hidden.borrow().clone();
        s.used.borrow_mut().retain(|t| !contains(&hidden, *t));
        let _ = this;
    }

    /// `used.clear(); used.addAll(usedCopy); for(UnitType o : hidden) used.remove(o);`
    fn refresh_used(s: &State, used_copy: &[&'static dyn UnitTypeT]) {
        let hidden = s.hidden.borrow().clone();
        *s.used.borrow_mut() = used_copy.iter().copied().filter(|t| !contains(&hidden, *t)).collect();
    }

    /// `color(UnitType type)`
    fn color(ty: &dyn UnitTypeT) -> Color {
        let c = Tmp::c1();
        c.from_hsv(ty.id.get() as f32 / Vars::content().units().len() as f32 * 360.0, 0.7, 1.0);
        *c
    }

    /// `nextStep(float value)`
    fn next_step(value: f32) -> i32 {
        let mut order = 1;
        while (order as f32) < value {
            if (order * 2) as f32 > value {
                return order * 2;
            }
            if (order * 5) as f32 > value {
                return order * 5;
            }
            if (order * 10) as f32 > value {
                return order * 10;
            }
            order *= 10;
        }
        order
    }
}

/// `new InputListener(){ enter(...) }`
struct EnterScroll;

impl InputListener for EnterScroll {
    fn enter(&self, event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _from: Option<&Rc<dyn Element>>) {
        if let Some(l) = event.base.listener() {
            l.request_scroll();
        }
    }
}

/// `new ElementGestureListener(){ pan, zoom, touchUp }`
struct Gestures {
    gesture: ElementGestureListener,
    s: Rc<State>,
}

impl ElementGestureListenerT for Gestures {
    fn gesture(&self) -> &ElementGestureListener {
        &self.gesture
    }

    fn pan(&self, _event: &InputEvent, _x: f32, _y: f32, delta_x: f32, _delta_y: f32) {
        self.s.pan.set(self.s.pan.get() - delta_x / self.s.zoom.get());
    }

    fn zoom(&self, _event: &InputEvent, initial_distance: f32, distance: f32) {
        if self.s.last_zoom.get() < 0.0 {
            self.s.last_zoom.set(self.s.zoom.get());
        }

        self.s.zoom.set(distance / initial_distance * self.s.last_zoom.get());
        WaveGraph::clamp_zoom(&self.s);
    }

    fn touch_up(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) {
        self.s.last_zoom.set(self.s.zoom.get());
    }
}

arc_core::element_gesture_listener_impl!(Gestures);

#[allow(dead_code)]
fn _unused(_: &Vec2) {}
