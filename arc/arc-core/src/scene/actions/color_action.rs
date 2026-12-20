// port of: Arc-160.8/arc-core/src/arc/scene/actions/ColorAction.java

//! Sets the element's color (or a specified color), from the current to the new color. Note this action transitions from
//! the color at the time the action starts to the specified color.
//! @author Nathan Sweet

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::alpha_action::ColorTarget;
use super::temporal_action::{TemporalAction, TemporalActionT};
use crate::graphics::color::Color;
use crate::scene::action::ActionBase;

#[derive(Default)]
pub struct ColorAction {
    pub base: ActionBase,
    pub temporal: TemporalAction,
    end: Cell<Color>,
    start_r: Cell<f32>,
    start_g: Cell<f32>,
    start_b: Cell<f32>,
    start_a: Cell<f32>,
    color: RefCell<Option<ColorTarget>>,
}

impl ColorAction {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_color(&self) -> Option<ColorTarget> {
        self.color.borrow().clone()
    }

    /// Sets the color to modify. If null (the default), the `Element#getColor() element's color` will be used.
    pub fn set_color(&self, color: Option<ColorTarget>) {
        *self.color.borrow_mut() = color;
    }

    pub fn get_end_color(&self) -> Color {
        self.end.get()
    }

    /// Sets the color to transition to. Required.
    pub fn set_end_color(&self, color: &Color) {
        self.end.set(*color);
    }
}

impl TemporalActionT for ColorAction {
    fn temporal(&self) -> &TemporalAction {
        &self.temporal
    }

    fn begin(&self) {
        if self.color.borrow().is_none() {
            *self.color.borrow_mut() = Some(ColorTarget::Element(Rc::downgrade(&self.base.target_ref())));
        }
        let c = self.color.borrow().as_ref().unwrap().get();
        self.start_r.set(c.r);
        self.start_g.set(c.g);
        self.start_b.set(c.b);
        self.start_a.set(c.a);
    }

    fn update(&self, percent: f32) {
        let end = self.end.get();
        let r = self.start_r.get() + (end.r - self.start_r.get()) * percent;
        let g = self.start_g.get() + (end.g - self.start_g.get()) * percent;
        let b = self.start_b.get() + (end.b - self.start_b.get()) * percent;
        let a = self.start_a.get() + (end.a - self.start_a.get()) * percent;
        let target = self.color.borrow().clone().unwrap();
        let mut c = target.get();
        c.set(r, g, b, a);
        target.set(c);
    }
}

crate::temporal_action_impl!(ColorAction, "arc.scene.actions.ColorAction", base: base, temporal: temporal, reset: |s| {
    *s.color.borrow_mut() = None;
});

impl std::ops::Deref for ColorAction {
    type Target = TemporalAction;

    fn deref(&self) -> &TemporalAction {
        &self.temporal
    }
}
