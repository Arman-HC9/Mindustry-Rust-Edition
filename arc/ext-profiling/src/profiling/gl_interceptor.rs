// port of: Arc-160.8/extensions/profiling/src/arc/profiling/GLInterceptor.java

//! The counters shared by `GL20Interceptor` and `GL30Interceptor`.
//!
//! Port notes: the abstract Java class is split into this shared state (`Rc`, read by `GLProfiler` while `Core.gl` owns
//! the interceptor) and the two concrete interceptors, which embed it as `base`. `glProfiler` (used only for its listener)
//! is the profiler's shared listener cell.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::gl20::{GL20, GL_INVALID_ENUM, GL_INVALID_FRAMEBUFFER_OPERATION, GL_INVALID_OPERATION, GL_INVALID_VALUE, GL_NO_ERROR, GL_OUT_OF_MEMORY};
use arc_core::math::float_counter::FloatCounter;

use crate::profiling::gl_error_listener::{with_call_name, GLErrorListener};

pub struct GLInterceptor {
    pub vertex_count: RefCell<FloatCounter>,
    pub calls: Cell<i32>,
    pub texture_bindings: Cell<i32>,
    pub draw_calls: Cell<i32>,
    pub shader_switches: Cell<i32>,
    pub state_changes: Cell<i32>,
    pub(crate) gl_profiler_listener: Rc<RefCell<GLErrorListener>>,
}

impl GLInterceptor {
    pub(crate) fn new(listener: Rc<RefCell<GLErrorListener>>) -> Self {
        GLInterceptor {
            vertex_count: RefCell::new(FloatCounter::new(0)),
            calls: Cell::new(0),
            texture_bindings: Cell::new(0),
            draw_calls: Cell::new(0),
            shader_switches: Cell::new(0),
            state_changes: Cell::new(0),
            gl_profiler_listener: listener,
        }
    }

    pub fn resolve_error_number(error: i32) -> String {
        match error {
            GL_INVALID_VALUE => "GL_INVALID_VALUE".into(),
            GL_INVALID_OPERATION => "GL_INVALID_OPERATION".into(),
            GL_INVALID_FRAMEBUFFER_OPERATION => "GL_INVALID_FRAMEBUFFER_OPERATION".into(),
            GL_INVALID_ENUM => "GL_INVALID_ENUM".into(),
            GL_OUT_OF_MEMORY => "GL_OUT_OF_MEMORY".into(),
            _ => format!("number {error}"),
        }
    }

    pub fn reset(&self) {
        self.calls.set(0);
        self.texture_bindings.set(0);
        self.draw_calls.set(0);
        self.shader_switches.set(0);
        self.state_changes.set(0);
        self.vertex_count.borrow_mut().reset();
    }

    fn on_error(&self, error: &str) {
        let listener = self.gl_profiler_listener.borrow().clone();
        listener(error);
    }

    /// The `check()` of both interceptors: reports a call off the main thread, then every pending GL error.
    /// `call` is the GL method that called it (see `GLErrorListener.getCallName()`).
    pub(crate) fn check(&self, gl: &mut dyn GL20, call: &str) {
        with_call_name(call, || {
            if !Core::app().is_on_main_thread() {
                let thread = std::thread::current();
                self.on_error(&format!("GL call on wrong thread: Thread[{}]", thread.name().unwrap_or("")));
            }

            let mut error = gl.gl_get_error();
            while error != GL_NO_ERROR {
                self.on_error(&Self::resolve_error_number(error));
                error = gl.gl_get_error();
            }
        });
    }
}
