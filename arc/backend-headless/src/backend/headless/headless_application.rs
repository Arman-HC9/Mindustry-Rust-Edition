// port of: Arc-160.8/backends/backend-headless/src/arc/backend/headless/HeadlessApplication.java

//! A headless application: a main loop thread that runs the posted runnables and updates the listeners at a fixed
//! interval, with mock graphics, files, audio and input.
//!
//! Port notes: `Core.*` statics and the (`Rc`) listeners belong to the thread that uses them, so the main loop thread
//! (named "HeadlessApplication" as in Java) creates the application itself: [`HeadlessApplication::start`] takes a `Send`
//! factory for the listener and returns the thread's handle (`getMainThread()`). The exception handler receives the panic
//! message (Java `Throwable`); the default one panics again (`throw new RuntimeException(t)`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;

use arc_core::application::{AppPoster, Application, ApplicationType, Runnable};
use arc_core::application_listener::ListenerRef;
use arc_core::core::Core;
use arc_core::mock::mock_audio::MockAudio;
use arc_core::mock::mock_files::MockFiles;
use arc_core::mock::mock_graphics::MockGraphics;
use arc_core::mock::mock_input::MockInput;
use arc_core::settings::Settings;
use arc_core::struct_::seq::Seq;
use arc_core::util::task_queue::TaskQueue;
use arc_core::util::threads::Threads;
use arc_core::util::time::Time;

/// `Cons<Throwable>`: receives the message of a panic of the main loop.
pub type ExceptionHandler = Box<dyn Fn(String) + Send>;

pub struct HeadlessApplication {
    pub(crate) listeners: Seq<ListenerRef>,
    pub(crate) runnables: Arc<TaskQueue>,
    pub(crate) render_interval: i64,
    pub(crate) running: Arc<AtomicBool>,
    main_thread: Option<std::thread::ThreadId>,
}

/// `getMainThread()`: the handle of the main loop thread.
pub struct HeadlessHandle {
    pub thread: JoinHandle<()>,
    running: Arc<AtomicBool>,
    runnables: Arc<TaskQueue>,
}

impl HeadlessHandle {
    /// `exit()` from another thread.
    pub fn exit(&self) {
        let running = self.running.clone();
        self.runnables.post(move || running.store(false, Ordering::SeqCst));
    }

    /// Waits for the main loop to end.
    pub fn join(self) -> std::thread::Result<()> {
        self.thread.join()
    }
}

fn panic_message(e: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = e.downcast_ref::<&str>() {
        s.to_string()
    } else if let Some(s) = e.downcast_ref::<String>() {
        s.clone()
    } else {
        "java.lang.Throwable".into()
    }
}

impl HeadlessApplication {
    /// `new HeadlessApplication(ApplicationListener listener)`: 60 updates per second, exceptions rethrown.
    pub fn start(listener: impl FnOnce() -> ListenerRef + Send + 'static) -> HeadlessHandle {
        Self::start_full(listener, 1.0 / 60.0, Box::new(|t| panic!("RuntimeException: {t}")))
    }

    /// `new HeadlessApplication(ApplicationListener listener, Cons<Throwable> exceptionHandler)`
    pub fn start_handler(listener: impl FnOnce() -> ListenerRef + Send + 'static, exception_handler: ExceptionHandler) -> HeadlessHandle {
        Self::start_full(listener, 1.0 / 60.0, exception_handler)
    }

    /// `new HeadlessApplication(ApplicationListener listener, float renderIntervalSec, Cons<Throwable> exceptionHandler)`
    pub fn start_full(listener: impl FnOnce() -> ListenerRef + Send + 'static, render_interval_sec: f32, exception_handler: ExceptionHandler) -> HeadlessHandle {
        let running = Arc::new(AtomicBool::new(true));
        let runnables = Arc::new(TaskQueue::new());
        let render_interval = if render_interval_sec > 0.0 {
            (render_interval_sec * 1000000000f32) as i64
        } else if render_interval_sec < 0.0 {
            -1
        } else {
            0
        };

        let (r2, q2) = (running.clone(), runnables.clone());
        let thread = std::thread::Builder::new()
            .name("HeadlessApplication".into())
            .spawn(move || {
                let app = HeadlessApplication {
                    listeners: Seq::new(),
                    runnables: q2,
                    render_interval,
                    running: r2,
                    main_thread: Some(std::thread::current().id()),
                };
                let (interval, running, runnables) = (app.render_interval, app.running.clone(), app.runnables.clone());
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
                    Self::install(app, listener());
                    Self::main_loop(interval, &running, &runnables);
                }));
                if let Err(e) = result {
                    exception_handler(panic_message(&*e));
                }
            })
            .expect("OutOfMemoryError: unable to create native thread");
        HeadlessHandle { thread, running, runnables }
    }

    /// The body of the Java constructor, on the main loop thread.
    fn install(mut app: HeadlessApplication, listener: ListenerRef) {
        app.add_listener(listener);

        Core::set_settings(Settings::new());
        Core::set_app(Box::new(app));
        Core::set_files(Arc::new(MockFiles::new()));
        Core::set_audio(MockAudio::new());
        Core::set_graphics(Box::new(MockGraphics::new()));
        Core::set_input(Box::new(MockInput::new()));
    }

    fn mock_graphics() -> &'static mut MockGraphics {
        Core::graphics().as_any_mut().and_then(|a| a.downcast_mut::<MockGraphics>()).expect("HeadlessApplication: graphics is not MockGraphics")
    }

    fn listeners() -> Vec<ListenerRef> {
        Core::app().get_listeners().iter().cloned().collect()
    }

    fn main_loop(render_interval: i64, running: &AtomicBool, runnables: &TaskQueue) {
        for listener in Self::listeners() {
            listener.borrow_mut().init();
        }

        let mut t = Time::nanos() + render_interval;
        if render_interval >= 0 {
            while running.load(Ordering::SeqCst) {
                let n = Time::nanos();
                if t > n {
                    let sleep = t - n;
                    Threads::sleep_nanos(sleep / 1000000, (sleep % 1000000) as i32);

                    t += render_interval;
                } else {
                    t = n + render_interval;
                }

                runnables.run();
                Self::mock_graphics().increment_frame_id();
                Core::app().default_update();

                for listener in Self::listeners() {
                    listener.borrow_mut().update();
                }
                Self::mock_graphics().update_time();

                // If one of the runnables set running to false, for example after an exit().
                if !running.load(Ordering::SeqCst) {
                    break;
                }
            }
        }

        for listener in Self::listeners() {
            let mut l = listener.borrow_mut();
            l.pause();
            l.dispose();
        }
        Core::app().dispose();
    }
}

impl Application for HeadlessApplication {
    fn get_listeners(&mut self) -> &mut Seq<ListenerRef> {
        &mut self.listeners
    }

    fn get_main_thread(&self) -> Option<std::thread::ThreadId> {
        self.main_thread
    }

    fn get_type(&self) -> ApplicationType {
        ApplicationType::headless
    }

    fn get_clipboard_text(&mut self) -> Option<String> {
        None
    }

    fn set_clipboard_text(&mut self, _text: &str) {}

    fn post(&mut self, runnable: Runnable) {
        self.runnables.post(runnable);
    }

    fn poster(&self) -> AppPoster {
        let q = self.runnables.clone();
        Arc::new(move |r| q.post(r))
    }

    fn exit(&mut self) {
        let running = self.running.clone();
        self.post(Box::new(move || running.store(false, Ordering::SeqCst)));
    }
}
