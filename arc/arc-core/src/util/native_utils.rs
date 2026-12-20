// port of: Arc-160.8/arc-core/src/arc/util/NativeUtils.java

//! Process environment helpers (`setenv`/`unsetenv`/`getenv` on Linux).
//!
//! Port notes: the Java natives call libc directly; `std::env` wraps the same libc functions on Linux.
//! As in Java, they do nothing (return -1 / "") on other platforms and on Android.

pub struct NativeUtils;

const LINUX: bool = cfg!(all(target_os = "linux", not(target_os = "android")));

impl NativeUtils {
    /// Returns 0 on success, -1 on failure. Does nothing on Windows.
    pub fn set_env(name: &str, value: &str, overwrite: bool) -> i32 {
        if !LINUX {
            return -1;
        }
        if name.is_empty() || name.contains('=') || name.contains('\0') || value.contains('\0') {
            return -1; // EINVAL
        }
        if !overwrite && std::env::var_os(name).is_some() {
            return 0;
        }
        // SAFETY: like the Java native (setenv), this races with concurrent getenv in other threads; callers use it at startup.
        unsafe { std::env::set_var(name, value) };
        0
    }

    /// Returns 0 on success, -1 on failure. Does nothing on Windows.
    pub fn unset_env(name: &str) -> i32 {
        if !LINUX {
            return -1;
        }
        if name.is_empty() || name.contains('=') || name.contains('\0') {
            return -1; // EINVAL
        }
        // SAFETY: see set_env.
        unsafe { std::env::remove_var(name) };
        0
    }

    /// Wraps getenv. This may differ from System.getenv. Returns the environment variable, or the empty string.
    pub fn get_env(name: &str) -> String {
        if !LINUX {
            return String::new();
        }
        std::env::var_os(name).map(|v| v.to_string_lossy().into_owned()).unwrap_or_default()
    }

    /// Fixes LC_ALL and LANG on Steam to avoid issues with Zenity. This doesn't really fix all of them, but at least the dialog
    /// opens.
    pub fn force_utf8_locale() {
        if !crate::util::os::OS::get().is_linux {
            return;
        }
        Self::set_env("LC_ALL", "en_US.UTF-8", true);
        Self::set_env("LANG", "en_US.UTF-8", true);
    }
}
