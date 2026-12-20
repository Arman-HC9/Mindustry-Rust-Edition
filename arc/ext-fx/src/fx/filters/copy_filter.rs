// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/CopyFilter.java

use crate::fx::fx_filter::{FxFilter, FxFilterBase};

pub struct CopyFilter {
    pub base: FxFilterBase,
}

impl CopyFilter {
    pub fn new() -> Self {
        CopyFilter { base: FxFilterBase::new_named("screenspace", "copy") }
    }
}

impl Default for CopyFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl FxFilter for CopyFilter {
    crate::fx_base!();
}
