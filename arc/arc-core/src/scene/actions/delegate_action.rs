// port of: Arc-160.8/arc-core/src/arc/scene/actions/DelegateAction.java

//! Base class for an action that wraps another action.
//! @author Nathan Sweet
//!
//! Port notes: a subclass implements [`DelegateActionT`] and returns itself from `Action::as_delegate`; the `Action`
//! defaults then run this class' `act` (which calls `delegate`), `restart`, `reset`, `setActor`, `setTarget` and `toString`.

use std::cell::RefCell;

use crate::scene::action::{Action, ActionRef};

#[derive(Default)]
pub struct DelegateAction {
    pub(crate) action: RefCell<Option<ActionRef>>,
}

/// The overridable part of `DelegateAction`.
pub trait DelegateActionT: Action {
    fn delegate_action(&self) -> &DelegateAction;

    fn delegate(&self, delta: f32) -> bool;
}

impl DelegateAction {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_action(&self) -> Option<ActionRef> {
        self.action.borrow().clone()
    }

    /// Sets the wrapped action.
    pub fn set_action(&self, action: Option<ActionRef>) {
        *self.action.borrow_mut() = action;
    }

    /// `restart()`
    pub fn restart_(this: &dyn DelegateActionT) {
        if let Some(action) = this.delegate_action().get_action() {
            action.restart();
        }
    }
}

/// Implements `Action` for a `DelegateAction` subclass (fields `base: ActionBase`, `delegate: DelegateAction`).
#[macro_export]
macro_rules! delegate_action_impl {
    ($ty:ty, $class:expr $(, restart: $restart:expr)? $(, set_target: $set_target:expr)?) => {
        impl $crate::scene::action::Action for $ty {
            fn base(&self) -> &$crate::scene::action::ActionBase {
                &self.base
            }

            fn as_any(&self) -> &dyn std::any::Any {
                self
            }

            fn class_name(&self) -> &'static str {
                $class
            }

            fn as_delegate(&self) -> Option<&dyn $crate::scene::actions::delegate_action::DelegateActionT> {
                Some(self)
            }

            $(
            fn restart(&self) {
                $crate::scene::actions::delegate_action::DelegateAction::restart_(self);
                let f: fn(&$ty) = $restart;
                f(self);
            }
            )?

            $(
            fn set_target(&self, target: Option<&$crate::scene::element::ElementRef>) {
                let f: fn(&$ty, Option<&$crate::scene::element::ElementRef>) = $set_target;
                f(self, target);
                if let Some(action) = self.delegate.get_action() {
                    action.set_target(target);
                }
                *self.base.target_cell().borrow_mut() = target.map(std::rc::Rc::downgrade);
            }
            )?
        }

        impl std::ops::Deref for $ty {
            type Target = $crate::scene::actions::delegate_action::DelegateAction;

            fn deref(&self) -> &Self::Target {
                &self.delegate
            }
        }
    };
}
