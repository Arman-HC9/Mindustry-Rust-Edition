// port of: Arc-160.8/arc-core/src/arc/Application.java

//! The running application: listeners, platform type, clipboard, main-loop posting.
//!
//! Port notes: `Runnable` posted to the main loop is `Box<dyn FnOnce() + Send>` (backends may receive them from worker
//! threads through a thread-safe queue). `Thread` → `ThreadId`. `getJavaHeap()` has no JVM heap: it reports the resident
//! memory of the process where available (Linux), 0 otherwise.

use std::rc::Rc;
use std::thread::ThreadId;

use crate::application_listener::ListenerRef;
use crate::core::Core;
use crate::struct_::seq::Seq;
use crate::util::time::Time;

pub type Runnable = Box<dyn FnOnce() + Send>;

/// A thread-safe handle on `Core.app.post(Runnable)`: Java calls `post` from any thread (the Timer thread, HTTP threads…),
/// while `Core.app` itself is a main-thread slot here. See [`Application::poster`] and `Core::app_post`.
pub type AppPoster = std::sync::Arc<dyn Fn(Runnable) + Send + Sync>;

pub trait Application {
    /// Returns a list of all the application listeners used.
    fn get_listeners(&mut self) -> &mut Seq<ListenerRef>;

    /// Adds a new application listener.
    fn add_listener(&mut self, listener: ListenerRef) {
        self.get_listeners().add(listener);
    }

    /// Removes an application listener (on the next main loop iteration).
    fn remove_listener(&mut self, listener: ListenerRef) {
        // the listener (an Rc) cannot cross threads; it is removed on the main thread through a pointer identity
        let ptr = Rc::as_ptr(&listener) as *const () as usize;
        drop(listener);
        self.post(Box::new(move || {
            let listeners = Core::app().get_listeners();
            let mut i = 0;
            while i < listeners.size() {
                if Rc::as_ptr(&listeners[i]) as *const () as usize == ptr {
                    listeners.remove(i);
                    break;
                }
                i += 1;
            }
        }));
    }

    /// Call this before update() in each backend.
    fn default_update(&mut self) {
        Core::settings().autosave();
        Time::update_global();
    }

    /// What [`ApplicationType`] this application has, e.g. Android or Desktop.
    fn get_type(&self) -> ApplicationType;

    fn is_desktop(&self) -> bool {
        self.get_type() == ApplicationType::desktop
    }

    fn is_headless(&self) -> bool {
        self.get_type() == ApplicationType::headless
    }

    fn is_android(&self) -> bool {
        self.get_type() == ApplicationType::android
    }

    fn is_ios(&self) -> bool {
        self.get_type() == ApplicationType::iOS
    }

    fn is_mobile(&self) -> bool {
        self.is_android() || self.is_ios()
    }

    fn is_web(&self) -> bool {
        self.get_type() == ApplicationType::web
    }

    /// The Android API level on Android, the major OS version on iOS (5, 6, 7, ..), or 0 on the desktop.
    fn get_version(&self) -> i32 {
        0
    }

    /// The heap memory use in bytes (resident set size of the process in the port).
    fn get_java_heap(&self) -> i64 {
        resident_memory()
    }

    /// The Native heap memory use in bytes. Only valid on Android.
    fn get_native_heap(&self) -> i64 {
        0
    }

    /// The main graphics thread, upon which all ApplicationListener methods are called. May return null if not initialized.
    fn get_main_thread(&self) -> Option<ThreadId> {
        None
    }

    /// Whether the currently executing thread is the main thread.
    /// If the main thread is not initialized, returns true by default. This is used for error checking purposes.
    fn is_on_main_thread(&self) -> bool {
        match self.get_main_thread() {
            None => true,
            Some(thread) => std::thread::current().id() == thread,
        }
    }

    fn get_clipboard_text(&mut self) -> Option<String>;

    fn set_clipboard_text(&mut self, text: &str);

    /// Open a folder in the system's file browser.
    /// Returns whether this operation was successful.
    fn open_folder(&mut self, _file: &str) -> bool {
        false
    }

    /// Launches the default browser to display a URI. If the default browser is not able to handle the specified URI, the
    /// application registered for handling URIs of the specified type is invoked. The application is determined from the protocol
    /// and path of the URI. A best effort is made to open the given URI; however, since external applications are involved, no guarantee
    /// can be made as to whether the URI was actually opened. If it is known that the URI was not opened, false will be returned;
    /// otherwise, true will be returned.
    fn open_uri(&mut self, _uri: &str) -> bool {
        false
    }

    fn get_dns_servers(&mut self, _out: &mut Seq<std::net::SocketAddr>) {}

    /// Posts a runnable on the main loop thread.
    fn post(&mut self, runnable: Runnable);

    /// The thread-safe form of [`post`](Application::post), callable from any thread (backends hand out the sending side of
    /// their runnable queue).
    fn poster(&self) -> AppPoster;

    /// Schedule an exit from the application. On android, this will cause a call to pause() and dispose() some time in the future,
    /// it will not immediately finish your application.
    /// On iOS this should be avoided in production as it breaks Apples guidelines.
    fn exit(&mut self);

    /// Disposes of core resources.
    fn dispose(&mut self) {
        //flush any changes to settings upon dispose
        if Core::has_settings() {
            Core::settings().autosave();
        }

        if Core::has_audio() {
            Core::audio().dispose();
        }
    }
}

fn resident_memory() -> i64 {
    // /proc/self/statm: size resident shared ... (in pages)
    if let Ok(s) = std::fs::read_to_string("/proc/self/statm") {
        if let Some(pages) = s.split_whitespace().nth(1).and_then(|p| p.parse::<i64>().ok()) {
            return pages * 4096;
        }
    }
    0
}

crate::java_enum! {
    /// Enumeration of possible [`Application`] types
    pub enum ApplicationType {
        android,
        desktop,
        headless,
        web,
        iOS,
    }
}
