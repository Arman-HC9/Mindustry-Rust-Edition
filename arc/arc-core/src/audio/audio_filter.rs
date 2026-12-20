// port of: Arc-160.8/arc-core/src/arc/audio/AudioFilter.java

//! A native audio filter (see `Filters` for the implementations).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioFilter {
    pub handle: i64,
}

impl AudioFilter {
    pub fn new(handle: i64) -> Self {
        AudioFilter { handle }
    }
}
