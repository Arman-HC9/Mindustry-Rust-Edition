// port of: Arc-160.8/arc-core/src/arc/scene/ui/ProgressBar.java

//! A progress bar is a widget that visually displays the progress of some activity or a value within given range. The
//! progress bar has a range (min, max) and a stepping between each value it represents. The percentage of completeness
//! typically starts out as an empty progress bar and gradually becomes filled in as the task or variable value progresses.
//!
//! `ChangeEvent` is fired when the progress bar knob is moved. Cancelling the event will move the knob to where it was
//! previously.
//!
//! For a horizontal progress bar, its preferred height is determined by the larger of the knob and background, and the
//! preferred width is 140, a relatively arbitrary size. These parameters are reversed for a vertical progress bar.
//! @author mzechner
//! @author Nathan Sweet
//!
//! Port notes: the overridable `getKnobDrawable` is the `knob_drawable` function of the part (set by `Slider`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::core::Core;
use crate::graphics::g2d::draw::Draw;
use crate::math::interp::{self, Interp};
use crate::math::mathf::Mathf;
use crate::rt::java::math_round_f;
use crate::scene::element::{new_element, BaseElement, Element, ElementExt, ElementVt};
use crate::scene::event::change_listener::ChangeEvent;
use crate::scene::style::drawable::DrawableRef;
use crate::scene::style::style::Style;

/// The style for a progress bar, see `ProgressBar`.
/// @author mzechner
/// @author Nathan Sweet
#[derive(Clone, Default)]
pub struct ProgressBarStyle {
    /// The progress bar background, stretched only in one direction. Optional.
    pub background: Option<DrawableRef>,
    /// Optional.
    pub disabled_background: Option<DrawableRef>,
    /// Optional, centered on the background.
    pub knob: Option<DrawableRef>,
    pub disabled_knob: Option<DrawableRef>,
    /// Optional.
    pub knob_before: Option<DrawableRef>,
    pub knob_after: Option<DrawableRef>,
    pub disabled_knob_before: Option<DrawableRef>,
    pub disabled_knob_after: Option<DrawableRef>,
}

impl Style for ProgressBarStyle {}

impl ProgressBarStyle {
    pub fn new() -> Self {
        Self::default()
    }

    /// `ProgressBarStyle(Drawable background, Drawable knob)`
    pub fn new_drawables(background: Option<DrawableRef>, knob: Option<DrawableRef>) -> Self {
        ProgressBarStyle { background, knob, ..Self::default() }
    }

    /// `ProgressBarStyle(ProgressBarStyle style)`
    pub fn copy(style: &ProgressBarStyle) -> Self {
        style.clone()
    }
}

pub struct ProgressBar {
    pub element: BaseElement,
    pub(crate) vertical: bool,
    pub(crate) position: Cell<f32>,
    pub(crate) disabled: Cell<bool>,
    style: RefCell<Option<Rc<ProgressBarStyle>>>,
    min: Cell<f32>,
    max: Cell<f32>,
    step_size: Cell<f32>,
    value: Cell<f32>,
    animate_from_value: Cell<f32>,
    animate_duration: Cell<f32>,
    animate_time: Cell<f32>,
    animate_interpolation: Cell<&'static dyn Interp>,
    visual_interpolation: Cell<&'static dyn Interp>,
    round: Cell<bool>,
    /// `getKnobDrawable()` (overridden by `Slider`)
    pub(crate) knob_drawable: Cell<fn(&dyn Element) -> Option<DrawableRef>>,
}

fn opt_round(v: f32) -> f32 {
    math_round_f(v) as f32
}

impl ProgressBar {
    pub const VT: ElementVt = ElementVt {
        class_name: "arc.scene.ui.ProgressBar",
        act: Self::act,
        draw: Self::draw,
        get_pref_width: Self::get_pref_width,
        get_pref_height: Self::get_pref_height,
        is_disabled: Some(|e| Self::pb(e).disabled.get()),
        set_disabled: Some(|e, d| Self::pb(e).disabled.set(d)),
        ..BaseElement::VT
    };

    /// The fields of `ProgressBar(float min, float max, float stepSize, boolean vertical, ProgressBarStyle style)` (the
    /// rest of the constructor is [`ProgressBar::init`]).
    pub fn new_part(min: f32, max: f32, step_size: f32, vertical: bool) -> ProgressBar {
        if min > max {
            panic!(
                "IllegalArgumentException: max must be > min. min,max: {}, {}",
                crate::rt::java::float_to_string(min),
                crate::rt::java::float_to_string(max)
            );
        }
        if step_size <= 0.0 {
            panic!("IllegalArgumentException: stepSize must be > 0: {}", crate::rt::java::float_to_string(step_size));
        }
        ProgressBar {
            element: BaseElement::new(),
            vertical,
            position: Cell::new(0.0),
            disabled: Cell::new(false),
            style: RefCell::new(None),
            min: Cell::new(min),
            max: Cell::new(max),
            step_size: Cell::new(step_size),
            value: Cell::new(min),
            animate_from_value: Cell::new(0.0),
            animate_duration: Cell::new(0.0),
            animate_time: Cell::new(0.0),
            animate_interpolation: Cell::new(&interp::linear),
            visual_interpolation: Cell::new(&interp::linear),
            round: Cell::new(true),
            knob_drawable: Cell::new(Self::get_knob_drawable_base),
        }
    }

    /// The body of the constructor (`setStyle` and `setSize`).
    pub fn init(this: &dyn Element, style: Rc<ProgressBarStyle>) {
        Self::pb(this).set_style(style);
        this.set_size(this.get_pref_width(), this.get_pref_height());
    }

    /// `new ProgressBar(float min, float max, float stepSize, boolean vertical, ProgressBarStyle style)`
    pub fn new(min: f32, max: f32, step_size: f32, vertical: bool, style: Rc<ProgressBarStyle>) -> Rc<ProgressBar> {
        let p = new_element(Self::new_part(min, max, step_size, vertical));
        Self::init(&*p, style);
        p
    }

    pub(crate) fn pb(this: &dyn Element) -> &ProgressBar {
        this.find_class::<ProgressBar>().unwrap()
    }

    pub fn get_style(&self) -> Rc<ProgressBarStyle> {
        self.style.borrow().clone().unwrap_or_else(|| panic!("NullPointerException: style is null"))
    }

    pub fn set_style(&self, style: Rc<ProgressBarStyle>) {
        *self.style.borrow_mut() = Some(style);
        self.self_ref().invalidate_hierarchy();
    }

    pub fn act(this: &dyn Element, delta: f32) {
        BaseElement::act(this, delta);
        let s = Self::pb(this);
        if s.animate_time.get() > 0.0 {
            s.animate_time.set(s.animate_time.get() - delta);
            if let Some(stage) = this.get_scene() {
                if stage.get_actions_request_rendering() {
                    Core::graphics().request_rendering();
                }
            }
        }
    }

    fn background(&self) -> Option<DrawableRef> {
        let style = self.get_style();
        if self.disabled.get() && style.disabled_background.is_some() { style.disabled_background.clone() } else { style.background.clone() }
    }

    pub fn draw(this: &dyn Element) {
        let s = Self::pb(this);
        let style = s.get_style();
        let disabled = s.disabled.get();
        let knob = (s.knob_drawable.get())(this);
        let bg = s.background();
        let knob_before = if disabled && style.disabled_knob_before.is_some() { style.disabled_knob_before.clone() } else { style.knob_before.clone() };
        let knob_after = if disabled && style.disabled_knob_after.is_some() { style.disabled_knob_after.clone() } else { style.knob_after.clone() };

        let b = this.base();
        let color = b.color.get();
        let x = b.x.get();
        let y = b.y.get();
        let width = this.get_width();
        let height = this.get_height();
        let knob_height = knob.as_ref().map_or(0.0, |k| k.get_min_height());
        let knob_width = knob.as_ref().map_or(0.0, |k| k.get_min_width());
        let percent = s.get_visual_percent();
        let round = s.round.get();
        let (min, max) = (s.min.get(), s.max.get());

        Draw::color_rgba(color.r, color.g, color.b, color.a * b.parent_alpha.get());

        if s.vertical {
            let mut position_height = height;

            let mut bg_top_height = 0.0;
            if let Some(bg) = &bg {
                if round {
                    bg.draw(opt_round(x + (width - bg.get_min_width()) * 0.5), y, opt_round(bg.get_min_width()), height);
                } else {
                    bg.draw(x + width - bg.get_min_width() * 0.5, y, bg.get_min_width(), height);
                }
                bg_top_height = bg.get_top_height();
                position_height -= bg_top_height + bg.get_bottom_height();
            }

            let mut knob_height_half = 0.0;
            if min != max {
                let mut position;
                if knob.is_none() {
                    knob_height_half = knob_before.as_ref().map_or(0.0, |k| k.get_min_height() * 0.5);
                    position = (position_height - knob_height_half) * percent;
                    position = (position_height - knob_height_half).min(position);
                } else {
                    knob_height_half = knob_height * 0.5;
                    position = (position_height - knob_height) * percent;
                    let bg = bg.as_ref().unwrap_or_else(|| panic!("NullPointerException: background is null"));
                    position = (position_height - knob_height).min(position) + bg.get_bottom_height();
                }
                s.position.set(position.max(0.0));
            }
            let position = s.position.get();

            if let Some(kb) = &knob_before {
                let offset = if bg.is_some() { bg_top_height } else { 0.0 };
                if round {
                    kb.draw(opt_round(x + (width - kb.get_min_width()) * 0.5), opt_round(y + offset), opt_round(kb.get_min_width()), opt_round(position + knob_height_half));
                } else {
                    kb.draw(x + (width - kb.get_min_width()) * 0.5, y + offset, kb.get_min_width(), position + knob_height_half);
                }
            }
            if let Some(ka) = &knob_after {
                if round {
                    ka.draw(
                        opt_round(x + (width - ka.get_min_width()) * 0.5),
                        opt_round(y + position + knob_height_half),
                        opt_round(ka.get_min_width()),
                        opt_round(height - position - knob_height_half),
                    );
                } else {
                    ka.draw(x + (width - ka.get_min_width()) * 0.5, y + position + knob_height_half, ka.get_min_width(), height - position - knob_height_half);
                }
            }
            if let Some(k) = &knob {
                if round {
                    k.draw(opt_round(x + (width - knob_width) * 0.5), opt_round(y + position), opt_round(knob_width), opt_round(knob_height));
                } else {
                    k.draw(x + (width - knob_width) * 0.5, y + position, knob_width, knob_height);
                }
            }
        } else {
            let position_width = width;

            let bg_left_width = 0.0;
            if let Some(bg) = &bg {
                //currently draws background under *everything*, not limited by bg height
                bg.draw(x, y, width, height);
            }

            let mut knob_width_half = 0.0;
            if min != max {
                let mut position;
                if knob.is_none() {
                    knob_width_half = knob_before.as_ref().map_or(0.0, |k| k.get_min_width() * 0.5);
                    position = (position_width - knob_width_half) * percent;
                    position = (position_width - knob_width_half).min(position);
                } else {
                    knob_width_half = knob_width * 0.5;
                    position = (position_width - knob_width) * percent;
                    position = (position_width - knob_width).min(position) + bg_left_width;
                }
                s.position.set(position.max(0.0));
            }
            let position = s.position.get();

            if let Some(kb) = &knob_before {
                let offset = if bg.is_some() { bg_left_width } else { 0.0 };
                if round {
                    kb.draw(opt_round(x + offset), opt_round(y + (height - kb.get_min_height()) * 0.5), opt_round(position + knob_width_half), opt_round(kb.get_min_height()));
                } else {
                    kb.draw(x + offset, y + (height - kb.get_min_height()) * 0.5, position + knob_width_half, kb.get_min_height());
                }
            }
            if let Some(ka) = &knob_after {
                if round {
                    ka.draw(
                        opt_round(x + position + knob_width_half),
                        opt_round(y + (height - ka.get_min_height()) * 0.5),
                        opt_round(width - position - knob_width_half),
                        opt_round(ka.get_min_height()),
                    );
                } else {
                    ka.draw(x + position + knob_width_half, y + (height - ka.get_min_height()) * 0.5, width - position - knob_width_half, ka.get_min_height());
                }
            }
            if let Some(k) = &knob {
                if round {
                    k.draw(opt_round(x + position), opt_round(y + (height - knob_height) * 0.5), opt_round(knob_width), opt_round(knob_height));
                } else {
                    k.draw(x + position, y + (height - knob_height) * 0.5, knob_width, knob_height);
                }
            }
        }
    }

    pub fn get_value(&self) -> f32 {
        self.value.get()
    }

    /// If `setAnimateDuration(float) animating` the progress bar value, this returns the value current displayed.
    pub fn get_visual_value(&self) -> f32 {
        if self.animate_time.get() > 0.0 {
            return self.animate_interpolation.get().apply_range(self.animate_from_value.get(), self.value.get(), 1.0 - self.animate_time.get() / self.animate_duration.get());
        }
        self.value.get()
    }

    pub fn get_percent(&self) -> f32 {
        (self.value.get() - self.min.get()) / (self.max.get() - self.min.get())
    }

    pub fn get_visual_percent(&self) -> f32 {
        self.visual_interpolation.get().apply((self.get_visual_value() - self.min.get()) / (self.max.get() - self.min.get()))
    }

    /// `getKnobDrawable()` of `ProgressBar`.
    pub fn get_knob_drawable_base(this: &dyn Element) -> Option<DrawableRef> {
        let s = Self::pb(this);
        let style = s.get_style();
        if s.disabled.get() && style.disabled_knob.is_some() { style.disabled_knob.clone() } else { style.knob.clone() }
    }

    /// `getKnobDrawable()` (virtual)
    pub fn get_knob_drawable(&self) -> Option<DrawableRef> {
        (self.knob_drawable.get())(&*self.self_ref())
    }

    /// Returns progress bar visual position within the range.
    pub fn get_knob_position(&self) -> f32 {
        self.position.get()
    }

    /// Sets the progress bar position, rounded to the value of step size and clamped to the minimum and maximum values.
    /// `clamp(float)` can be overridden to allow values outside of the progress bar's min/max range.
    /// @return false if the value was not changed because the progress bar already had the value or it was canceled by a
    /// listener.
    pub fn set_value(&self, value: f32) -> bool {
        self.set_value_fire(value, true)
    }

    /// `setValue(float value, boolean fireChanged)`
    pub fn set_value_fire(&self, value: f32, fire_changed: bool) -> bool {
        let value = self.clamp(math_round_f(value / self.step_size.get()) as f32 * self.step_size.get());
        let old_value = self.value.get();
        if value == old_value {
            return false;
        }
        let old_visual_value = self.get_visual_value();
        self.value.set(value);
        let cancelled = fire_changed && self.self_ref().fire(&ChangeEvent::new());
        if cancelled {
            self.value.set(old_value);
        } else if self.animate_duration.get() > 0.0 {
            self.animate_from_value.set(old_visual_value);
            self.animate_time.set(self.animate_duration.get());
        }
        !cancelled
    }

    /// Clamps the value to the progress bar's min/max range. This can be overridden to allow a range different from the
    /// progress bar knob's range.
    pub fn clamp(&self, value: f32) -> f32 {
        Mathf::clamp(value, self.min.get(), self.max.get())
    }

    /// Sets the range of this progress bar. The progress bar's current value is clamped to the range.
    pub fn set_range(&self, min: f32, max: f32) {
        if min > max {
            panic!("IllegalArgumentException: min must be <= max");
        }
        self.min.set(min);
        self.max.set(max);
        if self.value.get() < min {
            self.set_value(min);
        } else if self.value.get() > max {
            self.set_value(max);
        }
    }

    pub fn get_pref_width(this: &dyn Element) -> f32 {
        let s = Self::pb(this);
        if s.vertical {
            let knob = (s.knob_drawable.get())(this);
            let bg = s.background().unwrap_or_else(|| panic!("NullPointerException: background is null"));
            knob.map_or(0.0, |k| k.get_min_width()).max(bg.get_min_width())
        } else {
            140.0
        }
    }

    pub fn get_pref_height(this: &dyn Element) -> f32 {
        let s = Self::pb(this);
        if s.vertical {
            140.0
        } else {
            let knob = (s.knob_drawable.get())(this);
            let bg = s.background();
            knob.map_or(0.0, |k| k.get_min_height()).max(bg.map_or(0.0, |b| b.get_min_height()))
        }
    }

    pub fn get_min_value(&self) -> f32 {
        self.min.get()
    }

    pub fn get_max_value(&self) -> f32 {
        self.max.get()
    }

    pub fn get_step_size(&self) -> f32 {
        self.step_size.get()
    }

    pub fn set_step_size(&self, step_size: f32) {
        if step_size <= 0.0 {
            panic!("IllegalArgumentException: steps must be > 0: {}", crate::rt::java::float_to_string(step_size));
        }
        self.step_size.set(step_size);
    }

    /// If > 0, changes to the progress bar value via `setValue(float)` will happen over this duration in seconds.
    pub fn set_animate_duration(&self, duration: f32) {
        self.animate_duration.set(duration);
    }

    /// Sets the interpolation to use for `setAnimateDuration(float)`.
    pub fn set_animate_interpolation(&self, animate_interpolation: &'static dyn Interp) {
        self.animate_interpolation.set(animate_interpolation);
    }

    /// Sets the interpolation to use for display.
    pub fn set_visual_interpolation(&self, interpolation: &'static dyn Interp) {
        self.visual_interpolation.set(interpolation);
    }

    /// If true (the default), inner Drawable positions and sizes are rounded to integers.
    pub fn set_round(&self, round: bool) {
        self.round.set(round);
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled.get()
    }

    pub fn set_disabled(&self, disabled: bool) {
        self.disabled.set(disabled);
    }

    /// True if the progress bar is vertical, false if it is horizontal.
    pub fn is_vertical(&self) -> bool {
        self.vertical
    }
}

crate::impl_element!(ProgressBar, element, ProgressBar::VT);
