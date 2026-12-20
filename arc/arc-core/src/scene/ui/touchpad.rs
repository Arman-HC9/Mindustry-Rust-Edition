// port of: Arc-160.8/arc-core/src/arc/scene/ui/Touchpad.java

//! An on-screen joystick. The movement area of the joystick is circular, centered on the touchpad, and its size determined
//! by the smaller touchpad dimension.
//!
//! The preferred size of the touchpad is determined by the background.
//!
//! `ChangeEvent` is fired when the touchpad knob is moved. Cancelling the event will move the knob to where it was
//! previously.
//! @author Josh Street

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use crate::core::Core;
use crate::graphics::g2d::draw::Draw;
use crate::input::key_code::KeyCode;
use crate::math::geom::circle::Circle;
use crate::math::geom::shape2_d::Shape2D;
use crate::math::geom::vec2::Vec2;
use crate::math::geom::vector::Vector;
use crate::scene::element::{new_element, BaseElement, Element, ElementExt, ElementRef, ElementVt};
use crate::scene::event::change_listener::ChangeEvent;
use crate::scene::event::input_event::InputEvent;
use crate::scene::event::input_listener::InputListener;
use crate::scene::style::drawable::DrawableRef;

/// The style for a `Touchpad`.
/// @author Josh Street
#[derive(Clone, Default)]
pub struct TouchpadStyle {
    /// Stretched in both directions. Optional.
    pub background: Option<DrawableRef>,
    /// Optional.
    pub knob: Option<DrawableRef>,
}

impl TouchpadStyle {
    pub fn new() -> Self {
        Self::default()
    }

    /// `TouchpadStyle(Drawable background, Drawable knob)`
    pub fn new_drawables(background: Option<DrawableRef>, knob: Option<DrawableRef>) -> Self {
        TouchpadStyle { background, knob }
    }

    /// `TouchpadStyle(TouchpadStyle style)`
    pub fn copy(style: &TouchpadStyle) -> Self {
        style.clone()
    }
}

pub struct Touchpad {
    pub element: BaseElement,
    knob_bounds: Cell<Circle>,
    touch_bounds: Cell<Circle>,
    deadzone_bounds: Cell<Circle>,
    knob_position: Cell<Vec2>,
    knob_percent: Cell<Vec2>,
    touched: Cell<bool>,
    reset_on_touch_up: Cell<bool>,
    style: RefCell<Option<Rc<TouchpadStyle>>>,
    deadzone_radius: Cell<f32>,
}

struct TouchpadListener(Weak<dyn Element>);

impl TouchpadListener {
    fn pad(&self) -> Option<ElementRef> {
        self.0.upgrade()
    }
}

impl InputListener for TouchpadListener {
    fn touch_down(&self, _event: &InputEvent, x: f32, y: f32, _pointer: i32, _button: KeyCode) -> bool {
        let Some(e) = self.pad() else { return false };
        let t = Touchpad::tp(&*e);
        if t.touched.get() {
            return false;
        }
        t.touched.set(true);
        t.calculate_position_and_value(x, y, false);
        true
    }

    fn touch_dragged(&self, _event: &InputEvent, x: f32, y: f32, _pointer: i32) {
        if let Some(e) = self.pad() {
            Touchpad::tp(&*e).calculate_position_and_value(x, y, false);
        }
    }

    fn touch_up(&self, _event: &InputEvent, x: f32, y: f32, _pointer: i32, _button: KeyCode) {
        if let Some(e) = self.pad() {
            let t = Touchpad::tp(&*e);
            t.touched.set(false);
            t.calculate_position_and_value(x, y, t.reset_on_touch_up.get());
        }
    }
}

impl Touchpad {
    pub const VT: ElementVt = ElementVt {
        class_name: "arc.scene.ui.Touchpad",
        hit: Self::hit,
        layout: Self::layout,
        draw: Self::draw,
        get_pref_width: Self::get_pref_width,
        get_pref_height: Self::get_pref_height,
        ..BaseElement::VT
    };

    /// `new Touchpad(float deadzoneRadius)` (the scene's default `TouchpadStyle`)
    /// @param deadzoneRadius The distance in pixels from the center of the touchpad required for the knob to be moved.
    pub fn new(deadzone_radius: f32) -> Rc<Touchpad> {
        Self::new_style(deadzone_radius, Core::scene().get_style::<TouchpadStyle>())
    }

    /// `new Touchpad(float deadzoneRadius, TouchpadStyle style)`
    pub fn new_style(deadzone_radius: f32, style: Rc<TouchpadStyle>) -> Rc<Touchpad> {
        if deadzone_radius < 0.0 {
            panic!("IllegalArgumentException: deadzoneRadius must be > 0");
        }
        let t = new_element(Touchpad {
            element: BaseElement::new(),
            knob_bounds: Cell::new(Circle::new(0.0, 0.0, 0.0)),
            touch_bounds: Cell::new(Circle::new(0.0, 0.0, 0.0)),
            deadzone_bounds: Cell::new(Circle::new(0.0, 0.0, 0.0)),
            knob_position: Cell::new(Vec2::new(0.0, 0.0)),
            knob_percent: Cell::new(Vec2::new(0.0, 0.0)),
            touched: Cell::new(false),
            reset_on_touch_up: Cell::new(true),
            style: RefCell::new(None),
            deadzone_radius: Cell::new(deadzone_radius),
        });
        t.knob_position.set(Vec2::new(t.get_width() / 2.0, t.get_height() / 2.0));
        t.set_style(style);
        t.set_size(t.get_pref_width(), t.get_pref_height());
        t.add_listener(Rc::new(TouchpadListener(Rc::downgrade(&(t.clone() as ElementRef)))));
        t
    }

    fn tp(this: &dyn Element) -> &Touchpad {
        this.find_class::<Touchpad>().unwrap()
    }

    fn style(&self) -> Rc<TouchpadStyle> {
        self.style.borrow().clone().unwrap()
    }

    pub(crate) fn calculate_position_and_value(&self, x: f32, y: f32, is_touch_up: bool) {
        let old_position = self.knob_position.get();
        let old_percent = self.knob_percent.get();
        let knob_bounds = self.knob_bounds.get();
        let center_x = knob_bounds.x;
        let center_y = knob_bounds.y;
        let mut knob_position = Vec2::new(center_x, center_y);
        let mut knob_percent = Vec2::new(0.0, 0.0);
        if !is_touch_up && !self.deadzone_bounds.get().contains(x, y) {
            knob_percent = Vec2::new((x - center_x) / knob_bounds.radius, (y - center_y) / knob_bounds.radius);
            let length = knob_percent.len();
            if length > 1.0 {
                knob_percent.scl(1.0 / length);
            }
            if knob_bounds.contains(x, y) {
                knob_position = Vec2::new(x, y);
            } else {
                knob_position = knob_percent;
                knob_position.nor().scl(knob_bounds.radius).add_xy(knob_bounds.x, knob_bounds.y);
            }
        }
        self.knob_position.set(knob_position);
        self.knob_percent.set(knob_percent);
        if old_percent.x != knob_percent.x || old_percent.y != knob_percent.y {
            if self.self_ref().fire(&ChangeEvent::new()) {
                self.knob_percent.set(old_percent);
                self.knob_position.set(old_position);
            }
        }
    }

    pub fn get_style(&self) -> Rc<TouchpadStyle> {
        self.style()
    }

    pub fn set_style(&self, style: Rc<TouchpadStyle>) {
        *self.style.borrow_mut() = Some(style);
        self.self_ref().invalidate_hierarchy();
    }

    pub fn hit(this: &dyn Element, x: f32, y: f32, _touchable: bool) -> Option<ElementRef> {
        if Self::tp(this).touch_bounds.get().contains(x, y) {
            Some(this.self_ref())
        } else {
            None
        }
    }

    pub fn layout(this: &dyn Element) {
        let t = Self::tp(this);
        // Recalc margin and deadzone bounds
        let half_width = this.get_width() / 2.0;
        let half_height = this.get_height() / 2.0;
        let mut radius = half_width.min(half_height);
        t.touch_bounds.set(Circle::new(half_width, half_height, radius));
        if let Some(knob) = &t.style().knob {
            radius -= knob.get_min_width().max(knob.get_min_height()) / 2.0;
        }
        t.knob_bounds.set(Circle::new(half_width, half_height, radius));
        t.deadzone_bounds.set(Circle::new(half_width, half_height, t.deadzone_radius.get()));
        // Recalc margin values and knob position
        t.knob_position.set(Vec2::new(half_width, half_height));
        t.knob_percent.set(Vec2::new(0.0, 0.0));
    }

    pub fn draw(this: &dyn Element) {
        this.validate();
        let t = Self::tp(this);
        let b = this.base();

        let c = b.color.get();
        Draw::color_rgba(c.r, c.g, c.b, c.a * b.parent_alpha.get());

        let mut x = b.x.get();
        let mut y = b.y.get();
        let w = this.get_width();
        let h = this.get_height();

        let style = t.style();
        if let Some(bg) = &style.background {
            bg.draw(x, y, w, h);
        }

        if let Some(knob) = &style.knob {
            let pos = t.knob_position.get();
            x += pos.x - knob.get_min_width() / 2.0;
            y += pos.y - knob.get_min_height() / 2.0;
            knob.draw(x, y, knob.get_min_width(), knob.get_min_height());
        }
    }

    pub fn get_pref_width(this: &dyn Element) -> f32 {
        Self::tp(this).style().background.as_ref().map_or(0.0, |b| b.get_min_width())
    }

    pub fn get_pref_height(this: &dyn Element) -> f32 {
        Self::tp(this).style().background.as_ref().map_or(0.0, |b| b.get_min_height())
    }

    /// Returns true if the touchpad is being touched.
    pub fn is_touched(&self) -> bool {
        self.touched.get()
    }

    pub fn get_reset_on_touch_up(&self) -> bool {
        self.reset_on_touch_up.get()
    }

    /// @param reset Whether to reset the knob to the center on touch up.
    pub fn set_reset_on_touch_up(&self, reset: bool) {
        self.reset_on_touch_up.set(reset);
    }

    /// @param deadzoneRadius The distance in pixels from the center of the touchpad required for the knob to be moved.
    pub fn set_deadzone(&self, deadzone_radius: f32) {
        if deadzone_radius < 0.0 {
            panic!("IllegalArgumentException: deadzoneRadius must be > 0");
        }
        self.deadzone_radius.set(deadzone_radius);
        self.self_ref().invalidate();
    }

    /// Returns the x-position of the knob relative to the center of the widget. The positive direction is right.
    pub fn get_knob_x(&self) -> f32 {
        self.knob_position.get().x
    }

    /// Returns the y-position of the knob relative to the center of the widget. The positive direction is up.
    pub fn get_knob_y(&self) -> f32 {
        self.knob_position.get().y
    }

    /// Returns the x-position of the knob as a percentage from the center of the touchpad to the edge of the circular
    /// movement area. The positive direction is right.
    pub fn get_knob_percent_x(&self) -> f32 {
        self.knob_percent.get().x
    }

    /// Returns the y-position of the knob as a percentage from the center of the touchpad to the edge of the circular
    /// movement area. The positive direction is up.
    pub fn get_knob_percent_y(&self) -> f32 {
        self.knob_percent.get().y
    }
}

crate::impl_element!(Touchpad, element, Touchpad::VT);
