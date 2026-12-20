// port of: Arc-160.8/arc-core/src/arc/mock/MockApplication.java

//! A headless application that runs posted tasks immediately.

use crate::application::{AppPoster, Application, ApplicationType, Runnable};
use crate::application_listener::ListenerRef;
use crate::struct_::seq::Seq;

#[derive(Default)]
pub struct MockApplication {
    /// Java returns a new, empty `Seq` on every call; the port keeps one scratch list that is cleared each time.
    scratch: Seq<ListenerRef>,
}

impl MockApplication {
    pub fn new() -> Self {
        MockApplication { scratch: Seq::new() }
    }
}

impl Application for MockApplication {
    fn get_listeners(&mut self) -> &mut Seq<ListenerRef> {
        self.scratch.clear();
        &mut self.scratch
    }

    fn get_type(&self) -> ApplicationType {
        ApplicationType::headless
    }

    fn get_clipboard_text(&mut self) -> Option<String> {
        None
    }

    fn set_clipboard_text(&mut self, _text: &str) {}

    fn post(&mut self, runnable: Runnable) {
        runnable();
    }

    fn poster(&self) -> AppPoster {
        std::sync::Arc::new(|runnable| runnable())
    }

    fn exit(&mut self) {}
}
