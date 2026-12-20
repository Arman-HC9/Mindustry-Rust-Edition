//! Stand-in for `java.lang.System` properties and environment (`System.getProperty`,
//! `System.setProperty`, `System.getenv`) and `Runtime.availableProcessors`.
//!
//! The standard properties a JVM would define are seeded from the host (`os.name` uses the JVM's
//! spelling: "Linux", "Windows 10", "Mac OS X"; `os.arch` uses "amd64"/"aarch64"/"x86"...). There is no JVM, so
//! `java.*` properties are absent unless a launcher sets them. Launchers pass `-Dname=value`
//! arguments to `set_property`.

use std::collections::HashMap;
use std::sync::{LazyLock, RwLock};

static PROPS: LazyLock<RwLock<HashMap<String, String>>> = LazyLock::new(|| RwLock::new(default_props()));

fn default_props() -> HashMap<String, String> {
    let mut p = HashMap::new();
    let os_name = match std::env::consts::OS {
        "linux" => "Linux".to_string(),
        "windows" => "Windows 10".to_string(),
        "macos" => "Mac OS X".to_string(),
        "freebsd" => "FreeBSD".to_string(),
        "openbsd" => "OpenBSD".to_string(),
        "netbsd" => "NetBSD".to_string(),
        "android" => "Linux".to_string(),
        "ios" => "iOS".to_string(),
        other => other.to_string(),
    };
    p.insert("os.name".into(), os_name);
    let arch = match std::env::consts::ARCH {
        "x86_64" => "amd64",
        "x86" => "x86",
        "aarch64" => "aarch64",
        "arm" => "arm",
        "riscv64" => "riscv64",
        "powerpc64" => "ppc64",
        other => other,
    };
    p.insert("os.arch".into(), arch.into());
    p.insert("sun.arch.data.model".into(), (std::mem::size_of::<usize>() * 8).to_string());
    if let Some(v) = os_version() {
        p.insert("os.version".into(), v);
    }
    let user = std::env::var("USER").or_else(|_| std::env::var("USERNAME")).unwrap_or_else(|_| "?".into());
    p.insert("user.name".into(), user);
    let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_else(|_| "?".into());
    p.insert("user.home".into(), home);
    if let Ok(dir) = std::env::current_dir() {
        p.insert("user.dir".into(), dir.to_string_lossy().into_owned());
    }
    p.insert("java.io.tmpdir".into(), std::env::temp_dir().to_string_lossy().into_owned());
    p.insert("file.separator".into(), std::path::MAIN_SEPARATOR.to_string());
    p.insert("line.separator".into(), if cfg!(windows) { "\r\n" } else { "\n" }.into());
    p.insert("path.separator".into(), if cfg!(windows) { ";" } else { ":" }.into());
    p
}

fn os_version() -> Option<String> {
    if cfg!(target_os = "linux") {
        let s = std::fs::read_to_string("/proc/sys/kernel/osrelease").ok()?;
        Some(s.trim().to_string())
    } else {
        None
    }
}

/// `System.getProperty(name)`
pub fn get_property(name: &str) -> Option<String> {
    PROPS.read().unwrap().get(name).cloned()
}

/// `System.setProperty(name, value)`: returns the previous value.
pub fn set_property(name: &str, value: &str) -> Option<String> {
    PROPS.write().unwrap().insert(name.to_string(), value.to_string())
}

/// `System.clearProperty(name)`
pub fn clear_property(name: &str) -> Option<String> {
    PROPS.write().unwrap().remove(name)
}

/// Applies JVM-style `-Dname=value` arguments (others are ignored), as a `java` launcher would.
pub fn apply_define_args<'a>(args: impl IntoIterator<Item = &'a str>) {
    for a in args {
        if let Some(def) = a.strip_prefix("-D") {
            match def.split_once('=') {
                Some((k, v)) => set_property(k, v),
                None => set_property(def, ""),
            };
        }
    }
}

/// `System.getenv(name)`
pub fn getenv(name: &str) -> Option<String> {
    std::env::var_os(name).map(|v| v.to_string_lossy().into_owned())
}

/// `Runtime.getRuntime().availableProcessors()`
pub fn available_processors() -> i32 {
    std::thread::available_parallelism().map(|n| n.get() as i32).unwrap_or(1)
}

/// `System.currentTimeMillis()`
pub fn current_time_millis() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}
