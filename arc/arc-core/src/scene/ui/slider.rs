// port of: Arc-160.8/arc-core/src/arc/scene/ui/Slider.java

//! A slider is a horizontal indicator that allows a user to set a value. The slider has a range (min, max) and a stepping
//! between each value the slider represents.
//!
//! `ChangeEvent` is fired when the slider knob is moved. Canceling the event will move the knob to where it was previously.
//!
//! For a horizontal progress bar, its preferred height is determined by the larger of the knob and background, and the
//! preferred width is 140, a relatively arbitrary size. These parameters are reversed for a vertical progress bar.
//! @author mzechner
//! @author Nathan Sweet

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use super::progress_bar::{ProgressBar, ProgressBarStyle};
use crate::core::Core;
use crate::func::floatc::Floatc;
use crate::input::key_code::KeyCode;
use crate::math::interp::{self, Interp};
use crate::scene::element::{new_element, Element, ElementExt, ElementRef, ElementVt};
use crate::scene::event::change_listener::ChangeEvent;
use crate::scene::event::hand_cursor_listener::HandCursorListener;
use crate::scene::event::input_event::InputEvent;
use crate::scene::event::input_listener::InputListener;
use crate::scene::style::drawable::DrawableRef;
use crate::scene::style::style::Style;

/// The style for a slider, see `Slider`.
/// @author mzechner
/// @author Nathan Sweet
#[derive(Clone, Default)]
pub struct SliderStyle {
    pub bar: ProgressBarStyle,
    /// Optional.
    pub knob_over: Option<DrawableRef>,
    pub knob_down: Option<DrawableRef>,
}

impl Style for SliderStyle {}

impl std::ops::Deref for SliderStyle {
    type Target = ProgressBarStyle;

    fn deref(&self) -> &ProgressBarStyle {
        &self.bar
    }
}

impl std::ops::DerefMut for SliderStyle {
    fn deref_mut(&mut self) -> &mut ProgressBarStyle {
        &mut self.bar
    }
}

pub struct Slider {
    pub bar: ProgressBar,
    pub(crate) dragging_pointer: Cell<i32>,
    pub(crate) mouse_over: Cell<bool>,
    visual_interpolation_inverse: Cell<&'static dyn Interp>,
    snap_values: RefCell<Option<Vec<f32>>>,
    threshold: Cell<f32>,
    style: RefCell<Option<Rc<SliderStyle>>>,
}

struct SliderListener(Weak<dyn Element>);

impl SliderListener {
    fn slider(&self) -> Option<ElementRef> {
        self.0.upgrade()
    }
}

impl InputListener for SliderListener {
    fn touch_down(&self, _event: &InputEvent, x: f32, y: f32, pointer: i32, _button: KeyCode) -> bool {
        let Some(e) = self.slider() else { return false };
        let s = Slider::sl(&*e);
        if s.bar.disabled.get() {
            return false;
        }
        if s.dragging_pointer.get() != -1 {
            return false;
        }
        s.dragging_pointer.set(pointer);
        s.calculate_position_and_value(x, y);
        true
    }

    fn touch_up(&self, _event: &InputEvent, x: f32, y: f32, pointer: i32, _button: KeyCode) {
        let Some(e) = self.slider() else { return };
        let s = Slider::sl(&*e);
        if pointer != s.dragging_pointer.get() {
            return;
        }
        s.dragging_pointer.set(-1);
        if !s.calculate_position_and_value(x, y) {
            // Fire an event on touchUp even if the value didn't change, so listeners can see when a drag ends via isDragging.
            e.fire(&ChangeEvent::new());
        }
    }

    fn touch_dragged(&self, _event: &InputEvent, x: f32, y: f32, _pointer: i32) {
        if let Some(e) = self.slider() {
            Slider::sl(&*e).calculate_position_and_value(x, y);
        }
    }

    fn enter(&self, _event: &InputEvent, _x: f32, _y: f32, pointer: i32, _from_actor: Option<&ElementRef>) {
        if let Some(e) = self.slider() {
            if pointer == -1 {
                Slider::sl(&*e).mouse_over.set(true);
            }
        }
    }

    fn exit(&self, _event: &InputEvent, _x: f32, _y: f32, pointer: i32, _to_actor: Option<&ElementRef>) {
        if let Some(e) = self.slider() {
            if pointer == -1 {
                Slider::sl(&*e).mouse_over.set(false);
            }
        }
    }
}

impl Slider {
    pub const VT: ElementVt = ElementVt { class_name: "arc.scene.ui.Slider", ..ProgressBar::VT };

    /// `new Slider(float min, float max, float stepSize, boolean vertical)` (the scene's default `SliderStyle`)
    pub fn new(min: f32, max: f32, step_size: f32, vertical: bool) -> Rc<Slider> {
        Self::new_style(min, max, step_size, vertical, Core::scene().get_style::<SliderStyle>())
    }

    /// `new Slider(float min, float max, float stepSize, boolean vertical, SliderStyle style)`
    pub fn new_style(min: f32, max: f32, step_size: f32, vertical: bool, style: Rc<SliderStyle>) -> Rc<Slider> {
        let bar = ProgressBar::new_part(min, max, step_size, vertical);
        bar.knob_drawable.set(Self::get_knob_drawable);
        let s = new_element(Slider {
            bar,
            dragging_pointer: Cell::new(-1),
            mouse_over: Cell::new(false),
            visual_interpolation_inverse: Cell::new(&interp::linear),
            snap_values: RefCell::new(None),
            threshold: Cell::new(0.0),
            style: RefCell::new(Some(style.clone())),
        });
        ProgressBar::init(&*s, Rc::new(style.bar.clone()));
        s.add_listener(Rc::new(HandCursorListener::new()));
        s.add_listener(Rc::new(SliderListener(Rc::downgrade(&(s.clone() as ElementRef)))));
        s
    }

    fn sl(this: &dyn Element) -> &Slider {
        this.find_class::<Slider>().unwrap()
    }

    pub fn get_style(&self) -> Rc<SliderStyle> {
        self.style.borrow().clone().unwrap_or_else(|| panic!("NullPointerException: style is null"))
    }

    pub fn set_style(&self, style: Rc<SliderStyle>) {
        *self.style.borrow_mut() = Some(style.clone());
        self.bar.set_style(Rc::new(style.bar.clone()));
    }

    fn get_knob_drawable(this: &dyn Element) -> Option<DrawableRef> {
        let s = Self::sl(this);
        let style = s.get_style();
        if s.bar.disabled.get() && style.disabled_knob.is_some() {
            style.disabled_knob.clone()
        } else if s.is_dragging() && style.knob_down.is_some() {
            style.knob_down.clone()
        } else if s.mouse_over.get() && style.knob_over.is_some() {
            style.knob_over.clone()
        } else {
            style.knob.clone()
        }
    }

    pub(crate) fn calculate_position_and_value(&self, x: f32, y: f32) -> bool {
        let this = self.self_ref();
        let style = self.get_style();
        let knob = Self::get_knob_drawable(&*this);
        let bg = if self.bar.disabled.get() && style.disabled_background.is_some() { style.disabled_background.clone() } else { style.background.clone() };
        let bg = bg.unwrap_or_else(|| panic!("NullPointerException: background is null"));

        let old_position = self.bar.position.get();

        let min = self.bar.get_min_value();
        let max = self.bar.get_max_value();
        let mut value;
        if self.bar.vertical {
            let height = this.get_height() - bg.get_top_height() - bg.get_bottom_height();
            let knob_height = knob.as_ref().map_or(0.0, |k| k.get_min_height());
            let mut position = y - bg.get_bottom_height() - knob_height * 0.5;
            value = min + (max - min) * self.visual_interpolation_inverse.get().apply(position / (height - knob_height));
            position = position.max(0.0);
            position = (height - knob_height).min(position);
            self.bar.position.set(position);
        } else {
            let width = this.get_width() - bg.get_left_width() - bg.get_right_width();
            let knob_width = knob.as_ref().map_or(0.0, |k| k.get_min_width());
            let mut position = x - bg.get_left_width() - knob_width * 0.5;
            value = min + (max - min) * self.visual_interpolation_inverse.get().apply(position / (width - knob_width));
            position = position.max(0.0);
            position = (width - knob_width).min(position);
            self.bar.position.set(position);
        }

        let old_value = value;
        if !Core::input().key_down(KeyCode::shiftLeft) && !Core::input().key_down(KeyCode::shiftRight) {
            value = self.snap(value);
        }
        let value_set = self.bar.set_value(value);
        if value == old_value {
            self.bar.position.set(old_position);
        }
        value_set
    }

    /// Adds a change listener that receives the value.
    pub fn moved(&self, listener: Floatc) {
        let weak = Rc::downgrade(&self.self_ref());
        self.self_ref().changed(Rc::new(move || {
            if let Some(e) = weak.upgrade() {
                listener(Self::sl(&*e).bar.get_value());
            }
        }));
    }

    /// Returns a snapped value.
    pub fn snap(&self, value: f32) -> f32 {
        let snap_values = self.snap_values.borrow();
        let Some(snap_values) = snap_values.as_ref() else { return value };
        for v in snap_values {
            if (value - v).abs() <= self.threshold.get() {
                return *v;
            }
        }
        value
    }

    /// Will make this progress bar snap to the specified values, if the knob is within the threshold.
    /// @param values May be null.
    pub fn set_snap_to_values(&self, values: Option<Vec<f32>>, threshold: f32) {
        *self.snap_values.borrow_mut() = values;
        self.threshold.set(threshold);
    }

    /// Returns true if the slider is being dragged.
    pub fn is_dragging(&self) -> bool {
        self.dragging_pointer.get() != -1
    }

    /// Sets the inverse interpolation to use for display. This should perform the inverse of the
    /// `setVisualInterpolation(Interp) visual interpolation`.
    pub fn set_visual_interpolation_inverse(&self, interpolation: &'static dyn Interp) {
        self.visual_interpolation_inverse.set(interpolation);
    }
}

crate::impl_element!(Slider, bar, Slider::VT);

impl std::ops::Deref for Slider {
    type Target = ProgressBar;

    fn deref(&self) -> &ProgressBar {
        &self.bar
    }
}
