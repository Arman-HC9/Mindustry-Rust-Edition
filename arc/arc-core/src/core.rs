// port of: Arc-160.8/arc-core/src/arc/Core.java

//! Environment class holding references to the Application, Graphics, Audio, Files and Input instances.
//!
//! Port notes: Java static fields become `Global` slots with accessor functions (`Core::graphics()`).
//! `gl`, `gl20` and `gl30` are one slot: `Core::gl()` / `Core::gl20()` return the `GL20`, and
//! `Core::gl30()` returns it as `GL30` when the backend supports GL 3 (`GL20::as_gl30`).
//! `Core.files` is read from worker threads too (`Fi.file()` for external files), so it lives in a
//! thread-safe slot holding an `Arc`.
//! `Core.batch` is shared (`Rc<dyn Batch>`: Java code swaps it and keeps references to batches).
//! `Core.audio` is read from worker threads (lazy sound loading): `RwLock<Option<Arc<Audio>>>`. `Core.executor` is created on
//! first use (Java: a static initializer).
//! `Core.bundle` starts as `I18NBundle.createEmptyBundle()` (created on first use).
//! `Core.scene` is an `Rc<Scene>` (the scene is used through `&self`).

use std::sync::{Arc, RwLock};

use crate::application::{AppPoster, Application, ApplicationType, Runnable};
use crate::files_class::Files;
use crate::graphics::camera::Camera;
use crate::graphics::g2d::batch::Batch;
use crate::graphics::g2d::texture_atlas::TextureAtlas;
use crate::graphics::gl20::GL20;
use crate::graphics::gl30::GL30;
use crate::graphics_class::Graphics;
use crate::rt::global::Global;
use crate::settings::Settings;

pub struct Core;

pub static APP: Global<Box<dyn Application>> = Global::new();
pub static GRAPHICS: Global<Box<dyn Graphics>> = Global::new();
pub static GL: Global<Box<dyn GL20>> = Global::new();
/// The thread-safe part of `Core.app` (its `post` and type), readable from any thread.
pub static APP_POSTER: RwLock<Option<(AppPoster, ApplicationType)>> = RwLock::new(None);
pub static FILES: RwLock<Option<Arc<dyn Files>>> = RwLock::new(None);
pub static SETTINGS: Global<Settings> = Global::new();
pub static BATCH: Global<std::rc::Rc<dyn Batch>> = Global::new();
pub static ATLAS: Global<std::rc::Rc<TextureAtlas>> = Global::new();
pub static CAMERA: Global<Camera> = Global::new();
pub static INPUT: Global<Box<dyn crate::input_class::Input>> = Global::new();
pub static SCENE: Global<std::rc::Rc<crate::scene::scene::Scene>> = Global::new();
pub static ASSETS: Global<crate::assets::asset_manager::AssetManager> = Global::new();
thread_local! {
    static BUNDLE: std::cell::RefCell<Option<crate::util::i18_n_bundle::I18NBundle>> = const { std::cell::RefCell::new(None) };
}
static AUDIO: RwLock<Option<Arc<crate::audio::audio::Audio>>> = RwLock::new(None);
static EXECUTOR: std::sync::LazyLock<crate::rt::concurrent::ExecutorService> =
    std::sync::LazyLock::new(|| crate::util::threads::Threads::executor_named(Some("Main Executor"), crate::util::os::OS::get().cores));

impl Core {
    /// `Core.app`
    pub fn app() -> &'static mut dyn Application {
        APP.get().as_mut()
    }

    /// `Core.app = value`
    pub fn set_app(app: Box<dyn Application>) {
        Self::set_app_poster(Some((app.poster(), app.get_type())));
        APP.set(app);
    }

    /// Sets (or clears) the thread-safe side of `Core.app` alone (tests, or a backend that installs its queue first).
    pub fn set_app_poster(poster: Option<(AppPoster, ApplicationType)>) {
        *APP_POSTER.write().unwrap() = poster;
    }

    /// `Core.app.post(runnable)` from any thread; `false` when there is no application.
    pub fn app_post(runnable: Runnable) -> bool {
        let poster = APP_POSTER.read().unwrap().as_ref().map(|(p, _)| p.clone());
        match poster {
            Some(p) => {
                p(runnable);
                true
            }
            None => false,
        }
    }

    /// `Core.app.getType()` from any thread (`None` when there is no application).
    pub fn app_type() -> Option<ApplicationType> {
        APP_POSTER.read().unwrap().as_ref().map(|(_, t)| *t)
    }

    /// `Core.files` identity, for code that must notice a new application (`Arc` pointer, `None` when unset).
    pub fn files_id() -> Option<usize> {
        FILES.read().unwrap().as_ref().map(|f| Arc::as_ptr(f) as *const () as usize)
    }

    /// `Core.app != null`
    pub fn has_app() -> bool {
        APP.is_set()
    }

    /// `Core.graphics`
    pub fn graphics() -> &'static mut dyn Graphics {
        GRAPHICS.get().as_mut()
    }

    /// `Core.graphics = value`
    pub fn set_graphics(graphics: Box<dyn Graphics>) {
        GRAPHICS.set(graphics);
    }

    /// `Core.graphics != null`
    pub fn has_graphics() -> bool {
        GRAPHICS.is_set()
    }

    // --- GL (graphics-agent) ---

    /// `Core.gl`
    pub fn gl() -> &'static mut dyn GL20 {
        GL.get().as_mut()
    }

    /// `Core.gl20`
    pub fn gl20() -> &'static mut dyn GL20 {
        Self::gl()
    }

    /// `Core.gl30` (`null` → `None`)
    pub fn gl30() -> Option<&'static mut dyn GL30> {
        if !GL.is_set() {
            return None;
        }
        GL.get().as_mut().as_gl30()
    }

    /// `Core.gl = Core.gl20 = value` (and `Core.gl30` when `value.as_gl30()` is some)
    pub fn set_gl(gl: Box<dyn GL20>) {
        GL.set(gl);
    }

    /// `Core.gl != null`
    pub fn has_gl() -> bool {
        GL.is_set()
    }

    /// `Core.files`; panics like a `NullPointerException` when unset.
    pub fn files() -> Arc<dyn Files> {
        FILES.read().unwrap().clone().expect("NullPointerException: Core.files is null")
    }

    /// `Core.files = value`
    pub fn set_files(files: Arc<dyn Files>) {
        *FILES.write().unwrap() = Some(files);
    }

    /// `Core.files != null`
    pub fn has_files() -> bool {
        FILES.read().unwrap().is_some()
    }

    /// `Core.settings`
    pub fn settings() -> &'static mut Settings {
        SETTINGS.get()
    }

    /// `Core.settings = value`
    pub fn set_settings(settings: Settings) {
        SETTINGS.set(settings);
    }

    /// `Core.settings != null`
    pub fn has_settings() -> bool {
        SETTINGS.is_set()
    }
}

/// `Core.batch`, `Core.atlas`, `Core.camera`
impl Core {
    /// `Core.batch` (a shared reference).
    pub fn batch() -> std::rc::Rc<dyn Batch> {
        BATCH.get().clone()
    }

    /// `Core.batch = value`
    pub fn set_batch(batch: std::rc::Rc<dyn Batch>) {
        BATCH.set(batch);
    }

    /// `Core.batch != null`
    pub fn has_batch() -> bool {
        BATCH.is_set()
    }

    /// `Core.atlas` (a shared reference: the atlas is also an asset of `Core.assets`).
    pub fn atlas() -> std::rc::Rc<TextureAtlas> {
        ATLAS.get().clone()
    }

    /// `Core.atlas = value`
    pub fn set_atlas(atlas: std::rc::Rc<TextureAtlas>) {
        ATLAS.set(atlas);
    }

    /// `Core.atlas != null`
    pub fn has_atlas() -> bool {
        ATLAS.is_set()
    }

    /// `Core.camera`
    pub fn camera() -> &'static mut Camera {
        CAMERA.get()
    }

    /// `Core.camera = value`
    pub fn set_camera(camera: Camera) {
        CAMERA.set(camera);
    }

    /// `Core.camera != null`
    pub fn has_camera() -> bool {
        CAMERA.is_set()
    }

    /// `Core.input`
    pub fn input() -> &'static dyn crate::input_class::Input {
        &**INPUT.get()
    }

    /// `Core.input = value`
    pub fn set_input(input: Box<dyn crate::input_class::Input>) {
        INPUT.set(input);
    }

    /// `Core.input != null`
    pub fn has_input() -> bool {
        INPUT.is_set()
    }

    /// `Core.audio`
    pub fn audio() -> Arc<crate::audio::audio::Audio> {
        AUDIO.read().unwrap().clone().unwrap_or_else(|| panic!("NullPointerException: Core.audio is null"))
    }

    /// `Core.audio = value`
    pub fn set_audio(audio: Arc<crate::audio::audio::Audio>) {
        *AUDIO.write().unwrap() = Some(audio);
    }

    /// `Core.audio != null`
    pub fn has_audio() -> bool {
        AUDIO.read().unwrap().is_some()
    }

    /// `Core.executor`
    pub fn executor() -> &'static crate::rt::concurrent::ExecutorService {
        &EXECUTOR
    }

    /// `Core.bundle` (a shared handle)
    pub fn bundle() -> crate::util::i18_n_bundle::I18NBundle {
        BUNDLE.with(|b| b.borrow_mut().get_or_insert_with(crate::util::i18_n_bundle::I18NBundle::create_empty_bundle).clone())
    }

    /// `Core.bundle = value`
    pub fn set_bundle(bundle: crate::util::i18_n_bundle::I18NBundle) {
        BUNDLE.with(|b| *b.borrow_mut() = Some(bundle));
    }

    /// `Core.assets`
    pub fn assets() -> &'static mut crate::assets::asset_manager::AssetManager {
        ASSETS.get()
    }

    /// `Core.assets = value`
    pub fn set_assets(assets: crate::assets::asset_manager::AssetManager) {
        ASSETS.set(assets);
    }

    /// `Core.assets != null`
    pub fn has_assets() -> bool {
        ASSETS.is_set()
    }

    /// `Core.scene`
    pub fn scene() -> std::rc::Rc<crate::scene::scene::Scene> {
        SCENE.get().clone()
    }

    /// `Core.scene = value`
    pub fn set_scene(scene: std::rc::Rc<crate::scene::scene::Scene>) {
        SCENE.set(scene);
    }

    /// `Core.scene != null`
    pub fn has_scene() -> bool {
        SCENE.is_set()
    }
}
