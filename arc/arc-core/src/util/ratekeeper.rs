// port of: Arc-160.8/arc-core/src/arc/util/Ratekeeper.java

use crate::util::time::Time;

/// Keeps track of X actions in Y units of time.
#[derive(Clone, Debug, Default)]
pub struct Ratekeeper {
    pub occurences: i32,
    pub last_time: i64,
}

impl Ratekeeper {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns whether an action is allowed.
    /// `spacing`: the spacing between action chunks in milliseconds;
    /// `cap`: the maximum amount of actions per chunk.
    pub fn allow(&mut self, spacing: i64, cap: i32) -> bool {
        if Time::time_since_millis(self.last_time) > spacing {
            self.occurences = 0;
            self.last_time = Time::millis();
        }
        self.occurences += 1;
        self.occurences <= cap
    }

    pub fn reset(&mut self) {
        self.occurences = 0;
        self.last_time = 0;
    }
}
