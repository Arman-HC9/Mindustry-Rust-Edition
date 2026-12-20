//! GLProfiler: counters, error listener (with the GL call name) and restoring the original GL on disable.
use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;
use std::sync::atomic::{AtomicI32, Ordering};

use arc_core::core::Core;
use arc_core::graphics::gl20::{GL20, GL_INVALID_ENUM, GL_NO_ERROR};
use arc_core::mock::mock_application::MockApplication;
use arc_ext_profiling::profiling::gl_error_listener::throwing_listener;
use arc_ext_profiling::profiling::gl_interceptor::GLInterceptor;
use arc_ext_profiling::profiling::gl_profiler::GLProfiler;

/// Pending GL errors (reported once by `glGetError`).
static PENDING_ERROR: AtomicI32 = AtomicI32::new(0);

struct ErrGL;

impl GL20 for ErrGL {
    fn gl_get_error(&mut self) -> i32 {
        PENDING_ERROR.swap(GL_NO_ERROR, Ordering::SeqCst)
    }
}

#[test]
fn profiler_counts_and_checks() {
    Core::set_app(Box::new(MockApplication::new()));
    Core::set_gl(Box::new(ErrGL));

    let mut profiler = GLProfiler::new();
    profiler.enable();
    assert!(profiler.is_enabled());

    Core::gl().gl_bind_texture(0x0DE1, 3);
    Core::gl().gl_draw_arrays(4, 0, 6);
    Core::gl().gl_draw_elements_offset(4, 9, 0x1403, 0);
    Core::gl().gl_use_program(2);
    Core::gl().gl_enable(0x0BE2);
    assert_eq!(profiler.get_calls(), 5);
    assert_eq!(profiler.get_texture_bindings(), 1);
    assert_eq!(profiler.get_draw_calls(), 2);
    assert_eq!(profiler.get_shader_switches(), 1);
    assert_eq!(profiler.get_state_changes(), 1);
    assert_eq!(profiler.get_vertex_count().total, 15.0);

    // Errors go to the listener, with the GL method that detected them.
    let seen = Rc::new(RefCell::new(Vec::<String>::new()));
    let s = seen.clone();
    profiler.set_listener(Rc::new(move |e: &str| s.borrow_mut().push(format!("{e} {:?}", arc_ext_profiling::profiling::gl_error_listener::get_call_name()))));
    PENDING_ERROR.store(GL_INVALID_ENUM, Ordering::SeqCst);
    Core::gl().gl_clear(0x4000);
    assert_eq!(*seen.borrow(), vec!["GL_INVALID_ENUM Some(\"glClear\")".to_string()]);

    profiler.set_listener(throwing_listener());
    PENDING_ERROR.store(0x0501, Ordering::SeqCst);
    let err = catch_unwind(AssertUnwindSafe(|| Core::gl().gl_active_texture(0x84C0))).unwrap_err();
    let msg = err.downcast_ref::<String>().unwrap();
    assert_eq!(msg, "RuntimeException: [GLProfiler] Error GL_INVALID_VALUE from glActiveTexture");
    assert_eq!(GLInterceptor::resolve_error_number(7), "number 7");

    profiler.reset();
    assert_eq!(profiler.get_calls(), 0);
    profiler.disable();
    Core::gl().gl_clear(0x4000);
    assert_eq!(profiler.get_calls(), 0);
}
