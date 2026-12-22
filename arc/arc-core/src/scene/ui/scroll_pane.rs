// port of: Arc-160.8/arc-core/src/arc/scene/ui/ScrollPane.java

//! A group that scrolls a child widget using scrollbars and/or mouse or touch dragging.
//!
//! The widget is sized to its preferred size. If the widget's preferred width or height is less than the size of this scroll
//! pane, it is set to the size of this scroll pane. Scrollbars appear when the widget is larger than the scroll pane.
//!
//! The scroll pane's preferred size is that of the child widget. At this size, the child widget will not need to scroll, so
//! the scroll pane is typically sized by ignoring the preferred size in one or both directions.
//! @author mzechner
//! @author Nathan Sweet

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use super::layout::widget_group::WidgetGroup;
use super::slider::Slider;
use crate::core::Core;
use crate::graphics::g2d::draw::Draw;
use crate::graphics::g2d::scissor_stack::ScissorStack;
use crate::input::key_code::KeyCode;
use crate::math::geom::rect::Rect;
use crate::math::geom::shape2_d::Shape2D;
use crate::math::geom::vec2::Vec2;
use crate::math::interp::{self, Interp};
use crate::math::mathf::Mathf;
use crate::scene::element::{new_element, same, Element, ElementExt, ElementRef, ElementVt, RectRef};
use crate::scene::event::element_gesture_listener::{ElementGestureListener, ElementGestureListenerT};
use crate::scene::event::event_listener::EventListenerRef;
use crate::scene::event::input_event::{InputEvent, InputEventType};
use crate::scene::event::input_listener::InputListener;
use crate::scene::event::scene_event::SceneEvent;
use crate::scene::group::Group;
use crate::scene::scene::is_instance_of;
use crate::scene::style::drawable::DrawableRef;
use crate::scene::style::style::Style;

/// The style for a scroll pane, see `ScrollPane`.
/// @author mzechner
/// @author Nathan Sweet
#[derive(Clone, Default)]
pub struct ScrollPaneStyle {
    /// Optional.
    pub background: Option<DrawableRef>,
    pub corner: Option<DrawableRef>,
    /// Optional.
    pub h_scroll: Option<DrawableRef>,
    pub h_scroll_knob: Option<DrawableRef>,
    /// Optional.
    pub v_scroll: Option<DrawableRef>,
    pub v_scroll_knob: Option<DrawableRef>,
}

impl Style for ScrollPaneStyle {}

impl ScrollPaneStyle {
    pub fn new() -> Self {
        Self::default()
    }

    /// `ScrollPaneStyle(ScrollPaneStyle style)` (the corner is not copied)
    pub fn copy(style: &ScrollPaneStyle) -> Self {
        ScrollPaneStyle { corner: None, ..style.clone() }
    }
}

pub struct ScrollPane {
    pub widget_group: WidgetGroup,
    pub(crate) h_scroll_bounds: Cell<Rect>,
    pub(crate) v_scroll_bounds: Cell<Rect>,
    pub(crate) h_knob_bounds: Cell<Rect>,
    pub(crate) v_knob_bounds: Cell<Rect>,
    pub(crate) last_point: Cell<Vec2>,
    widget_area_bounds: Cell<Rect>,
    widget_culling_area: RectRef,
    disable_x: Cell<bool>,
    disable_y: Cell<bool>,
    pub(crate) scroll_x: Cell<bool>,
    pub(crate) scroll_y: Cell<bool>,
    v_scroll_on_right: Cell<bool>,
    h_scroll_on_bottom: Cell<bool>,
    pub(crate) amount_x: Cell<f32>,
    pub(crate) amount_y: Cell<f32>,
    visual_amount_x: Cell<f32>,
    visual_amount_y: Cell<f32>,
    max_x: Cell<f32>,
    max_y: Cell<f32>,
    touch_scroll_h: Cell<bool>,
    touch_scroll_v: Cell<bool>,
    area_width: Cell<f32>,
    area_height: Cell<f32>,
    fade_alpha: Cell<f32>,
    fade_alpha_seconds: Cell<f32>,
    fade_delay: Cell<f32>,
    fade_delay_seconds: Cell<f32>,
    cancel_touch_focus: Cell<bool>,
    flick_scroll: Cell<bool>,
    velocity_x: Cell<f32>,
    velocity_y: Cell<f32>,
    fling_timer: Cell<f32>,
    fling_time: Cell<f32>,
    dragging_pointer: Cell<i32>,
    style: RefCell<Option<Rc<ScrollPaneStyle>>>,
    widget: RefCell<Option<ElementRef>>,
    flick_scroll_listener: RefCell<Option<Rc<FlickScrollListener>>>,
    fade_scroll_bars: Cell<bool>,
    smooth_scrolling: Cell<bool>,
    overscroll_x: Cell<bool>,
    overscroll_y: Cell<bool>,
    overscroll_distance: Cell<f32>,
    overscroll_speed_min: Cell<f32>,
    overscroll_speed_max: Cell<f32>,
    force_scroll_x: Cell<bool>,
    force_scroll_y: Cell<bool>,
    clamp: Cell<bool>,
    scrollbars_on_top: Cell<bool>,
    variable_size_knobs: Cell<bool>,
    clip: Cell<bool>,
}

fn contains(r: &Rect, x: f32, y: f32) -> bool {
    r.contains(x, y)
}

/// The capture listener that drags the scrollbar knobs.
struct KnobListener {
    pane: Weak<dyn Element>,
    handle_position: Cell<f32>,
}

impl KnobListener {
    fn pane(&self) -> Option<ElementRef> {
        self.pane.upgrade()
    }
}

impl InputListener for KnobListener {
    fn enter(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _from_actor: Option<&ElementRef>) {
        if let Some(p) = self.pane() {
            p.request_scroll();
        }
    }

    fn touch_down(&self, event: &InputEvent, x: f32, y: f32, pointer: i32, button: KeyCode) -> bool {
        let Some(p) = self.pane() else { return false };
        let s = ScrollPane::sp(&*p);
        if s.dragging_pointer.get() != -1 {
            return false;
        }
        if pointer == 0 && button != KeyCode::mouseLeft {
            return false;
        }
        p.request_scroll();

        if !s.flick_scroll.get() {
            s.reset_fade();
        }

        if s.fade_alpha.get() == 0.0 {
            return false;
        }

        if s.scroll_x.get() && contains(&s.h_scroll_bounds.get(), x, y) {
            event.base.stop();
            s.reset_fade();
            let knob = s.h_knob_bounds.get();
            if contains(&knob, x, y) {
                s.last_point.set(Vec2::new(x, y));
                self.handle_position.set(knob.x);
                s.touch_scroll_h.set(true);
                s.dragging_pointer.set(pointer);
                return true;
            }
            s.set_scroll_x(s.amount_x.get() + s.area_width.get() * if x < knob.x { -1.0 } else { 1.0 });
            return true;
        }
        if s.scroll_y.get() && contains(&s.v_scroll_bounds.get(), x, y) {
            event.base.stop();
            s.reset_fade();
            let knob = s.v_knob_bounds.get();
            if contains(&knob, x, y) {
                s.last_point.set(Vec2::new(x, y));
                self.handle_position.set(knob.y);
                s.touch_scroll_v.set(true);
                s.dragging_pointer.set(pointer);
                return true;
            }
            s.set_scroll_y(s.amount_y.get() + s.area_height.get() * if y < knob.y { 1.0 } else { -1.0 });
            return true;
        }
        false
    }

    fn touch_up(&self, _event: &InputEvent, _x: f32, _y: f32, pointer: i32, _button: KeyCode) {
        let Some(p) = self.pane() else { return };
        let s = ScrollPane::sp(&*p);
        if pointer != s.dragging_pointer.get() {
            return;
        }
        s.cancel();
    }

    fn touch_dragged(&self, _event: &InputEvent, x: f32, y: f32, pointer: i32) {
        let Some(p) = self.pane() else { return };
        let s = ScrollPane::sp(&*p);
        if pointer != s.dragging_pointer.get() {
            return;
        }
        if s.touch_scroll_h.get() {
            let delta = x - s.last_point.get().x;
            let mut scroll_h = self.handle_position.get() + delta;
            self.handle_position.set(scroll_h);
            let bounds = s.h_scroll_bounds.get();
            let knob = s.h_knob_bounds.get();
            scroll_h = bounds.x.max(scroll_h);
            scroll_h = (bounds.x + bounds.width - knob.width).min(scroll_h);
            let total = bounds.width - knob.width;
            if total != 0.0 {
                s.set_scroll_percent_x((scroll_h - bounds.x) / total);
            }
            s.last_point.set(Vec2::new(x, y));
        } else if s.touch_scroll_v.get() {
            let delta = y - s.last_point.get().y;
            let mut scroll_v = self.handle_position.get() + delta;
            self.handle_position.set(scroll_v);
            let bounds = s.v_scroll_bounds.get();
            let knob = s.v_knob_bounds.get();
            scroll_v = bounds.y.max(scroll_v);
            scroll_v = (bounds.y + bounds.height - knob.height).min(scroll_v);
            let total = bounds.height - knob.height;
            if total != 0.0 {
                s.set_scroll_percent_y(1.0 - ((scroll_v - bounds.y) / total));
            }
            s.last_point.set(Vec2::new(x, y));
        }
    }

    fn mouse_moved(&self, _event: &InputEvent, _x: f32, _y: f32) -> bool {
        let Some(p) = self.pane() else { return false };
        let s = ScrollPane::sp(&*p);
        if !s.flick_scroll.get() {
            s.reset_fade();
        }
        p.request_scroll();
        false
    }
}

/// The flick scroll gesture listener of a scroll pane.
pub struct FlickScrollListener {
    pub gesture: ElementGestureListener,
    pane: Weak<dyn Element>,
}

impl ElementGestureListenerT for FlickScrollListener {
    fn gesture(&self) -> &ElementGestureListener {
        &self.gesture
    }

    fn pan(&self, _event: &InputEvent, _x: f32, _y: f32, delta_x: f32, delta_y: f32) {
        let Some(p) = self.pane.upgrade() else { return };
        let s = ScrollPane::sp(&*p);
        s.reset_fade();
        s.amount_x.set(s.amount_x.get() - delta_x);
        s.amount_y.set(s.amount_y.get() + delta_y);
        s.clamp_amounts();
        if s.cancel_touch_focus.get() && ((s.scroll_x.get() && delta_x != 0.0) || (s.scroll_y.get() && delta_y != 0.0)) {
            s.cancel_touch_focus();
        }
    }

    fn fling(&self, _event: &InputEvent, x: f32, y: f32, _button: KeyCode) {
        let Some(p) = self.pane.upgrade() else { return };
        let s = ScrollPane::sp(&*p);
        if x.abs() > 150.0 && s.scroll_x.get() {
            s.fling_timer.set(s.fling_time.get());
            s.velocity_x.set(x);
            if s.cancel_touch_focus.get() {
                s.cancel_touch_focus();
            }
        }
        if y.abs() > 150.0 && s.scroll_y.get() {
            s.fling_timer.set(s.fling_time.get());
            s.velocity_y.set(-y);
            if s.cancel_touch_focus.get() {
                s.cancel_touch_focus();
            }
        }
    }

    fn handle_gesture(&self, event: &dyn SceneEvent) -> bool {
        if ElementGestureListener::handle_(&self.gesture, event) {
            if event.as_any().downcast_ref::<InputEvent>().unwrap().type_.get() == Some(InputEventType::touchDown) {
                if let Some(p) = self.pane.upgrade() {
                    ScrollPane::sp(&*p).fling_timer.set(0.0);
                }
            }
            return true;
        }
        false
    }
}

crate::element_gesture_listener_impl!(FlickScrollListener);

/// The mouse wheel listener.
struct WheelListener(Weak<dyn Element>);

impl InputListener for WheelListener {
    fn scrolled(&self, _event: &InputEvent, _x: f32, _y: f32, sx: f32, sy: f32) -> bool {
        let Some(p) = self.0.upgrade() else { return false };
        let s = ScrollPane::sp(&*p);
        s.reset_fade();
        if s.scroll_y.get() {
            s.set_scroll_y(s.amount_y.get() + s.get_mouse_wheel_y() * sy);
        }
        if s.scroll_x.get() {
            s.set_scroll_x(s.amount_x.get() + s.get_mouse_wheel_x() * sx);
        }
        s.scroll_x.get() || s.scroll_y.get()
    }
}

/// The capture listener that disables flick scrolling while a slider or text field is touched.
struct SliderFieldListener {
    pane: Weak<dyn Element>,
    on: Cell<bool>,
}

impl InputListener for SliderFieldListener {
    fn touch_down(&self, _event: &InputEvent, x: f32, y: f32, _pointer: i32, _button: KeyCode) -> bool {
        let Some(p) = self.pane.upgrade() else { return false };
        let s = ScrollPane::sp(&*p);
        let actor = p.hit(x, y, true);
        self.on.set(s.flick_scroll.get());
        if let Some(actor) = actor {
            if (actor.is::<Slider>() || is_instance_of(&*actor, "arc.scene.ui.TextField")) && self.on.get() {
                s.set_flick_scroll(false);
                return true;
            }
        }
        false
    }

    fn touch_up(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) {
        if self.on.get() {
            if let Some(p) = self.pane.upgrade() {
                ScrollPane::sp(&*p).set_flick_scroll(true);
            }
        }
    }
}

impl ScrollPane {
    pub const VT: ElementVt = ElementVt {
        class_name: "arc.scene.ui.ScrollPane",
        act: Self::act,
        layout: Self::layout,
        draw: Self::draw,
        get_pref_width: Self::get_pref_width,
        get_pref_height: Self::get_pref_height,
        get_min_width: |_| 0.0,
        get_min_height: |_| 0.0,
        remove_child: Self::remove_child,
        hit: Self::hit,
        ..WidgetGroup::VT
    };

    /// The fields of a new scroll pane.
    pub fn new_part(style: Rc<ScrollPaneStyle>) -> ScrollPane {
        ScrollPane {
            widget_group: WidgetGroup::new(),
            h_scroll_bounds: Cell::new(Rect::default()),
            v_scroll_bounds: Cell::new(Rect::default()),
            h_knob_bounds: Cell::new(Rect::default()),
            v_knob_bounds: Cell::new(Rect::default()),
            last_point: Cell::new(Vec2::new(0.0, 0.0)),
            widget_area_bounds: Cell::new(Rect::default()),
            widget_culling_area: Rc::new(RefCell::new(Rect::default())),
            disable_x: Cell::new(false),
            disable_y: Cell::new(false),
            scroll_x: Cell::new(false),
            scroll_y: Cell::new(false),
            v_scroll_on_right: Cell::new(true),
            h_scroll_on_bottom: Cell::new(true),
            amount_x: Cell::new(0.0),
            amount_y: Cell::new(0.0),
            visual_amount_x: Cell::new(0.0),
            visual_amount_y: Cell::new(0.0),
            max_x: Cell::new(0.0),
            max_y: Cell::new(0.0),
            touch_scroll_h: Cell::new(false),
            touch_scroll_v: Cell::new(false),
            area_width: Cell::new(0.0),
            area_height: Cell::new(0.0),
            fade_alpha: Cell::new(1.0),
            fade_alpha_seconds: Cell::new(1.0),
            fade_delay: Cell::new(0.0),
            fade_delay_seconds: Cell::new(1.0),
            cancel_touch_focus: Cell::new(true),
            flick_scroll: Cell::new(true),
            velocity_x: Cell::new(0.0),
            velocity_y: Cell::new(0.0),
            fling_timer: Cell::new(0.0),
            fling_time: Cell::new(1.0),
            dragging_pointer: Cell::new(-1),
            style: RefCell::new(Some(style)),
            widget: RefCell::new(None),
            flick_scroll_listener: RefCell::new(None),
            fade_scroll_bars: Cell::new(false),
            smooth_scrolling: Cell::new(true),
            overscroll_x: Cell::new(true),
            overscroll_y: Cell::new(true),
            overscroll_distance: Cell::new(50.0),
            overscroll_speed_min: Cell::new(30.0),
            overscroll_speed_max: Cell::new(200.0),
            force_scroll_x: Cell::new(false),
            force_scroll_y: Cell::new(false),
            clamp: Cell::new(true),
            scrollbars_on_top: Cell::new(false),
            variable_size_knobs: Cell::new(true),
            clip: Cell::new(true),
        }
    }

    /// The body of `ScrollPane(Element widget, ScrollPaneStyle style)`.
    pub fn init(this: &dyn Element, widget: Option<ElementRef>) {
        let s = Self::sp(this);
        s.set_widget(widget);
        this.set_size(150.0, 150.0);
        this.set_transform(true);

        let me = Rc::downgrade(&this.self_ref());
        this.add_capture_listener(Rc::new(KnobListener { pane: me.clone(), handle_position: Cell::new(0.0) }));

        let flick = Rc::new_cyclic(|w: &Weak<FlickScrollListener>| FlickScrollListener {
            gesture: ElementGestureListener::new(w.clone() as Weak<dyn ElementGestureListenerT>),
            pane: me.clone(),
        });
        *s.flick_scroll_listener.borrow_mut() = Some(flick.clone());
        this.add_listener(flick);

        this.add_listener(Rc::new(WheelListener(me.clone())));

        this.add_capture_listener(Rc::new(SliderFieldListener { pane: me, on: Cell::new(false) }));
    }

    /// `new ScrollPane(Element widget)` (the scene's default `ScrollPaneStyle`)
    pub fn new(widget: Option<ElementRef>) -> Rc<ScrollPane> {
        Self::new_style(widget, Core::scene().get_style::<ScrollPaneStyle>())
    }

    /// `new ScrollPane(Element widget, ScrollPaneStyle style)`
    pub fn new_style(widget: Option<ElementRef>, style: Rc<ScrollPaneStyle>) -> Rc<ScrollPane> {
        let p = new_element(Self::new_part(style));
        Self::init(&*p, widget);
        p
    }

    pub(crate) fn sp(this: &dyn Element) -> &ScrollPane {
        this.find_class::<ScrollPane>().unwrap()
    }

    fn flick(&self) -> Rc<FlickScrollListener> {
        self.flick_scroll_listener.borrow().clone().unwrap()
    }

    fn style(&self) -> Rc<ScrollPaneStyle> {
        self.style.borrow().clone().unwrap()
    }

    pub(crate) fn reset_fade(&self) {
        self.fade_alpha.set(self.fade_alpha_seconds.get());
        self.fade_delay.set(self.fade_delay_seconds.get());
    }

    /// Cancels the stage's touch focus for all listeners except this scroll pane's flick scroll listener. This causes any
    /// widgets inside the scrollpane that have received touchDown to receive touchUp.
    /// @see #setCancelTouchFocus(boolean)
    pub fn cancel_touch_focus(&self) {
        let this = self.self_ref();
        if let Some(stage) = this.get_scene() {
            let flick: EventListenerRef = self.flick();
            stage.cancel_touch_focus_except(Some(&flick), Some(&*this));
        }
    }

    /// If currently scrolling by tracking a touch down, stop scrolling.
    pub fn cancel(&self) {
        self.dragging_pointer.set(-1);
        self.touch_scroll_h.set(false);
        self.touch_scroll_v.set(false);
        self.flick().gesture.get_gesture_detector().cancel();
    }

    /// `clamp()`
    pub(crate) fn clamp_amounts(&self) {
        if !self.clamp.get() {
            return;
        }
        let od = self.overscroll_distance.get();
        self.scroll_x_raw(if self.overscroll_x.get() {
            Mathf::clamp(self.amount_x.get(), -od, self.max_x.get() + od)
        } else {
            Mathf::clamp(self.amount_x.get(), 0.0, self.max_x.get())
        });
        self.scroll_y_raw(if self.overscroll_y.get() {
            Mathf::clamp(self.amount_y.get(), -od, self.max_y.get() + od)
        } else {
            Mathf::clamp(self.amount_y.get(), 0.0, self.max_y.get())
        });
    }

    /// The options of the pane, in the order of `oracle/uicheck/UiTour.java` (no Java equivalent, see `rt::scene_dump`).
    pub(crate) fn flags(&self) -> [bool; 16] {
        [
            &self.disable_x,
            &self.disable_y,
            &self.v_scroll_on_right,
            &self.h_scroll_on_bottom,
            &self.cancel_touch_focus,
            &self.flick_scroll,
            &self.fade_scroll_bars,
            &self.smooth_scrolling,
            &self.overscroll_x,
            &self.overscroll_y,
            &self.force_scroll_x,
            &self.force_scroll_y,
            &self.clamp,
            &self.scrollbars_on_top,
            &self.variable_size_knobs,
            &self.clip,
        ]
        .map(|f| f.get())
    }

    pub fn get_style(&self) -> Rc<ScrollPaneStyle> {
        self.style()
    }

    pub fn set_style(&self, style: Rc<ScrollPaneStyle>) {
        *self.style.borrow_mut() = Some(style);
        self.self_ref().invalidate_hierarchy();
    }

    pub fn act(this: &dyn Element, delta: f32) {
        Group::act(this, delta);
        let s = Self::sp(this);

        let panning = s.flick().gesture.get_gesture_detector().is_panning();
        let mut animating = false;

        if s.fade_alpha.get() > 0.0 && s.fade_scroll_bars.get() && !panning && !s.touch_scroll_h.get() && !s.touch_scroll_v.get() {
            s.fade_delay.set(s.fade_delay.get() - delta);
            if s.fade_delay.get() <= 0.0 {
                s.fade_alpha.set((s.fade_alpha.get() - delta).max(0.0));
            }
            animating = true;
        }

        if s.fling_timer.get() > 0.0 {
            s.reset_fade();

            let alpha = s.fling_timer.get() / s.fling_time.get();
            s.amount_x.set(s.amount_x.get() - s.velocity_x.get() * alpha * delta);
            s.amount_y.set(s.amount_y.get() - s.velocity_y.get() * alpha * delta);
            s.clamp_amounts();

            // Stop fling if hit overscroll distance.
            let od = s.overscroll_distance.get();
            if s.amount_x.get() == -od {
                s.velocity_x.set(0.0);
            }
            if s.amount_x.get() >= s.max_x.get() + od {
                s.velocity_x.set(0.0);
            }
            if s.amount_y.get() == -od {
                s.velocity_y.set(0.0);
            }
            if s.amount_y.get() >= s.max_y.get() + od {
                s.velocity_y.set(0.0);
            }

            s.fling_timer.set(s.fling_timer.get() - delta);
            if s.fling_timer.get() <= 0.0 {
                s.velocity_x.set(0.0);
                s.velocity_y.set(0.0);
            }

            animating = true;
        }

        let (hsb, hkb, vsb, vkb) = (s.h_scroll_bounds.get(), s.h_knob_bounds.get(), s.v_scroll_bounds.get(), s.v_knob_bounds.get());
        if s.smooth_scrolling.get()
            && s.fling_timer.get() <= 0.0
            && !panning
            // Scroll smoothly when grabbing the scrollbar if one pixel of scrollbar movement is > 10% of the scroll area.
            && ((!s.touch_scroll_h.get() || (s.scroll_x.get() && s.max_x.get() / (hsb.width - hkb.width) > s.area_width.get() * 0.1))
                && (!s.touch_scroll_v.get() || (s.scroll_y.get() && s.max_y.get() / (vsb.height - vkb.height) > s.area_height.get() * 0.1)))
        {
            let (ax, vx) = (s.amount_x.get(), s.visual_amount_x.get());
            if vx != ax {
                if vx < ax {
                    s.visual_scroll_x(ax.min(vx + (200.0 * delta).max((ax - vx) * 7.0 * delta)));
                } else {
                    s.visual_scroll_x(ax.max(vx - (200.0 * delta).max((vx - ax) * 7.0 * delta)));
                }
                animating = true;
            }
            let (ay, vy) = (s.amount_y.get(), s.visual_amount_y.get());
            if vy != ay {
                if vy < ay {
                    s.visual_scroll_y(ay.min(vy + (200.0 * delta).max((ay - vy) * 7.0 * delta)));
                } else {
                    s.visual_scroll_y(ay.max(vy - (200.0 * delta).max((vy - ay) * 7.0 * delta)));
                }
                animating = true;
            }
        } else {
            if s.visual_amount_x.get() != s.amount_x.get() {
                s.visual_scroll_x(s.amount_x.get());
            }
            if s.visual_amount_y.get() != s.amount_y.get() {
                s.visual_scroll_y(s.amount_y.get());
            }
        }

        if !panning {
            let (smin, smax, od) = (s.overscroll_speed_min.get(), s.overscroll_speed_max.get(), s.overscroll_distance.get());
            if s.overscroll_x.get() && s.scroll_x.get() {
                if s.amount_x.get() < 0.0 {
                    s.reset_fade();
                    s.amount_x.set(s.amount_x.get() + (smin + (smax - smin) * -s.amount_x.get() / od) * delta);
                    if s.amount_x.get() > 0.0 {
                        s.scroll_x_raw(0.0);
                    }
                    animating = true;
                } else if s.amount_x.get() > s.max_x.get() {
                    s.reset_fade();
                    s.amount_x.set(s.amount_x.get() - (smin + (smax - smin) * -(s.max_x.get() - s.amount_x.get()) / od) * delta);
                    if s.amount_x.get() < s.max_x.get() {
                        s.scroll_x_raw(s.max_x.get());
                    }
                    animating = true;
                }
            }
            if s.overscroll_y.get() && s.scroll_y.get() {
                if s.amount_y.get() < 0.0 {
                    s.reset_fade();
                    s.amount_y.set(s.amount_y.get() + (smin + (smax - smin) * -s.amount_y.get() / od) * delta);
                    if s.amount_y.get() > 0.0 {
                        s.scroll_y_raw(0.0);
                    }
                    animating = true;
                } else if s.amount_y.get() > s.max_y.get() {
                    s.reset_fade();
                    s.amount_y.set(s.amount_y.get() - (smin + (smax - smin) * -(s.max_y.get() - s.amount_y.get()) / od) * delta);
                    if s.amount_y.get() < s.max_y.get() {
                        s.scroll_y_raw(s.max_y.get());
                    }
                    animating = true;
                }
            }
        }

        if animating {
            if let Some(stage) = this.get_scene() {
                if stage.get_actions_request_rendering() {
                    Core::graphics().request_rendering();
                }
            }
        }
    }

    pub fn set_clip(&self, clip: bool) {
        self.clip.set(clip);
    }

    pub fn layout(this: &dyn Element) {
        let s = Self::sp(this);
        let style = s.style();
        let bg = style.background.clone();
        let h_scroll_knob = style.h_scroll_knob.clone();
        let v_scroll_knob = style.v_scroll_knob.clone();

        let (mut bg_left_width, mut bg_right_width, mut bg_top_height, mut bg_bottom_height) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        if let Some(bg) = &bg {
            bg_left_width = bg.get_left_width();
            bg_right_width = bg.get_right_width();
            bg_top_height = bg.get_top_height();
            bg_bottom_height = bg.get_bottom_height();
        }

        let width = this.get_width();
        let height = this.get_height();

        let mut scrollbar_height = 0.0f32;
        if let Some(k) = &h_scroll_knob {
            scrollbar_height = k.get_min_height();
        }
        if let Some(h) = &style.h_scroll {
            scrollbar_height = scrollbar_height.max(h.get_min_height());
        }
        let mut scrollbar_width = 0.0f32;
        if let Some(k) = &v_scroll_knob {
            scrollbar_width = k.get_min_width();
        }
        if let Some(v) = &style.v_scroll {
            scrollbar_width = scrollbar_width.max(v.get_min_width());
        }

        // Get available space size by subtracting background's padded area.
        let mut area_width = width - bg_left_width - bg_right_width;
        let mut area_height = height - bg_top_height - bg_bottom_height;
        s.area_width.set(area_width);
        s.area_height.set(area_height);

        let Some(widget) = s.widget.borrow().clone() else { return };

        // Get widget's desired width.
        let mut widget_width = widget.get_pref_width();
        let mut widget_height = widget.get_pref_height();

        // Determine if horizontal/vertical scrollbars are needed.
        let (disable_x, disable_y) = (s.disable_x.get(), s.disable_y.get());
        let mut scroll_x = s.force_scroll_x.get() || (widget_width > area_width && !disable_x);
        let mut scroll_y = s.force_scroll_y.get() || (widget_height > area_height && !disable_y);

        let fade = s.fade_scroll_bars.get();
        if !fade {
            // Check again, now taking into account the area that's taken up by any enabled scrollbars.
            if scroll_y {
                area_width -= scrollbar_width;
                if !scroll_x && widget_width > area_width && !disable_x {
                    scroll_x = true;
                }
            }
            if scroll_x {
                area_height -= scrollbar_height;
                if !scroll_y && widget_height > area_height && !disable_y {
                    scroll_y = true;
                    area_width -= scrollbar_width;
                }
            }
        }

        // The bounds of the scrollable area for the widget.
        let mut wab = Rect::new(bg_left_width, bg_bottom_height, area_width, area_height);

        if fade {
            // Make sure widget is drawn under fading scrollbars.
            if scroll_x && scroll_y {
                area_height -= scrollbar_height;
                area_width -= scrollbar_width;
            }
        } else if s.scrollbars_on_top.get() {
            // Make sure widget is drawn under non-fading scrollbars.
            if scroll_x {
                wab.height += scrollbar_height;
            }
            if scroll_y {
                wab.width += scrollbar_width;
            }
        } else {
            // Offset widget area y for horizontal scrollbar at bottom.
            if scroll_x && s.h_scroll_on_bottom.get() {
                wab.y += scrollbar_height;
            }
            // Offset widget area x for vertical scrollbar at left.
            if scroll_y && !s.v_scroll_on_right.get() {
                wab.x += scrollbar_width;
            }
        }
        s.widget_area_bounds.set(wab);
        s.scroll_x.set(scroll_x);
        s.scroll_y.set(scroll_y);
        s.area_width.set(area_width);
        s.area_height.set(area_height);

        // If the widget is smaller than the available space, make it take up the available space.
        widget_width = if disable_x { area_width } else { area_width.max(widget_width) };
        widget_height = if disable_y { area_height } else { area_height.max(widget_height) };

        let mut max_x = widget_width - area_width;
        let mut max_y = widget_height - area_height;
        if fade {
            // Make sure widget is drawn under fading scrollbars.
            if scroll_x && scroll_y {
                max_y -= scrollbar_height;
                max_x -= scrollbar_width;
            }
        }
        s.max_x.set(max_x);
        s.max_y.set(max_y);
        s.scroll_x_raw(Mathf::clamp(s.amount_x.get(), 0.0, max_x));
        //scrollY(Mathf.clamp(amountY, 0, maxY));

        // Set the bounds and scroll knob sizes if scrollbars are needed.
        if scroll_x {
            if let Some(h_scroll_knob) = &h_scroll_knob {
                let h_scroll_height = h_scroll_knob.get_min_height();
                // The corner gap where the two scroll bars intersect might have to flip from right to left.
                let bounds_x = if s.v_scroll_on_right.get() { bg_left_width } else { bg_left_width + scrollbar_width };
                // Scrollbar on the top or bottom.
                let bounds_y = if s.h_scroll_on_bottom.get() { bg_bottom_height } else { height - bg_top_height - h_scroll_height };
                let hsb = Rect::new(bounds_x, bounds_y, area_width, h_scroll_height);
                s.h_scroll_bounds.set(hsb);
                let mut hkb = s.h_knob_bounds.get();
                if s.variable_size_knobs.get() {
                    hkb.width = h_scroll_knob.get_min_width().max((hsb.width * area_width / widget_width) as i32 as f32);
                } else {
                    hkb.width = h_scroll_knob.get_min_width();
                }
                hkb.height = h_scroll_knob.get_min_height();
                hkb.x = hsb.x + ((hsb.width - hkb.width) * s.get_scroll_percent_x()) as i32 as f32;
                hkb.y = hsb.y;
                s.h_knob_bounds.set(hkb);
            } else {
                s.h_scroll_bounds.set(Rect::new(0.0, 0.0, 0.0, 0.0));
                s.h_knob_bounds.set(Rect::new(0.0, 0.0, 0.0, 0.0));
            }
        }
        if scroll_y {
            if let Some(v_scroll_knob) = &v_scroll_knob {
                let v_scroll_width = v_scroll_knob.get_min_width();
                // the small gap where the two scroll bars intersect might have to flip from bottom to top
                let bounds_y = if s.h_scroll_on_bottom.get() { height - bg_top_height - area_height } else { bg_bottom_height };
                // bar on the left or right
                let bounds_x = if s.v_scroll_on_right.get() { width - bg_right_width - v_scroll_width } else { bg_left_width };
                let vsb = Rect::new(bounds_x, bounds_y, v_scroll_width, area_height);
                s.v_scroll_bounds.set(vsb);
                let mut vkb = s.v_knob_bounds.get();
                vkb.width = v_scroll_knob.get_min_width();
                if s.variable_size_knobs.get() {
                    vkb.height = v_scroll_knob.get_min_height().max((vsb.height * area_height / widget_height) as i32 as f32);
                } else {
                    vkb.height = v_scroll_knob.get_min_height();
                }
                if s.v_scroll_on_right.get() {
                    vkb.x = width - bg_right_width - v_scroll_knob.get_min_width();
                } else {
                    vkb.x = bg_left_width;
                }
                vkb.y = vsb.y + ((vsb.height - vkb.height) * (1.0 - s.get_scroll_percent_y())) as i32 as f32;
                s.v_knob_bounds.set(vkb);
            } else {
                s.v_scroll_bounds.set(Rect::new(0.0, 0.0, 0.0, 0.0));
                s.v_knob_bounds.set(Rect::new(0.0, 0.0, 0.0, 0.0));
            }
        }

        widget.set_size(widget_width, widget_height);
        widget.validate();
    }

    pub fn draw(this: &dyn Element) {
        let s = Self::sp(this);
        let Some(widget) = s.widget.borrow().clone() else { return };

        this.validate();

        // Setup transform for this group.
        let transform = Group::compute_transform(this);
        s.widget_group.group.apply_transform(&transform);

        if s.scroll_x.get() {
            let hsb = s.h_scroll_bounds.get();
            let mut hkb = s.h_knob_bounds.get();
            hkb.x = hsb.x + ((hsb.width - hkb.width) * s.get_visual_scroll_percent_x()) as i32 as f32;
            s.h_knob_bounds.set(hkb);
        }
        if s.scroll_y.get() {
            let vsb = s.v_scroll_bounds.get();
            let mut vkb = s.v_knob_bounds.get();
            vkb.y = vsb.y + ((vsb.height - vkb.height) * (1.0 - s.get_visual_scroll_percent_y())) as i32 as f32;
            s.v_knob_bounds.set(vkb);
        }

        // Calculate the widget's position depending on the scroll state and available widget area.
        let wab = s.widget_area_bounds.get();
        let mut y = wab.y;
        if !s.scroll_y.get() {
            y -= s.max_y.get() as i32 as f32;
        } else {
            y -= (s.max_y.get() - s.visual_amount_y.get()) as i32 as f32;
        }

        let mut x = wab.x;
        if s.scroll_x.get() {
            x -= s.visual_amount_x.get() as i32 as f32;
        }

        let style = s.style();
        if !s.fade_scroll_bars.get() && s.scrollbars_on_top.get() {
            if s.scroll_x.get() && s.h_scroll_on_bottom.get() {
                let mut scrollbar_height = 0.0f32;
                if let Some(k) = &style.h_scroll_knob {
                    scrollbar_height = k.get_min_height();
                }
                if let Some(h) = &style.h_scroll {
                    scrollbar_height = scrollbar_height.max(h.get_min_height());
                }
                y += scrollbar_height;
            }
            if s.scroll_y.get() && !s.v_scroll_on_right.get() {
                let mut scrollbar_width = 0.0f32;
                if let Some(k) = &style.h_scroll_knob {
                    scrollbar_width = k.get_min_width();
                }
                if let Some(h) = &style.h_scroll {
                    scrollbar_width = scrollbar_width.max(h.get_min_width());
                }
                x += scrollbar_width;
            }
        }

        widget.set_position(x, y);

        if let Some(set_culling_area) = widget.vt().set_culling_area {
            {
                let mut area = s.widget_culling_area.borrow_mut();
                area.x = -widget.x() + wab.x;
                area.y = -widget.y() + wab.y;
                area.width = wab.width;
                area.height = wab.height;
            }
            set_culling_area(&*widget, Some(s.widget_culling_area.clone()));
        }

        // Draw the background ninepatch.
        if let Some(bg) = &style.background {
            bg.draw(0.0, 0.0, this.get_width(), this.get_height());
        }

        // Caculate the scissor bounds based on the batch transform, the available widget area and the camera transform. We need
        // to project those to screen coordinates for OpenGL ES to consume.
        let mut scissor_bounds = Rect::default();
        Core::scene().calculate_scissors(&wab, &mut scissor_bounds);

        if s.clip.get() {
            // Enable scissors for widget area and draw the widget.
            if ScissorStack::push(&mut scissor_bounds) {
                this.draw_children();
                ScissorStack::pop();
            }
        } else {
            this.draw_children();
        }

        // Render scrollbars and knobs on top.
        let b = this.base();
        let color = b.color.get();
        Draw::color_rgba(color.r, color.g, color.b, color.a * b.parent_alpha.get() * interp::fade.apply(s.fade_alpha.get() / s.fade_alpha_seconds.get()));
        let (hsb, hkb, vsb, vkb) = (s.h_scroll_bounds.get(), s.h_knob_bounds.get(), s.v_scroll_bounds.get(), s.v_knob_bounds.get());
        if s.scroll_x.get() && s.scroll_y.get() {
            if let Some(corner) = &style.corner {
                corner.draw(hsb.x + hsb.width, hsb.y, vsb.width, vsb.y);
            }
        }
        if s.scroll_x.get() {
            if let Some(h) = &style.h_scroll {
                h.draw(hsb.x, hsb.y, hsb.width, hsb.height);
            }
            if let Some(k) = &style.h_scroll_knob {
                k.draw(hkb.x, hkb.y, hkb.width, hkb.height);
            }
        }
        if s.scroll_y.get() {
            if let Some(v) = &style.v_scroll {
                v.draw(vsb.x, vsb.y, vsb.width, vsb.height);
            }
            if let Some(k) = &style.v_scroll_knob {
                k.draw(vkb.x, vkb.y, vkb.width, vkb.height);
            }
        }

        s.widget_group.group.reset_transform();
    }

    /// Generate fling gesture.
    /// @param flingTime Time in seconds for which you want to fling last.
    /// @param velocityX Velocity for horizontal direction.
    /// @param velocityY Velocity for vertical direction.
    pub fn fling(&self, fling_time: f32, velocity_x: f32, velocity_y: f32) {
        self.fling_timer.set(fling_time);
        self.velocity_x.set(velocity_x);
        self.velocity_y.set(velocity_y);
    }

    pub fn get_pref_width(this: &dyn Element) -> f32 {
        let s = Self::sp(this);
        let mut width = 0.0f32;
        if let Some(widget) = s.widget.borrow().clone() {
            this.validate();
            width = widget.get_pref_width();
        }
        let style = s.style();
        if let Some(bg) = &style.background {
            width += bg.get_left_width() + bg.get_right_width();
        }
        if s.scroll_y.get() {
            let mut scrollbar_width = 0.0f32;
            if let Some(k) = &style.v_scroll_knob {
                scrollbar_width = k.get_min_width();
            }
            if let Some(v) = &style.v_scroll {
                scrollbar_width = scrollbar_width.max(v.get_min_width());
            }
            width += scrollbar_width;
        }
        width
    }

    pub fn get_pref_height(this: &dyn Element) -> f32 {
        let s = Self::sp(this);
        let mut height = 0.0f32;
        if let Some(widget) = s.widget.borrow().clone() {
            this.validate();
            height = widget.get_pref_height();
        }
        let style = s.style();
        if let Some(bg) = &style.background {
            height += bg.get_top_height() + bg.get_bottom_height();
        }
        if s.scroll_x.get() {
            let mut scrollbar_height = 0.0f32;
            if let Some(k) = &style.h_scroll_knob {
                scrollbar_height = k.get_min_height();
            }
            if let Some(h) = &style.h_scroll {
                scrollbar_height = scrollbar_height.max(h.get_min_height());
            }
            height += scrollbar_height;
        }
        height
    }

    /// Returns the actor embedded in this scroll pane, or null.
    pub fn get_widget(&self) -> Option<ElementRef> {
        self.widget.borrow().clone()
    }

    /// Sets the `Element` embedded in this scroll pane.
    /// @param widget May be null to remove any current actor.
    pub fn set_widget(&self, widget: Option<ElementRef>) {
        let this = self.self_ref();
        if let Some(w) = &widget {
            if same(&**w, &*this) {
                panic!("IllegalArgumentException: widget cannot be the ScrollPane.");
            }
        }
        let old = self.widget.borrow().clone();
        if let Some(old) = old {
            // `super.removeChild(widget)` is `removeChild(widget, true)`, which this class overrides
            this.remove_child_unfocus(&old, true);
        }
        *self.widget.borrow_mut() = widget.clone();
        if let Some(w) = widget {
            Group::add_child(&*this, w);
        }
    }

    pub fn remove_child(this: &dyn Element, actor: &ElementRef, unfocus: bool) -> bool {
        let s = Self::sp(this);
        let is_widget = s.widget.borrow().as_ref().is_some_and(|w| same(&**w, &**actor));
        if !is_widget {
            return false;
        }
        *s.widget.borrow_mut() = None;
        Group::remove_child(this, actor, unfocus)
    }

    pub fn hit(this: &dyn Element, x: f32, y: f32, touchable: bool) -> Option<ElementRef> {
        if x < 0.0 || x >= this.get_width() || y < 0.0 || y >= this.get_height() {
            return None;
        }
        let s = Self::sp(this);
        if s.scroll_x.get() && contains(&s.h_scroll_bounds.get(), x, y) {
            return Some(this.self_ref());
        }
        if s.scroll_y.get() && contains(&s.v_scroll_bounds.get(), x, y) {
            return Some(this.self_ref());
        }
        Group::hit(this, x, y, touchable)
    }

    /// Called whenever the x scroll amount is changed. (Java: `scrollX(float pixelsX)`)
    pub fn scroll_x_raw(&self, pixels_x: f32) {
        self.amount_x.set(pixels_x);
    }

    /// Called whenever the y scroll amount is changed. (Java: `scrollY(float pixelsY)`)
    pub fn scroll_y_raw(&self, pixels_y: f32) {
        self.amount_y.set(pixels_y);
    }

    /// Called whenever the visual x scroll amount is changed.
    pub fn visual_scroll_x(&self, pixels_x: f32) {
        self.visual_amount_x.set(pixels_x);
    }

    /// Called whenever the visual y scroll amount is changed.
    pub fn visual_scroll_y(&self, pixels_y: f32) {
        self.visual_amount_y.set(pixels_y);
    }

    /// Returns the amount to scroll horizontally when the mouse wheel is scrolled.
    pub fn get_mouse_wheel_x(&self) -> f32 {
        self.area_width.get().min(self.area_width.get() * 0.9 / 4.0)
    }

    /// Returns the amount to scroll vertically when the mouse wheel is scrolled.
    pub fn get_mouse_wheel_y(&self) -> f32 {
        self.area_height.get().min(self.area_height.get() * 0.9 / 4.0)
    }

    pub fn set_scroll_x_force(&self, pixels: f32) {
        self.visual_amount_x.set(pixels);
        self.amount_x.set(pixels);
    }

    /// Returns the x scroll position in pixels, where 0 is the left of the scroll pane.
    pub fn get_scroll_x(&self) -> f32 {
        self.amount_x.get()
    }

    pub fn set_scroll_y_force(&self, pixels: f32) {
        self.visual_amount_y.set(pixels);
        self.amount_y.set(pixels);
    }

    /// Returns the y scroll position in pixels, where 0 is the top of the scroll pane.
    pub fn get_scroll_y(&self) -> f32 {
        self.amount_y.get()
    }

    /// Sets the visual scroll amount equal to the scroll amount. This can be used when setting the scroll amount without
    /// animating.
    pub fn update_visual_scroll(&self) {
        self.visual_amount_x.set(self.amount_x.get());
        self.visual_amount_y.set(self.amount_y.get());
    }

    pub fn get_visual_scroll_x(&self) -> f32 {
        if !self.scroll_x.get() { 0.0 } else { self.visual_amount_x.get() }
    }

    pub fn get_visual_scroll_y(&self) -> f32 {
        if !self.scroll_y.get() { 0.0 } else { self.visual_amount_y.get() }
    }

    pub fn get_visual_scroll_percent_x(&self) -> f32 {
        Mathf::clamp(self.visual_amount_x.get() / self.max_x.get(), 0.0, 1.0)
    }

    pub fn get_visual_scroll_percent_y(&self) -> f32 {
        Mathf::clamp(self.visual_amount_y.get() / self.max_y.get(), 0.0, 1.0)
    }

    pub fn get_scroll_percent_x(&self) -> f32 {
        if (self.amount_x.get() / self.max_x.get()).is_nan() {
            return 1.0;
        }
        Mathf::clamp(self.amount_x.get() / self.max_x.get(), 0.0, 1.0)
    }

    pub fn set_scroll_percent_x(&self, percent_x: f32) {
        self.scroll_x_raw(self.max_x.get() * Mathf::clamp(percent_x, 0.0, 1.0));
    }

    pub fn get_scroll_percent_y(&self) -> f32 {
        if (self.amount_y.get() / self.max_y.get()).is_nan() {
            return 1.0;
        }
        Mathf::clamp(self.amount_y.get() / self.max_y.get(), 0.0, 1.0)
    }

    pub fn set_scroll_percent_y(&self, percent_y: f32) {
        self.scroll_y_raw(self.max_y.get() * Mathf::clamp(percent_y, 0.0, 1.0));
    }

    pub fn set_flick_scroll(&self, flick_scroll: bool) {
        if self.flick_scroll.get() == flick_scroll {
            return;
        }
        self.flick_scroll.set(flick_scroll);
        let this = self.self_ref();
        let flick: EventListenerRef = self.flick();
        if flick_scroll {
            this.add_listener(flick);
        } else {
            this.remove_listener(&flick);
        }
        this.invalidate();
    }

    pub fn set_flick_scroll_tap_square_size(&self, half_tap_square_size: f32) {
        self.flick().gesture.get_gesture_detector().set_tap_square_size(half_tap_square_size);
    }

    /// Sets the scroll offset so the specified rectangle is fully in view, if possible. Coordinates are in the scroll pane
    /// widget's coordinate system.
    pub fn scroll_to(&self, x: f32, y: f32, width: f32, height: f32) {
        self.scroll_to_center(x, y, width, height, false, false);
    }

    /// Sets the scroll offset so the specified rectangle is fully in view, and optionally centered vertically and/or
    /// horizontally, if possible. Coordinates are in the scroll pane widget's coordinate system.
    pub fn scroll_to_center(&self, x: f32, y: f32, width: f32, height: f32, center_horizontal: bool, center_vertical: bool) {
        let (area_width, area_height, max_x, max_y) = (self.area_width.get(), self.area_height.get(), self.max_x.get(), self.max_y.get());
        let mut amount_x = self.amount_x.get();
        if center_horizontal {
            amount_x = x - area_width / 2.0 + width / 2.0;
        } else {
            if x + width > amount_x + area_width {
                amount_x = x + width - area_width;
            }
            if x < amount_x {
                amount_x = x;
            }
        }
        self.scroll_x_raw(Mathf::clamp(amount_x, 0.0, max_x));

        let mut amount_y = self.amount_y.get();
        if center_vertical {
            amount_y = max_y - y + area_height / 2.0 - height / 2.0;
        } else {
            if amount_y > max_y - y - height + area_height {
                amount_y = max_y - y - height + area_height;
            }
            if amount_y < max_y - y {
                amount_y = max_y - y;
            }
        }
        self.scroll_y_raw(Mathf::clamp(amount_y, 0.0, max_y));
    }

    /// Returns the maximum scroll value in the x direction.
    pub fn get_max_x(&self) -> f32 {
        self.max_x.get()
    }

    /// Returns the maximum scroll value in the y direction.
    pub fn get_max_y(&self) -> f32 {
        self.max_y.get()
    }

    pub fn get_scroll_bar_height(&self) -> f32 {
        if !self.scroll_x.get() {
            return 0.0;
        }
        let style = self.style();
        let mut height = 0.0f32;
        if let Some(k) = &style.h_scroll_knob {
            height = k.get_min_height();
        }
        if let Some(h) = &style.h_scroll {
            height = height.max(h.get_min_height());
        }
        height
    }

    pub fn get_scroll_bar_width(&self) -> f32 {
        if !self.scroll_y.get() {
            return 0.0;
        }
        let style = self.style();
        let mut width = 0.0f32;
        if let Some(k) = &style.v_scroll_knob {
            width = k.get_min_width();
        }
        if let Some(v) = &style.v_scroll {
            width = width.max(v.get_min_width());
        }
        width
    }

    /// Returns the width of the scrolled viewport.
    pub fn get_scroll_width(&self) -> f32 {
        self.area_width.get()
    }

    /// Returns the height of the scrolled viewport.
    pub fn get_scroll_height(&self) -> f32 {
        self.area_height.get()
    }

    /// Returns true if the widget is larger than the scroll pane horizontally.
    pub fn is_scroll_x(&self) -> bool {
        self.scroll_x.get()
    }

    /// Set the x scroll position in pixels, where 0 is the left of the scroll pane.
    pub fn set_scroll_x(&self, pixels: f32) {
        self.scroll_x_raw(Mathf::clamp(pixels, 0.0, self.max_x.get()));
    }

    /// Returns true if the widget is larger than the scroll pane vertically.
    pub fn is_scroll_y(&self) -> bool {
        self.scroll_y.get()
    }

    /// Set the y scroll position in pixels, where 0 is the top of the scroll pane.
    pub fn set_scroll_y(&self, pixels: f32) {
        self.scroll_y_raw(Mathf::clamp(pixels, 0.0, self.max_y.get()));
    }

    /// Disables scrolling in a direction. The widget will be sized to the FlickScrollPane in the disabled direction.
    pub fn set_scrolling_disabled(&self, x: bool, y: bool) {
        self.disable_x.set(x);
        self.disable_y.set(y);
    }

    pub fn set_scrolling_disabled_x(&self, x: bool) {
        self.disable_x.set(x);
    }

    pub fn set_scrolling_disabled_y(&self, y: bool) {
        self.disable_y.set(y);
    }

    pub fn is_scrolling_disabled_x(&self) -> bool {
        self.disable_x.get()
    }

    pub fn is_scrolling_disabled_y(&self) -> bool {
        self.disable_y.get()
    }

    pub fn is_left_edge(&self) -> bool {
        !self.scroll_x.get() || self.amount_x.get() <= 0.0
    }

    pub fn is_right_edge(&self) -> bool {
        !self.scroll_x.get() || self.amount_x.get() >= self.max_x.get()
    }

    pub fn is_top_edge(&self) -> bool {
        !self.scroll_y.get() || self.amount_y.get() <= 0.0
    }

    pub fn is_bottom_edge(&self) -> bool {
        !self.scroll_y.get() || self.amount_y.get() >= self.max_y.get()
    }

    pub fn is_dragging(&self) -> bool {
        self.dragging_pointer.get() != -1
    }

    pub fn is_panning(&self) -> bool {
        self.flick().gesture.get_gesture_detector().is_panning()
    }

    pub fn is_flinging(&self) -> bool {
        self.fling_timer.get() > 0.0
    }

    /// Gets the flick scroll x velocity.
    pub fn get_velocity_x(&self) -> f32 {
        self.velocity_x.get()
    }

    /// Sets the flick scroll x velocity.
    pub fn set_velocity_x(&self, velocity_x: f32) {
        self.velocity_x.set(velocity_x);
    }

    /// Gets the flick scroll y velocity.
    pub fn get_velocity_y(&self) -> f32 {
        self.velocity_y.get()
    }

    pub fn set_velocity_y(&self, velocity_y: f32) {
        self.velocity_y.set(velocity_y);
    }

    /// For flick scroll, if true the widget can be scrolled slightly past its bounds and will animate back to its bounds
    /// when scrolling is stopped. Default is true.
    pub fn set_overscroll(&self, overscroll_x: bool, overscroll_y: bool) {
        self.overscroll_x.set(overscroll_x);
        self.overscroll_y.set(overscroll_y);
    }

    /// For flick scroll, sets the overscroll distance in pixels and the speed it returns to the widget's bounds in seconds.
    /// Default is 50, 30, 200.
    pub fn setup_overscroll(&self, distance: f32, speed_min: f32, speed_max: f32) {
        self.overscroll_distance.set(distance);
        self.overscroll_speed_min.set(speed_min);
        self.overscroll_speed_max.set(speed_max);
    }

    /// Forces enabling scrollbars (for non-flick scroll) and overscrolling (for flick scroll) in a direction, even if the
    /// contents do not exceed the bounds in that direction.
    pub fn set_force_scroll(&self, x: bool, y: bool) {
        self.force_scroll_x.set(x);
        self.force_scroll_y.set(y);
    }

    pub fn is_force_scroll_x(&self) -> bool {
        self.force_scroll_x.get()
    }

    pub fn is_force_scroll_y(&self) -> bool {
        self.force_scroll_y.get()
    }

    /// For flick scroll, sets the amount of time in seconds that a fling will continue to scroll. Default is 1.
    pub fn set_fling_time(&self, fling_time: f32) {
        self.fling_time.set(fling_time);
    }

    /// For flick scroll, prevents scrolling out of the widget's bounds. Default is true.
    pub fn set_clamp(&self, clamp: bool) {
        self.clamp.set(clamp);
    }

    /// Set the position of the vertical and horizontal scroll bars.
    pub fn set_scroll_bar_positions(&self, bottom: bool, right: bool) {
        self.h_scroll_on_bottom.set(bottom);
        self.v_scroll_on_right.set(right);
    }

    /// When true the scrollbars don't reduce the scrollable size and fade out after some time of not being used.
    pub fn set_fade_scroll_bars(&self, fade_scroll_bars: bool) {
        if self.fade_scroll_bars.get() == fade_scroll_bars {
            return;
        }
        self.fade_scroll_bars.set(fade_scroll_bars);
        if !fade_scroll_bars {
            self.fade_alpha.set(self.fade_alpha_seconds.get());
        }
        self.self_ref().invalidate();
    }

    pub fn setup_fade_scroll_bars(&self, fade_alpha_seconds: f32, fade_delay_seconds: f32) {
        self.fade_alpha_seconds.set(fade_alpha_seconds);
        self.fade_delay_seconds.set(fade_delay_seconds);
    }

    pub fn set_smooth_scrolling(&self, smooth_scrolling: bool) {
        self.smooth_scrolling.set(smooth_scrolling);
    }

    /// When false (the default), the widget is clipped so it is not drawn under the scrollbars. When true, the widget is
    /// clipped to the entire scroll pane bounds and the scrollbars are drawn on top of the widget. If
    /// `setFadeScrollBars(boolean)` is true, the scroll bars are always drawn on top.
    pub fn set_scrollbars_on_top(&self, scrollbars_on_top: bool) {
        self.scrollbars_on_top.set(scrollbars_on_top);
        self.self_ref().invalidate();
    }

    pub fn get_variable_size_knobs(&self) -> bool {
        self.variable_size_knobs.get()
    }

    /// If true, the scroll knobs are sized based on `getMaxX()` or `getMaxY()`. If false, the scroll knobs are sized
    /// based on `Drawable#getMinWidth()` or `Drawable#getMinHeight()`. Default is true.
    pub fn set_variable_size_knobs(&self, variable_size_knobs: bool) {
        self.variable_size_knobs.set(variable_size_knobs);
    }

    /// When true (default) and flick scrolling begins, `cancelTouchFocus()` is called. This causes any widgets inside the
    /// scrollpane that have received touchDown to receive touchUp when flick scrolling begins.
    pub fn set_cancel_touch_focus(&self, cancel_touch_focus: bool) {
        self.cancel_touch_focus.set(cancel_touch_focus);
    }
}

crate::impl_element!(ScrollPane, widget_group, ScrollPane::VT);

impl std::ops::Deref for ScrollPane {
    type Target = WidgetGroup;

    fn deref(&self) -> &WidgetGroup {
        &self.widget_group
    }
}
