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
    shot_frames: i32,
    game_frame: i32,
    /// `loader`: the loading screen, null once the game has loaded
    loader: Option<crate::graphics::load_renderer::LoadRenderer>,
    /// the platform of this launcher (`platform = this`)
    platform: Rc<dyn Platform>,
}

impl ClientLauncher {
    /// `new ClientLauncher()`
    pub fn new(platform: Rc<dyn Platform>) -> ClientLauncher {
        ClientLauncher { core: ApplicationCore::new(), next_frame: 0, begin_time: 0, last_target_fps: -1, finished: false, shot_frames: 0, game_frame: 0, loader: None, platform }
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
                // test hook (no Java equivalent): `MINDUSTRY_LOAD_SHOT=<png>` writes the loading screen after 6 loading frames and exits
                if let Some(path) = std::env::var_os("MINDUSTRY_LOAD_SHOT") {
                    self.shot_frames += 1;
                    if self.shot_frames == 6 {
                        let (w, h) = (Core::graphics().get_width(), Core::graphics().get_height());
                        let pixels = arc_core::util::screen_utils::ScreenUtils::get_frame_buffer_pixels_area(0, 0, w, h, true);
                        let pm = arc_core::graphics::pixmap::Pixmap::new(w, h);
                        pm.pixels.as_mut_slice().copy_from_slice(&pixels);
                        arc_core::graphics::pixmap_io::PixmapIO::write_png(&Fi::new(&path.to_string_lossy()), &pm);
                        Core::app().exit();
                    }
                }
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

            // test hook (no Java equivalent): `MINDUSTRY_SCREENSHOT=<png>` writes a frame after 300 frames and exits
            if let Some(path) = std::env::var_os("MINDUSTRY_SCREENSHOT") {
                self.shot_frames += 1;
                // `MINDUSTRY_TEST_SHOW=<custom|database|info:<block>|play:<map>>` opens a dialog / starts a map at frame 30 (to look at it in the frame)
                if self.shot_frames == 30 {
                    if let Some(what) = std::env::var_os("MINDUSTRY_TEST_SHOW") {
                        let what = what.to_string_lossy().to_string();
                        match what.as_str() {
                            "settings" => Vars::ui().settings.borrow().as_ref().unwrap().show(),
                            "schematics" => Vars::ui().schematics.borrow().as_ref().unwrap().show(),
                            "loaddialog" => Vars::ui().load.borrow().as_ref().unwrap().show(),
                            "custom" => Vars::ui().custom.borrow().as_ref().unwrap().show(),
                            "planet" => {
                                let p = Vars::ui().planet.borrow().clone().unwrap();
                                p.show();
                            }
                            "groundzero" => {
                                Vars::universe().clear_loadout_info();
                                Vars::control().play_sector_only(crate::content::sector_presets::SectorPresets::ground_zero().sector());
                            }
                            w if w.starts_with("preset:") => {
                                // test hook: play a sector preset by name (e.g. `preset:onset`)
                                let p = Vars::content().get_by_name(crate::ctype::content_type::ContentType::sector, Some(&w[7..])).expect("preset");
                                let p = p.find_class::<crate::type_::sector_preset::SectorPreset>().expect("SectorPreset");
                                Vars::universe().clear_loadout_info();
                                Vars::control().play_sector_only(p.sector());
                            }
                            "mods" => Vars::ui().mods.borrow().as_ref().unwrap().show(),
                            "modbrowser" => Vars::ui().mods.borrow().as_ref().unwrap().browser.borrow().as_ref().unwrap().show(),
                            "editor" => {
                                Vars::ui().editor.borrow().as_ref().unwrap().show();
                                // test hook: pre-select the block drawn by the editor (`MINDUSTRY_TEST_DRAWBLOCK=<name>`)
                                if let Ok(name) = std::env::var("MINDUSTRY_TEST_DRAWBLOCK") {
                                    if let Some(b) = Vars::content().block_by_name(&name) {
                                        Vars::editor().draw_block.set(b);
                                    }
                                }
                            }
                            "editorgen" => {
                                let e = Vars::ui().editor.borrow().clone().unwrap();
                                e.show();
                                let g = e.get_generate_dialog();
                                let g2 = g.clone();
                                g.show(Rc::new(move |f| g2.apply_to_editor(f)));
                            }
                            "editorinfo" => {
                                let e = Vars::ui().editor.borrow().clone().unwrap();
                                e.show();
                                e.get_info_dialog().show();
                            }
                            "objectives" => {
                                // test hook: the objectives dialog with a few sample objectives
                                let d = crate::editor::map_objectives_dialog::MapObjectivesDialog::new();
                                let a = crate::game::map_objectives::ResearchObjective::default().into_obj();
                                let t = crate::game::map_objectives::TimerObjective::default().into_obj();
                                let f = crate::game::map_objectives::FlagObjective::default().into_obj();
                                crate::game::map_objectives::with_objective(&t, |o| o.parents_mut().push(a.clone()));
                                d.show_objectives(vec![a, t, f], std::rc::Rc::new(|_| {}));
                                std::mem::forget(d);
                            }
                            "objedit" => {
                                // test hook: the field editor of an objective (`MINDUSTRY_TEST_OBJ=quad|text|timer`)
                                use crate::game::map_objectives as mo;
                                let which = std::env::var("MINDUSTRY_TEST_OBJ").unwrap_or_default();
                                let obj = match which.as_str() {
                                    "quad" => mo::QuadMarker::default().into_obj(),
                                    "text" => mo::ShapeTextMarker::default().into_obj(),
                                    _ => mo::TimerObjective::default().into_obj(),
                                };
                                let dialog = crate::ui::dialogs::base_dialog::BaseDialog::new("@editor.objectives");
                                let o = obj.clone();
                                dialog.cont.pane_cons(move |t| {
                                    crate::editor::map_objectives_dialog::build_object(t, &crate::editor::map_objectives_dialog::type_name_of(&o), &o);
                                });
                                dialog.add_close_button();
                                dialog.show();
                            }
                            "assets" => {
                                // test hook: the map assets dialog with a sample patch and content (`MINDUSTRY_TEST_ASSETS=content|patch`)
                                use crate::mod_::data::{content_asset::ContentAsset, patch_asset::PatchAsset};
                                use crate::mod_::data_manager::DataManager;
                                let data = &Vars::state().data;
                                data.add_asset(crate::mod_::data::data_asset_type::DataAssetType::patch, DataManager::wrap(PatchAsset::new(r#"{"name":"sample","block":{"copper-wall":{"health":900}}}"#)));
                                data.add_asset(crate::mod_::data::data_asset_type::DataAssetType::content, DataManager::wrap(ContentAsset::new("test-item.json", crate::ctype::content_type::ContentType::item, r#"{"color":"ff0000"}"#)));
                                data.reload_content(false);
                                let d = crate::editor::data::map_assets_dialog::MapAssetsDialog::new();
                                d.show();
                                if std::env::var("MINDUSTRY_TEST_ASSETS").as_deref() == Ok("content") {
                                    crate::editor::data::map_assets_dialog::MapAssetsDialog::change_type(&d, crate::mod_::data::data_asset_type::DataAssetType::content);
                                }
                                std::mem::forget(d);
                            }
                            "editormaps" => Vars::ui().maps.borrow().as_ref().unwrap().show(),
                            "logic" => {
                                let code = "set x 10\nop add x x 1\nprint \"hi\"\ndraw clear 0 0 0\nradar enemy any any distance turret1 1 result\njump 0 notEqual x false\nucontrol move 0 0 0 0 0\nsensor r block1 @copper\nend\n";
                                let l = Vars::ui().logic.borrow().clone().unwrap();
                                l.show(code, Vec::new(), None, false, std::rc::Rc::new(|_| {}));
                            }
                            "menubuilder" => {
                                // test hook: a MenuBuilder dialog parsed from the UI DSL
                                let dsl = "table {\n  background: black6\n  margin: 8\n  label: \"[accent]Menu builder\" { style: outlineLabel growX: true colspan: 2 }\n  row\n  field: \"name\" { id: nm hint: type growX: true }\n  slider { id: sl min: 0 max: 10 step: 1 defaultValue: 4 width: 160 }\n  row\n  check: \"flag\" { id: fl checked: true }\n  image: copper { size: 32 }\n  row\n  button: \"OK\" { clicked: ok growX: true }\n  button: \"Cancel\" { clicked: cancel growX: true }\n}";
                                let b = crate::ui::builder::ui_dsl_parser::UiDslParser::parse(dsl).0;
                                // (Menus.menuBuilder hides its dialog at once without a network connection: build into a plain dialog)
                                let d = crate::ui::dialogs::base_dialog::BaseDialog::new("DSL test");
                                crate::ui::builder::ui_tree_builder::UiTreeBuilder::build_listener(&d.cont, &b, Some(Rc::new(|r| Vars::ui().show_info(&r.to_string()))));
                                d.add_close_button();
                                d.show();
                                std::mem::forget(d);
                            }
                            "research" => Vars::ui().research.borrow().as_ref().unwrap().show(),
                            "database" => Vars::ui().database.borrow().as_ref().unwrap().show(),
                            w if w.starts_with("info:") => {
                                let b = Vars::content().get_by_name(crate::ctype::content_type::ContentType::block, Some(&w[5..])).expect("block");
                                Vars::ui().content.borrow().as_ref().unwrap().show(b.as_unlockable().expect("unlockable"));
                            }
                            w if w.starts_with("join:") => {
                                let (ip, port) = w[5..].split_once(':').map_or((&w[5..], 6567), |(i, p)| (i, p.parse().unwrap_or(6567)));
                                if Vars::player().name().trim().is_empty() {
                                    Vars::player().set_name("rustclient".to_string());
                                }
                                Vars::ui().join.borrow().as_ref().unwrap().connect_to(ip, port);
                            }
                            // `slot:<save name>`: loads a save slot like the load dialog; `sector:<planet>-<id>`: plays a campaign sector
                            w if w.starts_with("slot:") => {
                                let slots = Vars::control().saves.get_save_slots();
                                let Some(slot) = slots.iter().find(|s| s.get_name() == w[5..] || s.file.borrow().name() == w[5..]).cloned() else {
                                    let names: Vec<String> = slots.iter().map(|s| format!("{} ({})", s.get_name(), s.file.borrow().name())).collect();
                                    panic!("no save slot '{}', available: {}", &w[5..], names.join(", "));
                                };
                                Vars::ui().load_and(move || match slot.load() {
                                    Ok(()) => {
                                        Vars::state().rules.editor = false;
                                        Vars::state().rules.sector = None.into();
                                        Vars::state().set(crate::core::game_state::State::playing);
                                    }
                                    Err(e) => Log::err("@", &[&e]),
                                });
                            }
                            w if w.starts_with("sector:") => {
                                let (planet, id) = w[7..].split_once('-').expect("planet-id");
                                let planet = Vars::content().planets().into_iter().find(|p| p.name == planet).expect("planet");
                                let sector = planet.sectors.borrow()[id.parse::<usize>().expect("id")].clone();
                                Vars::control().play_sector_only(sector);
                            }
                            w if w.starts_with("play:") => {
                                let map = Vars::maps().by_name(&w[5..]).expect("map");
                                // (a playtest does not create a save slot: the test runs must not fill the saves directory)
                                Vars::control().play_map_playtest(map.clone(), map.rules(), true);
                            }
                            _ => {}
                        }
                    }
                }
                // `ARC_INPUT_START=<file>`: touched when a game starts, so that the input script frames count from there
                if let Some(f) = std::env::var_os("ARC_INPUT_START") {
                    if Vars::state().is_game() && !std::path::Path::new(&f).exists() {
                        let _ = std::fs::write(&f, "go");
                        self.game_frame = self.shot_frames;
                    }
                }
                // `MINDUSTRY_TEST_SKIPLAND=1`: ends the landing cutscene and respawns the player at frame 70
                if self.game_frame > 0 && self.shot_frames == self.game_frame + 40 && std::env::var_os("MINDUSTRY_TEST_SKIPLAND").is_some() {
                    Vars::renderer().land_time.set(0.0);
                    Vars::player().set_death_timer(crate::entities::comp::player_comp::PlayerComp::deathDelay);
                }
                // `MINDUSTRY_TEST_WAVE=<n>`: runs n waves at game frame 60
                if self.game_frame > 0 && self.shot_frames == self.game_frame + 60 {
                    if let Some(n) = std::env::var("MINDUSTRY_TEST_WAVE").ok().and_then(|f| f.parse::<i32>().ok()) {
                        for _ in 0..n {
                            Vars::logic().run_wave();
                        }
                        Log::info("@", &[&format!("[wave] wave={} enemies={} units={}", Vars::state().wave, Vars::state().enemies, crate::gen_::Groups::unit().size())]);
                    }
                }
                // `MINDUSTRY_TEST_ORE=1`: prints the screen position of the closest copper ore tile of the core at game frame 50
                if self.game_frame > 0 && self.shot_frames == self.game_frame + 120 && std::env::var_os("MINDUSTRY_TEST_ORE").is_some() {
                    if let Some(core) = Vars::player().core() {
                        let mut best: Option<(f32, f32, f32)> = None;
                        let mut best_tile: Option<Rc<crate::world::tile::Tile>> = None;
                        for dx in -30..30 {
                            for dy in -30..30 {
                                if let Some(t) = Vars::world().tile(core.tile_x() + dx, core.tile_y() + dy) {
                                    if crate::world::tile::Tile::drop(&t).is_some_and(|d| d.mappable.name == "copper") && t.block().is_air() {
                                        let d = ((dx * dx + dy * dy) as f32).sqrt();
                                        if best.is_none_or(|b| d < b.0) {
                                            best = Some((d, t.worldx(), t.worldy()));
                                            best_tile = Some(t.clone());
                                        }
                                    }
                                }
                            }
                        }
                        if let (Some(t), Some(u)) = (best_tile.clone(), Vars::player().unit()) {
                                                        Log::info("@", &[&format!("[mine?] valid_mine={} result={:?} accepts={} floor_unmineable={} overlay_unmineable={} can_mine={} unit=({:.0},{:.0}) tile=({:.0},{:.0}) range={}", u.valid_mine(Some(&t)), u.get_mine_result(Some(&t)).map(|i| i.mappable.name.clone()), u.get_mine_result(Some(&t)).is_some_and(|i| u.accepts_item(i)), t.floor().player_unmineable.get(), t.overlay().player_unmineable.get(), Vars::control().input().can_mine(&t), u.x(), u.y(), t.worldx(), t.worldy(), u.type_().mine_range.get())]);
                        }
                        if let Some((d, wx, wy)) = best {
                            let mut v = arc_core::math::geom::vec2::Vec2::new(wx, wy);
                            Core::camera().project(&mut v);
                            Log::info("@", &[&format!("[ore] copper at dist={d:.1} screen=({:.0},{:.0})", v.x, Core::graphics().get_height() as f32 - v.y)]);
                        }
                    }
                }
                // `MINDUSTRY_TEST_DEMO=1`: places a few blocks around the core and spawns enemy units at game frame 40
                if self.game_frame > 0 && self.shot_frames == self.game_frame + 40 && std::env::var_os("MINDUSTRY_TEST_DEMO").is_some() {
                    if let Some(core) = Vars::player().core() {
                        let team = Vars::player().team();
                        let (cx, cy) = (core.tile_x(), core.tile_y());
                        let place = |dx: i32, dy: i32, name: &str, rot: i32| {
                            if let (Some(t), Some(b)) = (Vars::world().tile(cx + dx, cy + dy), Vars::content().block_by_name(name)) {
                                t.set_block_rot(b, team, rot);
                            }
                        };
                        for i in 0..5 {
                            place(4 + i, 4, "conveyor", 0);
                        }
                        place(-5, 5, "duo", 0);
                        place(-5, -5, "duo", 0);
                        place(6, -4, "mechanical-drill", 0);
                        place(0, 7, "copper-wall", 0);
                        place(1, 7, "copper-wall", 0);
                        place(-8, 0, "combustion-generator", 0);
                        place(-8, 3, "power-node", 0);
                        place(8, 0, "scatter", 0);
                        place(-2, -9, "ground-factory", 0);
                        if let Some(b) = Vars::world().tile(cx - 2, cy - 9).and_then(|t| t.build()) {
                            if let Some(d) = Vars::content().get_by_name(crate::ctype::content_type::ContentType::unit, Some("dagger")) {
                                b.configure_any(Some(crate::io::type_io::JObj::Content(d)));
                            }
                        }
                        for (i, name) in ["flare", "dagger", "flare", "dagger"].iter().enumerate() {
                            if let Some(u) = Vars::content().get_by_name(crate::ctype::content_type::ContentType::unit, Some(name)).and_then(|u| u.find_class::<crate::type_::unit_type::UnitType>()) {
                                u.spawn(crate::game::team::Team::crux(), core.x() + 100.0 + 20.0 * i as f32, core.y() + 60.0);
                            }
                        }
                    }
                }
                // `MINDUSTRY_TEST_LAUNCH=1`: starts the core launch (take-off) animation at game frame 60
                if self.game_frame > 0 && self.shot_frames == self.game_frame + 60 && std::env::var_os("MINDUSTRY_TEST_LAUNCH").is_some() {
                    if let Some(core) = Vars::player().core() {
                        Vars::renderer().show_launch(crate::world::blocks::storage::core_block::CoreLaunch::new(core.clone()));
                    }
                }
                // `MINDUSTRY_TEST_MARKERS=1`: adds objective markers around the core at game frame 40
                if self.game_frame > 0 && self.shot_frames == self.game_frame + 40 && std::env::var_os("MINDUSTRY_TEST_MARKERS").is_some() {
                    use crate::game::map_objectives::*;
                    if let Some(core) = Vars::player().core() {
                        let (cx, cy) = (core.x(), core.y());
                        let mut st = ShapeTextMarker { text: Some("Hello marker".to_string()), ..Default::default() };
                        st.pos.set_xy(cx - 60.0, cy + 40.0);
                        let mut pt = PointMarker::default();
                        pt.pos.set_xy(cx + 60.0, cy + 40.0);
                        let mut ln = LineMarker::default();
                        ln.pos.set_xy(cx - 40.0, cy - 40.0);
                        ln.end_pos.set_xy(cx + 40.0, cy - 60.0);
                        ln.stroke = 3.0;
                        let mut tx = TextureMarker::default();
                        tx.pos.set_xy(cx, cy + 70.0);
                        let mut v = tx.texture.clone();
                        v.value = TextureValueBox(TextureValue::Str("alpha".to_string()));
                        tx.texture = v;
                        let mut sh = ShapeMarker::default();
                        sh.pos.set_xy(cx + 60.0, cy - 40.0);
                        sh.sides = 6;
                        let only = std::env::var("MINDUSTRY_TEST_MARKERS").unwrap_or_default();
                        for (k, m) in [('s', st.into_obj()), ('p', pt.into_obj()), ('l', ln.into_obj()), ('t', tx.into_obj()), ('h', sh.into_obj())] {
                            if only != "1" && !only.contains(k) {
                                continue;
                            }
                            with_marker(&m, |mk| mk.set_world(-1));
                            Vars::state().markers.update_marker(MarkerList::World, &m, true);
                        }
                    }
                }
                // `MINDUSTRY_TEST_KILLCORE=1`: kills the player's core at game frame 60
                if self.game_frame > 0 && self.shot_frames == self.game_frame + 60 && std::env::var_os("MINDUSTRY_TEST_KILLCORE").is_some() {
                    if let Some(core) = Vars::player().core() {
                        core.kill();
                    }
                }
                // `MINDUSTRY_TEST_KILL=1`: kills the player's unit at game frame 60
                if self.game_frame > 0 && self.shot_frames == self.game_frame + 60 && std::env::var_os("MINDUSTRY_TEST_KILL").is_some() {
                    if let Some(u) = Vars::player().unit() {
                        u.kill();
                    }
                }
                // `MINDUSTRY_TEST_GIVE=<n>`: adds n of every item to the core at game frame 30
                if self.game_frame > 0 && self.shot_frames == self.game_frame + 30 {
                    if let Some(n) = std::env::var("MINDUSTRY_TEST_GIVE").ok().and_then(|f| f.parse::<i32>().ok()) {
                        if let Some(core) = Vars::player().core() {
                            for item in Vars::content().items().iter() {
                                if let Some(m) = core.items().as_ref() { m.add(item, n); }
                            }
                        }
                    }
                }
                // `MINDUSTRY_TEST_UNITS=<name,name,...>`: spawns player-team units in a row below the core at game frame 40
                if self.game_frame > 0 && self.shot_frames == self.game_frame + 40 {
                    if let Ok(names) = std::env::var("MINDUSTRY_TEST_UNITS") {
                        if let Some(core) = Vars::player().core() {
                            for (i, name) in names.split(',').enumerate() {
                                if let Some(u) = Vars::content().get_by_name(crate::ctype::content_type::ContentType::unit, Some(name)).and_then(|u| u.find_class::<crate::type_::unit_type::UnitType>()) {
                                    u.spawn(Vars::player().team(), core.x() - 150.0 + 40.0 * (i % 8) as f32, core.y() - 80.0 - 40.0 * (i / 8) as f32);
                                }
                            }
                        }
                    }
                }
                // `MINDUSTRY_TEST_MINING=1`: a drill on the nearest copper ore with a conveyor line to the core, at game frame 40
                if self.game_frame > 0 && self.shot_frames == self.game_frame + 40 && std::env::var_os("MINDUSTRY_TEST_MINING").is_some() {
                    if let Some(core) = Vars::player().core() {
                        let team = Vars::player().team();
                        let (cx, cy) = (core.tile_x(), core.tile_y());
                        let mut best: Option<(i32, i32, i32)> = None;
                        for dx in -25..25i32 {
                            for dy in -25..25i32 {
                                let ok = (0..2).all(|i| (0..2).all(|j| Vars::world().tile(cx + dx + i, cy + dy + j).is_some_and(|t| crate::world::tile::Tile::drop(&t).is_some_and(|d| d.mappable.name == "copper") && t.block().is_air())));
                                let d = dx * dx + dy * dy;
                                if ok && dx.abs() > 3 && best.is_none_or(|b| d < b.0) {
                                    best = Some((d, dx, dy));
                                }
                            }
                        }
                        if let (Some((_, dx, dy)), Some(drill), Some(conv)) = (best, Vars::content().block_by_name("mechanical-drill"), Vars::content().block_by_name("conveyor")) {
                            if let Some(t) = Vars::world().tile(cx + dx, cy + dy) {
                                t.set_block_rot(drill, team, 0);
                            }
                            // conveyor along x from the drill to the core column, then along y
                            let (mut x, y) = (cx + dx, cy + dy);
                            let step_x = if dx > 0 { -1 } else { 1 };
                            x += if dx > 0 { -1 } else { 2 };
                            while (x - cx).abs() > 2 {
                                if let Some(t) = Vars::world().tile(x, y) { t.set_block_rot(conv, team, if step_x < 0 { 2 } else { 0 }); }
                                x += step_x;
                            }
                        }
                    }
                }
                // `MINDUSTRY_TEST_PROBE=<block name or ->`: selects that block at frame 80 and prints the player's state every 40 frames from frame 100
                if let Some(probe) = std::env::var_os("MINDUSTRY_TEST_PROBE") {
                    let probe = probe.to_string_lossy().to_string();
                    if self.shot_frames == std::env::var("MINDUSTRY_PROBE_FRAME").ok().and_then(|f| f.parse::<i32>().ok()).unwrap_or(80).saturating_add(self.frame_origin()) && probe != "-" {
                        crate::input::input_handler::InputHandler::set_block(Vars::content().block_by_name(&probe));
                    }
                    if self.shot_frames == 60 + self.frame_origin().min(1000000) && std::env::var_os("MINDUSTRY_TEST_UNLOCKED").is_some() {
                        let names: Vec<String> = Vars::content().blocks().into_iter().filter(|b| crate::ctype::unlockable_content::UnlockableExt::unlocked(*b)).map(|b| b.mappable.name.clone()).collect();
                        if let Some(root) = crate::content::planets::Planets::serpulo().tech_tree.get() {
                            let kids: Vec<String> = root.children.borrow().iter().map(|c| format!("{}(req={:?})", c.content.mappable.name, c.requirements.borrow().len())).collect();
                            Log::info("[tree] root=@ children=@", &[&root.content.mappable.name, &kids.join(",")]);
                        }
                        Log::info("[unlocked] @ campaign=@: @", &[&names.len(), &Vars::state().is_campaign(), &names.join(",")]);
                    }
                    if self.shot_frames % 20 == 0 && crate::gen_::Groups::bullet().size() > 0 {
                        for b in crate::gen_::Groups::bullet().iter().take(2) {
                            let ty = b.type_();
                            let basic = (ty as &dyn crate::ctype::content::ContentT).find_class::<crate::entities::bullet::basic_bullet_type::BasicBulletType>();
                            Log::info("@", &[&format!("[bullet] pos=({:.0},{:.0}) rot={:.0} layer={} w={:?} h={:?} front_found={:?} fin={:.2} time={:.1} lifetime={}", b.x(), b.y(), b.rotation(), ty.layer.get(), basic.map(|x| x.width.get()), basic.map(|x| x.height.get()), basic.map(|x| x.front_region.borrow().found()), b.fin(), b.time(), ty.lifetime.get())]);
                        }
                    }
                    if self.shot_frames >= 32 && (self.shot_frames - self.frame_origin().min(self.shot_frames)) % std::env::var("MINDUSTRY_PROBE_EVERY").ok().and_then(|v| v.parse::<i32>().ok()).unwrap_or(20) == 0 {
                        use crate::gen_::Groups;
                        let mounts: Vec<String> = Vars::player().unit().map(|u| u.mounts().iter().map(|m| { let m = m.borrow(); format!("[reload={:.1} shoot={} aim=({:.0},{:.0}) rot={:.0}]", m.reload, m.shoot, m.aim_x, m.aim_y, m.rotation) }).collect()).unwrap_or_default();
                        match Vars::player().unit() {
                            Some(u) => {
                                arc_core::util::log::Log::info("@", &[&format!(
                                    "[probe {}] unit={} pos=({:.0},{:.0}) shooting={} plans={} bullets={} mine={} stack={} block={:?} input={} axis=({},{}) d={} vel=({:.2},{:.2}) mounts={}",
                                    self.shot_frames,
                                    u.type_().mappable.name.clone(),
                                    u.x(),
                                    u.y(),
                                    u.is_shooting(),
                                    u.plans().len(),
                                    Groups::bullet().size(),
                                    u.mine_tile().is_some(),
                                    { let st = u.stack(); format!("{}x{}", st.item.mappable.name, st.amount) },
                                    crate::input::input_handler::InputHandler::block().map(|b| b.mappable.name.clone()),
                                    Vars::control().input_opt().is_some(),
                                    Core::input().axis_bind(&crate::input::binding::Binding::move_x()),
                                    Core::input().axis_bind(&crate::input::binding::Binding::move_y()),
                                    Core::input().key_down(arc_core::input::key_code::KeyCode::d),
                                    { let v = *u.vel(); v.x },
                                    { let v = *u.vel(); v.y },
                                    mounts.join("")
                                )]);
                            }
                            None => arc_core::util::log::Log::info("@", &[&format!("[probe {}] no unit, land={} camscale={}", self.shot_frames, Vars::renderer().land_time.get(), Vars::renderer().camerascale.get())]),
                        }
                    }
                }
                // `MINDUSTRY_TEST_DUMPUI=<x>,<y>` (window coordinates from the top): prints the chain of elements under that point at the screenshot frame
                if let Some(pt) = std::env::var_os("MINDUSTRY_TEST_DUMPUI") {
                    if self.shot_frames == std::env::var("MINDUSTRY_SHOT_FRAME").ok().and_then(|f| f.parse::<i32>().ok()).unwrap_or(300).saturating_add(self.frame_origin()) - 1 {
                        let pt = pt.to_string_lossy().to_string();
                        let (x, y) = pt.split_once(',').map(|(a, b)| (a.parse::<f32>().unwrap_or(0.0), b.parse::<f32>().unwrap_or(0.0))).unwrap_or((0.0, 0.0));
                        let mut v = arc_core::math::geom::vec2::Vec2::new(x, y);
                        Core::scene().screen_to_stage_coordinates(&mut v);
                        fn dump(e: &arc_core::scene::element::ElementRef, x: f32, y: f32, depth: usize) {
                            use arc_core::scene::element::ElementExt;
                            for c in e.get_children() {
                                let (cx, cy, w, h) = (c.base().x.get(), c.base().y.get(), c.get_width(), c.get_height());
                                if c.visible() && x >= cx && x <= cx + w && y >= cy && y <= cy + h {
                                    eprintln!("[ui] {}{} name={} pos=({:.0},{:.0}) size=({:.0},{:.0})", " ".repeat(depth), c.vt().class_name, c.name().unwrap_or_default(), cx, cy, w, h);
                                    dump(&c, x - cx, y - cy, depth + 1);
                                }
                            }
                        }
                        let root: arc_core::scene::element::ElementRef = Core::scene().root();
                        dump(&root, v.x, v.y, 0);
                    }
                }
                // `MINDUSTRY_TEST_CANVAS=1` (after `play:`): places a canvas next to the core, draws on it and opens its edit dialog at frame 150
                if self.shot_frames == 150 && std::env::var_os("MINDUSTRY_TEST_CANVAS").is_some() {
                    if let Some(core) = Vars::player().core() {
                        let (tx, ty) = (core.tile_x() + 6, core.tile_y());
                        if let Some(t) = Vars::world().tile(tx, ty) {
                            t.set_block_rot(crate::content::blocks::Blocks::canvas(), Vars::player().team(), 0);
                            if let Some(b) = t.build() {
                                let c = crate::world::blocks::logic::canvas_block::CanvasBuild::of(&*b);
                                for i in 0..40 {
                                    c.set_pixel(i * 3 % 144, i % 8);
                                }
                                crate::ui::dialogs::canvas_edit_dialog::CanvasEditDialog::new(&b).show();
                            }
                        }
                    }
                }
                // `MINDUSTRY_TEST_TILEDISPLAY=1` (after `play:`): places a 3x2 block of tileable logic displays next to the core
                if self.shot_frames == 100 && std::env::var_os("MINDUSTRY_TEST_TILEDISPLAY").is_some() {
                    if let Some(core) = Vars::player().core() {
                        let (bx, by) = (core.tile_x() + 6, core.tile_y() + 6);
                        for dx in 0..3 {
                            for dy in 0..2 {
                                if let Some(t) = Vars::world().tile(bx + dx, by + dy) {
                                    t.set_block_rot(crate::content::blocks::Blocks::tile_logic_display(), Vars::player().team(), 0);
                                }
                            }
                        }
                    }
                }
                // `MINDUSTRY_TEST_HOVER=1` (after `play:`): shows the info panels of the core and of the player's unit at frame 200
                if self.shot_frames == 200 && std::env::var_os("MINDUSTRY_TEST_HOVER").is_some() {
                    use arc_core::scene::element::ElementExt;
                    let table = arc_core::scene::ui::layout::table::Table::create();
                    table.set_background(Some(crate::gen_::Tex::buttonTrans()));
                    table.margin(8.0);
                    if let Some(core) = Vars::player().core() {
                        core.display(&table);
                    }
                    table.row();
                    if let Some(unit) = Vars::player().unit_ref() {
                        unit.type_().display(&unit, &table);
                    }
                    table.row();
                    if let Some(t) = Vars::world().tile(10, 10) {
                        t.display(&table);
                    }
                    table.pack();
                    table.set_position(300.0, 300.0);
                    Core::scene().add(table);
                }
                // `MINDUSTRY_TEST_SCHEM=1` (after `play:`): saves the area around the core as a schematic, shows the dialog, removes it at the end
                if self.shot_frames == 150 && std::env::var_os("MINDUSTRY_TEST_SCHEM").is_some() {
                    if let Some(core) = Vars::player().core() {
                        let (cx, cy) = (core.tile().x.get() as i32, core.tile().y.get() as i32);
                        let mut sch = Vars::schematics().create(cx - 3, cy - 3, cx + 3, cy + 3);
                        sch.tags.put("name".to_string(), "rust test".to_string());
                        sch.tags.put("description".to_string(), "made by the test hook".to_string());
                        let added = Vars::schematics().add(sch);
                        Vars::ui().schematics.borrow().as_ref().unwrap().show_info(&added);
                    }
                }
                if self.shot_frames == std::env::var("MINDUSTRY_SHOT_FRAME").ok().and_then(|f| f.parse::<i32>().ok()).unwrap_or(300).saturating_add(self.frame_origin()) {
                    // `MINDUSTRY_TEST_PLANET=<name>`: draws that planet over the frame (3D scene check)
                    if let Some(name) = std::env::var_os("MINDUSTRY_TEST_PLANET") {
                        let mut params = crate::graphics::g3d::planet_params::PlanetParams::new();
                        params.planet = Vars::content().planets().into_iter().find(|p| p.name == name.to_string_lossy()).expect("planet");
                        params.draw_ui = true;
                        arc_core::graphics::g2d::draw::Draw::flush();
                        Vars::renderer().planets().render(&mut params);
                    }
                    let (w, h) = (Core::graphics().get_width(), Core::graphics().get_height());
                    let pixels = arc_core::util::screen_utils::ScreenUtils::get_frame_buffer_pixels_area(0, 0, w, h, true);
                    let pm = arc_core::graphics::pixmap::Pixmap::new(w, h);
                    pm.pixels.as_mut_slice().copy_from_slice(&pixels);
                    arc_core::graphics::pixmap_io::PixmapIO::write_png(&Fi::new(&path.to_string_lossy()), &pm);
                    Log::info("Frame written: @ (@x@, backbuffer @x@)", &[&path.to_string_lossy(), &w, &h, &Core::graphics().get_back_buffer_width(), &Core::graphics().get_back_buffer_height()]);
                    if std::env::var_os("MINDUSTRY_TEST_SCHEM").is_some() {
                        for s in Vars::schematics().all() {
                            if s.name() == "rust test" {
                                Vars::schematics().remove(&s);
                            }
                        }
                    }
                    Core::app().exit();
                }
            }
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

    /// the first frame of the game when the test scripts are relative to it (`ARC_INPUT_START`), 0 otherwise (`i32::MAX` before the game starts)
    fn frame_origin(&self) -> i32 {
        if std::env::var_os("ARC_INPUT_START").is_none() {
            0
        } else if self.game_frame > 0 {
            self.game_frame
        } else {
            i32::MAX / 2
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
