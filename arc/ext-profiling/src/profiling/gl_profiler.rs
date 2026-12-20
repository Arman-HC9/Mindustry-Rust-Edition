// port of: Arc-160.8/extensions/profiling/src/arc/profiling/GLProfiler.java

//! When enabled, collects statistics about GL calls and checks for GL errors. Enabling will wrap Core.gl* instances with
//! delegate classes which provide described functionality and route GL calls to the actual GL instances.
//! @author Daniel Holderbaum
//! @author Jan Polák
//! @see GL20Interceptor
//! @see GL30Interceptor
//!
//! Port notes: `Core.gl` owns its GL (`Box<dyn GL20>`), so `enable()` moves it into the interceptor (a cell shared with
//! this profiler) and `disable()` moves it back. The statistics live in the shared `GLInterceptor`, kept across
//! enable/disable cycles like the single Java interceptor object. `Graphics.getGL30() != null` is `Core::gl30()`.

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::{Core, GL};
use arc_core::math::float_counter::FloatCounter;

use crate::profiling::gl20_interceptor::{GL20Interceptor, WrappedGL};
use crate::profiling::gl30_interceptor::GL30Interceptor;
use crate::profiling::gl_error_listener::{logging_listener, GLErrorListener};
use crate::profiling::gl_interceptor::GLInterceptor;

pub struct GLProfiler {
    gl_interceptor: Rc<GLInterceptor>,
    /// Whether the monitored GL is a GL30 (`GL30Interceptor`) or not (`GL20Interceptor`).
    gl30: bool,
    wrapped: WrappedGL,
    listener: Rc<RefCell<GLErrorListener>>,
    enabled: bool,
}

impl GLProfiler {
    /// Create a new instance of GLProfiler to monitor the gl calls of `Core.graphics`.
    pub fn new() -> Self {
        let listener = Rc::new(RefCell::new(logging_listener()));
        GLProfiler {
            gl_interceptor: Rc::new(GLInterceptor::new(listener.clone())),
            gl30: Core::gl30().is_some(),
            wrapped: Rc::new(RefCell::new(None)),
            listener,
            enabled: false,
        }
    }

    /// Enables profiling by replacing the `GL20` and `GL30` instances with profiling ones.
    pub fn enable(&mut self) {
        if self.enabled {
            return;
        }

        let gl = GL.clear().unwrap_or_else(|| panic!("NullPointerException: Core.gl is null"));
        *self.wrapped.borrow_mut() = Some(gl);
        if self.gl30 {
            Core::set_gl(Box::new(GL30Interceptor::new(self.gl_interceptor.clone(), self.wrapped.clone())));
        } else {
            Core::set_gl(Box::new(GL20Interceptor::new(self.gl_interceptor.clone(), self.wrapped.clone())));
        }

        self.enabled = true;
    }

    /// Disables profiling by resetting the `GL20` and `GL30` instances with the original ones.
    pub fn disable(&mut self) {
        if !self.enabled {
            return;
        }

        drop(GL.clear());
        let original = self.wrapped.borrow_mut().take().expect("GLProfiler: no wrapped GL");
        Core::set_gl(original);

        self.enabled = false;
    }

    /// @return the current `GLErrorListener`
    pub fn get_listener(&self) -> GLErrorListener {
        self.listener.borrow().clone()
    }

    /// Set the current listener for the `GLProfiler` to `errorListener`
    pub fn set_listener(&self, error_listener: GLErrorListener) {
        *self.listener.borrow_mut() = error_listener;
    }

    /// @return true if the GLProfiler is currently profiling
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// @return the total gl calls made since the last reset
    pub fn get_calls(&self) -> i32 {
        self.gl_interceptor.calls.get()
    }

    /// @return the total amount of texture bindings made since the last reset
    pub fn get_texture_bindings(&self) -> i32 {
        self.gl_interceptor.texture_bindings.get()
    }

    pub fn get_state_changes(&self) -> i32 {
        self.gl_interceptor.state_changes.get()
    }

    /// @return the total amount of draw calls made since the last reset
    pub fn get_draw_calls(&self) -> i32 {
        self.gl_interceptor.draw_calls.get()
    }

    /// @return the total amount of shader switches made since the last reset
    pub fn get_shader_switches(&self) -> i32 {
        self.gl_interceptor.shader_switches.get()
    }

    /// @return `FloatCounter` containing information about rendered vertices since the last reset
    pub fn get_vertex_count(&self) -> std::cell::Ref<'_, FloatCounter> {
        self.gl_interceptor.vertex_count.borrow()
    }

    /// Will reset the statistical information which has been collected so far. This should be called after every frame.
    /// Error listener is kept as it is.
    pub fn reset(&self) {
        self.gl_interceptor.reset();
    }
}

impl Default for GLProfiler {
    fn default() -> Self {
        Self::new()
    }
}
