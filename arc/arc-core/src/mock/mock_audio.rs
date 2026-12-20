// port of: Arc-160.8/arc-core/src/arc/mock/MockAudio.java

//! An `Audio` that doesn't even try to initialize.

use std::sync::Arc;

use crate::audio::audio::Audio;

pub struct MockAudio;

impl MockAudio {
    /// `new MockAudio()`
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> Arc<Audio> {
        Audio::new_mock()
    }
}
