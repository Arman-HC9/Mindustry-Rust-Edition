// port of: Arc-160.8/backends/backend-sdl/src/arc/backend/sdl/SdlApplication.java

//! The desktop application: creates the SDL window and GL context, installs the `Core.*` services and runs the main loop on
//! the calling thread until the application exits (like the Java constructor).
//!
//! Port notes: `ArcNativesLoader.load()` and `NativeUtils.forceUtf8Locale()` have no equivalent (the natives are linked;
//! Rust strings are UTF-8). `restartMac()` relaunches the JVM with `-XstartOnFirstThread`, which a native binary does not
//! need: it is not ported. `SdlError` is a panic with the SDL error message.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::thread::ThreadId;

use arc_core::application::{AppPoster, Application, ApplicationType, Runnable};
use arc_core::application_listener::{ApplicationListener, ListenerRef};
use arc_core::audio::audio::Audio;
use arc_core::core::Core;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::math::geom::vec2::Vec2;
use arc_core::rt::scene_dump;
use arc_core::scene::element::{ElementExt, ElementRef};
use arc_core::scene::ui::text_field::TextField;
use arc_core::settings::Settings;
use arc_core::struct_::seq::Seq;
use arc_core::util::log::Log;
use arc_core::util::os::OS;
use arc_core::util::task_queue::TaskQueue;
use arc_core::util::threads::Threads;

use super::jni::sdl::*;
use super::sdl_config::SdlConfig;
use super::sdl_files::SdlFiles;
use super::sdl_graphics::SdlGraphics;
use super::sdl_input::SdlInput;

/// `SdlApplication.SdlError`: an exception with the current SDL error.
fn sdl_error() -> ! {
    panic!("SdlError: {}", SDL::SDL_GetError())
}

fn check(code: i32) {
    if code != 0 {
        sdl_error();
    }
}

fn panic_message(e: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = e.downcast_ref::<&str>() {
        s.to_string()
    } else if let Some(s) = e.downcast_ref::<String>() {
        s.clone()
    } else {
        "java.lang.Throwable".into()
    }
}

pub struct SdlApplication {
    listeners: Seq<ListenerRef>,
    runnables: Arc<TaskQueue>,
    pub(crate) config: SdlConfig,
    main_thread: ThreadId,
    running: Rc<Cell<bool>>,
    window: i64,
    context: i64,
}

/// The listener that starts/stops SDL text input for the focused scene text field. Used for Scene text fields.
struct TextInputListener {
    last_focus: Option<ElementRef>,
}

impl ApplicationListener for TextInputListener {
    fn update(&mut self) {
        let focus = if Core::has_scene() { Core::scene().get_keyboard_focus() } else { None };
        match focus.filter(|f| f.find_class::<TextField>().is_some()) {
            Some(next) => {
                if self.last_focus.is_none() {
                    SDL::SDL_StartTextInput();
                }
                self.last_focus = Some(next);
            }
            None => {
                if self.last_focus.is_some() {
                    SDL::SDL_StopTextInput();
                    self.last_focus = None;
                }
            }
        }

        if let Some(last) = &self.last_focus {
            let mut pos = Vec2::new(0.0, 0.0);
            last.local_to_stage_coordinates(&mut pos);
            SDL::SDL_SetTextInputRect(
                pos.x as i32,
                Core::graphics().get_height() - 1 - (pos.y + last.get_height()) as i32,
                last.get_width() as i32,
                last.get_height() as i32,
            );
        }
    }
}

impl SdlApplication {
    /// `new SdlApplication(ApplicationListener listener, SdlConfig config)`: runs the application until it exits.
    pub fn run(listener: ListenerRef, config: SdlConfig) {
        let running = Rc::new(Cell::new(true));
        let runnables = Arc::new(TaskQueue::new());
        let mut app = SdlApplication {
            listeners: Seq::new(),
            runnables: runnables.clone(),
            config,
            main_thread: std::thread::current().id(),
            running: running.clone(),
            window: 0,
            context: 0,
        };
        app.listeners.add(listener);
        app.init();

        let config = app.config.clone();
        let window = app.window;
        Core::set_app(Box::new(app));
        Core::set_files(Arc::new(SdlFiles::new()));
        Core::set_graphics(Box::new(SdlGraphics::new(window, &config)));
        let input = SdlInput::new();
        Core::set_input(Box::new(input.clone()));
        Core::set_settings(Settings::new());
        if !config.disable_audio && !arc_core::audio::soloud::Soloud::has_backend() {
            arc_core::audio::soloud::Soloud::set_backend(Some(super::sdl_soloud::SdlSoloud::new()));
        }
        Core::set_audio(Audio::new_enabled(!config.disable_audio));
        Self::init_icon(&config, window);
        Self::graphics().update_size(config.width, config.height);

        //can't be bothered to recompile arc for mac
        if !OS::get().is_mac {
            Core::app().add_listener(Rc::new(RefCell::new(TextInputListener { last_focus: None })));
        }

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            Self::main_loop(&config, window, &running, &runnables, &input);
            Self::listen(|l| l.exit());
        }));
        if let Err(e) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Self::cleanup(window))) {
            Log::err("@", &[&panic_message(&*e)]);
        }
        if let Err(e) = result {
            std::panic::resume_unwind(e);
        }
    }

    fn graphics() -> &'static mut SdlGraphics {
        Core::graphics().as_any_mut().and_then(|a| a.downcast_mut::<SdlGraphics>()).expect("Core.graphics is not SdlGraphics")
    }

    fn init_icon(config: &SdlConfig, window: i64) {
        let Some(paths) = &config.window_icon_paths else { return };
        if paths.is_empty() {
            return;
        }
        let path = paths[0].clone();
        let file_type = config.window_icon_file_type.unwrap_or_else(|| panic!("NullPointerException: windowIconFileType"));
        let r = std::panic::catch_unwind(move || {
            let mut p = Pixmap::new_file(&Core::files().get(&path, file_type));
            let surface = SDL::SDL_CreateRGBSurfaceFrom(p.pixels.as_mut_slice(), p.width, p.height);
            SDL::SDL_SetWindowIcon(window, surface);
            SDL::SDL_FreeSurface(surface);
            p.dispose();
        });
        if let Err(e) = r {
            Log::err("@", &[&panic_message(&*e)]);
        }
    }

    fn init(&mut self) {
        let os = OS::get();
        //wayland is broken and newer SDL versions force it
        if os.is_linux && !OS::has_env_flag("MINDUSTRY_FORCE_WAYLAND") {
            SDL::SDL_SetHint("SDL_VIDEO_DRIVER", "x11");
        }

        check(SDL::SDL_Init(SDL_INIT_VIDEO | SDL_INIT_EVENTS));

        SDL::SDL_SetHint("SDL_IME_SHOW_UI", "1");

        //this must be AFTER SDL_Init; otherwise, it causes issues. removing it entirely may lead to other issues, so don't touch it.
        SDL::SDL_SetHint("SDL_WINDOWS_DPI_SCALING", "1");

        let config = &self.config;
        check(SDL::SDL_GL_SetAttribute(
            SDL_GL_CONTEXT_PROFILE_MASK,
            if os.is_mac || config.core_profile { SDL_GL_CONTEXT_PROFILE_CORE } else { SDL_GL_CONTEXT_PROFILE_COMPATIBILITY },
        ));

        check(SDL::SDL_GL_SetAttribute(SDL_GL_RED_SIZE, config.r));
        check(SDL::SDL_GL_SetAttribute(SDL_GL_GREEN_SIZE, config.g));
        check(SDL::SDL_GL_SetAttribute(SDL_GL_BLUE_SIZE, config.b));
        check(SDL::SDL_GL_SetAttribute(SDL_GL_DEPTH_SIZE, config.depth));
        check(SDL::SDL_GL_SetAttribute(SDL_GL_STENCIL_SIZE, config.stencil));
        check(SDL::SDL_GL_SetAttribute(SDL_GL_DOUBLEBUFFER, 1));

        //this doesn't seem to do anything, but at least I tried
        if config.samples > 0 {
            check(SDL::SDL_GL_SetAttribute(SDL_GL_MULTISAMPLEBUFFERS, 1));
            check(SDL::SDL_GL_SetAttribute(SDL_GL_MULTISAMPLESAMPLES, config.samples));
        }

        let mut flags = SDL_WINDOW_OPENGL;
        if config.initial_visible {
            flags |= SDL_WINDOW_SHOWN;
        }
        if !config.decorated {
            flags |= SDL_WINDOW_BORDERLESS;
        }
        if config.resizable {
            flags |= SDL_WINDOW_RESIZABLE;
        }
        if config.maximized {
            flags |= SDL_WINDOW_MAXIMIZED;
        }
        if config.fullscreen {
            flags |= SDL_WINDOW_FULLSCREEN;
        }

        self.window = SDL::SDL_CreateWindow(&config.title, config.width, config.height, flags);
        if self.window == 0 {
            sdl_error();
        }

        let mut final_error: Option<String> = None;
        let mut created_context = false;

        for attempted_version in &config.gl_versions {
            //always run a compatibility profile for 2.x; only 3.2+ allows core profiles
            if attempted_version[0] == 2 {
                check(SDL::SDL_GL_SetAttribute(SDL_GL_CONTEXT_PROFILE_MASK, SDL_GL_CONTEXT_PROFILE_COMPATIBILITY));
            }

            check(SDL::SDL_GL_SetAttribute(SDL_GL_CONTEXT_MAJOR_VERSION, attempted_version[0]));
            check(SDL::SDL_GL_SetAttribute(SDL_GL_CONTEXT_MINOR_VERSION, attempted_version[1]));

            self.context = SDL::SDL_GL_CreateContext(self.window);
            if self.context != 0 {
                created_context = true;
                break;
            }
            let error = SDL::SDL_GetError();
            Log::err("Failed to initialize OpenGL @.@: @", &[&attempted_version[0], &attempted_version[1], &format!("SdlError: {error}")]);
            final_error = Some(error);
        }

        if let (Some(error), false) = (final_error, created_context) {
            panic!("SdlError: {error}");
        }

        if config.v_sync_enabled {
            SDL::SDL_GL_SetSwapInterval(if std::env::var_os("ARC_NO_VSYNC").is_some() { 0 } else { 1 });
        }

        let mut ver = [0i32; 3];
        SDL::SDL_GetVersion(&mut ver);
        Log::info("[Core] Initialized SDL v@.@.@", &[&ver[0], &ver[1], &ver[2]]);
    }

    fn main_loop(config: &SdlConfig, window: i64, running: &Cell<bool>, runnables: &TaskQueue, input: &SdlInput) {
        let mut inputs = [0i32; 64];
        Self::graphics().update_size(config.width, config.height);
        Self::listen(|l| l.init());

        // test hook (no Java equivalent): `ARC_INPUT_SCRIPT=<file>` replays input events at given frames. Lines: `<frame> move <x> <y>`,
        // `<frame> down|up left|right|middle <x> <y>`, `<frame> key down|up <char or code>` (window coordinates, y from the top).
        let script: Vec<(i64, Vec<i32>)> = std::env::var("ARC_INPUT_SCRIPT").ok().and_then(|p| std::fs::read_to_string(p).ok()).map(|t| Self::parse_script(&t)).unwrap_or_default();
        // `ARC_INPUT_START=<file>`: the script frame counter only starts once that file exists (created by the game when a map is playing)
        let start_flag = std::env::var_os("ARC_INPUT_START");
        let mut frame: i64 = 0;
        // `ARC_FPS_CAP=<n>` (test hook): sleeps to keep n frames per second when vsync is off
        let frame_nanos: Option<u128> = std::env::var("ARC_FPS_CAP").ok().and_then(|f| f.parse::<u128>().ok()).filter(|f| *f > 0).map(|f| 1_000_000_000 / f);
        let mut last_frame = std::time::Instant::now();
        while running.get() {
            if let Some(n) = frame_nanos {
                let el = last_frame.elapsed().as_nanos();
                if el < n {
                    std::thread::sleep(std::time::Duration::from_nanos((n - el) as u64));
                }
                last_frame = std::time::Instant::now();
            }
            if start_flag.as_ref().is_none_or(|f| std::path::Path::new(f).exists()) {
                for (f, ev) in &script {
                    if *f == frame {
                        input.handle_input(ev);
                    }
                }
                frame += 1;
            }
            // (the events that the scripted comparisons simulate)
            for mut event in arc_core::rt::scene_dump::take_inputs() {
                event.resize(64, 0);
                if event[0] == SDL_EVENT_KEYBOARD && event[4] < 0 {
                    let key = -1 - event[4];
                    event[4] = (0..512).find(|i| crate::backend::sdl::sdl_scanmap::SdlScanmap::get_code(*i).ordinal() == key).unwrap_or(0);
                }
                input.handle_input(&event);
            }
            while SDL::SDL_PollEvent(&mut inputs) {
                if inputs[0] == SDL_EVENT_QUIT {
                    running.set(false);
                } else if inputs[0] == SDL_EVENT_WINDOW {
                    let type_ = inputs[1];
                    if type_ == SDL_WINDOWEVENT_SIZE_CHANGED {
                        Self::graphics().update_size(inputs[2], inputs[3]);
                        let (w, h) = (inputs[2], inputs[3]);
                        Self::listen(|l| l.resize(w, h));
                    } else if type_ == SDL_WINDOWEVENT_MAXIMIZED || type_ == SDL_WINDOWEVENT_RESTORED || type_ == SDL_WINDOWEVENT_EXPOSED {
                        // port addition: the size event may never come (the window is maximized before the loop starts)
                        let changed = Self::graphics().poll_window_size();
                        if let Some((w, h)) = changed {
                            Self::graphics().update_size(w, h);
                            Self::listen(|l| l.resize(w, h));
                        }
                    } else if type_ == SDL_WINDOWEVENT_FOCUS_GAINED {
                        Self::listen(|l| l.resume());
                    } else if type_ == SDL_WINDOWEVENT_FOCUS_LOST {
                        Self::listen(|l| l.pause());
                    }
                } else if inputs[0] == SDL_EVENT_MOUSE_MOTION
                    || inputs[0] == SDL_EVENT_MOUSE_BUTTON
                    || inputs[0] == SDL_EVENT_MOUSE_WHEEL
                    || inputs[0] == SDL_EVENT_KEYBOARD
                    || inputs[0] == SDL_EVENT_TEXT_INPUT
                    || inputs[0] == SDL_EVENT_TEXT_EDIT
                {
                    input.handle_input(&inputs);
                }
            }

            Self::graphics().update();
            input.update();
            Core::app().default_update();

            Self::listen(|l| l.update());

            runnables.run();

            SDL::SDL_GL_SwapWindow(window);
            input.post_update();
        }
    }

    fn parse_script(text: &str) -> Vec<(i64, Vec<i32>)> {
        let mut out = Vec::new();
        for line in text.lines() {
            let w: Vec<&str> = line.split_whitespace().collect();
            if w.len() < 2 || w[0].starts_with('#') {
                continue;
            }
            let Ok(frame) = w[0].parse::<i64>() else { continue };
            let num = |i: usize| w.get(i).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
            let button = |n: &str| match n {
                "right" => SDL_BUTTON_RIGHT,
                "middle" => SDL_BUTTON_MIDDLE,
                _ => SDL_BUTTON_LEFT,
            };
            match w[1] {
                "move" => out.push((frame, vec![SDL_EVENT_MOUSE_MOTION, num(2), num(3), 0, 0])),
                "down" | "up" => out.push((frame, vec![SDL_EVENT_MOUSE_BUTTON, (w[1] == "down") as i32, num(3), num(4), button(w.get(2).copied().unwrap_or("left"))])),
                "key" => {
                    let name = w.get(3).copied().unwrap_or("");
                    // SDL scancodes (the backend decodes scancodes, see `SdlScanmap`)
                    let code = match name {
                        "shift" => 225,
                        "ctrl" => 224,
                        "esc" => 41,
                        "enter" => 40,
                        "space" => 44,
                        n if n.chars().count() == 1 => {
                            let c = n.chars().next().unwrap();
                            match c {
                                'a'..='z' => 4 + (c as i32 - 'a' as i32),
                                '1'..='9' => 30 + (c as i32 - '1' as i32),
                                '0' => 39,
                                _ => 0,
                            }
                        }
                        n => n.parse().unwrap_or(0),
                    };
                    out.push((frame, vec![SDL_EVENT_KEYBOARD, (w.get(2).copied() == Some("down")) as i32, 0, 0, code]));
                }
                _ => {}
            }
        }
        out
    }

    fn listen(mut cons: impl FnMut(&mut dyn ApplicationListener)) {
        let listeners: Vec<ListenerRef> = Core::app().get_listeners().iter().cloned().collect();
        for l in listeners {
            cons(&mut *l.borrow_mut());
        }
    }

    fn cleanup(window: i64) {
        Self::listen(|l| {
            l.pause();
            if let Err(t) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| l.dispose())) {
                Log::err("@", &[&panic_message(&*t)]);
            }
        });
        Core::app().dispose();

        SDL::SDL_DestroyWindow(window);
        SDL::SDL_Quit();
    }

    pub fn get_window(&self) -> i64 {
        self.window
    }

    /// The GL context handle.
    pub fn get_context(&self) -> i64 {
        self.context
    }
}

/// `URI.create(url)` succeeds: no characters that are illegal in a URI.
fn is_valid_uri(url: &str) -> bool {
    !url.chars().any(|c| c.is_whitespace() || c.is_control() || matches!(c, '"' | '<' | '>' | '\\' | '^' | '`' | '{' | '|' | '}'))
}

impl Application for SdlApplication {
    fn get_listeners(&mut self) -> &mut Seq<ListenerRef> {
        &mut self.listeners
    }

    fn get_main_thread(&self) -> Option<ThreadId> {
        Some(self.main_thread)
    }

    fn open_folder(&mut self, file: &str) -> bool {
        // (the screen tour of the tests, no Java equivalent: nothing leaves the game)
        if scene_dump::record(|| "open folder".into()) {
            return true;
        }
        let file = file.to_string();
        Threads::daemon(move || {
            let os = OS::get();
            if os.is_windows {
                OS::exec_safe(&format!("explorer.exe /select,{}", file.replace('/', "\\")));
            } else if os.is_linux {
                OS::exec_safe_args(&["xdg-open", &file]);
            } else if os.is_mac {
                OS::exec_safe_args(&["open", &file]);
            }
        });
        true
    }

    fn open_uri(&mut self, url: &str) -> bool {
        //make sure it's a valid URI; a leading dash would be interpreted as an option by the commands below
        if url.is_empty() || url.starts_with('-') {
            return false;
        }
        if !is_valid_uri(url) {
            return false;
        }
        if scene_dump::record(|| format!("open {url}")) {
            return true;
        }

        let url = url.to_string();
        Threads::daemon(move || {
            let os = OS::get();
            if os.is_mac {
                OS::exec_safe_args(&["open", &url]);
            } else if os.is_linux {
                OS::exec_safe_args(&["xdg-open", &url]);
            } else if os.is_windows {
                OS::exec_safe_args(&["rundll32", "url.dll,FileProtocolHandler", &url]);
            }
        });
        true
    }

    fn get_type(&self) -> ApplicationType {
        ApplicationType::desktop
    }

    fn get_clipboard_text(&mut self) -> Option<String> {
        scene_dump::clipboard().unwrap_or_else(SDL::SDL_GetClipboardText)
    }

    fn set_clipboard_text(&mut self, text: &str) {
        if scene_dump::record(|| format!("copy {}", text.encode_utf16().count())) {
            return scene_dump::set_clipboard(Some(text.to_string()));
        }
        SDL::SDL_SetClipboardText(text);
    }

    fn post(&mut self, runnable: Runnable) {
        self.runnables.post(runnable);
    }

    fn poster(&self) -> AppPoster {
        let q = self.runnables.clone();
        Arc::new(move |r| q.post(r))
    }

    fn exit(&mut self) {
        if scene_dump::record(|| "exit".into()) {
            return;
        }
        self.running.set(false);
    }
}
