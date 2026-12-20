// port of: Arc-160.8/arc-core/src/arc/ApplicationCore.java

//! A listener made of modules: each lifecycle call is forwarded to every module, in insertion order.
//!
//! Port notes: the abstract class becomes a struct holding the modules plus the [`ApplicationCoreImpl`] trait,
//! whose `setup` is the abstract method; a subclass embeds an `ApplicationCore` and implements the trait
//! (the `ApplicationListener` methods forward to the modules by default).

use crate::application_listener::{ApplicationListener, ListenerRef};
use crate::files::fi::Fi;

#[derive(Default)]
pub struct ApplicationCore {
    /// `protected ApplicationListener[] modules`
    pub modules: Vec<ListenerRef>,
}

impl ApplicationCore {
    pub fn new() -> Self {
        ApplicationCore { modules: Vec::new() }
    }

    pub fn add(&mut self, module: ListenerRef) {
        //use an array instead of a seq/list, for faster iteration; modules do not get added often, so a resize each time is acceptable
        self.modules.push(module);
    }

    /// The modules, cloned so that a module may add another one while being called (Java iterates the old array).
    pub fn snapshot(&self) -> Vec<ListenerRef> {
        self.modules.clone()
    }
}

/// `ApplicationCore`'s overridable behavior. Implementors return their embedded [`ApplicationCore`].
pub trait ApplicationCoreImpl {
    fn core(&mut self) -> &mut ApplicationCore;

    fn setup(&mut self);

    fn init(&mut self) {
        self.setup();

        for listener in self.core().snapshot() {
            listener.borrow_mut().init();
        }
    }

    fn resize(&mut self, width: i32, height: i32) {
        for listener in self.core().snapshot() {
            listener.borrow_mut().resize(width, height);
        }
    }

    fn update(&mut self) {
        for listener in self.core().snapshot() {
            listener.borrow_mut().update();
        }
    }

    fn pause(&mut self) {
        for listener in self.core().snapshot() {
            listener.borrow_mut().pause();
        }
    }

    fn resume(&mut self) {
        for listener in self.core().snapshot() {
            listener.borrow_mut().resume();
        }
    }

    fn dispose(&mut self) {
        for listener in self.core().snapshot() {
            listener.borrow_mut().dispose();
        }
    }

    fn file_dropped(&mut self, file: &Fi) {
        for listener in self.core().snapshot() {
            listener.borrow_mut().file_dropped(file);
        }
    }

    /// `exit()` (`ApplicationCore` does not override it: nothing by default)
    fn exit(&mut self) {}
}

/// Every `ApplicationCore` is an `ApplicationListener` (Java: `implements ApplicationListener`).
impl<T: ApplicationCoreImpl> ApplicationListener for T {
    fn init(&mut self) {
        ApplicationCoreImpl::init(self)
    }

    fn resize(&mut self, width: i32, height: i32) {
        ApplicationCoreImpl::resize(self, width, height)
    }

    fn update(&mut self) {
        ApplicationCoreImpl::update(self)
    }

    fn pause(&mut self) {
        ApplicationCoreImpl::pause(self)
    }

    fn resume(&mut self) {
        ApplicationCoreImpl::resume(self)
    }

    fn dispose(&mut self) {
        ApplicationCoreImpl::dispose(self)
    }

    fn file_dropped(&mut self, file: &Fi) {
        ApplicationCoreImpl::file_dropped(self, file)
    }

    fn exit(&mut self) {
        ApplicationCoreImpl::exit(self)
    }
}
