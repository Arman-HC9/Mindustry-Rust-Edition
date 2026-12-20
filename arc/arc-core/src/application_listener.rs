// port of: Arc-160.8/arc-core/src/arc/ApplicationListener.java

//! An `ApplicationListener` is called when the [`Application`](crate::application::Application) is created, resumed,
//! rendering, paused or destroyed. All methods are called in a thread that has the OpenGL context current. You can thus
//! safely create and manipulate graphics resources.
//!
//! The `ApplicationListener` interface follows the standard Android activity life-cycle and is emulated on the desktop
//! accordingly.
//!
//! Port notes: listeners are shared objects in Java (a module is also referenced from `Vars`), so the
//! application holds them as [`ListenerRef`] (`Rc<RefCell<…>>`); identity is `Rc::ptr_eq`.

use std::cell::RefCell;
use std::rc::Rc;

use crate::files::fi::Fi;

/// A shared listener reference (Java object reference).
pub type ListenerRef = Rc<RefCell<dyn ApplicationListener>>;

pub trait ApplicationListener {
    /// Called when the Application is first created.
    /// Only gets called if the application is created before the listener is added.
    fn init(&mut self) {}

    /// Called when the Application is resized. This can happen at any point during a non-paused state but will never happen
    /// before a call to [`init`](Self::init).
    fn resize(&mut self, _width: i32, _height: i32) {}

    /// Called when the Application should update itself.
    fn update(&mut self) {}

    /// Called when the Application is paused, usually when it's not active or visible on screen. An Application is also
    /// paused before it is destroyed.
    fn pause(&mut self) {}

    /// Called when the Application is resumed from a paused state, usually when it regains focus.
    fn resume(&mut self) {}

    /// Called when the Application is destroyed. Preceded by a call to [`pause`](Self::pause).
    fn dispose(&mut self) {}

    /// Called when the applications exits gracefully, either through `Core.app.exit()` or through a window closing.
    /// Never called after a crash, unlike dispose().
    fn exit(&mut self) {}

    /// Called when an external file is dropped into the window, e.g from the desktop.
    fn file_dropped(&mut self, _file: &Fi) {}
}
