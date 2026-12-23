// port of: Mindustry-160.8/core/src/mindustry/ClientLauncher.java

//! Port notes: `ClientLauncher extends ApplicationCore implements Platform`; the modules (`logic`, `control`, `renderer`, `ui`, `netServer`,
//! `netClient`) are the shared objects of `Vars`, driven through closure listeners (as `ServerLauncher` does), and the `Loadable` modules
//! (`Vars`, `Control`, `UI`, `Schematics`) are queued on the asset manager with `loadRun`.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use arc_core::application_core::{ApplicationCore, ApplicationCoreImpl};
use arc_core::application_listener::{ApplicationListener, ListenerRef};
use arc_core::assets::asset_descriptor::{AssetDescriptorRef, AssetRef, AssetType};
use arc_core::assets::asset_loader_parameters::ParamsRef;
use arc_core::assets::asset_manager::AssetManager;
use arc_core::assets::loaders::asset_loader::AssetLoader;
use arc_core::assets::loaders::asynchronous_asset_loader::AsynchronousAssetLoader;
use arc_core::assets::loaders::music_loader::MusicParameter;
use arc_core::assets::loaders::sound_loader::SoundParameter;
use arc_core::audio::music::Music;
use arc_core::audio::sound::Sound;
use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::files::fi::Fi;
use arc_core::graphics::g2d::sprite_batch::SpriteBatch;
use arc_core::graphics::g2d::texture_atlas::TextureAtlas;
use arc_core::graphics::gl_class::Gl;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::seq::Seq;
use arc_core::util::log::Log;
use arc_core::util::os::OS;
use arc_core::util::strings::Strings;
use arc_core::util::time::Time;

use crate::core::platform::Platform;
use crate::game::event_type::{ClientCreateEvent, ClientLoadEvent};
use crate::vars::Vars;

/// An `ApplicationListener` made of closures (the modules of the launcher).
pub struct ModuleListener {
    pub update: Box<dyn FnMut()>,
    pub init: Box<dyn FnMut()>,
    pub resize: Box<dyn FnMut(i32, i32)>,
    pub pause: Box<dyn FnMut()>,
    pub resume: Box<dyn FnMut()>,
    pub dispose: Box<dyn FnMut()>,
}

impl ModuleListener {
    /// A module that only updates.
    pub fn new(update: impl FnMut() + 'static) -> ModuleListener {
        ModuleListener { update: Box::new(update), init: Box::new(|| {}), resize: Box::new(|_, _| {}), pause: Box::new(|| {}), resume: Box::new(|| {}), dispose: Box::new(|| {}) }
    }
}

impl ApplicationListener for ModuleListener {
    fn init(&mut self) {
        (self.init)();
    }

    fn resize(&mut self, width: i32, height: i32) {
        (self.resize)(width, height);
    }

    fn update(&mut self) {
        (self.update)();
    }

    fn pause(&mut self) {
        (self.pause)();
    }

    fn resume(&mut self) {
        (self.resume)();
    }

    fn dispose(&mut self) {
        (self.dispose)();
    }
}

const LOADING_FPS: i64 = 20;

/// `ClientLauncher`
pub struct ClientLauncher {
    core: ApplicationCore,
    next_frame: i64,
    begin_time: i64,
    last_target_fps: i64,
    finished: bool,
    /// the hooks of the scripted tests (no Java equivalent)
    test_hooks: crate::test_hooks::TestHooks,
    /// `loader`: the loading screen, null once the game has loaded
    loader: Option<crate::graphics::load_renderer::LoadRenderer>,
    /// the platform of this launcher (`platform = this`)
    platform: Rc<dyn Platform>,
}

impl ClientLauncher {
    /// `new ClientLauncher()`
    pub fn new(platform: Rc<dyn Platform>) -> ClientLauncher {
        ClientLauncher { core: ApplicationCore::new(), next_frame: 0, begin_time: 0, last_target_fps: -1, finished: false, test_hooks: Default::default(), loader: None, platform }
    }

    /// `add(ApplicationListener module)`
    fn add_module(&mut self, module: ListenerRef) {
        self.core.add(module);
    }

    /// `runOnClientLoad(Runnable run)`
    pub fn run_on_client_load(run: impl Fn() + 'static) {
        if Vars::client_loaded() {
            run();
        } else {
            std::mem::forget(Events::on(move |_: &ClientLoadEvent| run()));
        }
    }
}

impl ApplicationCoreImpl for ClientLauncher {
    fn core(&mut self) -> &mut ApplicationCore {
        &mut self.core
    }

    fn setup(&mut self) {
        let data_dir = std::env::var("MINDUSTRY_DATA_DIR").ok().or_else(|| arc_core::rt::system::get_property("mindustry.data.dir"));
        if let Some(dir) = data_dir {
            Core::settings().set_data_directory(Core::files().absolute(&dir));
        }

        Vars::check_launch();
        Vars::load_logger();

        self.loader = Some(crate::graphics::load_renderer::LoadRenderer::new());
        Events::fire(&ClientCreateEvent);

        Vars::load_file_logger();
        Vars::set_platform(self.platform.clone());
        Vars::set_max_texture_size(Gl::get_int(Gl::maxTextureSize));
        self.begin_time = Time::millis();

        // debug GL information
        let gl_version = Core::graphics().get_gl_version().to_string();
        Log::info("[GL] Version: @", &[&gl_version]);
        Log::info("[GL] Max texture size: @", &[&Vars::max_texture_size()]);
        Log::info("[GL] Using @ API.", &[&if Core::gl30().is_some() { "OpenGL 3" } else { "OpenGL 2" }]);

        crate::graphics::intel_gpu_check::IntelGpuCheck::init(&Core::graphics().get_gl_version().vendor_string);

        let is_intel = crate::graphics::intel_gpu_check::IntelGpuCheck::was_intel();

        if is_intel && !Core::graphics().is_gl30_available() {
            Log::warn("[GL] Intel GPU detected on previous launch. Due to memory corruption issues, OpenGL 3 support has been disabled for Intel GPUs. See issue #11041.", &[]);
        }

        if Core::gl30().is_none() && !is_intel {
            Log::warn("[GL] Your device or video drivers do not support OpenGL 3. This will cause performance issues.", &[]);
        }

        if crate::graphics::nv_gpu_info::NvGpuInfo::has_memory_info() {
            Log::info("[GL] Total available VRAM: @", &[&Strings::format_byte_count(crate::graphics::nv_gpu_info::NvGpuInfo::get_max_memory_kb() as i64 * 1000)]);
        }

        if Vars::max_texture_size() < 4096 {
            Log::warn("[GL] Your maximum texture size is below the recommended minimum of 4096. This will cause severe performance issues.", &[]);
        }

        // the Java edition logs `[JAVA] Version: @` here (the JVM version); the Rust edition logs the compiler version
        Log::info("[Rust] Version: @", &[&crate::core::version::Version::RUST]);

        if Core::app().is_android() {
            Log::info("[ANDROID] API level: @", &[&Core::app().get_version()]);
        }
        if Core::app().is_ios() {
            Log::info("[iOS] OS version: @", &[&Core::app().get_version()]);
        }

        // (Java: the maximum size of the heap)
        if let Some(mb) = (!OS::get().is_ios).then(crate::net::crash_handler::CrashHandler::available_memory).flatten() {
            Log::info("[RAM] Available: @", &[&Strings::format_byte_count(mb * 1024 * 1024)]);
        }

        Time::set_delta_provider(|| {
            let result = Core::graphics().get_delta_time() * 60.0;
            if result.is_nan() || result.is_infinite() { 1.0 } else { Mathf::clamp(result, 0.0001, Vars::maxDeltaClient) }
        });

        crate::core::ui::UI::load_colors();
        Core::set_batch(Rc::new(SpriteBatch::new()));
        Core::set_assets(AssetManager::new());
        Core::assets().set_loader_suffix(
            AssetType::of::<arc_core::graphics::texture::Texture>(),
            Some(&format!(".{}", Vars::mapExtension)),
            Rc::new(std::cell::RefCell::new(crate::maps::map_preview_loader::MapPreviewLoader::new())),
        );

        Vars::set_tree(Rc::new(crate::core::file_tree::FileTree::new()));
        let assets = Core::assets();
        assets.set_loader(AssetType::of::<Arc<Sound>>(), Rc::new(RefCell::new(LazySoundLoader { resolver: tree_resolver() })));
        assets.set_loader(AssetType::of::<Arc<Music>>(), Rc::new(RefCell::new(BackgroundMusicLoader { resolver: tree_resolver() })));

        assets.load("sprites/error.png", AssetType::of::<arc_core::graphics::texture::Texture>());
        Core::set_atlas(Rc::new(TextureAtlas::blank_atlas()));
        Vars::set_net(crate::net::net::Net::new(self.platform.get_net()));
        crate::maps::map_preview_loader::MapPreviewLoader::setup_loaders();
        Vars::set_mods(Some(crate::mod_::mods::Mods::new()));
        Vars::set_schematics(crate::game::schematics::Schematics::new());

        crate::ui::fonts::Fonts::load_system_cursors();

        // `assets.load(new Vars())`: `loadSettings(); init();`
        assets.load_run("vars", AssetType::new::<Vars>("mindustry.Vars", "Vars"), || {
            Vars::load_settings();
            Vars::init();
        });

        crate::ui::fonts::Fonts::load_default_font();

        // load fallback atlas if max texture size is below 4096
        let atlas_file = if Vars::max_texture_size() >= 4096 { "sprites/sprites.aatls" } else { "sprites/fallback/sprites.aatls" };
        let desc = assets.load(atlas_file, AssetType::of::<TextureAtlas>());
        desc.borrow_mut().loaded = Rc::new(|t| {
            if let Ok(t) = t.clone().downcast::<TextureAtlas>() {
                Core::set_atlas(t);
            }
        });
        assets.load_run("maps", AssetType::new::<crate::maps::map::Map>("mindustry.maps.Map", "Map"), || {
            Vars::maps().load_previews();
        });

        crate::gen_::Musics::load();
        crate::gen_::Sounds::load();

        assets.load_run_sync(
            "contentcreate",
            AssetType::new::<crate::ctype::content::ContentVt>("mindustry.ctype.Content", "Content"),
            || {
                crate::core::content_loader::ContentLoader::create_base_content();
                Vars::content().load_colors();
                // `state = new GameState()` of `Vars.init()`: needs the items of the base content (default rules)
                Vars::init_state();
            },
            || {
                Vars::mods().load_scripts();
                Vars::content().create_mod_content();
            },
        );

        // `assets.load(mods)`: `loadAsync()` (the sprites of the mods) then `loadSync()`
        assets.load_run_sync("mods", AssetType::new::<crate::mod_::mods::Mods>("mindustry.mod.Mods", "Mods"), || arc_core::assets::loadable::Loadable::load_async(&*Vars::mods()), || arc_core::assets::loadable::Loadable::load_sync(&*Vars::mods()));
        assets.load_run_sync(
            "mergeUI",
            AssetType::new::<arc_core::graphics::g2d::pixmap_packer::PixmapPacker>("arc.graphics.g2d.PixmapPacker", "PixmapPacker"),
            || {},
            || crate::ui::fonts::Fonts::merge_font_atlas(&Core::atlas()),
        );

        // add(logic = new Logic()) ...
        Vars::set_logic(crate::core::logic::Logic::new());
        self.add_module(Rc::new(RefCell::new(ModuleListener::new(|| Vars::logic().update()))));
        {
            let mut m = ModuleListener::new(|| Vars::control().update());
            m.init = Box::new(|| Vars::control().init());
            m.pause = Box::new(|| Vars::control().pause());
            m.resume = Box::new(|| Vars::control().resume());
            m.dispose = Box::new(|| Vars::control().dispose());
            Vars::set_control(crate::core::control::Control::new());
            // `Control` is `Loadable`: `loadAsync()` then `loadSync()`
            assets.load_run_sync("control", AssetType::new::<crate::core::control::Control>("mindustry.core.Control", "Control"), || Vars::control().load_async(), || Vars::control().load_sync());
            self.add_module(Rc::new(RefCell::new(m)));
        }
        Vars::set_renderer(Some(Rc::new(crate::core::renderer::Renderer::new())));
        {
            let mut m = ModuleListener::new(|| Vars::renderer().update());
            m.init = Box::new(|| Vars::renderer().init());
            m.resume = Box::new(|| Vars::renderer().resume());
            m.dispose = Box::new(|| Vars::renderer().dispose());
            self.add_module(Rc::new(RefCell::new(m)));
        }
        {
            Vars::set_ui(Some(crate::core::ui::UI::new()));
            // the constructor of `UI`: `Fonts.loadFonts()`
            crate::ui::fonts::Fonts::load_fonts();
            let mut m = ModuleListener::new(|| Vars::ui().update());
            m.init = Box::new(|| Vars::ui().init());
            m.resize = Box::new(|w, h| Vars::ui().resize(w, h));
            assets.load_run_sync("ui", AssetType::new::<crate::core::ui::UI>("mindustry.core.UI", "UI"), || {}, || Vars::ui().load_sync());
            self.add_module(Rc::new(RefCell::new(m)));
        }
        Vars::set_net_server(crate::core::net_server::NetServer::new());
        self.add_module(Rc::new(RefCell::new(ModuleListener::new(|| Vars::net_server().update()))));
        Vars::set_net_client(crate::core::net_client::NetClient::new());
        self.add_module(Rc::new(RefCell::new(ModuleListener::new(|| Vars::net_client().update()))));

        // `assets.load(schematics)`: `loadSync() { load(); }`
        assets.load_run_sync("schematics", AssetType::new::<crate::game::schematics::Schematics>("mindustry.game.Schematics", "Schematics"), || {}, || Vars::schematics().load());

        assets.load_run_sync(
            "contentinit",
            AssetType::new::<crate::core::content_loader::ContentLoader>("mindustry.core.ContentLoader", "ContentLoader"),
            || Vars::content().init(),
            || {
                Vars::content().load();
                Vars::mods().load_mod_patches();
                // the `createAllPreviews` hook of the content loader (`CustomLoader.loaded`, set by `Maps()`)
                Vars::maps().create_all_previews();
            },
        );
        assets.load_run_sync("baseparts", AssetType::new::<crate::ai::base_registry::BaseRegistry>("mindustry.ai.BaseRegistry", "BaseRegistry"), || {}, || Vars::load_bases());

        let desc = assets.load("sprites/schematic-background.png", AssetType::of::<arc_core::graphics::texture::Texture>());
        desc.borrow_mut().loaded = Rc::new(|t| {
            if let Ok(t) = t.clone().downcast::<arc_core::graphics::texture::Texture>() {
                t.set_wrap(arc_core::graphics::texture::TextureWrap::repeat);
            }
        });
    }

    fn resize(&mut self, width: i32, height: i32) {
        if !Core::has_assets() {
            return;
        }

        if !self.finished {
            arc_core::graphics::g2d::draw::Draw::proj_ortho(0.0, 0.0, width as f32, height as f32);
        } else {
            for l in self.core.modules.clone() {
                l.borrow_mut().resize(width, height);
            }
        }
    }

    fn update(&mut self) {
        crate::core::perf_counter::PerfCounter::update.begin();

        let targetfps = if Vars::ios() { 0 } else { Core::settings().get_int_or("fpscap", 120) as i64 };
        let changed = self.last_target_fps != targetfps && self.last_target_fps != -1;
        let limit_fps = targetfps > 0 && targetfps <= 240;

        self.last_target_fps = targetfps;

        if limit_fps && !changed {
            self.next_frame += (1000 * 1_000_000) / targetfps;
        } else {
            self.next_frame = Time::nanos();
        }

        if !self.finished {
            if let Some(loader) = &self.loader {
                loader.draw();
                self.test_hooks.loading();
            }
            if Self::update_assets(1000 / LOADING_FPS) {
                if let Some(loader) = self.loader.take() {
                    loader.dispose();
                }
                crate::audio::sound_priority::SoundPriority::init(&Vars::control().sound.ui_bus);
                for listener in self.core.modules.clone() {
                    listener.borrow_mut().init();
                }
                Vars::mods().each_class(|m| m.init());
                self.finished = true;
                Events::fire(&ClientLoadEvent);
                Log::info("Total time to load: @ms", &[&Time::time_since_millis(self.begin_time)]);
                Vars::set_client_loaded(true);
                let (w, h) = (Core::graphics().get_width(), Core::graphics().get_height());
                for l in self.core.modules.clone() {
                    l.borrow_mut().resize(w, h);
                }
                // `app.post(() -> app.post(() -> app.post(() -> app.post(...))))`
                fn nested(n: i32) {
                    arc_core::rt::main_post::post(move || {
                        if n > 1 {
                            nested(n - 1);
                        } else {
                            let (w, h) = (Core::graphics().get_width(), Core::graphics().get_height());
                            if let Some(l) = CLIENT_MODULES.with(|m| m.borrow().clone()) {
                                for l in l {
                                    l.borrow_mut().resize(w, h);
                                }
                            }
                            // mark initialization as complete
                            Vars::finish_launch();
                        }
                    });
                }
                CLIENT_MODULES.with(|m| *m.borrow_mut() = Some(self.core.modules.clone()));
                nested(4);
            }
        } else {
            Vars::async_core().begin();

            for l in self.core.snapshot() {
                l.borrow_mut().update();
            }

            Vars::async_core().end();

            self.test_hooks.frame();
        }

        if limit_fps {
            let current = Time::nanos();
            if self.next_frame > current {
                let to_sleep = self.next_frame - current;
                arc_core::util::threads::Threads::sleep_nanos(to_sleep / 1_000_000, (to_sleep % 1_000_000) as i32);
            }
        }

        crate::core::perf_counter::PerfCounter::update.end();

        let mut raw_update = crate::core::perf_counter::PerfCounter::update.latest_value_ns();
        for counter in crate::core::perf_counter::PerfCounter::displayedCounters {
            if counter != crate::core::perf_counter::PerfCounter::other {
                raw_update -= counter.latest_value_ns();
            }
        }
        crate::core::perf_counter::PerfCounter::other.add(raw_update);

        for counter in crate::core::perf_counter::PerfCounter::all {
            counter.check_update();
        }
    }

    fn exit(&mut self) {
        // on graceful exit, finish the launch normally.
        Vars::finish_launch();
    }

    fn init(&mut self) {
        self.next_frame = Time::nanos();
        self.setup();
    }

    fn resume(&mut self) {
        if self.finished {
            for l in self.core.modules.clone() {
                l.borrow_mut().resume();
            }
        }
    }

    fn pause(&mut self) {
        // when the user tabs out on mobile, the exit() event doesn't fire reliably - in that case, just assume they're about to kill the app
        // this isn't 100% reliable but it should work for most cases
        if Vars::mobile() {
            Vars::finish_launch();
        }
        if self.finished {
            for l in self.core.modules.clone() {
                l.borrow_mut().pause();
            }
        }
    }

    fn file_dropped(&mut self, file: &Fi) {
        if OS::get().is_ios || OS::get().is_android {
            return;
        }

        if file.ext_equals(Vars::saveExtension) || file.ext_equals(Vars::schematicExtension) {
            Self::handle_file_import(file);
        }
    }
}

thread_local! {
    static CLIENT_MODULES: RefCell<Option<Vec<ListenerRef>>> = const { RefCell::new(None) };
}

impl ClientLauncher {
    /// `AssetManager.update(int millis)`
    fn update_assets(millis: i64) -> bool {
        let end_time = Time::millis() + millis;
        loop {
            let done = Core::assets().update();
            if std::env::var_os("MINDUSTRY_LOAD_TRACE").is_some() {
                thread_local! { static LAST: std::cell::Cell<i64> = const { std::cell::Cell::new(0) }; }
                if Time::millis() - LAST.with(|l| l.get()) > 3000 {
                    LAST.with(|l| l.set(Time::millis()));
                    Log::info("[load] progress=@ queued=@ loaded=@", &[&Core::assets().get_progress(), &Core::assets().get_queued_assets(), &Core::assets().get_loaded_assets()]);
                }
            }
            if done || Time::millis() > end_time {
                return done;
            }
            std::thread::yield_now();
        }
    }

    /// Can be called from any thread. The file must exist and not have any permission nonsense guarding it.
    /// `handleFileImport(Fi file)`
    pub fn handle_file_import(file: &Fi) {
        let file = file.clone();
        Core::app_post(Box::new(move || {
            if let Err(e) = arc_core::rt::throwable::try_catch(|| Self::import_file(&file)).and_then(|r| r) {
                Log::err_with("Failed to import file", &e);
                Vars::ui().show_exception("@save.import.invalid", e);
            }
        }));
    }

    /// The body of the `try` of `handleFileImport`.
    fn import_file(file: &Fi) -> Result<(), arc_core::rt::throwable::Throwable> {
        let ui = Vars::ui();
        if crate::game::schematics::Schematics::is_schematic(file) {
            let schematics = ui.schematics.borrow().clone().expect("ui.schematics");
            schematics.show();
            schematics.import_and_show(file);
            return Ok(());
        }

        let meta = crate::io::save_io::SaveIO::get_meta(file)?;
        let maps = ui.maps.borrow().clone().expect("ui.maps");
        if !meta.is_map() {
            // open save
            if meta.rules.sector.is_none() {
                // not sure if this is a great idea, but leaving the editor open would lead to catastrophic bugs
                let editor = ui.editor.borrow().clone().expect("ui.editor");
                if editor.is_shown() {
                    editor.hide();
                }
                if maps.is_shown() {
                    maps.hide();
                }

                let slot = Vars::control().saves.import_save(file)?;
                crate::ui::dialogs::load_dialog::LoadDialog::run_load_save(&slot);
            } else {
                ui.show_error_message("@save.nocampaign");
            }
        } else {
            // open map
            if !maps.is_shown() {
                maps.show();
            }
            let maps2 = maps.clone();
            maps.try_import_map(file, Some(Rc::new(move |result| maps2.show_map(result))));
        }
        Ok(())
    }
}

/// `tree` as the resolver of an asset loader
fn tree_resolver() -> arc_core::assets::loaders::file_handle_resolver::FileHandleResolver {
    Rc::new(|name: &str| Vars::tree().get(name))
}

/// `new SoundLoader(tree){ … }`: the sounds of the game read their file the first time that they are played.
struct LazySoundLoader {
    resolver: arc_core::assets::loaders::file_handle_resolver::FileHandleResolver,
}

impl AssetLoader for LazySoundLoader {
    fn resolver(&self) -> &arc_core::assets::loaders::file_handle_resolver::FileHandleResolver {
        &self.resolver
    }

    fn get_dependencies(&mut self, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) -> Option<Seq<AssetDescriptorRef>> {
        None
    }

    fn as_async(&mut self) -> Option<&mut dyn AsynchronousAssetLoader> {
        Some(self)
    }
}

impl AsynchronousAssetLoader for LazySoundLoader {
    fn load_async(&mut self, _manager: &mut AssetManager, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) {}

    fn load_sync(&mut self, _manager: &mut AssetManager, _file_name: &str, file: &Fi, parameter: Option<&ParamsRef>) -> AssetRef {
        let sound = parameter.and_then(|p| p.as_any().downcast_ref::<SoundParameter>()).and_then(|p| p.sound.clone()).unwrap_or_default();
        sound.load_lazy(file);
        Rc::new(sound)
    }
}

/// `new MusicLoader(tree){ … }`: the music files are opened on the main executor, the game does not wait for them.
struct BackgroundMusicLoader {
    resolver: arc_core::assets::loaders::file_handle_resolver::FileHandleResolver,
}

impl AssetLoader for BackgroundMusicLoader {
    fn resolver(&self) -> &arc_core::assets::loaders::file_handle_resolver::FileHandleResolver {
        &self.resolver
    }

    fn get_dependencies(&mut self, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) -> Option<Seq<AssetDescriptorRef>> {
        None
    }

    fn as_async(&mut self) -> Option<&mut dyn AsynchronousAssetLoader> {
        Some(self)
    }
}

impl AsynchronousAssetLoader for BackgroundMusicLoader {
    fn load_async(&mut self, _manager: &mut AssetManager, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) {}

    fn load_sync(&mut self, _manager: &mut AssetManager, _file_name: &str, file: &Fi, parameter: Option<&ParamsRef>) -> AssetRef {
        let music = parameter.and_then(|p| p.as_any().downcast_ref::<MusicParameter>()).and_then(|p| p.music.clone()).unwrap_or_default();
        let (music2, file) = (music.clone(), file.clone());
        // (the cache files are named on the main thread, `Core.settings` belongs to it)
        let caches = match arc_core::rt::throwable::try_catch(|| Music::caches_of(&file)).and_then(|r| r) {
            Ok(caches) => caches,
            Err(t) => {
                Log::err_with(&format!("Error loading music: {file}"), &t);
                return Rc::new(music);
            }
        };
        Core::executor().execute(move || {
            if let Err(t) = arc_core::rt::throwable::try_catch(|| music2.load_cached(&file, &caches)).and_then(|r| r) {
                Log::err_with(&format!("Error loading music: {file}"), &t);
            }
        });
        Rc::new(music)
    }
}
