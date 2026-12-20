// port of: Arc-160.8/arc-core/src/arc/mock/MockSettings.java

//! Settings that are never loaded from nor saved to disk.
//!
//! Port note: the subclass overrides `load()` and `forceSave()`; [`Settings`] exposes these as
//! `load_override`/`force_save_override`.

use crate::settings::Settings;

pub struct MockSettings;

impl MockSettings {
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> Settings {
        let mut settings = Settings::new();
        settings.load_override = Some(|_| {});
        settings.force_save_override = Some(|_| {});
        settings
    }
}
