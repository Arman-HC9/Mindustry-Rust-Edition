// port of: Arc-160.8/arc-core/src/arc/scene/Action.java

//! Actions attach to an `Element` and perform some task, often over time.
//! @author Nathan Sweet
//!
//! Port notes:
//! - Actions are shared (`Rc<dyn Action>`, [`ActionRef`]) and mutable through `&self`, like elements: an action can be
//!   reached from its element's list while it runs code that changes that list.
//! - The abstract classes `TemporalAction` and `DelegateAction` are reached through [`Action::as_temporal`] /
//!   [`Action::as_delegate`]; the default `act`/`restart`/`reset`/`setActor`/`setTarget`/`toString` methods dispatch to their
//!   behaviour, so a subclass only overrides what its Java class overrides.
//! - The actor and target references are weak (the element owns its actions).
//! - Actions are not pooled (`Actions` creates a new action each time, in the state a pooled one has after `reset()`), so
//!   `getPool`/`setPool` are not ported.

use std::any::Any;
use std::cell::RefCell;
use std::rc::{Rc, Weak};

use super::actions::delegate_action::{DelegateAction, DelegateActionT};
use super::actions::temporal_action::{TemporalAction, TemporalActionT};
use super::element::{Element, ElementRef};

/// A shared action reference.
pub type ActionRef = Rc<dyn Action>;

/// The fields of `Action`.
#[derive(Default)]
pub struct ActionBase {
    /// The element this action is attached to, or null if it is not attached.
    actor: RefCell<Option<Weak<dyn Element>>>,
    /// The element this action targets, or null if a target has not been set.
    target: RefCell<Option<Weak<dyn Element>>>,
}

impl ActionBase {
    pub fn new() -> Self {
        Self::default()
    }

    /// `actor`
    pub fn actor(&self) -> Option<ElementRef> {
        self.actor.borrow().as_ref().and_then(Weak::upgrade)
    }

    /// `target`
    pub fn target(&self) -> Option<ElementRef> {
        self.target.borrow().as_ref().and_then(Weak::upgrade)
    }

    /// `target`, which the running action requires.
    pub fn target_ref(&self) -> ElementRef {
        self.target().unwrap_or_else(|| panic!("NullPointerException: action target is null"))
    }

    #[doc(hidden)]
    pub fn target_cell(&self) -> &RefCell<Option<Weak<dyn Element>>> {
        &self.target
    }

    fn set_actor_field(&self, actor: Option<&ElementRef>) {
        *self.actor.borrow_mut() = actor.map(Rc::downgrade);
    }

    fn set_target_field(&self, target: Option<&ElementRef>) {
        *self.target.borrow_mut() = target.map(Rc::downgrade);
    }
}

pub trait Action: Any {
    fn base(&self) -> &ActionBase;

    fn as_any(&self) -> &dyn Any;

    /// `getClass().getName()`
    fn class_name(&self) -> &'static str;

    /// `instanceof TemporalAction`
    fn as_temporal(&self) -> Option<&dyn TemporalActionT> {
        None
    }

    /// `instanceof DelegateAction`
    fn as_delegate(&self) -> Option<&dyn DelegateActionT> {
        None
    }

    /// Updates the action based on time. Typically this is called each frame by `Element#act(float)`.
    /// @param delta Time in seconds since the last frame.
    /// @return true if the action is done. This method may continue to be called after the action is done.
    fn act(&self, delta: f32) -> bool {
        if let Some(t) = self.as_temporal() {
            return TemporalAction::act_(t, delta);
        }
        if let Some(d) = self.as_delegate() {
            return d.delegate(delta);
        }
        panic!("AbstractMethodError: {}.act", self.class_name());
    }

    /// Sets the state of the action so it can be run again.
    fn restart(&self) {
        if let Some(t) = self.as_temporal() {
            TemporalAction::restart_(t);
        } else if let Some(d) = self.as_delegate() {
            DelegateAction::restart_(d);
        }
    }

    /// Resets the optional state of this action to as if it were newly created, allowing the action to be pooled and reused.
    /// State required to be set for every usage of this action or computed during the action does not need to be reset.
    ///
    /// The default implementation calls `restart()`.
    ///
    /// If a subclass has optional state, it must override this method, call super, and reset the optional state.
    fn reset(&self) {
        action_reset_base(self);
        if let Some(t) = self.as_temporal() {
            TemporalAction::reset_fields(t);
        }
        if let Some(d) = self.as_delegate() {
            *d.delegate_action().action.borrow_mut() = None;
        }
    }

    /// Sets the element this action is attached to. This also sets the `setTarget(Element) target` element if it is null.
    /// This method is called automatically when an action is added to an element. This method is also called with null when
    /// an action is removed from an element.
    fn set_actor(&self, actor: Option<&ElementRef>) {
        if let Some(d) = self.as_delegate() {
            if let Some(action) = d.delegate_action().get_action() {
                action.set_actor(actor);
            }
        }
        action_set_actor_base(self, actor);
    }

    /// Sets the element this action will manipulate. If no target element is set, `setActor(Element)` will set the target
    /// element when the action is added to an element.
    fn set_target(&self, target: Option<&ElementRef>) {
        if let Some(d) = self.as_delegate() {
            if let Some(action) = d.delegate_action().get_action() {
                action.set_target(target);
            }
        }
        self.base().set_target_field(target);
    }

    /// `toString()`
    fn to_java_string(&self) -> String {
        let mut s = action_simple_name(self.class_name());
        if let Some(d) = self.as_delegate() {
            if let Some(action) = d.delegate_action().get_action() {
                s.push_str(&format!("({})", action.to_java_string()));
            }
        }
        s
    }
}

/// `Action.setActor` (the base behaviour, Java `super.setActor`).
pub fn action_set_actor_base<A: Action + ?Sized>(this: &A, actor: Option<&ElementRef>) {
    this.base().set_actor_field(actor);
    if this.base().target.borrow().is_none() {
        this.set_target(actor);
    }
}

/// `Action.reset` (the base behaviour, Java `super.reset` of a direct subclass).
pub fn action_reset_base<A: Action + ?Sized>(this: &A) {
    this.base().set_actor_field(None);
    this.base().set_target_field(None);
    this.restart();
}

/// `Action.toString`: the simple class name without the `Action` suffix.
pub fn action_simple_name(class_name: &str) -> String {
    let mut name = match class_name.rfind('.') {
        Some(i) => &class_name[i + 1..],
        None => class_name,
    };
    if let Some(i) = name.rfind('$') {
        name = &name[i + 1..];
    }
    let name = name.strip_suffix("Action").unwrap_or(name);
    name.to_string()
}

impl dyn Action {
    /// `getActor()`
    pub fn get_actor(&self) -> Option<ElementRef> {
        self.base().actor()
    }

    /// `getTarget()`
    pub fn get_target(&self) -> Option<ElementRef> {
        self.base().target()
    }
}
