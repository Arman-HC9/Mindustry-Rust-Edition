// port of: Arc-160.8/arc-core/src/arc/util/OS.java

//! Operating system information and process helpers.
//!
//! The Java statics are computed once (`OS::get()`); they are never reassigned after the static
//! initializer. Java system properties come from `rt::system` (`java.*` properties are absent
//! unless a launcher defines them, so `java_version` is empty and `java_version_number` is 8, as the
//! Java code computes for a missing property).

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::LazyLock;

use crate::rt::system;
use crate::util::strings::Strings;

pub struct OS {
    pub cores: i32,
    pub username: Option<String>,
    pub user_home: Option<String>,
    pub os_name: Option<String>,
    pub os_version: Option<String>,
    pub os_arch: String,
    pub os_arch_bits: String,
    pub java_version: String,
    pub java_version_number: i32,
    pub is_windows: bool,
    pub is_linux: bool,
    pub is_mac: bool,
    pub is_ios: bool,
    pub is_android: bool,
    pub is_arm: bool,
    pub is_64_bit: bool,
    pub is_mobile: bool,
    pub is_desktop: bool,
}

static INSTANCE: LazyLock<OS> = LazyLock::new(OS::init);

/// The folder given by `OS::set_app_data_directory`.
static APP_DATA_DIRECTORY: std::sync::RwLock<Option<String>> = std::sync::RwLock::new(None);

impl OS {
    pub fn get() -> &'static OS {
        &INSTANCE
    }

    fn init() -> OS {
        let java_version = Self::prop_no_null("java.version");
        let os_name = Self::prop_no_null("os.name");
        let os_arch = Self::prop_no_null("os.arch");
        let mut os = OS {
            cores: system::available_processors(),
            username: Self::prop("user.name"),
            user_home: Self::prop("user.home"),
            os_name: Self::prop("os.name"),
            os_version: Self::prop("os.version"),
            os_arch: os_arch.clone(),
            os_arch_bits: Self::prop_no_null("sun.arch.data.model"),
            java_version: java_version.clone(),
            java_version_number: 0,
            is_windows: os_name.contains("Windows"),
            is_linux: os_name.contains("Linux") || os_name.contains("BSD"),
            is_mac: os_name.contains("Mac"),
            is_ios: false,
            is_android: cfg!(target_os = "android"),
            is_arm: os_arch.starts_with("arm") || os_arch.starts_with("aarch64"),
            is_64_bit: os_arch.contains("64") || os_arch.starts_with("armv8"),
            is_mobile: false,
            is_desktop: false,
        };
        if os.is_android {
            os.is_windows = false;
            os.is_linux = false;
            os.is_mac = false;
            os.is_64_bit = false;
        }
        //if it's none of the standard operating systems, it's iOS
        if Self::prop_no_null("moe.platform.name") == "iOS" || (!os.is_android && !os.is_windows && !os.is_linux && !os.is_mac) {
            os.is_ios = true;
            os.is_android = false;
            os.is_windows = false;
            os.is_linux = false;
            os.is_mac = false;
            os.is_64_bit = false;
        }
        os.is_mobile = os.is_android || os.is_ios;
        os.is_desktop = !os.is_mobile;
        os.java_version_number = if os.is_android || os.is_ios {
            0
        } else if java_version.starts_with("1.") {
            8
        } else {
            let lead: String = java_version.chars().take_while(|c| c.is_ascii_digit()).collect();
            let s = if lead.is_empty() { java_version.clone() } else { lead };
            Strings::parse_int_or(&s, 8)
        };
        os
    }

    /// Replaces the folder of `getAppDataDirectoryString` (no Java equivalent: the desktop game keeps its data next to the executable).
    pub fn set_app_data_directory(dir: &str) {
        *APP_DATA_DIRECTORY.write().unwrap() = Some(format!("{}/", dir.trim_end_matches('/')));
    }

    pub fn get_app_data_directory_string(appname: &str) -> String {
        if let Some(dir) = APP_DATA_DIRECTORY.read().unwrap().clone() {
            return dir;
        }
        let os = Self::get();
        if os.is_windows {
            format!("{}\\\\{}", Self::env("AppData").unwrap_or_else(|| "null".into()), appname)
        } else if os.is_ios || os.is_android {
            crate::core::Core::files().get_local_storage_path()
        } else if os.is_linux {
            if let Some(mut dir) = system::getenv("XDG_DATA_HOME") {
                if !dir.ends_with('/') {
                    dir.push('/');
                }
                return format!("{dir}{appname}/");
            }
            format!("{}/.local/share/{}/", os.user_home.as_deref().unwrap_or("null"), appname)
        } else if os.is_mac {
            format!("{}/Library/Application Support/{}/", os.user_home.as_deref().unwrap_or("null"), appname)
        } else {
            //else, probably web
            String::new()
        }
    }

    pub fn get_app_data_directory(appname: &str) -> crate::files::fi::Fi {
        crate::core::Core::files().absolute(&Self::get_app_data_directory_string(appname))
    }

    pub fn get_windows_tmp_dir() -> String {
        if let Some(temp) = Self::env("TEMP") {
            return temp;
        }
        if let Some(tmp) = Self::env("TMP") {
            return tmp;
        }
        "C:\\Windows\\TEMP".into()
    }

    /// `exec(boolean logErr, String... args)`: runs a process and returns its output lines
    /// (stderr appended when `log_err`), without the trailing newline.
    pub fn exec_log(log_err: bool, args: &[&str]) -> String {
        let output = match Command::new(args[0]).args(&args[1..]).stdin(Stdio::null()).output() {
            Ok(o) => o,
            Err(e) => panic!("RuntimeException: java.io.IOException: {e}"),
        };
        let mut result = String::new();
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            result.push_str(line);
            result.push('\n');
        }
        if log_err {
            for line in String::from_utf8_lossy(&output.stderr).lines() {
                result.push_str(line);
                result.push('\n');
            }
        }
        //trim trailing newline
        if result.ends_with('\n') {
            result.pop();
        }
        result
    }

    /// `exec(String... args)`
    pub fn exec(args: &[&str]) -> String {
        Self::exec_log(false, args)
    }

    /// `execSafe(String command)`: the command is split on whitespace like `Runtime.exec(String)`;
    /// output lines are printed. Returns false on any error.
    pub fn exec_safe(command: &str) -> bool {
        let parts: Vec<&str> = command.split_whitespace().collect();
        Self::exec_safe_args(&parts)
    }

    /// `execSafe(String... command)`
    pub fn exec_safe_args(command: &[&str]) -> bool {
        if command.is_empty() {
            return false;
        }
        let Ok(mut child) = Command::new(command[0]).args(&command[1..]).stdout(Stdio::piped()).spawn() else {
            return false;
        };
        if let Some(out) = child.stdout.take() {
            for line in BufReader::new(out).lines() {
                match line {
                    Ok(l) => println!("{l}"),
                    Err(_) => return false,
                }
            }
        }
        true
    }

    pub fn has_prop(name: &str) -> bool {
        system::get_property(name).is_some()
    }

    pub fn prop(name: &str) -> Option<String> {
        system::get_property(name)
    }

    pub fn has_env_flag(name: &str) -> bool {
        system::getenv(name).as_deref() == Some("1")
    }

    pub fn has_env(name: &str) -> bool {
        system::getenv(name).is_some()
    }

    pub fn env(name: &str) -> Option<String> {
        system::getenv(name)
    }

    pub fn prop_no_null(name: &str) -> String {
        Self::prop(name).unwrap_or_default()
    }
}
