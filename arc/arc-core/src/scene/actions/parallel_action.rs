// port of: Arc-160.8/arc-core/src/arc/scene/actions/ParallelAction.java

//! Executes a number of actions at the same time.
//! @author Nathan Sweet

use std::any::Any;
use std::cell::{Cell, RefCell};

use crate::scene::action::{action_reset_base, action_set_actor_base, action_simple_name, Action, ActionBase, ActionRef};
use crate::scene::element::ElementRef;
use crate::struct_::seq::Seq;

pub struct ParallelAction {
    pub base: ActionBase,
    pub(crate) actions: RefCell<Seq<ActionRef>>,
    complete: Cell<bool>,
}

impl Default for ParallelAction {
    fn default() -> Self {
        Self::new()
    }
}

impl ParallelAction {
    pub fn new() -> Self {
        ParallelAction { base: ActionBase::new(), actions: RefCell::new(Seq::with_capacity(4)), complete: Cell::new(false) }
    }

    /// `ParallelAction(Action... actions)` (the 1 to 5 argument constructors)
    pub fn with(actions: Vec<ActionRef>) -> Self {
        let p = Self::new();
        for a in actions {
            p.add_action(a);
        }
        p
    }

    /// `act(float delta)`
    pub fn act_(&self, delta: f32) -> bool {
        if self.complete.get() {
            return true;
        }
        self.complete.set(true);
        let n = self.actions.borrow().size();
        let mut i = 0;
        while i < n && self.base.actor().is_some() {
            let current_action = self.actions.borrow().get(i).clone();
            if current_action.get_actor().is_some() && !current_action.act(delta) {
                self.complete.set(false);
            }
            if self.base.actor().is_none() {
                return true; // This action was removed.
            }
            i += 1;
        }
        self.complete.get()
    }

    /// `restart()`
    pub fn restart_(&self) {
        self.complete.set(false);
        let actions: Vec<ActionRef> = self.actions.borrow().iter().cloned().collect();
        for a in actions {
            a.restart();
        }
    }

    pub fn add_action(&self, action: ActionRef) {
        self.actions.borrow_mut().add(action.clone());
        if let Some(actor) = self.base.actor() {
            action.set_actor(Some(&actor));
        }
    }

    /// `setActor(Element actor)`
    pub fn set_actor_<A: Action + ?Sized>(this: &A, parallel: &ParallelAction, actor: Option<&ElementRef>) {
        let actions: Vec<ActionRef> = parallel.actions.borrow().iter().cloned().collect();
        for a in actions {
            a.set_actor(actor);
        }
        action_set_actor_base(this, actor);
    }

    pub fn get_actions(&self) -> std::cell::Ref<'_, Seq<ActionRef>> {
        self.actions.borrow()
    }

    /// `toString()`
    pub fn to_string_(&self, class_name: &str) -> String {
        let mut buffer = action_simple_name(class_name);
        buffer.push('(');
        for (i, a) in self.actions.borrow().iter().enumerate() {
            if i > 0 {
                buffer.push_str(", ");
            }
            buffer.push_str(&a.to_java_string());
        }
        buffer.push(')');
        buffer
    }
}

impl Action for ParallelAction {
    fn base(&self) -> &ActionBase {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn class_name(&self) -> &'static str {
        "arc.scene.actions.ParallelAction"
    }

    fn act(&self, delta: f32) -> bool {
        self.act_(delta)
    }

    fn restart(&self) {
        self.restart_();
    }

    fn reset(&self) {
        action_reset_base(self);
        self.actions.borrow_mut().clear();
    }

    fn set_actor(&self, actor: Option<&ElementRef>) {
        ParallelAction::set_actor_(self, self, actor);
    }

    fn to_java_string(&self) -> String {
        self.to_string_(self.class_name())
    }
}
