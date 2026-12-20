//! The headless main loop: init, updates, posted runnables, exit, pause and dispose.
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex};

use arc_backend_headless::backend::headless::headless_application::HeadlessApplication;
use arc_core::application_listener::{ApplicationListener, ListenerRef};
use arc_core::core::Core;

struct Counter {
    log: Arc<Mutex<Vec<String>>>,
    updates: Arc<AtomicI32>,
}

impl ApplicationListener for Counter {
    fn init(&mut self) {
        self.log.lock().unwrap().push(format!("init headless={}", Core::app().is_headless()));
        let log = self.log.clone();
        Core::app().post(Box::new(move || log.lock().unwrap().push("posted".into())));
    }

    fn update(&mut self) {
        let n = self.updates.fetch_add(1, Ordering::SeqCst) + 1;
        if n == 3 {
            self.log.lock().unwrap().push(format!("frame {}", Core::graphics().get_frame_id()));
            Core::app().exit();
        }
    }

    fn pause(&mut self) {
        self.log.lock().unwrap().push("pause".into());
    }

    fn dispose(&mut self) {
        self.log.lock().unwrap().push("dispose".into());
    }
}

#[test]
fn main_loop_runs_and_exits() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let updates = Arc::new(AtomicI32::new(0));
    let (l, u) = (log.clone(), updates.clone());
    let handle = HeadlessApplication::start_full(
        move || Rc::new(RefCell::new(Counter { log: l, updates: u })) as ListenerRef,
        0.001,
        Box::new(|t| panic!("unexpected: {t}")),
    );
    handle.join().unwrap();
    assert_eq!(updates.load(Ordering::SeqCst), 4);
    assert_eq!(*log.lock().unwrap(), vec!["init headless=true", "posted", "frame 2", "pause", "dispose"]);
}
