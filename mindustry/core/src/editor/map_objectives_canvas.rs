// port of: Mindustry-160.8/core/src/mindustry/editor/MapObjectivesCanvas.java

// Deviation: `Connector.isPressed()/isOver()` are overridden in Java; here they are not virtual in `arc.scene.ui.Button`, so the
// connector is only highlighted by its own click listener while a connection is dragged.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::input::key_code::KeyCode;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::rt::reflect::Obj;
use arc_core::scene::element::{new_element, Element, ElementExt, ElementRef, ElementVt};
use arc_core::scene::event::element_gesture_listener::{ElementGestureListener, ElementGestureListenerT};
use arc_core::scene::event::input_event::InputEvent;
use arc_core::scene::event::input_listener::InputListener;
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::ui::button::{Button, ButtonStyle, ButtonVt};
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::layout::widget_group::WidgetGroup;
use arc_core::util::align::Align;
use arc_core::util::time::Time;

use crate::game::map_objectives::with_objective;
use crate::gen_::{Icon, Tex};
use crate::graphics::pal::Pal;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

pub const objWidth: i32 = 5;
pub const objHeight: i32 = 2;
pub const bounds: i32 = 100;

fn overlaps(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> bool {
    a.0 < b.0 + b.2 && a.0 + a.2 > b.0 && a.1 < b.1 + b.3 && a.1 + a.3 > b.1
}

/// `MapObjectivesCanvas`
pub struct MapObjectivesCanvas {
    pub group: WidgetGroup,
    pub unit_size: f32,
    pub objectives: RefCell<Vec<Obj>>,
    pub tilemap: RefCell<Option<Rc<ObjectiveTilemap>>>,
    pub query: RefCell<Option<Obj>>,
    pressed: Cell<bool>,
    visual_pressed: Cell<i64>,
    query_x: Cell<i32>,
    query_y: Cell<i32>,
}

impl std::ops::Deref for MapObjectivesCanvas {
    type Target = WidgetGroup;

    fn deref(&self) -> &WidgetGroup {
        &self.group
    }
}

arc_core::impl_element!(MapObjectivesCanvas, group, MapObjectivesCanvas::VT);

struct CanvasCapture {
    canvas: Weak<MapObjectivesCanvas>,
}

impl InputListener for CanvasCapture {
    fn touch_down(&self, event: &InputEvent, _x: f32, _y: f32, _pointer: i32, button: KeyCode) -> bool {
        let Some(c) = self.canvas.upgrade() else { return false };
        if c.query.borrow().is_some() && button == KeyCode::mouseRight {
            c.stop_query();

            event.base.stop();
            true
        } else {
            false
        }
    }
}

struct CanvasGestures {
    gesture: ElementGestureListener,
    canvas: Weak<MapObjectivesCanvas>,
    press_pointer: Cell<i32>,
}

impl ElementGestureListenerT for CanvasGestures {
    fn gesture(&self) -> &ElementGestureListener {
        &self.gesture
    }

    fn pan(&self, _event: &InputEvent, _x: f32, _y: f32, delta_x: f32, delta_y: f32) {
        let Some(c) = self.canvas.upgrade() else { return };
        let tm = c.tilemap();
        if tm.moving.borrow().is_some() || tm.connecting.borrow().is_some() {
            return;
        }
        let us = c.unit_size;
        let b = tm.base();
        b.x.set(Mathf::clamp(b.x.get() + delta_x, -(bounds as f32) * us + c.get_width(), bounds as f32 * us));
        b.y.set(Mathf::clamp(b.y.get() + delta_y, -(bounds as f32) * us + c.get_height(), bounds as f32 * us));
    }

    fn tap(&self, _event: &InputEvent, x: f32, y: f32, _count: i32, _button: KeyCode) {
        let Some(c) = self.canvas.upgrade() else { return };
        if c.query.borrow().is_none() {
            return;
        }

        let mut pos = Vec2::new(x, y);
        arc_core::scene::group::Group::local_to_descendant_coordinates(&*c, &*c.tilemap(), &mut pos);
        c.query_x.set(Mathf::round((pos.x - objWidth as f32 * c.unit_size / 2.0) / c.unit_size));
        c.query_y.set(Mathf::floor((pos.y - c.unit_size) / c.unit_size));

        // In mobile, placing the query is done in a separate button.
        if !Vars::mobile() {
            c.place_query();
        }
    }

    fn touch_down(&self, _event: &InputEvent, _x: f32, _y: f32, pointer: i32, _button: KeyCode) {
        let Some(c) = self.canvas.upgrade() else { return };
        if self.press_pointer.get() != -1 {
            return;
        }
        self.press_pointer.set(pointer);
        c.pressed.set(true);
        c.visual_pressed.set(Time::millis() + 100);
    }

    fn touch_up(&self, _event: &InputEvent, _x: f32, _y: f32, pointer: i32, _button: KeyCode) {
        let Some(c) = self.canvas.upgrade() else { return };
        if pointer == self.press_pointer.get() {
            self.press_pointer.set(-1);
            c.pressed.set(false);
        }
    }
}

arc_core::element_gesture_listener_impl!(CanvasGestures);

impl MapObjectivesCanvas {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.editor.MapObjectivesCanvas", ..WidgetGroup::VT };

    /// `new MapObjectivesCanvas()`
    pub fn new() -> Rc<MapObjectivesCanvas> {
        let this = new_element(MapObjectivesCanvas {
            group: WidgetGroup::new(),
            unit_size: Scl::scl(48.0),
            objectives: RefCell::new(Vec::new()),
            tilemap: RefCell::new(None),
            query: RefCell::new(None),
            pressed: Cell::new(false),
            visual_pressed: Cell::new(0),
            query_x: Cell::new(-objWidth),
            query_y: Cell::new(-objHeight),
        });
        this.set_fill_parent(true);
        let tilemap = ObjectiveTilemap::new(&this);
        this.add_child(tilemap.clone());
        *this.tilemap.borrow_mut() = Some(tilemap);

        this.add_capture_listener(Rc::new(CanvasCapture { canvas: Rc::downgrade(&this) }));
        let cw = Rc::downgrade(&this);
        this.add_capture_listener(Rc::new_cyclic(|w: &Weak<CanvasGestures>| CanvasGestures {
            gesture: ElementGestureListener::new(w.clone() as Weak<dyn ElementGestureListenerT>),
            canvas: cw.clone(),
            press_pointer: Cell::new(-1),
        }));

        this
    }

    /// the tilemap
    pub fn tilemap(&self) -> Rc<ObjectiveTilemap> {
        self.tilemap.borrow().clone().expect("tilemap")
    }

    /// `clearObjectives()`
    pub fn clear_objectives(&self) {
        self.stop_query();
        self.tilemap().clear_tiles();
        self.tilemap().base().x.set(0.0);
        self.tilemap().base().y.set(0.0);
    }

    /// `stopQuery()`
    pub fn stop_query(&self) {
        if self.query.borrow().is_none() {
            return;
        }
        *self.query.borrow_mut() = None;

        Core::graphics().restore_cursor();
    }

    /// `query(MapObjective obj)`
    pub fn query(&self, obj: Obj) {
        self.stop_query();
        *self.query.borrow_mut() = Some(obj);
    }

    /// `placeQuery()`
    pub fn place_query(&self) {
        let q = self.query.borrow().clone();
        if let Some(q) = q {
            if self.tilemap().create_tile(self.query_x.get(), self.query_y.get(), &q) {
                self.objectives.borrow_mut().push(q);
                self.stop_query();
            }
        }
    }

    /// `isQuerying()`
    pub fn is_querying(&self) -> bool {
        self.query.borrow().is_some()
    }

    /// `isVisualPressed()`
    pub fn is_visual_pressed(&self) -> bool {
        self.pressed.get() || self.visual_pressed.get() > Time::millis()
    }
}

/// `MapObjectivesCanvas.ObjectiveTilemap`
pub struct ObjectiveTilemap {
    pub group: WidgetGroup,
    canvas: Weak<MapObjectivesCanvas>,
    /// The connector button that is being pressed.
    pub connecting: RefCell<Option<Rc<Connector>>>,
    /// The current tile that is being moved.
    pub moving: RefCell<Option<Rc<ObjectiveTile>>>,
    me: RefCell<Weak<ObjectiveTilemap>>,
}

impl std::ops::Deref for ObjectiveTilemap {
    type Target = WidgetGroup;

    fn deref(&self) -> &WidgetGroup {
        &self.group
    }
}

arc_core::impl_element!(ObjectiveTilemap, group, ObjectiveTilemap::VT);

impl ObjectiveTilemap {
    pub const VT: ElementVt = ElementVt {
        class_name: "mindustry.editor.MapObjectivesCanvas$ObjectiveTilemap",
        draw: Self::draw,
        get_pref_width: |_| bounds as f32 * Scl::scl(48.0),
        get_pref_height: |_| bounds as f32 * Scl::scl(48.0),
        ..WidgetGroup::VT
    };

    fn new(canvas: &Rc<MapObjectivesCanvas>) -> Rc<ObjectiveTilemap> {
        let this = new_element(ObjectiveTilemap { group: WidgetGroup::new(), canvas: Rc::downgrade(canvas), connecting: RefCell::new(None), moving: RefCell::new(None), me: RefCell::new(Weak::new()) });
        *this.me.borrow_mut() = Rc::downgrade(&this);
        this.set_transform(false);
        this.set_size(this.get_pref_width(), this.get_pref_height());
        let cw = Rc::downgrade(canvas);
        this.touchable_by(Rc::new(move || if cw.upgrade().is_some_and(|c| c.is_querying()) { Touchable::disabled } else { Touchable::childrenOnly }));
        this
    }

    fn canvas(&self) -> Rc<MapObjectivesCanvas> {
        self.canvas.upgrade().expect("canvas")
    }

    fn tiles(&self) -> Vec<Rc<ObjectiveTile>> {
        self.get_children().iter().filter_map(ObjectiveTile::from_ref).collect()
    }

    fn draw(this: &dyn Element) {
        let s = this.find_class::<ObjectiveTilemap>().expect("ObjectiveTilemap");
        let canvas = s.canvas();
        let us = canvas.unit_size;
        this.validate();
        let (px, py, width, height) = (this.base().x.get(), this.base().y.get(), this.get_width(), this.get_height());
        let parent_alpha = this.base().parent_alpha.get();
        let min_x = Mathf::floor((px - width - 1.0) / us).max(-bounds);
        let min_y = Mathf::floor((py - height - 1.0) / us).max(-bounds);
        let max_x = Mathf::ceil((px + width + 1.0) / us).min(bounds);
        let max_y = Mathf::ceil((py + height + 1.0) / us).min(bounds);
        let (prog_x, prog_y) = (px % us, py % us);

        Lines::stroke(3.0);
        Draw::color_ca(&Pal::darkestGray, parent_alpha);

        for x in min_x..=max_x {
            Lines::line(prog_x + x as f32 * us, min_y as f32 * us, prog_x + x as f32 * us, max_y as f32 * us);
        }
        for y in min_y..=max_y {
            Lines::line(min_x as f32 * us, prog_y + y as f32 * us, max_x as f32 * us, prog_y + y as f32 * us);
        }

        if canvas.is_querying() {
            let (tx, ty);
            if Vars::mobile() {
                tx = canvas.query_x.get();
                ty = canvas.query_y.get();
            } else {
                let mut pos = Core::input().mouse();
                this.screen_to_local_coordinates(&mut pos);
                tx = Mathf::round((pos.x - objWidth as f32 * us / 2.0) / us);
                ty = Mathf::floor((pos.y - us) / us);
            }

            Lines::stroke(4.0);
            Draw::color_ca(
                &if canvas.is_visual_pressed() {
                    Pal::metalGrayDark
                } else if s.valid_place(tx, ty, None) {
                    Pal::accent
                } else {
                    Pal::remove
                },
                parent_alpha,
            );

            Lines::rect(px + tx as f32 * us, py + ty as f32 * us, objWidth as f32 * us, objHeight as f32 * us);
        }

        let moving = s.moving.borrow().clone();
        if let Some(m) = &moving {
            let tx = Mathf::round(m.base().x.get() / us);
            let ty = Mathf::round(m.base().y.get() / us);
            let x = px + tx as f32 * us;
            let y = py + ty as f32 * us;

            Draw::color_ca(&if s.valid_place(tx, ty, Some(m)) { Pal::accent } else { Pal::remove }, 0.5 * parent_alpha);

            Fill::crect(x, y, objWidth as f32 * us, objHeight as f32 * us);
        }

        Draw::reset();
        (WidgetGroup::VT.draw)(this);

        Draw::reset();
        let tiles = s.tiles();

        let mut con_target: Option<Rc<Connector>> = None;
        let connecting = s.connecting.borrow().clone();
        if let Some(c) = &connecting {
            let mut pos = Vec2::new(c.point_x.get(), c.point_y.get());
            c.local_to_ascendant_coordinates(Some(this), &mut pos);
            if let Some(hit) = this.hit(pos.x, pos.y, true) {
                if let Some(con) = Connector::from_ref(&hit) {
                    if c.can_connect_to(&con) {
                        con_target = Some(con);
                    }
                }
            }
        }

        let mut removing = false;
        for tile in &tiles {
            let parents = with_objective(&tile.obj, |o| o.parents().clone()).unwrap_or_default();
            for parent in parents {
                let Some(parent_tile) = tiles.iter().find(|t| Rc::ptr_eq(&t.obj, &parent)) else { continue };

                let con_from = parent_tile.con_children();
                let con_to = tile.con_parent();

                if let (Some(target), Some(c)) = (&con_target, &connecting) {
                    if (c.find_parent && Rc::ptr_eq(c, &con_to) && Rc::ptr_eq(target, &con_from)) || (!c.find_parent && Rc::ptr_eq(c, &con_from) && Rc::ptr_eq(target, &con_to)) {
                        removing = true;
                        continue;
                    }
                }

                let mut from = Vec2::new(con_from.get_width() / 2.0, con_from.get_height() / 2.0);
                con_from.local_to_ascendant_coordinates(Some(this), &mut from);
                let mut to = Vec2::new(con_to.get_width() / 2.0, con_to.get_height() / 2.0);
                con_to.local_to_ascendant_coordinates(Some(this), &mut to);

                Self::draw_curve(parent_alpha, false, from.x + px, from.y + py, to.x + px, to.y + py);
            }
        }

        if let Some(c) = &connecting {
            let mut mouse = match &con_target {
                None => Vec2::new(c.point_x.get(), c.point_y.get()),
                Some(t) => Vec2::new(t.get_width() / 2.0, t.get_height() / 2.0),
            };
            match &con_target {
                None => c.local_to_ascendant_coordinates(Some(this), &mut mouse),
                Some(t) => t.local_to_ascendant_coordinates(Some(this), &mut mouse),
            };
            mouse.add_xy(px, py);
            let mut anchor = Vec2::new(c.get_width() / 2.0, c.get_height() / 2.0);
            c.local_to_ascendant_coordinates(Some(this), &mut anchor);
            anchor.add_xy(px, py);

            let (from, to) = if c.find_parent { (mouse, anchor) } else { (anchor, mouse) };

            Self::draw_curve(parent_alpha, removing, from.x, from.y, to.x, to.y);
        }

        Draw::reset();
    }

    fn draw_curve(parent_alpha: f32, remove: bool, x1: f32, y1: f32, x2: f32, y2: f32) {
        Lines::stroke(4.0);
        Draw::color_ca(&if remove { Pal::remove } else { Pal::accent }, parent_alpha);

        Fill::square_rot(x1, y1, 8.0, 45.0);
        Fill::square_rot(x2, y2, 8.0, 45.0);

        let dist = (x1 - x2).abs() / 2.0;
        let cx1 = x1 + dist;
        let cx2 = x2 - dist;

        if Mathf::equal_tol(y1, y2, 0.1) {
            Lines::line(x1, y1, x2, y2);
        } else {
            Lines::curve(x1, y1, cx1, y1, cx2, y2, x2, y2, 4.max((Mathf::dst(x1, y1, x2, y2) / 4.0) as i32));
        }

        let progress = (Time::get().time % (60.0 * 4.0)) / (60.0 * 4.0);

        let t2 = progress * progress;
        let t3 = progress * t2;
        let t1 = 1.0 - progress;
        let t13 = t1 * t1 * t1;
        let kx1 = t13 * x1 + 3.0 * progress * t1 * t1 * cx1 + 3.0 * t2 * t1 * cx2 + t3 * x2;
        let ky1 = t13 * y1 + 3.0 * progress * t1 * t1 * y1 + 3.0 * t2 * t1 * y2 + t3 * y2;

        Fill::circle(kx1, ky1, 6.0);

        Draw::reset();
    }

    /// `validPlace(int x, int y, ObjectiveTile ignore)`
    pub fn valid_place(&self, x: i32, y: i32, ignore: Option<&Rc<ObjectiveTile>>) -> bool {
        let r1 = (x as f32 + 0.001, y as f32 + 0.001, objWidth as f32 - 0.002, objHeight as f32 - 0.002);

        let b = bounds as f32;
        let (bx, by, bw, bh) = (-b, -b, b * 2.0, b * 2.0);
        if !(r1.0 >= bx && r1.1 >= by && r1.0 + r1.2 <= bx + bw && r1.1 + r1.3 <= by + bh) {
            return false;
        }

        for tile in self.tiles() {
            if ignore.is_some_and(|i| Rc::ptr_eq(i, &tile)) {
                continue;
            }
            let (ex, ey) = with_objective(&tile.obj, |o| {
                let (a, b) = o.editor();
                (*a, *b)
            })
            .unwrap_or((0, 0));
            if overlaps((ex as f32, ey as f32, objWidth as f32, objHeight as f32), r1) {
                return false;
            }
        }

        true
    }

    /// `createTile(MapObjective obj)`
    pub fn create_tile_obj(&self, obj: &Obj) -> bool {
        let (x, y) = with_objective(obj, |o| {
            let (a, b) = o.editor();
            (*a, *b)
        })
        .unwrap_or((0, 0));
        self.create_tile(x, y, obj)
    }

    /// `createTile(int x, int y, MapObjective obj)`
    pub fn create_tile(&self, x: i32, y: i32, obj: &Obj) -> bool {
        self.create_tile_force(x, y, obj, false)
    }

    /// `createTile(int x, int y, MapObjective obj, boolean force)`
    pub fn create_tile_force(&self, x: i32, y: i32, obj: &Obj, force: bool) -> bool {
        if !force && !self.valid_place(x, y, None) {
            return false;
        }

        let tile = ObjectiveTile::new(&self.canvas(), self, obj, x, y);
        tile.pack();

        self.add_child(tile);

        true
    }

    /// `moveTile(ObjectiveTile tile, int newX, int newY)`
    pub fn move_tile(&self, tile: &Rc<ObjectiveTile>, new_x: i32, new_y: i32) -> bool {
        if !self.valid_place(new_x, new_y, Some(tile)) {
            return false;
        }

        tile.pos(new_x, new_y);

        true
    }

    /// `removeTile(ObjectiveTile tile)`
    pub fn remove_tile(&self, tile: &Rc<ObjectiveTile>) {
        if !tile.is_descendant_of(self) {
            return;
        }
        tile.remove();
    }

    /// `clearTiles()`
    pub fn clear_tiles(&self) {
        self.clear_children();
    }
}

/// `MapObjectivesCanvas.ObjectiveTilemap.ObjectiveTile`
pub struct ObjectiveTile {
    pub table: Table,
    pub obj: Obj,
    canvas: Weak<MapObjectivesCanvas>,
    tilemap: Weak<ObjectiveTilemap>,
    me: RefCell<Weak<ObjectiveTile>>,
    con_parent: RefCell<Option<Rc<Connector>>>,
    con_children: RefCell<Option<Rc<Connector>>>,
}

impl std::ops::Deref for ObjectiveTile {
    type Target = Table;

    fn deref(&self) -> &Table {
        &self.table
    }
}

arc_core::impl_element!(ObjectiveTile, table, ObjectiveTile::VT);

struct Mover {
    tile: Weak<ObjectiveTile>,
    prev_x: Cell<i32>,
    prev_y: Cell<i32>,
    last_x: Cell<f32>,
    last_y: Cell<f32>,
}

impl InputListener for Mover {
    fn touch_down(&self, event: &InputEvent, x: f32, y: f32, _pointer: i32, _button: KeyCode) -> bool {
        let Some(tile) = self.tile.upgrade() else { return false };
        let Some(tm) = tile.tilemap.upgrade() else { return false };
        if tm.moving.borrow().is_some() {
            return false;
        }
        *tm.moving.borrow_mut() = Some(tile.clone());
        tile.to_front();

        let (ex, ey) = with_objective(&tile.obj, |o| {
            let (a, b) = o.editor();
            (*a, *b)
        })
        .unwrap_or((0, 0));
        self.prev_x.set(ex);
        self.prev_y.set(ey);

        // Convert to world pos first because the button gets dragged too.
        let mut pos = Vec2::new(x, y);
        if let Some(l) = event.base.listener() {
            l.local_to_stage_coordinates(&mut pos);
        }
        self.last_x.set(pos.x);
        self.last_y.set(pos.y);
        true
    }

    fn touch_dragged(&self, event: &InputEvent, x: f32, y: f32, _pointer: i32) {
        let Some(tile) = self.tile.upgrade() else { return };
        let mut pos = Vec2::new(x, y);
        if let Some(l) = event.base.listener() {
            l.local_to_stage_coordinates(&mut pos);
        }

        tile.move_by(pos.x - self.last_x.get(), pos.y - self.last_y.get());
        self.last_x.set(pos.x);
        self.last_y.set(pos.y);
    }

    fn touch_up(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) {
        let Some(tile) = self.tile.upgrade() else { return };
        let Some(tm) = tile.tilemap.upgrade() else { return };
        let us = tm.canvas().unit_size;
        if !tm.move_tile(&tile, Mathf::round(tile.base().x.get() / us), Mathf::round(tile.base().y.get() / us)) {
            tile.pos(self.prev_x.get(), self.prev_y.get());
        }
        *tm.moving.borrow_mut() = None;
    }
}

impl ObjectiveTile {
    pub const VT: ElementVt = ElementVt {
        class_name: "mindustry.editor.MapObjectivesCanvas$ObjectiveTilemap$ObjectiveTile",
        get_pref_width: |_| objWidth as f32 * Scl::scl(48.0),
        get_pref_height: |_| objHeight as f32 * Scl::scl(48.0),
        remove: Self::remove_tile,
        ..Table::VT
    };

    /// the tile behind an element reference
    pub fn from_ref(e: &ElementRef) -> Option<Rc<ObjectiveTile>> {
        e.find_class::<ObjectiveTile>().and_then(|x| x.me.borrow().upgrade())
    }

    fn new(canvas: &Rc<MapObjectivesCanvas>, tilemap: &ObjectiveTilemap, obj: &Obj, x: i32, y: i32) -> Rc<ObjectiveTile> {
        let tm_rc = tilemap.me.borrow().upgrade();
        let this = new_element(ObjectiveTile {
            table: Table::new(),
            obj: obj.clone(),
            canvas: Rc::downgrade(canvas),
            tilemap: tm_rc.as_ref().map_or_else(Weak::new, Rc::downgrade),
            me: RefCell::new(Weak::new()),
            con_parent: RefCell::new(None),
            con_children: RefCell::new(None),
        });
        Table::init(&*this);
        *this.me.borrow_mut() = Rc::downgrade(&this);
        let us = canvas.unit_size;
        this.set_transform(false);
        this.set_clip(false);

        let con_parent = Connector::new(true, &this, tm_rc.clone());
        this.add(con_parent.clone()).size_wh(us / Scl::scl(1.0), us * 2.0 / Scl::scl(1.0));
        *this.con_parent.borrow_mut() = Some(con_parent);

        let (tw, cw, objc) = (Rc::downgrade(&this), Rc::downgrade(canvas), obj.clone());
        let mover = Rc::new(Mover { tile: Rc::downgrade(&this), prev_x: Cell::new(0), prev_y: Cell::new(0), last_x: Cell::new(0.0), last_y: Cell::new(0.0) });
        let main = this.table_background_cons(Some(Tex::whiteui()), move |t| {
            let pad = (us / Scl::scl(1.0) - 32.0) / 2.0 - 4.0;
            t.margin(pad);
            t.set_touchable(Touchable::enabled);
            t.set_color(&Pal::gray);

            let type_name = crate::editor::map_objectives_dialog::type_name_of(&objc);
            t.label_wrap(&type_name).style_label(&Styles::outline_label()).left().grow().get().set_alignment(Align::left);

            t.row();

            let (tw, cw, objc) = (tw.clone(), cw.clone(), objc.clone());
            t.table_cons(move |b| {
                b.left().defaults().size(40.0);

                let objc2 = objc.clone();
                b.button_icon(Some(Icon::pencilSmall()), Some(Rc::new(move || {
                    let dialog = BaseDialog::new("@editor.objectives");
                    let objc3 = objc2.clone();
                    dialog.cont.pane_style_cons(Styles::no_bar_pane(), move |list| {
                        list.top().table_cons(move |e| {
                            e.margin(0.0);
                            crate::editor::map_objectives_dialog::build_object(e, &crate::editor::map_objectives_dialog::type_name_of(&objc3), &objc3);
                        })
                        .width((Core::graphics().get_width() as f32 * 0.95 / Scl::scl(1.0) - Scl::scl(20.0)).min(700.0))
                        .fill_y();
                    })
                    .grow();

                    dialog.add_close_button();
                    dialog.show();
                })));
                let (tw, _cw) = (tw.clone(), cw.clone());
                b.button_icon(Some(Icon::trashSmall()), Some(Rc::new(move || {
                    if let Some(t) = tw.upgrade() {
                        if let Some(tm) = t.tilemap.upgrade() {
                            tm.remove_tile(&t);
                        }
                    }
                })));
            })
            .left()
            .grow();
        });
        main.grow_x().height(us / Scl::scl(1.0) * 2.0);
        main.get().add_capture_listener(mover);

        let con_children = Connector::new(false, &this, tm_rc);
        this.add(con_children.clone()).size_wh(us / Scl::scl(1.0), us / Scl::scl(1.0) * 2.0);
        *this.con_children.borrow_mut() = Some(con_children);

        this.set_size(this.get_pref_width(), this.get_pref_height());
        this.pos(x, y);
        this
    }

    /// the parent connector
    pub fn con_parent(&self) -> Rc<Connector> {
        self.con_parent.borrow().clone().expect("conParent")
    }

    /// the children connector
    pub fn con_children(&self) -> Rc<Connector> {
        self.con_children.borrow().clone().expect("conChildren")
    }

    /// `pos(int x, int y)`
    pub fn pos(&self, x: i32, y: i32) {
        with_objective(&self.obj, |o| {
            let (ex, ey) = o.editor();
            *ex = x;
            *ey = y;
        });
        let us = self.canvas.upgrade().map_or(Scl::scl(48.0), |c| c.unit_size);
        self.base().x.set(x as f32 * us);
        self.base().y.set(y as f32 * us);
    }

    fn remove_tile(this: &dyn Element) -> bool {
        if (Table::VT.remove)(this) {
            let s = this.find_class::<ObjectiveTile>().expect("ObjectiveTile");
            let obj = s.obj.clone();
            with_objective(&obj, |o| o.parents_mut().clear());

            if let Some(canvas) = s.canvas.upgrade() {
                let mut objectives = canvas.objectives.borrow_mut();
                objectives.retain(|next| {
                    if Rc::ptr_eq(next, &obj) {
                        false
                    } else {
                        with_objective(next, |n| n.parents_mut().retain(|p| !Rc::ptr_eq(p, &obj)));
                        true
                    }
                });
            }

            true
        } else {
            false
        }
    }
}

/// `ObjectiveTile.Connector`
pub struct Connector {
    pub button: Button,
    pub point_x: Cell<f32>,
    pub point_y: Cell<f32>,
    pub find_parent: bool,
    tile: Weak<ObjectiveTile>,
    tilemap: Weak<ObjectiveTilemap>,
    me: RefCell<Weak<Connector>>,
}

impl std::ops::Deref for Connector {
    type Target = Button;

    fn deref(&self) -> &Button {
        &self.button
    }
}

arc_core::impl_element!(Connector, button, Connector::VT);

struct ConnectorListener {
    connector: Weak<Connector>,
    tilemap: Weak<ObjectiveTilemap>,
    con_pointer: Cell<i32>,
}

impl InputListener for ConnectorListener {
    fn touch_down(&self, _event: &InputEvent, x: f32, y: f32, pointer: i32, _button: KeyCode) -> bool {
        let (Some(c), Some(tm)) = (self.connector.upgrade(), self.tilemap.upgrade()) else { return false };
        if self.con_pointer.get() != -1 {
            return false;
        }
        self.con_pointer.set(pointer);

        if tm.connecting.borrow().is_some() {
            return false;
        }
        *tm.connecting.borrow_mut() = Some(c.clone());

        c.point_x.set(x);
        c.point_y.set(y);
        true
    }

    fn touch_dragged(&self, _event: &InputEvent, x: f32, y: f32, pointer: i32) {
        let Some(c) = self.connector.upgrade() else { return };
        if self.con_pointer.get() != pointer {
            return;
        }
        c.point_x.set(x);
        c.point_y.set(y);
    }

    fn touch_up(&self, _event: &InputEvent, x: f32, y: f32, pointer: i32, _button: KeyCode) {
        let (Some(c), Some(tm)) = (self.connector.upgrade(), self.tilemap.upgrade()) else { return };
        let is_self = tm.connecting.borrow().as_ref().is_some_and(|k| Rc::ptr_eq(k, &c));
        if self.con_pointer.get() != pointer || !is_self {
            return;
        }
        self.con_pointer.set(-1);

        let mut pos = Vec2::new(x, y);
        c.local_to_ascendant_coordinates(Some(&*tm), &mut pos);
        if let Some(hit) = tm.hit(pos.x, pos.y, true) {
            if let Some(con) = Connector::from_ref(&hit) {
                if con.can_connect_to(&c) {
                    let obj = c.tile().obj.clone();
                    let other = con.tile().obj.clone();
                    if c.find_parent {
                        let removed = with_objective(&obj, |o| {
                            let n = o.parents().len();
                            o.parents_mut().retain(|p| !Rc::ptr_eq(p, &other));
                            n != o.parents().len()
                        })
                        .unwrap_or(false);
                        if !removed {
                            with_objective(&obj, |o| o.parents_mut().push(other.clone()));
                        }
                    } else {
                        let removed = with_objective(&other, |o| {
                            let n = o.parents().len();
                            o.parents_mut().retain(|p| !Rc::ptr_eq(p, &obj));
                            n != o.parents().len()
                        })
                        .unwrap_or(false);
                        if !removed {
                            with_objective(&other, |o| o.parents_mut().push(obj.clone()));
                        }
                    }
                }
            }
        }

        *tm.connecting.borrow_mut() = None;
    }
}

impl Connector {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.editor.MapObjectivesCanvas$ObjectiveTilemap$ObjectiveTile$Connector", draw: Self::draw_connector, ..Button::VT };

    const BVT: ButtonVt = ButtonVt {
        is_pressed: |this| {
            (Button::BVT.is_pressed)(this) || {
                let s = this.find_class::<Connector>().expect("Connector");
                s.connecting().is_some_and(|c| std::ptr::eq(&*c, s))
            }
        },
        is_over: |this| {
            (Button::BVT.is_over)(this) && {
                let s = this.find_class::<Connector>().expect("Connector");
                s.connecting().is_none_or(|c| c.can_connect_to(s))
            }
        },
    };

    /// the connector that the user is dragging (`ObjectiveTilemap.this.connecting`)
    fn connecting(&self) -> Option<Rc<Connector>> {
        self.tilemap.upgrade().and_then(|tm| tm.connecting.borrow().clone())
    }

    /// the connector behind an element reference
    pub fn from_ref(e: &ElementRef) -> Option<Rc<Connector>> {
        e.find_class::<Connector>().and_then(|x| x.me.borrow().upgrade())
    }

    fn new(find_parent: bool, tile: &Rc<ObjectiveTile>, tilemap: Option<Rc<ObjectiveTilemap>>) -> Rc<Connector> {
        let this = new_element(Connector { button: Button::new_part(), point_x: Cell::new(0.0), point_y: Cell::new(0.0), find_parent, tile: Rc::downgrade(tile), tilemap: tilemap.as_ref().map_or_else(Weak::new, Rc::downgrade), me: RefCell::new(Weak::new()) });
        let style = ButtonStyle {
            down: Some(if find_parent { Tex::buttonSideLeftDown() } else { Tex::buttonSideRightDown() }),
            up: Some(if find_parent { Tex::buttonSideLeft() } else { Tex::buttonSideRight() }),
            over: Some(if find_parent { Tex::buttonSideLeftOver() } else { Tex::buttonSideRightOver() }),
            ..Default::default()
        };
        this.button.bvt.set(&Self::BVT);
        *this.me.borrow_mut() = Rc::downgrade(&this);
        Button::init_style(&*this, Rc::new(style));

        this.clear_children();

        this.add_capture_listener(Rc::new(ConnectorListener { connector: Rc::downgrade(&this), tilemap: tilemap.as_ref().map_or_else(Weak::new, Rc::downgrade), con_pointer: Cell::new(-1) }));

        this
    }

    /// `canConnectTo(Connector other)`
    pub fn can_connect_to(&self, other: &Connector) -> bool {
        self.find_parent != other.find_parent && !std::ptr::eq(&*self.tile(), &*other.tile())
    }

    /// `tile()`
    pub fn tile(&self) -> Rc<ObjectiveTile> {
        self.tile.upgrade().expect("tile")
    }

    fn draw_connector(this: &dyn Element) {
        (Button::VT.draw)(this);
        let s = this.find_class::<Connector>().expect("Connector");
        let cx = this.base().x.get() + this.get_width() / 2.0;
        let cy = this.base().y.get() + this.get_height() / 2.0;

        // these are all magic numbers tweaked until they looked good in-game, don't mind them.
        Lines::stroke_color(3.0, &Pal::accent);
        if s.find_parent {
            Lines::line(cx, cy + 9.0, cx + 9.0, cy);
            Lines::line(cx + 9.0, cy, cx, cy - 9.0);
        } else {
            Lines::square_rot(cx, cy, 9.0, 45.0);
        }
    }
}

#[allow(dead_code)]
fn _unused(_: Color) {}
