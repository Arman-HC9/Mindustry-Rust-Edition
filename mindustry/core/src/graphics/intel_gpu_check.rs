// port of: Mindustry-160.8/core/src/mindustry/graphics/IntelGpuCheck.java

use std::cell::Cell;

use arc_core::files::fi::Fi;
use arc_core::util::os::OS;

thread_local! {
    static WAS_INTEL: Cell<bool> = const { Cell::new(false) };
    static CHECKED_LAST_LAUNCH: Cell<bool> = const { Cell::new(false) };
}

fn flag_file() -> Fi {
    Fi::new(&OS::get_app_data_directory_string("Mindustry")).child("was_intel_gpu")
}

/// `IntelGpuCheck`
pub struct IntelGpuCheck;

impl IntelGpuCheck {
    /// Initialize intel version check for the next application launch.
    /// `init(String vendor)`
    pub fn init(vendor: &str) {
        if !OS::get().is_windows {
            return;
        }

        let is_intel = vendor.to_lowercase().contains("intel");
        let file = flag_file();
        if is_intel {
            file.write_string("1");
        } else if file.exists() {
            file.delete();
        }
    }

    /// Whether the last launch used an intel GPU on Windows.
    /// `wasIntel()`
    pub fn was_intel() -> bool {
        if !OS::get().is_windows {
            return false;
        }
        if CHECKED_LAST_LAUNCH.with(|c| c.get()) {
            return WAS_INTEL.with(|c| c.get());
        }
        CHECKED_LAST_LAUNCH.with(|c| c.set(true));

        let file = flag_file();
        if file.exists() && file.read_string() == "1" {
            WAS_INTEL.with(|c| c.set(true));
            return true;
        }
        WAS_INTEL.with(|c| c.set(false));
        false
    }
}
