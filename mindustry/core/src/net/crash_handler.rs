// port of: Mindustry-160.8/core/src/mindustry/net/CrashHandler.java

//! Port notes: a Java `Throwable` is the panic message plus a backtrace string.

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::util::log::Log;
use arc_core::util::os::OS;

use crate::core::version::Version;
use crate::mod_::mods::LoadedMod;
use crate::vars::Vars;

/// `CrashHandler`
pub struct CrashHandler;

impl CrashHandler {
    /// `createReport(Throwable exception)`
    pub fn create_report(exception: &str) -> String {
        use arc_core::rt::throwable::try_catch;

        let null = |s: &Option<String>| s.clone().unwrap_or_else(|| "null".to_string());
        let cause = Self::get_mod_cause(exception);
        let mods = try_catch(|| Vars::mods_opt().map(|m| m.list().to_vec())).ok().flatten();

        let mut report = match &cause {
            None => "Mindustry has crashed. How unfortunate.\n".to_string(),
            Some(cause) => format!("The mod '{}' ({}) has caused Mindustry to crash.\n", null(&cause.meta.display_name), cause.name),
        };
        if mods.as_ref().is_some_and(|m| m.is_empty()) && Version::get().build != -1 {
            report += &format!("Report this at {}\n\n", Vars::reportIssueURL);
        }

        let os = OS::get();
        let line = |f: &dyn Fn() -> Option<String>| try_catch(f).ok().flatten().unwrap_or_default();
        report += &format!(
            "Version: {}{}{}\n",
            Version::combined(),
            if Version::get().build_date == "unknown" { String::new() } else { format!(" (Built {})", Version::get().build_date) },
            if Vars::headless() { " (Server)" } else { "" }
        );
        report += &format!("Date: {}\n", arc_core::rt::date::simple_date_format("MMMM d, yyyy HH:mm:ss a", arc_core::rt::java::current_time_millis()));
        report += &format!(
            "OS: {}{} ({})\n",
            os.os_name.clone().unwrap_or_default(),
            if os.os_arch_bits.is_empty() { String::new() } else { format!(" x{}", os.os_arch_bits) },
            os.os_arch
        );
        report += &line(&|| Core::has_graphics().then(|| format!("GL Version: {}\n", Core::graphics().get_gl_version())));
        if os.is_android || os.is_ios {
            report += &line(&|| Core::has_app().then(|| format!("Android API level: {}\n", Core::app().get_version())));
        }
        report += &line(&|| Self::available_memory().map(|mb| format!("Available Memory: {mb}mb\n")));
        report += &format!("Cores: {}\n", os.cores);
        if let Some(cause) = &cause {
            report += &format!("Likely Cause: {} ({} v{})\n", null(&cause.meta.display_name), cause.name, null(&cause.meta.version));
        }
        report += &match mods {
            None => "<no mod init>\n".to_string(),
            Some(mods) => {
                let enabled: Vec<String> = mods.iter().filter(|m| m.should_be_enabled() && m.is_supported()).map(|m| format!("{}:{}", m.name, null(&m.meta.version))).collect();
                format!("Mods: {}\n", if enabled.is_empty() { "none (vanilla)".to_string() } else { enabled.join(", ") })
            }
        };
        report += "\n\n";
        report += exception;
        report += &line(&|| {
            let patches: Vec<String> = Vars::state_opt()?
                .data
                .get_patches()
                .iter()
                .filter_map(|p| p.borrow().as_any().downcast_ref::<crate::mod_::data::patch_asset::PatchAsset>().map(|p| p.patch.clone()))
                .collect();
            (!patches.is_empty()).then(|| format!("\n\nPatches: \n{}\n", patches.join("\n---\n")))
        });
        report
    }

    /// `Runtime.getRuntime().maxMemory()`: there is no limit here, so this is the memory that the system can still give (Linux only).
    pub fn available_memory() -> Option<i64> {
        let info = std::fs::read_to_string("/proc/meminfo").ok()?;
        let line = info.lines().find(|l| l.starts_with("MemAvailable:"))?;
        Some(line.split_whitespace().nth(1)?.parse::<i64>().ok()? / 1024)
    }

    /// @return the mod that is likely to have caused the supplied crash
    /// `getModCause(Throwable e)`: only the scripts of the mods can appear in a stack trace (`modname/file.js:line`).
    pub fn get_mod_cause(exception: &str) -> Option<Rc<LoadedMod>> {
        arc_core::rt::throwable::try_catch(|| {
            let mods = Vars::mods_opt()?;
            for word in exception.split(|c: char| c.is_whitespace() || "()'\"".contains(c)) {
                let Some(at) = word.find(".js") else { continue };
                let file = &word[..at];
                let found = mods.list().iter().find(|m| file.strip_prefix(m.name.as_str()).is_some_and(|rest| rest.starts_with('/'))).cloned();
                if found.is_some() {
                    return found;
                }
            }
            None
        })
        .ok()
        .flatten()
    }

    /// `log(Throwable exception)`
    pub fn log(exception: &str) {
        let _ = arc_core::rt::throwable::try_catch(|| {
            arc_core::core::Core::settings()
                .get_data_directory()
                .child("crashes")
                .child(&format!("crash_{}.txt", arc_core::rt::java::current_time_millis()))
                .write_string(&Self::create_report(exception));
        });
    }

    /// `handle(Throwable exception, Cons<File> writeListener)`
    pub fn handle(exception: &str, write_listener: impl FnOnce(&Fi)) -> ! {
        let _ = arc_core::rt::throwable::try_catch(|| {
            // log to file
            Log::err("@", &[&exception]);

            // try saving game data
            let _ = arc_core::rt::throwable::try_catch(|| arc_core::core::Core::settings().manual_save());

            // don't create crash logs for custom builds, as it's expected
            if OS::get().username.as_deref() == Some("anuke") && Version::get().modifier != "steam" {
                std::process::exit(1);
            }

            // attempt to load version regardless
            if Version::get().number == 0 {
                if let Err(e) = arc_core::rt::throwable::try_catch(Version::init) {
                    Log::err_with("Failed to parse version.", &e);
                }
            }

            let saved = arc_core::rt::throwable::try_catch(|| {
                let dir = Fi::new(&OS::get_app_data_directory_string(Vars::appName));
                let file = dir.child("crashes").child(&format!("crash-report-{}.txt", arc_core::rt::date::simple_date_format("MM_dd_yyyy_HH_mm_ss", arc_core::rt::java::current_time_millis())));
                dir.child("crashes").mkdirs();
                file.write_string(&Self::create_report(exception));
                write_listener(&file);
            });
            if let Err(e) = saved {
                Log::err_with("Failed to save local crash report.", &e);
            }

            // attempt to close connections, if applicable
            if let Some(net) = Vars::net_opt() {
                let _ = arc_core::rt::throwable::try_catch(|| net.dispose());
            }
        });

        std::process::exit(1);
    }
}

