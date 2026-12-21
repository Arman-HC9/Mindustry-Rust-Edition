// port of: Mindustry-160.8/desktop/src/mindustry/desktop/DesktopLauncher.java

// PORT-INCOMPLETE: the Steam integration (`SteamAPI`, `SNet`, `SStats`, `SWorkshop`, `SUser`, the `+connect_lobby` argument, the Steam rich
// presence and UUID), `CrashHandler.getModCause` (mods), the GL profiler argument (`-gltrace`).

use std::cell::RefCell;
use std::rc::Rc;

use arc_backend_sdl::backend::sdl::jni::sdl::SDL;
use arc_backend_sdl::backend::sdl::sdl_application::SdlApplication;
use arc_backend_sdl::backend::sdl::sdl_config::SdlConfig;
use arc_core::application_listener::ListenerRef;
use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::files_class::FileType;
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
    use_discord: std::sync::atomic::AtomicBool,
}

impl DesktopLauncher {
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
                        "maximized" => config.maximized = next == "true",
                        "testMobile" => Vars::set_test_mobile(true),
                        // PORT-INCOMPLETE: "gltrace"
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
            let msg = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_else(|| "unknown".into());
            Self::handle_crash(&msg);
        }
    }

    fn check_32_bit() {
        if OS::get().is_windows && !OS::get().is_64_bit {
            ErrorDialog::show("You are running a 32-bit installation of Windows and/or a 32-bit JVM. 32-bit windows is no longer supported.");
        }
    }

    /// `new DesktopLauncher(String[] args)`
    pub fn new(args: Vec<String>) -> DesktopLauncher {
        let use_discord = !OS::has_prop("nodiscord");
        let this = DesktopLauncher { args, use_discord: std::sync::atomic::AtomicBool::new(use_discord) };

        if use_discord {
            std::thread::spawn(|| match DiscordRPC::connect(DISCORD_ID) {
                Ok(()) => Log::info("Initialized Discord rich presence.", &[]),
                Err(_) => {
                    // don't log if no client is found
                }
            });
        }
        // PORT-INCOMPLETE: the Steam setup
        this
    }

    /// `handleCrash(Throwable e)`
    fn handle_crash(e: &str) {
        let mut bad_gpu = false;
        let total = e.to_string();
        if total.contains("Couldn't create window") || total.contains("OpenGL 2.0 or higher") || total.to_lowercase().contains("pixel format") || total.contains("GLEW") || total.contains("unsupported combination of formats") {
            Self::message(&if total.contains("Couldn't create window") {
                format!("A graphics initialization error has occured! Try to update your graphics drivers:\n{e}")
            } else {
                format!("Your graphics card does not support the right OpenGL features.\nTry to update your graphics drivers. If this doesn't work, your computer may not support Mindustry.\n\nFull message: {e}")
            });
            bad_gpu = true;
        }

        let cause_string = "Mindustry has crashed.".to_string();
        let msg = e.to_string();
        let trace = LAST_PANIC.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let e_full = format!("{e}\n{trace}");
        let e = e_full.as_str();
        CrashHandler::handle(e, move |file| {
            if !bad_gpu {
                Self::message(&format!("{}\nThe logs have been saved in:\n{}\n{}", cause_string, file.absolute_path(), msg));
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
            // PORT-INCOMPLETE: `ui.editor.isShown()` / `ui.planet.isShown()`
            ui_state = "In Menu".to_string();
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
