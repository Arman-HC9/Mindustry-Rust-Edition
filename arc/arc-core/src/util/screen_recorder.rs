// port of: Arc-160.8/arc-core/src/arc/util/ScreenRecorder.java

//! Wrapper for the GifRecorder utility (extension `recorder`), which is optional.
//!
//! Port notes: Java resolves `arc.gif.GifRecorder` by reflection in a static initializer (constructing it, setting its
//! `exportDirectory` to `Core.files.local("../../gifs")` and calling `update()` on each `record()`). Without reflection, the
//! recorder extension registers its update function with [`ScreenRecorder::set_recorder`] when it is linked in; until then
//! `record()` does nothing, exactly like Java when the class is absent. Failures of the recorder are ignored, as in Java.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

use crate::rt::global::Global;

static RECORD: Global<Option<Rc<dyn Fn()>>> = Global::lazy(|| None);

pub struct ScreenRecorder;

impl ScreenRecorder {
    /// Registers the recorder's `update` (done by the GifRecorder extension).
    pub fn set_recorder(record: Option<Rc<dyn Fn()>>) {
        *RECORD.get() = record;
    }

    pub fn record() {
        let Some(r) = RECORD.get().clone() else { return };
        let _ = catch_unwind(AssertUnwindSafe(|| r()));
    }
}
