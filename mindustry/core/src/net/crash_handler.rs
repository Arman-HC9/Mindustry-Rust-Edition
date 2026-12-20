// port of: Mindustry-160.8/core/src/mindustry/net/CrashHandler.java

// PORT-INCOMPLETE: the mod parts (`getModCause`, the enabled mods list: mods are not ported), `Core.graphics` GL version,
// the patches list of `state.data`, `version.properties` reading (the version is loaded by `Version::init`).

//! Port notes: a Java `Throwable` is the panic message plus a backtrace string.


use arc_core::files::fi::Fi;
use arc_core::util::log::Log;
use arc_core::util::os::OS;

use crate::core::version::Version;
use crate::vars::Vars;

/// `CrashHandler`
pub struct CrashHandler;

impl CrashHandler {
    /// `createReport(Throwable exception)`
    pub fn create_report(exception: &str) -> String {
        let error = exception.to_string();

        let mut report = String::from("Mindustry has crashed. How unfortunate.\n");
        if Version::get().build != -1 {
            report += &format!("Report this at {}\n\n", Vars::reportIssueURL);
        }

        let os = OS::get();
        format!(
            "{}Version: {}{}{}\nDate: {}\nOS: {}{} ({})\nJava Version: {}\nRuntime Available Memory: {}mb\nCores: {}\nMods: none (vanilla)\n\n\n{}",
            report,
            Version::combined(),
            if Version::get().build_date == "unknown" { String::new() } else { format!(" (Built {})", Version::get().build_date) },
            if Vars::headless() { " (Server)" } else { "" },
            arc_core::rt::date::simple_date_format("MMMM d, yyyy HH:mm:ss a", arc_core::rt::java::current_time_millis()),
            os.os_name.clone().unwrap_or_default(),
            if os.os_arch_bits.is_empty() { String::new() } else { format!(" x{}", os.os_arch_bits) },
            os.os_arch,
            os.java_version,
            0,
            os.cores,
            error
        )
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

            let dir = Fi::new(&OS::get_app_data_directory_string(Vars::appName));
            let file = dir.child("crashes").child(&format!("crash-report-{}.txt", arc_core::rt::date::simple_date_format("MM_dd_yyyy_HH_mm_ss", arc_core::rt::java::current_time_millis())));
            dir.child("crashes").mkdirs();
            file.write_string(&Self::create_report(exception));
            write_listener(&file);

            // attempt to close connections, if applicable
            if let Some(net) = Vars::net_opt() {
                let _ = arc_core::rt::throwable::try_catch(|| net.dispose());
            }
        });

        std::process::exit(1);
    }
}

