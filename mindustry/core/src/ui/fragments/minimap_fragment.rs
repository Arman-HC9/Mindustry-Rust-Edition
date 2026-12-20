// port of: Mindustry-160.8/core/src/mindustry/ui/fragments/MinimapFragment.java

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::input::key_code::KeyCode;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::scene::element::{Element, ElementExt, ElementRef};
use arc_core::scene::event::element_gesture_listener::{ElementGestureListener, ElementGestureListenerT};
use arc_core::scene::event::input_event::InputEvent;
use arc_core::scene::event::input_listener::InputListener;
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::ui::text_field::TextField;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;

use crate::core::ui::UI;
use crate::gen_::{Call, Icon};
use crate::input::binding::Binding;
use crate::ui::styles::Styles;
use crate::vars::Vars;

struct State {
    shown: Cell<bool>,
    panx: Cell<f32>,
    pany: Cell<f32>,
    zoom: Cell<f32>,
    last_zoom: Cell<f32>,
    base_size: f32,
    elem: RefCell<Option<ElementRef>>,
}

/// `MinimapFragment`
pub struct MinimapFragment {
    s: Rc<State>,
}

impl Default for MinimapFragment {
    fn default() -> Self {
        Self::new()
    }
}

impl State {
    /// `getRectBounds()`
    fn get_rect_bounds(&self) -> Rect {
        let (w, h) = (Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);
        let ratio = match Vars::renderer().minimap.get_texture() {
            None => 1.0,
            Some(t) => t.height.get() as f32 / t.width.get() as f32,
        };
        let size = self.base_size * self.zoom.get() * Vars::world().width() as f32;

        Rect::new(w / 2.0 + self.panx.get() * self.zoom.get() - size / 2.0, h / 2.0 + self.pany.get() * self.zoom.get() - size / 2.0 * ratio, size, size * ratio)
    }

    /// `convert(float relativeX, float relativeY)`
    fn convert(&self, relative_x: f32, relative_y: f32) -> Vec2 {
        let r = self.get_rect_bounds();
        let world = Vars::world();
        let scene = Core::scene();
        let mut v = Vec2::new(relative_x, relative_y);
        v.sub_xy(r.x - scene.margin_left.get(), r.y - scene.margin_bottom.get()).scl_xy(1.0 / r.width, 1.0 / r.height).scl_xy(world.unit_width() as f32, world.unit_height() as f32).sub_xy(Vars::tilesize as f32 / 2.0, Vars::tilesize as f32 / 2.0);
        v
    }

    /// `panTo(float relativeX, float relativeY)`
    fn pan_to(&self, relative_x: f32, relative_y: f32) {
        let world = Vars::world();
        let ts = Vars::tilesize as f32;
        let mut v = self.convert(relative_x, relative_y);
        v.clamp_rect(-ts / 2.0, -ts / 2.0, world.unit_width() as f32 + ts / 2.0, world.unit_height() as f32 + ts / 2.0);
        Vars::control().input().pan_camera(&v);
    }
}

/// the gestures of the big minimap (`ElementGestureListener`)
struct MapGestures {
    gesture: ElementGestureListener,
    s: Rc<State>,
}

impl ElementGestureListenerT for MapGestures {
    fn gesture(&self) -> &ElementGestureListener {
        &self.gesture
    }

    fn zoom(&self, _event: &InputEvent, initial_distance: f32, distance: f32) {
        if self.s.last_zoom.get() < 0.0 {
            self.s.last_zoom.set(self.s.zoom.get());
        }

        self.s.zoom.set(Mathf::clamp(distance / initial_distance * self.s.last_zoom.get(), 0.25, 10.0));
    }

    fn pan(&self, event: &InputEvent, x: f32, y: f32, delta_x: f32, delta_y: f32) {
        if event.key_code.get() != KeyCode::mouseRight {
            self.s.panx.set(self.s.panx.get() + delta_x / self.s.zoom.get());
            self.s.pany.set(self.s.pany.get() + delta_y / self.s.zoom.get());
        } else {
            self.s.pan_to(x, y);
        }
    }

    fn touch_down(&self, _event: &InputEvent, x: f32, y: f32, _pointer: i32, button: KeyCode) {
        if button == KeyCode::mouseRight {
            self.s.pan_to(x, y);
        }
    }

    fn tap(&self, _event: &InputEvent, x: f32, y: f32, count: i32, _button: KeyCode) {
        if Vars::mobile() && count == 2 {
            let pos = self.s.convert(x, y);
            Call::ping_location(Some(Vars::player()), pos.x, pos.y, None);
        }
    }

    fn touch_up(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) {
        self.s.last_zoom.set(self.s.zoom.get());
    }
}

arc_core::element_gesture_listener_impl!(MapGestures);

/// the scroll / ping key listener of the big minimap
struct MapInput {
    s: Rc<State>,
}

impl InputListener for MapInput {
    fn scrolled(&self, _event: &InputEvent, _x: f32, _y: f32, _amount_x: f32, amount_y: f32) -> bool {
        self.s.zoom.set(Mathf::clamp(self.s.zoom.get() - amount_y / 10.0 * self.s.zoom.get(), 0.25, 10.0));
        true
    }

    fn key_down(&self, event: &InputEvent, keycode: KeyCode) -> bool {
        if Binding::ping().value.get().key == Some(keycode) {
            let pos = self.s.convert(event.stage_x.get(), event.stage_y.get());
            if Core::input().ctrl() {
                Vars::ui().show_text_input_len(
                    "",
                    "@ping.text",
                    Vars::maxPingTextLength,
                    "",
                    Rc::new(move |result: String| {
                        Call::ping_location(Some(Vars::player()), pos.x, pos.y, Some(UI::format_icons(&result)));
                    }),
                );
            } else {
                Call::ping_location(Some(Vars::player()), pos.x, pos.y, None);
            }
        }
        false
    }
}

impl MinimapFragment {
    /// `new MinimapFragment()`
    pub fn new() -> MinimapFragment {
        MinimapFragment { s: Rc::new(State { shown: Cell::new(false), panx: Cell::new(0.0), pany: Cell::new(0.0), zoom: Cell::new(1.0), last_zoom: Cell::new(-1.0), base_size: Scl::scl(5.0), elem: RefCell::new(None) }) }
    }

    /// `build(Group parent)`
    pub fn build(&self, parent: &dyn Element) {
        let s = self.s.clone();
        let s2 = s.clone();
        let elem = Table::fill_group(
            parent,
            Rc::new(move |_x, _y, _w, _h| {
                let (w, h) = (Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);
                let size = s2.base_size * s2.zoom.get() * Vars::world().width() as f32;

                Draw::color_c(&Color::black);
                Fill::crect(0.0, 0.0, w, h);

                let renderer = Vars::renderer();
                if let Some(tex) = renderer.minimap.get_texture() {
                    Draw::color();
                    let ratio = tex.height.get() as f32 / tex.width.get() as f32;
                    let reg = Draw::wrap(&tex);
                    Draw::rect_wh(&reg, w / 2.0 + s2.panx.get() * s2.zoom.get(), h / 2.0 + s2.pany.get() * s2.zoom.get(), size, size * ratio);

                    let bounds = s2.get_rect_bounds();
                    renderer.minimap.draw_entities(bounds.x, bounds.y, bounds.width, bounds.height, true);
                }

                Draw::reset();
            }),
        );
        *s.elem.borrow_mut() = Some(elem.clone());

        {
            let s2 = s.clone();
            elem.visible_by(Rc::new(move || s2.shown.get()));
        }
        {
            let (s2, ew) = (s.clone(), Rc::downgrade(&elem));
            elem.update(Rc::new(move || {
                let Some(elem) = ew.upgrade() else { return };
                let scene = Core::scene();
                if !Vars::ui().chatfrag.borrow().as_ref().is_some_and(|c| c.shown()) && !scene.get_keyboard_focus().is_some_and(|f| f.find_class::<TextField>().is_some()) {
                    elem.request_keyboard();
                    elem.request_scroll();
                }
                elem.set_fill_parent(true);
                elem.set_bounds(0.0, 0.0, Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);

                if Core::input().key_tap_bind(&Binding::menu()) {
                    s2.shown.set(false);
                }
            }));
        }
        elem.set_touchable(Touchable::enabled);

        elem.add_listener(Rc::new_cyclic(|w: &Weak<MapGestures>| MapGestures { gesture: ElementGestureListener::new(w.clone() as Weak<dyn ElementGestureListenerT>), s: s.clone() }));
        elem.add_listener(Rc::new(MapInput { s: s.clone() }));

        let s2 = s.clone();
        Table::fill_group_table(parent, None, move |t| {
            t.set_fill_parent(true);
            let s3 = s2.clone();
            t.visible_by(Rc::new(move || s3.shown.get()));
            let tw = Rc::downgrade(t);
            t.update(Rc::new(move || {
                if let Some(t) = tw.upgrade() {
                    t.set_bounds(0.0, 0.0, Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);
                }
            }));

            t.add_str("@minimap").style_label(&Styles::outline_label()).pad(10.0);
            t.row();
            t.add_empty().grow_y();
            t.row();
            let s3 = s2.clone();
            t.button_image("@back", Icon::leftOpen(), Rc::new(move || s3.shown.set(false))).size_wh(220.0, 60.0).pad(10.0);
        });
    }

    /// `elem`
    pub fn elem(&self) -> Option<ElementRef> {
        self.s.elem.borrow().clone()
    }

    /// `panTo(float relativeX, float relativeY)`
    pub fn pan_to(&self, relative_x: f32, relative_y: f32) {
        self.s.pan_to(relative_x, relative_y);
    }

    /// `convert(float relativeX, float relativeY)`
    pub fn convert(&self, relative_x: f32, relative_y: f32) -> Vec2 {
        self.s.convert(relative_x, relative_y)
    }

    /// `shown()`
    pub fn shown(&self) -> bool {
        self.s.shown.get()
    }

    /// `hide()`
    pub fn hide(&self) {
        self.s.shown.set(false);
    }

    /// `toggle()`
    pub fn toggle(&self) {
        let s = &self.s;
        if let Some(tex) = Vars::renderer().minimap.get_texture() {
            let world = Vars::world();
            let size = s.base_size * s.zoom.get() * world.width() as f32;
            let ratio = tex.height.get() as f32 / tex.width.get() as f32;
            let player = Vars::player();
            let (px, py) = if player.dead() { (Core::camera().position.x, Core::camera().position.y) } else { (player.x(), player.y()) };
            let ts = Vars::tilesize as f32;
            s.panx.set((size / 2.0 - px / (world.width() as f32 * ts) * size) / s.zoom.get());
            s.pany.set((size * ratio / 2.0 - py / (world.height() as f32 * ts) * size * ratio) / s.zoom.get());
        }

        s.shown.set(!s.shown.get());
    }
}
