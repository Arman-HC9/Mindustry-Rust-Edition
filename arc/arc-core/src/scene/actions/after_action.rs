// port of: Arc-160.8/arc-core/src/arc/scene/actions/AfterAction.java

//! Executes an action only after all other actions on the element at the time this action's target was set have finished.
//! @author Nathan Sweet

use crate::scene::element::ElementExt;
use std::cell::RefCell;
use std::rc::Rc;

use super::delegate_action::{DelegateAction, DelegateActionT};
use crate::scene::action::{ActionBase, ActionRef};
use crate::scene::element::ElementRef;
use crate::struct_::seq::Seq;

pub struct AfterAction {
    pub base: ActionBase,
    pub delegate: DelegateAction,
    wait_for_actions: RefCell<Seq<ActionRef>>,
}

impl Default for AfterAction {
    fn default() -> Self {
        AfterAction { base: ActionBase::new(), delegate: DelegateAction::new(), wait_for_actions: RefCell::new(Seq::with_ordered(false)) }
    }
}

impl AfterAction {
    pub fn new() -> Self {
        Self::default()
    }

    fn set_target_(&self, target: Option<&ElementRef>) {
        if let Some(target) = target {
            let actions: Vec<ActionRef> = target.get_actions().iter().cloned().collect();
            let mut wait = self.wait_for_actions.borrow_mut();
            for a in actions {
                wait.add(a);
            }
        }
    }
}

impl DelegateActionT for AfterAction {
    fn delegate_action(&self) -> &DelegateAction {
        &self.delegate
    }

    fn delegate(&self, delta: f32) -> bool {
        let target = self.base.target_ref();
        let current_actions: Vec<ActionRef> = target.get_actions().iter().cloned().collect();
        if current_actions.len() == 1 {
            self.wait_for_actions.borrow_mut().clear();
        }
        {
            let mut wait = self.wait_for_actions.borrow_mut();
            let mut i = wait.size() - 1;
            while i >= 0 {
                let action = wait.get(i).clone();
                if !current_actions.iter().any(|a| Rc::ptr_eq(a, &action)) {
                    wait.remove(i);
                }
                i -= 1;
            }
        }
        if self.wait_for_actions.borrow().size() > 0 {
            return false;
        }
        let action = self.delegate.get_action().unwrap_or_else(|| panic!("NullPointerException: action is null"));
        action.act(delta)
    }
}

crate::delegate_action_impl!(AfterAction, "arc.scene.actions.AfterAction",
    restart: |s| { s.wait_for_actions.borrow_mut().clear(); },
    set_target: |s, t| s.set_target_(t));
