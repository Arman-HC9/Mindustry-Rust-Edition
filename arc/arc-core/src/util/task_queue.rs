// port of: Arc-160.8/arc-core/src/arc/util/TaskQueue.java

//! A thread-safe queue of runnables, run (and drained) on the owning thread.

use std::sync::Mutex;

pub type Task = Box<dyn FnOnce() + Send>;

#[derive(Default)]
pub struct TaskQueue {
    runnables: Mutex<Vec<Task>>,
}

impl TaskQueue {
    pub fn new() -> Self {
        Self::default()
    }

    /// Runs every queued task (those posted while running wait for the next call).
    pub fn run(&self) {
        let executed: Vec<Task> = std::mem::take(&mut *self.runnables.lock().unwrap());
        for runnable in executed {
            runnable();
        }
    }

    pub fn size(&self) -> i32 {
        self.runnables.lock().unwrap().len() as i32
    }

    pub fn clear(&self) {
        self.runnables.lock().unwrap().clear();
    }

    pub fn post(&self, runnable: impl FnOnce() + Send + 'static) {
        self.runnables.lock().unwrap().push(Box::new(runnable));
    }
}
