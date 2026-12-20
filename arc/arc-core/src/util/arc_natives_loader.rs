// port of: Arc-160.8/arc-core/src/arc/util/ArcNativesLoader.java

//! Loads the arc native library (`libarc`) once.
//!
//! Port notes: the Rust port links its native dependencies through crates, so nothing calls this by default; it is kept for
//! code that still loads the Java natives library by name.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::util::shared_library_loader::SharedLibraryLoader;

pub struct ArcNativesLoader;

pub static disableNativesLoading: AtomicBool = AtomicBool::new(false);
pub static loaded: AtomicBool = AtomicBool::new(false);
static LOCK: Mutex<()> = Mutex::new(());

impl ArcNativesLoader {
    /// Loads the arc native libraries if they have not already been loaded.
    pub fn load() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        if loaded.load(Ordering::SeqCst) {
            return;
        }
        loaded.store(true, Ordering::SeqCst);

        if disableNativesLoading.load(Ordering::SeqCst) {
            return;
        }

        SharedLibraryLoader::new().load("arc");
    }
}
