//! The headless main loop hands a panic to the exception handler (one application per process: `Core` statics belong to
//! the main loop thread).
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use arc_backend_headless::backend::headless::headless_application::HeadlessApplication;
use arc_core::application_listener::{ApplicationListener, ListenerRef};

struct Thrower;

impl ApplicationListener for Thrower {
    fn update(&mut self) {
        panic!("boom");
    }
}

#[test]
fn exception_handler_gets_the_panic() {
    let got = Arc::new(Mutex::new(None));
    let g = got.clone();
    let handle = HeadlessApplication::start_handler(move || Rc::new(RefCell::new(Thrower)) as ListenerRef, Box::new(move |t| *g.lock().unwrap() = Some(t)));
    handle.join().unwrap();
    assert_eq!(got.lock().unwrap().as_deref(), Some("boom"));
}
