// port of: Mindustry-160.8/desktop/src/mindustry/desktop/DesktopLauncher.java

//! Port notes: a crash is a Rust panic, its trace comes from the panic hook of `main`. Deferred: the Steam integration (`SteamAPI`, `SNet`,
//! `SStats`, `SWorkshop`, `SUser`, the `+connect_lobby` argument, the Steam rich presence and UUID).

use std::cell::RefCell;
use std::rc::Rc;

use arc_backend_sdl::backend::sdl::jni::sdl::SDL;
use arc_backend_sdl::backend::sdl::sdl_application::SdlApplication;
use arc_backend_sdl::backend::sdl::sdl_config::SdlConfig;
use arc_core::application_listener::{ApplicationListener, ListenerRef};
use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::files_class::FileType;
use arc_core::rt::throwable::Throwable;
use arc_core::rt::message_format::FmtArg;
use arc_core::util::log::{Log, LogLevel};
use arc_core::util::os::OS;
use arc_core::util::strings::Strings;
use arc_ext_discord::discord::discord_rpc::{DiscordRPC, RichPresence};
use arc_ext_filedialogs::filedialogs::file_dialogs::FileDialogs;
use mindustry::client_launcher::ClientLauncher;
use mindustry::core::platform::Platform;
use mindustry::core::version::Version;
use mindustry::graphics::intel_gpu_check::IntelGpuCheck;
use mindustry::net::crash_handler::CrashHandler;
use mindustry::ui::dialogs::file_chooser_dialog::FileChooserDialog;
use mindustry::ui::file_chooser::{FileChooser, FileChooserParams};
use mindustry::vars::Vars;

use crate::desktop::error_dialog::ErrorDialog;

pub const DISCORD_ID: i64 = 610508934456934412;

/// `DesktopLauncher` (the `Platform` part; the `ClientLauncher` part is [`ClientLauncher`])
/// The location and backtrace of the last panic (for the crash report).
static LAST_PANIC: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

pub struct DesktopLauncher {
    pub args: Vec<String>,
    use_discord: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

/// The listener of the `gltrace` argument: `profiler.reset()` on each frame.
struct GlTrace(arc_ext_profiling::profiling::gl_profiler::GLProfiler);

impl ApplicationListener for GlTrace {
    fn update(&mut self) {
        self.0.reset();
    }
}

/// The folder of the saves, settings, maps, mods and schematics, next to the executable.
const DATA_FOLDER: &str = "mindustry-rust-saves";

impl DesktopLauncher {
    /// Deviation from the original game, whose data are in a folder of the user (only its Steam version keeps them next to the game): everything is
    /// saved in `mindustry-rust-saves`, next to the executable. The folder of the user is only used when that place cannot be written.
    /// `MINDUSTRY_DATA_DIR` chooses another folder, like in the original.
    fn choose_data_directory() {
        if let Ok(dir) = std::env::var("MINDUSTRY_DATA_DIR") {
            OS::set_app_data_directory(&dir);
            return;
        }
        let Some(dir) = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|p| p.join(DATA_FOLDER))) else { return };
        if Self::is_writable(&dir) {
            OS::set_app_data_directory(&dir.to_string_lossy());
        } else {
            eprintln!("{} cannot be written: the data are in {}", dir.display(), OS::get_app_data_directory_string(Vars::appName));
        }
    }

    /// Creates the folder if needed and tries to write in it.
    fn is_writable(dir: &std::path::Path) -> bool {
        let probe = dir.join(".write-test");
        let ok = std::fs::create_dir_all(dir).is_ok() && std::fs::write(&probe, b"").is_ok();
        let _ = std::fs::remove_file(&probe);
        ok
    }

    /// `main(String[] arg)`
    pub fn main(arg: Vec<String>) {
        // (no Java equivalent) the Java crash report ends with the stack trace of the exception: remember where the panic happened
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let trace = format!("{}\n{}", info.location().map(|l| format!("at {l}")).unwrap_or_default(), std::backtrace::Backtrace::force_capture());
            *LAST_PANIC.lock().unwrap_or_else(|e| e.into_inner()) = trace;
            previous(info);
        }));
        let result = std::panic::catch_unwind(|| {
            Self::choose_data_directory();
            Version::init();
            Vars::load_logger();
            Vars::load_file_logger_file(&Fi::new(&OS::get_app_data_directory_string(Vars::appName)).child("last_log.txt"));

            Self::check_32_bit();

            let mut config = SdlConfig { title: "Mindustry Rust Edition".into(), maximized: true, core_profile: true, width: 900, height: 700, ..SdlConfig::default() };

            // on Windows, Intel drivers might be buggy with OpenGL 3.x, so only use 2.x. See https://github.com/Anuken/Mindustry/issues/11041
            if IntelGpuCheck::was_intel() {
                config.allow_gl30 = false;
                config.core_profile = false;
                config.gl_versions = vec![[2, 1], [2, 0]];
            } else if OS::get().is_mac {
                // MacOS supports 4.1 at most
                config.gl_versions = vec![[4, 1], [3, 2], [2, 1], [2, 0]];
            } else {
                // try essentially every OpenGL version
                config.gl_versions = vec![[4, 6], [4, 5], [4, 4], [4, 1], [3, 3], [3, 2], [3, 1], [2, 1], [2, 0]];
            }

            let mut i = 0;
            while i < arg.len() {
                if arg[i].starts_with('-') {
                    let name = &arg[i][1..];
                    let next = arg.get(i + 1).cloned().unwrap_or_default();
                    match name {
                        "width" => config.width = Strings::parse_int_or(&next, config.width),
                        "height" => config.height = Strings::parse_int_or(&next, config.height),
                        "gl" => {
                            let mut ok = false;
                            if next.contains('.') {
                                let split: Vec<&str> = next.split('.').collect();
                                if split.len() == 2 && Strings::can_parse_positive_int(split[0]) && Strings::can_parse_positive_int(split[1]) {
                                    config.gl_versions = vec![[Strings::parse_int_or(split[0], 0), Strings::parse_int_or(split[1], 0)]];
                                    config.allow_gl30 = true; // when a version is explicitly specified always allow GL 3
                                    ok = true;
                                }
                            }
                            if !ok {
                                Log::err("Invalid GL version format string: '@'. GL version must be of the form <major>.<minor>", &[&next]);
                            }
                        }
                        "coreGl" => config.core_profile = true,
                        "compatibilityGl" => config.core_profile = false,
                        "antialias" => config.samples = 16,
                        "debug" => Log::set_level(LogLevel::debug),
                        "maximized" => config.maximized = next.eq_ignore_ascii_case("true"),
                        "testMobile" => Vars::set_test_mobile(true),
                        "gltrace" => {
                            std::mem::forget(arc_core::events::Events::on(|_: &mindustry::game::event_type::ClientCreateEvent| {
                                let mut profiler = arc_ext_profiling::profiling::gl_profiler::GLProfiler::new();
                                profiler.enable();
                                Core::app().add_listener(Rc::new(RefCell::new(GlTrace(profiler))));
                            }));
                        }
                        _ => {}
                    }
                }
                i += 1;
            }
            if !(OS::get().is_mac && Version::get().build != -1) {
                config.window_icon_file_type = Some(FileType::internal);
                config.window_icon_paths = Some(vec!["icons/icon.png".to_string()]);
            }

            let platform: Rc<dyn Platform> = Rc::new(DesktopLauncher::new(arg.clone()));
            let launcher: ListenerRef = Rc::new(RefCell::new(ClientLauncher::new(platform)));
            SdlApplication::run(launcher, config);
        });
        if let Err(e) = result {
            Self::handle_crash(&Throwable::from_panic(e.as_ref()));
        }
        // `Runtime.addShutdownHook(DiscordRPC::close)`
        DiscordRPC::close();
    }

    fn check_32_bit() {
        if OS::get().is_windows && !OS::get().is_64_bit {
            ErrorDialog::show("You are running a 32-bit installation of Windows and/or a 32-bit JVM. 32-bit windows is no longer supported.");
        }
    }

    /// `new DesktopLauncher(String[] args)`
    pub fn new(args: Vec<String>) -> DesktopLauncher {
        let use_discord = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(!OS::has_prop("nodiscord")));

        if use_discord.load(std::sync::atomic::Ordering::Relaxed) {
            let use_discord = use_discord.clone();
            std::thread::spawn(move || match DiscordRPC::connect(DISCORD_ID) {
                Ok(()) => Log::info("Initialized Discord rich presence.", &[]),
                // don't log if no client is found
                Err(_) => use_discord.store(false, std::sync::atomic::Ordering::Relaxed),
            });
        }
        DesktopLauncher { args, use_discord }
    }

    /// The first three frames of the game in the trace of the last panic (`fc.getStackTrace()`), as `file.function: line`.
    fn first_stack_traces(trace: &str) -> Vec<String> {
        // `path/file.rs:line:column` -> (`file`, `line`)
        fn location(text: &str) -> Option<(String, String)> {
            let mut parts = text.trim().rsplitn(3, ':');
            let (_, line, path) = (parts.next()?, parts.next()?, parts.next()?);
            Some((path.rsplit(['/', '\\']).next()?.trim_end_matches(".rs").to_string(), line.to_string()))
        }

        let lines: Vec<&str> = trace.lines().collect();
        let mut frames = Vec::new();
        for pair in lines.windows(2) {
            let Some((number, function)) = pair[0].trim_start().split_once(": ") else { continue };
            let Some(place) = pair[1].trim_start().strip_prefix("at ") else { continue };
            if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) || place.contains("/rustc/") || place.contains("rustlib") {
                continue;
            }
            // (the panic hooks themselves)
            let Some((file, line)) = location(place).filter(|(f, _)| f != "desktop_launcher" && f != "throwable") else { continue };
            frames.push(format!("{file}.{}: {line}", function.rsplit("::").next().unwrap_or(function)));
            if frames.len() == 3 {
                break;
            }
        }
        if frames.is_empty() {
            frames.extend(lines.first().and_then(|l| l.strip_prefix("at ")).and_then(location).map(|(file, line)| format!("{file}: {line}")));
        }
        frames
    }

    /// `handleCrash(Throwable e)`
    fn handle_crash(error: &Throwable) {
        let mut bad_gpu = false;
        let e = Strings::get_final_message(error).unwrap_or_else(|| "null".to_string());
        let total = Strings::get_causes(error).iter().map(|t| t.to_string()).collect::<Vec<_>>().join(", ");
        if total.contains("Couldn't create window") || total.contains("OpenGL 2.0 or higher") || total.to_lowercase().contains("pixel format") || total.contains("GLEW") || total.contains("unsupported combination of formats") {
            Self::message(&if total.contains("Couldn't create window") {
                format!("A graphics initialization error has occured! Try to update your graphics drivers:\n{e}")
            } else {
                format!("Your graphics card does not support the right OpenGL features.\nTry to update your graphics drivers. If this doesn't work, your computer may not support Mindustry.\n\nFull message: {e}")
            });
            bad_gpu = true;
        }

        let trace = LAST_PANIC.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let report = format!("{error}\n{trace}");

        let cause_string = match CrashHandler::get_mod_cause(&report) {
            Some(cause) => format!("'{}' ({}) has caused Mindustry to crash.\nConsider disabling this mod if issues persist.\n", cause.meta.display_name.as_deref().unwrap_or("null"), cause.name),
            None if trace.contains("scripts.rs") => "A mod or script has caused Mindustry to crash.\nConsider disabling your mods if the issue persists.\n".to_string(),
            None => "Mindustry has crashed.".to_string(),
        };

        CrashHandler::handle(&report, move |file| {
            let fc = Strings::get_final_cause(error);
            if !bad_gpu {
                let first_stack_traces: String = Self::first_stack_traces(&trace).iter().map(|f| format!("\n{f}")).collect();
                Self::message(&format!(
                    "{}\nThe logs have been saved in:\n{}\n{}{}{}",
                    cause_string,
                    file.absolute_path(),
                    fc.simple_name().replace("Exception", ""),
                    fc.get_message().map(|m| format!(":\n{m}")).unwrap_or_default(),
                    first_stack_traces
                ));
            }
        });
    }

    fn message(message: &str) {
        // `MINDUSTRY_NO_DIALOG`: only log (for automated runs, the message box blocks until clicked)
        if std::env::var_os("MINDUSTRY_NO_DIALOG").is_some() {
            Log::err("@", &[&message]);
            return;
        }
        SDL::SDL_ShowSimpleMessageBox(arc_backend_sdl::backend::sdl::jni::sdl::SDL_MESSAGEBOX_ERROR, "oh no", message);
    }
}

impl Platform for DesktopLauncher {
    fn show_file_chooser(&self, params: Rc<FileChooserParams>) {
        let ext = params.extensions.borrow().clone();
        let open = *params.open.borrow();
        let allow_multiple = *params.allow_multiple.borrow();
        let title = params.title.borrow().clone().unwrap_or_default();
        let file_name = params.file_name.borrow().clone().unwrap_or_default();
        // (the screen tour of the tests, no Java equivalent)
        if arc_core::rt::scene_dump::record(|| format!("file chooser {} {title} [{}]", if open { "open" } else { "save" }, ext.join(", "))) {
            if let Some(file) = arc_core::rt::scene_dump::take_chosen_file() {
                params.handle_choose_result(vec![Core::files().absolute(&file)]);
            }
            return;
        }
        let last_dir = FileChooserDialog::get_last_directory();
        let (last_dir_path, last_file) = (last_dir.absolute_path(), last_dir.child(&file_name).absolute_path());

        // the dialog blocks: run it in a thread, and hand the result back to the main loop
        let result_cb = arc_core::rt::main_post::remote(move |result: Result<Option<String>, String>| match result {
            Ok(None) => {}
            Ok(Some(mut result)) => {
                // cancelled selection, ignore result
                if result.is_empty() || result == "\n" {
                    return;
                }
                if result.ends_with('\n') {
                    result.pop();
                }

                let result_files: Vec<Fi> = result.split('|').map(|s| Core::files().absolute(s)).collect();

                if result.is_empty() {
                    return;
                }

                FileChooserDialog::set_last_directory(&if result_files[0].is_directory() { result_files[0].clone() } else { result_files[0].parent() });

                let params = CURRENT_PARAMS.with(|p| p.borrow().clone());
                let Some(params) = params else { return };
                if !*params.open.borrow() {
                    let mut single = result_files[0].clone();
                    // fix extension to match filters
                    let exts = params.extensions.borrow().clone();
                    if !exts.iter().any(|e| single.ext_equals(e)) {
                        single = single.parent().child(&format!("{}.{}", single.name_without_extension(), exts[0]));
                    }
                    params.handle_choose_result(vec![single]);
                } else {
                    params.handle_choose_result(result_files);
                }
            }
            Err(error) => {
                Log::err("Failed to execute native file chooser: @", &[&error]);
                if let Some(p) = CURRENT_PARAMS.with(|p| p.borrow().clone()) {
                    FileChooser::show_fallback_file_chooser(p);
                }
            }
        });
        CURRENT_PARAMS.with(|p| *p.borrow_mut() = Some(params));

        std::thread::spawn(move || {
            let run = || -> Result<Option<String>, String> {
                FileDialogs::load_natives()?;
                let mut patterns: Vec<String> = ext.iter().map(|e| format!("*.{e}")).collect();

                // on MacOS, .msav is not properly recognized until I put garbage into the array?
                if patterns.len() == 1 && OS::get().is_mac && open {
                    patterns = vec![String::new(), format!("*.{}", ext[0])];
                }
                let pats: Vec<&str> = patterns.iter().map(|s| s.as_str()).collect();
                let desc = format!(".{} files", ext[0]);
                Ok(if open {
                    FileDialogs::open_file_dialog(Some(&title), Some(&format!("{last_dir_path}/")), Some(&pats), Some(&desc), allow_multiple)
                } else {
                    FileDialogs::save_file_dialog(Some(&title), Some(&last_file), Some(&pats), Some(&desc))
                })
            };
            result_cb.send(run());
        });
    }

    fn update_rpc(&self) {
        use std::sync::atomic::Ordering;
        // if we're using neither discord nor steam, do no work
        if !self.use_discord.load(Ordering::Relaxed) {
            return;
        }

        // common elements they each share
        let state = Vars::state();
        let in_game = state.is_game();
        let mut game_map_with_wave = "Unknown Map".to_string();
        let mut game_mode = String::new();
        let mut game_players_suffix = String::new();
        let mut ui_state = String::new();

        if in_game {
            if let Some(map) = &state.map {
                game_map_with_wave = Strings::capitalize(&Strings::strip_colors(&map.name()));
            }

            if state.rules.waves {
                game_map_with_wave.push_str(&format!(" | Wave {}", state.wave));
            }
            game_mode = if state.rules.pvp { "PvP" } else if state.rules.attack_mode { "Attack" } else if state.rules.infinite_resources { "Sandbox" } else { "Survival" }.to_string();
            let players = mindustry::gen_::Groups::player().size();
            if Vars::net().active() && players > 1 {
                game_players_suffix = format!(" | {players} Players");
            }
        } else {
            let ui = Vars::ui();
            ui_state = if ui.editor.borrow().as_ref().is_some_and(|e| e.is_shown()) {
                "In Editor"
            } else if ui.planet.borrow().as_ref().is_some_and(|p| p.is_shown()) {
                "In Launch Selection"
            } else {
                "In Menu"
            }
            .to_string();
        }

        let mut presence = RichPresence::default();

        if in_game {
            presence.state = Some(format!("{game_mode}{game_players_suffix}"));
            presence.details = Some(game_map_with_wave);
            if state.rules.waves {
                presence.large_image_text = Some(format!("Wave {}", state.wave));
            }
        } else {
            presence.state = Some(ui_state);
        }

        presence.large_image_key = Some("logo".to_string());

        // `try{ DiscordRPC.send(presence); }catch(Exception ignored){}`
        let _ = arc_core::rt::throwable::try_catch(|| DiscordRPC::send(Some(&presence)));
        let _ = FmtArg::Long(0);
    }
}

thread_local! {
    static CURRENT_PARAMS: RefCell<Option<Rc<FileChooserParams>>> = const { RefCell::new(None) };
}

#[cfg(test)]
mod tests {
    use super::DesktopLauncher;

    #[test]
    fn data_folder_is_created_where_it_can_be_written() {
        let base = std::env::temp_dir().join(format!("mindustry-data-folder-{}", std::process::id()));
        let dir = base.join(super::DATA_FOLDER);
        assert!(DesktopLauncher::is_writable(&dir));
        assert!(dir.is_dir() && std::fs::read_dir(&dir).unwrap().next().is_none(), "the folder is empty");
        std::fs::remove_dir_all(&base).unwrap();
        // a file in the way: nothing can be written there
        std::fs::write(&base, b"").unwrap();
        assert!(!DesktopLauncher::is_writable(&dir));
        std::fs::remove_file(&base).unwrap();
    }

    #[test]
    fn crash_frames() {
        let trace = "at mindustry/core/src/ui/dialogs/research_dialog.rs:782:110\n   0: {closure#0}\n             at ./mindustry/desktop/src/desktop/desktop_launcher.rs:50:107\n   1: std::panicking::panic_with_hook\n             at /rustc/abc/library/std/src/panicking.rs:819:13\n   2: rebuild_all\n             at ./mindustry/core/src/ui/dialogs/research_dialog.rs:782:110\n   3: <core::option::Option<T>>::map\n             at /x/toolchains/stable/lib/rustlib/src/rust/library/core/src/option.rs:971:21\n   4: mindustry::core::ui::UI::init\n             at ./mindustry/core/src/core/ui.rs:155:52\n   5: update\n             at ./mindustry/core/src/client_launcher.rs:365:43\n   6: main\n             at ./main.rs:1:1\n";
        assert_eq!(DesktopLauncher::first_stack_traces(trace), ["research_dialog.rebuild_all: 782", "ui.init: 155", "client_launcher.update: 365"]);
        // a release build has no lines in its trace: only the place of the panic is known
        assert_eq!(DesktopLauncher::first_stack_traces("at mindustry/core/src/vars.rs:12:3\n   0: mindustry::x\n"), ["vars: 12"]);
        assert!(DesktopLauncher::first_stack_traces("").is_empty());
    }
}
