// port of: Mindustry-160.8/core/src/mindustry/editor/OperationStack.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::editor::draw_operation::DrawOperation;

/// `OperationStack`
pub struct OperationStack {
    stack: RefCell<Vec<Rc<DrawOperation>>>,
    index: Cell<i32>,
}

impl OperationStack {
    const MAX_SIZE: usize = 30;

    /// `OperationStack()`
    pub fn new() -> OperationStack {
        OperationStack { stack: RefCell::new(Vec::new()), index: Cell::new(0) }
    }

    /// `clear()`
    pub fn clear(&self) {
        self.stack.borrow_mut().clear();
        self.index.set(0);
    }

    /// `add(DrawOperation action)`
    pub fn add(&self, action: Rc<DrawOperation>) {
        let mut stack = self.stack.borrow_mut();
        let new_len = (stack.len() as i32 + self.index.get()).max(0) as usize;
        stack.truncate(new_len);
        self.index.set(0);
        stack.push(action);

        if stack.len() > Self::MAX_SIZE {
            stack.remove(0);
        }
    }

    /// `canUndo()`
    pub fn can_undo(&self) -> bool {
        !(self.stack.borrow().len() as i32 - 1 + self.index.get() < 0)
    }

    /// `canRedo()`
    pub fn can_redo(&self) -> bool {
        !(self.index.get() > -1 || self.stack.borrow().len() as i32 + self.index.get() < 0)
    }

    /// `undo()`
    pub fn undo(&self) {
        if !self.can_undo() {
            return;
        }

        let op = self.stack.borrow()[(self.stack.borrow().len() as i32 - 1 + self.index.get()) as usize].clone();
        op.undo();
        self.index.set(self.index.get() - 1);
    }

    /// `redo()`
    pub fn redo(&self) {
        if !self.can_redo() {
            return;
        }

        self.index.set(self.index.get() + 1);
        let op = self.stack.borrow()[(self.stack.borrow().len() as i32 - 1 + self.index.get()) as usize].clone();
        op.redo();
    }
}

impl Default for OperationStack {
    fn default() -> Self {
        Self::new()
    }
}
