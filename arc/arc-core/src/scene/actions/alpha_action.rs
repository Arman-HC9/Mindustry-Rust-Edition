// port of: Arc-160.8/arc-core/src/arc/scene/actions/AlphaAction.java

//! Sets the alpha for an element's color (or a specified color), from the current alpha to the new alpha. Note this action
//! transitions from the alpha at the time the action starts to the specified alpha.
//! @author Nathan Sweet
//!
//! Port notes: the Java `Color color` reference (the target's `color` or a user color) is a [`ColorTarget`].

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use super::temporal_action::{TemporalAction, TemporalActionT};
use crate::graphics::color::Color;
use crate::scene::action::ActionBase;
use crate::scene::element::Element;

/// A mutable `Color` reference: an element's `color` field, or a shared user color.
#[derive(Clone)]
pub enum ColorTarget {
    Element(Weak<dyn Element>),
    Custom(Rc<Cell<Color>>),
}

impl ColorTarget {
    pub fn get(&self) -> Color {
        match self {
            ColorTarget::Element(e) => e.upgrade().map(|e| e.base().color.get()).unwrap_or_default(),
            ColorTarget::Custom(c) => c.get(),
        }
    }

    pub fn set(&self, color: Color) {
        match self {
            ColorTarget::Element(e) => {
                if let Some(e) = e.upgrade() {
                    e.base().color.set(color);
                }
            }
            ColorTarget::Custom(c) => c.set(color),
        }
    }
}

#[derive(Default)]
pub struct AlphaAction {
    pub base: ActionBase,
    pub temporal: TemporalAction,
    start: Cell<f32>,
    end: Cell<f32>,
    color: RefCell<Option<ColorTarget>>,
}

impl AlphaAction {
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

    pub fn get_alpha(&self) -> f32 {
        self.end.get()
    }

    pub fn set_alpha(&self, alpha: f32) {
        self.end.set(alpha);
    }
}

impl TemporalActionT for AlphaAction {
    fn temporal(&self) -> &TemporalAction {
        &self.temporal
    }

    fn begin(&self) {
        if self.color.borrow().is_none() {
            *self.color.borrow_mut() = Some(ColorTarget::Element(Rc::downgrade(&self.base.target_ref())));
        }
        self.start.set(self.color.borrow().as_ref().unwrap().get().a);
    }

    fn update(&self, percent: f32) {
        let target = self.color.borrow().clone().unwrap();
        let mut c = target.get();
        c.a = self.start.get() + (self.end.get() - self.start.get()) * percent;
        target.set(c);
    }
}

crate::temporal_action_impl!(AlphaAction, "arc.scene.actions.AlphaAction", base: base, temporal: temporal, reset: |s| {
    *s.color.borrow_mut() = None;
});

impl std::ops::Deref for AlphaAction {
    type Target = TemporalAction;

    fn deref(&self) -> &TemporalAction {
        &self.temporal
    }
}
