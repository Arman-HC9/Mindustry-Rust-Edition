// port of: Arc-160.8/arc-core/src/arc/assets/AssetManager.java

//! Loads and stores assets like textures, bitmapfonts, tile maps, sounds, music and so on.
//!
//! Port notes:
//! - `Class` keys are [`AssetType`]s, assets are `Rc<dyn Any>` ([`AssetRef`]); `get_typed`/`get_all_typed` downcast.
//! - The `Assets` executor runs submitted work in place (see `asset_loading_task.rs`); `synchronized` is not needed
//!   since the manager is a main-thread object.
//! - `containsAsset`/`getAssetFileName` compare assets by identity (`Rc::ptr_eq`); Java also tries `equals`.
//! - The overridable `taskFailed` is the `task_failed` hook (default: rethrow).
//! - `Disposable` assets are disposed through [`AssetType::dispose`].
//!
//!
//! @author mzechner

use std::any::Any;
use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::rc::Rc;

use super::asset_descriptor::{Asset, AssetDescriptor, AssetDescriptorRef, AssetRef, AssetType};
use super::asset_error_listener::AssetErrorListener;
use super::asset_loader_parameters::ParamsRef;
use super::asset_loading_task::{AssetLoadingTask, TaskRef};
use super::loadable::Loadable;
use super::loaders::asset_loader::{AssetLoader, LoaderRef};
use super::loaders::asynchronous_asset_loader::AsynchronousAssetLoader;
use super::loaders::custom_loader::CustomLoader;
use super::loaders::file_handle_resolver::{FileHandleResolver, internal_resolver};
use crate::files::fi::Fi;
use crate::rt::throwable::Throwable;
use crate::struct_::object_int_map::ObjectIntMap;
use crate::struct_::object_map::ObjectMap;
use crate::struct_::object_set::ObjectSet;
use crate::struct_::seq::Seq;
use crate::util::time::Time;

/// `taskFailed(AssetDescriptor, RuntimeException)` override.
pub type TaskFailedHook = Rc<dyn Fn(&AssetDescriptorRef, &Throwable)>;

pub struct RefCountedContainer {
    pub object: AssetRef,
    pub count: i32,
}

impl RefCountedContainer {
    pub fn new(object: AssetRef) -> Self {
        RefCountedContainer { object, count: 1 }
    }
}

pub struct AssetManager {
    pub assets: ObjectMap<AssetType, ObjectMap<String, RefCountedContainer>>,
    pub asset_types: ObjectMap<String, AssetType>,
    pub asset_dependencies: ObjectMap<String, Seq<String>>,
    injected: ObjectSet<String>,

    pub loaders: ObjectMap<AssetType, ObjectMap<String, LoaderRef>>,
    pub load_queue: Seq<AssetDescriptorRef>,

    pub tasks: Seq<TaskRef>,
    resolver: FileHandleResolver,
    listener: Option<Rc<dyn AssetErrorListener>>,
    pub loaded: i32,
    pub to_load: i32,
    pub peak_tasks: i32,
    pub task_failed: Option<TaskFailedHook>,
}

impl Default for AssetManager {
    fn default() -> Self {
        Self::new()
    }
}

/// A panic payload kept to be rethrown as is.
type Payload = Box<dyn Any + Send>;

impl AssetManager {
    /// Creates a new AssetManager with all default loaders (resolving with `Core.files::internal`).
    pub fn new() -> Self {
        Self::with_resolver(internal_resolver())
    }

    /// `AssetManager(FileHandleResolver resolver)`: creates a new AssetManager with all default loaders.
    pub fn with_resolver(resolver: FileHandleResolver) -> Self {
        Self::with_resolver_loaders(resolver, true)
    }

    /// Creates a new AssetManager with optionally all default loaders. If you don't add the default loaders then you do have to
    /// manually add the loaders you need, including any loaders they might depend on.
    pub fn with_resolver_loaders(resolver: FileHandleResolver, default_loaders: bool) -> Self {
        let mut m = AssetManager {
            assets: ObjectMap::new(),
            asset_types: ObjectMap::new(),
            asset_dependencies: ObjectMap::new(),
            injected: ObjectSet::new(),
            loaders: ObjectMap::new(),
            load_queue: Seq::new(),
            tasks: Seq::new(),
            resolver,
            listener: None,
            loaded: 0,
            to_load: 0,
            peak_tasks: 0,
            task_failed: None,
        };
        if default_loaders {
            use super::loaders::*;
            use std::cell::RefCell;
            let r = || m.resolver.clone();
            let loaders: Vec<(AssetType, LoaderRef)> = vec![
                (AssetType::of::<crate::graphics::g2d::font::Font>(), Rc::new(RefCell::new(font_loader::FontLoader::new(r())))),
                (AssetType::of::<std::sync::Arc<crate::audio::music::Music>>(), Rc::new(RefCell::new(music_loader::MusicLoader::new(r())))),
                (AssetType::of::<crate::graphics::pixmap::Pixmap>(), Rc::new(RefCell::new(pixmap_loader::PixmapLoader::new(r())))),
                (AssetType::of::<std::sync::Arc<crate::audio::sound::Sound>>(), Rc::new(RefCell::new(sound_loader::SoundLoader::new(r())))),
                (
                    AssetType::of::<crate::graphics::g2d::texture_atlas::TextureAtlas>(),
                    Rc::new(RefCell::new(texture_atlas_loader::TextureAtlasLoader::new(r()))),
                ),
                (AssetType::of::<crate::graphics::texture::Texture>(), Rc::new(RefCell::new(texture_loader::TextureLoader::new(r())))),
                (AssetType::of::<crate::util::i18_n_bundle::I18NBundle>(), Rc::new(RefCell::new(i18_n_bundle_loader::I18NBundleLoader::new(r())))),
                (
                    AssetType::of::<crate::graphics::gl::shader::Shader>(),
                    Rc::new(RefCell::new(shader_program_loader::ShaderProgramLoader::new(r()))),
                ),
                (AssetType::of::<crate::graphics::cubemap::Cubemap>(), Rc::new(RefCell::new(cubemap_loader::CubemapLoader::new(r())))),
            ];
            for (type_, loader) in loaders {
                m.set_loader(type_, loader);
            }
        }
        m
    }

    /// Returns the [`FileHandleResolver`] for which this AssetManager was loaded with.
    pub fn get_file_handle_resolver(&self) -> &FileHandleResolver {
        &self.resolver
    }

    fn not_loaded(file_name: &str) -> ! {
        panic!("ArcRuntimeException: Asset not loaded: {file_name}")
    }

    /// `get(String fileName)`
    pub fn get(&self, file_name: &str) -> AssetRef {
        let Some(type_) = self.asset_types.get(&file_name.to_string()) else { Self::not_loaded(file_name) };
        self.get_type(file_name, *type_)
    }

    /// `get(String fileName, Class<T> type)`
    pub fn get_type(&self, file_name: &str, type_: AssetType) -> AssetRef {
        let Some(assets_by_type) = self.assets.get(&type_) else { Self::not_loaded(file_name) };
        let Some(asset_container) = assets_by_type.get(&file_name.to_string()) else { Self::not_loaded(file_name) };
        asset_container.object.clone()
    }

    /// `get(String fileName, Class<T> type)` with a downcast.
    pub fn get_typed<T: Asset>(&self, file_name: &str) -> Rc<T> {
        self.get_type(file_name, AssetType::of::<T>())
            .downcast::<T>()
            .unwrap_or_else(|_| panic!("ClassCastException: asset {file_name} is not a {}", T::NAME))
    }

    /// `getOrNull(String fileName, Class<T> type)`
    pub fn get_or_null(&self, file_name: &str, type_: AssetType) -> Option<AssetRef> {
        let assets_by_type = self.assets.get(&type_)?;
        assets_by_type.get(&file_name.to_string()).map(|c| c.object.clone())
    }

    /// `getAll(Class<T> type, Seq<T> out)`: all the assets matching the specified type.
    pub fn get_all<'a>(&self, type_: AssetType, out: &'a mut Seq<AssetRef>) -> &'a mut Seq<AssetRef> {
        if let Some(assets_by_type) = self.assets.get(&type_) {
            for (_, asset) in assets_by_type.entries() {
                out.add(asset.object.clone());
            }
        }
        out
    }

    /// `getAll` with a downcast.
    pub fn get_all_typed<T: Asset>(&self) -> Seq<Rc<T>> {
        let mut out = Seq::new();
        if let Some(assets_by_type) = self.assets.get(&AssetType::of::<T>()) {
            for (_, asset) in assets_by_type.entries() {
                if let Ok(t) = asset.object.clone().downcast::<T>() {
                    out.add(t);
                }
            }
        }
        out
    }

    /// `getAllEntries(Class<T> type, Seq<Entry<String, T>> out)`: all the assets matching the specified type as entries by
    /// file name.
    pub fn get_all_entries<'a>(&self, type_: AssetType, out: &'a mut Seq<(String, AssetRef)>) -> &'a mut Seq<(String, AssetRef)> {
        if let Some(assets_by_type) = self.assets.get(&type_) {
            for (key, asset) in assets_by_type.entries() {
                out.add((key.clone(), asset.object.clone()));
            }
        }
        out
    }

    /// `get(AssetDescriptor<T> assetDescriptor)`
    pub fn get_desc(&self, asset_descriptor: &AssetDescriptorRef) -> AssetRef {
        let d = asset_descriptor.borrow();
        self.get_type(&d.file_name, d.type_)
    }

    /// Returns true if an asset with the specified name is loading, queued to be loaded, or has been loaded.
    pub fn contains(&self, file_name: &str) -> bool {
        if self.tasks.size() > 0 && self.tasks.first().asset_desc.borrow().file_name == file_name {
            return true;
        }

        for i in 0..self.load_queue.size() {
            if self.load_queue.get(i).borrow().file_name == file_name {
                return true;
            }
        }

        self.is_loaded(Some(file_name))
    }

    /// `contains(String fileName, Class type)`: returns true if an asset with the specified name and type is loading,
    /// queued to be loaded, or has been loaded.
    pub fn contains_type(&self, file_name: &str, type_: AssetType) -> bool {
        if self.tasks.size() > 0 {
            let asset_desc = self.tasks.first().asset_desc.borrow();
            if asset_desc.type_ == type_ && asset_desc.file_name == file_name {
                return true;
            }
        }

        for i in 0..self.load_queue.size() {
            let asset_desc = self.load_queue.get(i).borrow();
            if asset_desc.type_ == type_ && asset_desc.file_name == file_name {
                return true;
            }
        }

        self.is_loaded_type(file_name, type_)
    }

    /// Removes the asset and all its dependencies, if they are not used by other assets.
    pub fn unload(&mut self, file_name: &str) {
        // check if it's currently processed (and the first element in the stack, thus not a dependency) and cancel if necessary
        if self.tasks.size() > 0 {
            let curr_asset = self.tasks.first();
            if curr_asset.asset_desc.borrow().file_name == file_name {
                curr_asset.cancel.set(true);
                return;
            }
        }

        // check if it's in the queue
        let mut found_index = -1;
        for i in 0..self.load_queue.size() {
            if self.load_queue.get(i).borrow().file_name == file_name {
                found_index = i;
                break;
            }
        }
        if found_index != -1 {
            self.to_load -= 1;
            self.load_queue.remove(found_index);
            return;
        }

        // get the asset and its type
        let key = file_name.to_string();
        let Some(type_) = self.asset_types.get(&key).copied() else { return };

        let Some(asset_ref) = self.assets.get_mut(&type_).and_then(|m| m.get_mut(&key)) else { return };

        // if it is reference counted, decrement ref count and check if we can really get rid of it.
        asset_ref.count -= 1;
        let count = asset_ref.count;
        if count <= 0 {
            let object = asset_ref.object.clone();
            // if it is disposable dispose it
            if let Some(dispose) = type_.dispose {
                dispose(&*object);
            }

            // remove the asset from the manager.
            self.asset_types.remove(&key);
            if let Some(m) = self.assets.get_mut(&type_) {
                m.remove(&key);
            }
        }

        // remove any dependencies (or just decrement their ref count).
        if let Some(dependencies) = self.asset_dependencies.get(&key).cloned() {
            for dependency in dependencies.iter() {
                if self.is_loaded(Some(dependency)) {
                    self.unload(dependency);
                }
            }
        }
        // remove dependencies if ref count < 0
        if count <= 0 {
            self.asset_dependencies.remove(&key);
        }
    }

    /// Whether the asset is contained in this manager (compared by identity).
    pub fn contains_asset(&self, asset: &AssetRef) -> bool {
        let type_id = (**asset).type_id();
        for (t, assets_by_type) in self.assets.entries() {
            if t.id != type_id {
                continue;
            }
            for (_, other) in assets_by_type.entries() {
                if Rc::ptr_eq(&other.object, asset) {
                    return true;
                }
            }
        }
        false
    }

    /// The filename of the asset or null.
    pub fn get_asset_file_name(&self, asset: &AssetRef) -> Option<String> {
        for (_, assets_by_type) in self.assets.entries() {
            for (file_name, other) in assets_by_type.entries() {
                if Rc::ptr_eq(&other.object, asset) {
                    return Some(file_name.clone());
                }
            }
        }
        None
    }

    /// `isLoaded(AssetDescriptor assetDesc)`
    pub fn is_loaded_desc(&self, asset_desc: &AssetDescriptorRef) -> bool {
        self.is_loaded(Some(&asset_desc.borrow().file_name))
    }

    /// `isLoaded(String fileName)`
    pub fn is_loaded(&self, file_name: Option<&str>) -> bool {
        match file_name {
            None => false,
            Some(f) => self.asset_types.contains_key(&f.to_string()),
        }
    }

    /// `isLoaded(String fileName, Class type)`
    pub fn is_loaded_type(&self, file_name: &str, type_: AssetType) -> bool {
        let Some(assets_by_type) = self.assets.get(&type_) else { return false };
        assets_by_type.get(&file_name.to_string()).is_some()
    }

    /// Returns the default loader for the given type, or null if none exists.
    pub fn get_loader(&self, type_: AssetType) -> Option<LoaderRef> {
        self.get_loader_for(type_, None)
    }

    /// Returns the loader for the given type and the specified filename. If no loader exists for the specific filename, the
    /// default loader for that type is returned.
    pub fn get_loader_for(&self, type_: AssetType, file_name: Option<&str>) -> Option<LoaderRef> {
        let loaders = self.loaders.get(&type_)?;
        if loaders.size() < 1 {
            return None;
        }
        let Some(file_name) = file_name else { return loaders.get(&String::new()).cloned() };
        let mut result = None;
        let mut l: i32 = -1;
        for (key, value) in loaders.entries() {
            let len = crate::rt::java::str_len(key);
            if len > l && file_name.ends_with(key.as_str()) {
                result = Some(value.clone());
                l = len;
            }
        }
        result
    }

    /// `load(String fileName, Class<T> type)`: adds the given asset to the loading queue of the AssetManager.
    pub fn load(&mut self, file_name: &str, type_: AssetType) -> AssetDescriptorRef {
        self.load_params(file_name, type_, None)
    }

    /// `loadRun(String name, Class<?> type, Runnable loadasync)`: loads a custom one-time 'asset' that knows how to load
    /// itself.
    pub fn load_run(&mut self, name: &str, type_: AssetType, loadasync: impl FnMut() + 'static) -> AssetDescriptorRef {
        self.load_run_sync(name, type_, loadasync, || {})
    }

    /// `loadRun(String name, Class<?> type, Runnable loadasync, Runnable loadsync)`
    pub fn load_run_sync(
        &mut self,
        name: &str,
        type_: AssetType,
        loadasync: impl FnMut() + 'static,
        loadsync: impl FnMut() + 'static,
    ) -> AssetDescriptorRef {
        if self.get_loader(type_).is_none() {
            let mut loader = CustomLoader::new(loadasync);
            loader.load_sync_fn = Box::new(loadsync);
            self.set_loader(type_, Rc::new(RefCell::new(loader)));
        } else {
            panic!("IllegalArgumentException: Class already registered or loaded: class {}", type_.name);
        }
        self.load_params(name, type_, None)
    }

    /// `load(Loadable load)`: loads a custom one-time 'asset' that knows how to load itself.
    pub fn load_loadable<T: Loadable + Asset>(&mut self, load: Rc<T>) -> AssetDescriptorRef {
        let type_ = AssetType::of::<T>();
        if self.get_loader(type_).is_none() {
            self.set_loader(type_, Rc::new(RefCell::new(LoadableLoader { resolver: internal_resolver(), load: load.clone() })));
        }
        self.load_params(&load.get_name(), type_, None)
    }

    /// `load(String fileName, Class<T> type, AssetLoaderParameters<T> parameter)`: adds the given asset to the loading queue
    /// of the AssetManager.
    pub fn load_params(&mut self, file_name: &str, type_: AssetType, parameter: Option<ParamsRef>) -> AssetDescriptorRef {
        if self.get_loader_for(type_, Some(file_name)).is_none() {
            panic!("ArcRuntimeException: No loader for type: {}", type_.simple_name);
        }

        // reset stats
        if self.load_queue.size() == 0 {
            self.loaded = 0;
            self.to_load = 0;
            self.peak_tasks = 0;
        }

        // check if an asset with the same name but a different type has already been added.

        // check preload queue
        for i in 0..self.load_queue.size() {
            let desc = self.load_queue.get(i).borrow();
            if desc.file_name == file_name && desc.type_ != type_ {
                panic!(
                    "ArcRuntimeException: Asset with name '{file_name}' already in preload queue, but has different type (expected: {}, found: {})",
                    type_.simple_name, desc.type_.simple_name
                );
            }
        }

        // check task list
        for i in 0..self.tasks.size() {
            let desc = self.tasks.get(i).asset_desc.borrow();
            if desc.file_name == file_name && desc.type_ != type_ {
                panic!(
                    "ArcRuntimeException: Asset with name '{file_name}' already in task list, but has different type (expected: {}, found: {})",
                    type_.simple_name, desc.type_.simple_name
                );
            }
        }

        // check loaded assets
        if let Some(other_type) = self.asset_types.get(&file_name.to_string()) {
            if *other_type != type_ {
                panic!(
                    "ArcRuntimeException: Asset with name '{file_name}' already loaded, but has different type (expected: {}, found: {})",
                    type_.simple_name, other_type.simple_name
                );
            }
        }

        self.to_load += 1;
        let asset_desc = AssetDescriptor::with_params(file_name, type_, parameter).into_ref();
        self.load_queue.add(asset_desc.clone());
        asset_desc
    }

    /// `load(AssetDescriptor<T> desc)`: adds the given asset to the loading queue of the AssetManager.
    pub fn load_desc(&mut self, desc: &AssetDescriptorRef) -> AssetDescriptorRef {
        let (name, type_, params) = {
            let d = desc.borrow();
            (d.file_name.clone(), d.type_, d.params.clone())
        };
        self.load_params(&name, type_, params)
    }

    /// Updates the AssetManager, keeping it loading any assets in the preload queue.
    /// Returns true if all loading is finished.
    pub fn update(&mut self) -> bool {
        let r = catch_unwind(AssertUnwindSafe(|| -> bool {
            if self.tasks.size() == 0 {
                // loop until we have a new task ready to be processed
                while self.load_queue.size() != 0 && self.tasks.size() == 0 {
                    self.next_task();
                }
                // have we not found a task? We are done!
                if self.tasks.size() == 0 {
                    return true;
                }
            }
            self.update_task() && self.load_queue.size() == 0 && self.tasks.size() == 0
        }));
        match r {
            Ok(done) => done,
            Err(p) => {
                let t = Throwable::from_panic(p.as_ref());
                self.handle_task_error(t);
                self.load_queue.size() == 0
            }
        }
    }

    /// The asset loading task that is currently being processed. May return null if nothing is being loaded.
    pub fn get_current_loading(&self) -> Option<AssetDescriptorRef> {
        if self.tasks.size() > 0 {
            return Some(self.tasks.first().asset_desc.clone());
        }
        None
    }

    /// `update(int millis)`: updates the AssetManager continuously for the specified number of milliseconds. This may block for
    /// less time if all loading tasks are complete.
    /// Returns true if all loading is finished.
    pub fn update_millis(&mut self, millis: i32) -> bool {
        let end_time = Time::millis() + millis as i64;
        loop {
            let done = self.update();
            if done || Time::millis() > end_time {
                return done;
            }
            std::thread::yield_now();
        }
    }

    /// Returns true when all assets are loaded.
    pub fn is_finished(&self) -> bool {
        self.load_queue.size() == 0 && self.tasks.size() == 0
    }

    /// Blocks until all assets are loaded.
    pub fn finish_loading(&mut self) {
        while !self.update() {
            std::thread::yield_now();
        }
    }

    /// `finishLoadingAsset(AssetDescriptor assetDesc)`: blocks until the specified asset is loaded.
    pub fn finish_loading_asset_desc(&mut self, asset_desc: &AssetDescriptorRef) {
        let name = asset_desc.borrow().file_name.clone();
        self.finish_loading_asset(&name);
    }

    /// Blocks until the specified asset is loaded.
    pub fn finish_loading_asset(&mut self, file_name: &str) {
        while !self.is_loaded(Some(file_name)) {
            self.update();
            std::thread::yield_now();
        }
    }

    pub fn inject_dependencies(&mut self, parent_asset_filename: &str, dependend_asset_descs: &Seq<AssetDescriptorRef>) {
        for desc in dependend_asset_descs.iter() {
            let name = desc.borrow().file_name.clone();
            if self.injected.contains(&name) {
                continue; // Ignore subsequent dependencies if there are duplicates.
            }
            self.injected.add(name);
            self.inject_dependency(parent_asset_filename, desc);
        }
        self.injected.clear();
    }

    fn inject_dependency(&mut self, parent_asset_filename: &str, dependend_asset_desc: &AssetDescriptorRef) {
        let dep_name = dependend_asset_desc.borrow().file_name.clone();
        // add the asset as a dependency of the parent asset
        let key = parent_asset_filename.to_string();
        if self.asset_dependencies.get(&key).is_none() {
            self.asset_dependencies.put(key.clone(), Seq::new());
        }
        self.asset_dependencies.get_mut(&key).unwrap().add(dep_name.clone());

        // if the asset is already loaded, increase its reference count.
        if self.is_loaded(Some(&dep_name)) {
            self.increment_ref(&dep_name);
            self.increment_ref_counted_dependencies(&dep_name);
        }
        // else add a new task for the asset.
        else {
            self.add_task(dependend_asset_desc.clone());
        }
    }

    fn increment_ref(&mut self, file_name: &str) {
        let key = file_name.to_string();
        let type_ = *self.asset_types.get(&key).unwrap_or_else(|| panic!("NullPointerException"));
        let asset_ref = self.assets.get_mut(&type_).and_then(|m| m.get_mut(&key)).unwrap_or_else(|| panic!("NullPointerException"));
        asset_ref.count += 1;
    }

    /// Removes a task from the loadQueue and adds it to the task stack. If the asset is already loaded (which can happen if it was
    /// a dependency of a previously loaded asset) its reference count will be increased.
    fn next_task(&mut self) {
        let asset_desc = self.load_queue.remove(0);
        let (name, type_, params) = {
            let d = asset_desc.borrow();
            (d.file_name.clone(), d.type_, d.params.clone())
        };

        // if the asset not meant to be reloaded and is already loaded, increase its reference count
        if self.is_loaded(Some(&name)) {
            self.increment_ref(&name);
            self.increment_ref_counted_dependencies(&name);
            if let Some(cb) = params.as_ref().and_then(|p| p.base().loaded_callback.clone()) {
                cb(self, &name, type_);
            }
            self.loaded += 1;
        } else {
            // else add a new task for the asset.
            self.add_task(asset_desc);
        }
    }

    /// Adds a [`AssetLoadingTask`] to the task stack for the given asset.
    fn add_task(&mut self, asset_desc: AssetDescriptorRef) {
        let (name, type_) = {
            let d = asset_desc.borrow();
            (d.file_name.clone(), d.type_)
        };
        let Some(loader) = self.get_loader_for(type_, Some(&name)) else {
            panic!("ArcRuntimeException: No loader for type: {}", type_.simple_name)
        };
        self.tasks.add(Rc::new(AssetLoadingTask::new(asset_desc, loader)));
        self.peak_tasks += 1;
    }

    /// Adds an asset to this AssetManager
    pub fn add_asset(&mut self, file_name: &str, type_: AssetType, asset: AssetRef) {
        // add the asset to the filename lookup
        self.asset_types.put(file_name.to_string(), type_);

        // add the asset to the type lookup
        if self.assets.get(&type_).is_none() {
            self.assets.put(type_, ObjectMap::new());
        }
        self.assets.get_mut(&type_).unwrap().put(file_name.to_string(), RefCountedContainer::new(asset));
    }

    /// Updates the current task on the top of the task stack.
    /// Returns true if the asset is loaded or the task was cancelled.
    fn update_task(&mut self) -> bool {
        let task = self.tasks.peek().clone();

        let mut complete = true;
        let r = catch_unwind(AssertUnwindSafe(|| task.cancel.get() || task.update(self)));
        match r {
            Ok(c) => complete = c,
            Err(payload) => {
                task.cancel.set(true);
                self.task_failed_dispatch(&task.asset_desc, payload);
            }
        }

        // if the task has been cancelled or has finished loading
        if complete {
            // increase the number of loaded assets and pop the task from the stack
            if self.tasks.size() == 1 {
                self.loaded += 1;
                self.peak_tasks = 0;
            }
            self.tasks.pop();

            if task.cancel.get() {
                return true;
            }

            let (name, type_, params, loaded) = {
                let d = task.asset_desc.borrow();
                (d.file_name.clone(), d.type_, d.params.clone(), d.loaded.clone())
            };
            let asset = task.get_asset().unwrap_or_else(|| panic!("IllegalArgumentException: Object must not be null"));
            self.add_asset(&name, type_, asset.clone());

            // otherwise, if a listener was found in the parameter invoke it
            if let Some(cb) = params.as_ref().and_then(|p| p.base().loaded_callback.clone()) {
                cb(self, &name, type_);
            }

            loaded(&asset);

            return true;
        }
        false
    }

    fn task_failed_dispatch(&mut self, asset_desc: &AssetDescriptorRef, payload: Payload) {
        match self.task_failed.clone() {
            Some(hook) => hook(asset_desc, &Throwable::from_panic(payload.as_ref())),
            None => self.task_failed(asset_desc, payload),
        }
    }

    /// Called when a task throws an exception during loading. The default implementation rethrows the exception. Set
    /// [`AssetManager::task_failed`] to suppress it when loading failure is recoverable.
    pub fn task_failed(&mut self, _asset_desc: &AssetDescriptorRef, ex: Payload) {
        resume_unwind(ex)
    }

    fn increment_ref_counted_dependencies(&mut self, parent: &str) {
        let Some(dependencies) = self.asset_dependencies.get(&parent.to_string()).cloned() else { return };

        for dependency in dependencies.iter() {
            self.increment_ref(dependency);
            self.increment_ref_counted_dependencies(dependency);
        }
    }

    /// Handles a runtime/loading error in `update()` by optionally invoking the [`AssetErrorListener`].
    fn handle_task_error(&mut self, t: Throwable) {
        if self.tasks.is_empty() {
            panic!("ArcRuntimeException: {t}");
        }

        // pop the faulty task from the stack
        let task = self.tasks.pop();
        let asset_desc = task.asset_desc.clone();

        // remove all dependencies
        if task.dependencies_loaded.get() {
            if let Some(deps) = task.dependencies.borrow().clone() {
                for desc in deps.iter() {
                    let name = desc.borrow().file_name.clone();
                    self.unload(&name);
                }
            }
        }

        // clear the rest of the stack
        self.tasks.clear();

        // inform the listener that something bad happened
        if let Some(listener) = self.listener.clone() {
            listener.error(&asset_desc, &t);
        }

        let errored = asset_desc.borrow().errored.clone();
        match errored {
            Some(e) => e(&t),
            None => panic!("ArcRuntimeException: {t}"),
        }
    }

    /// `setLoader(Class<T> type, AssetLoader<T, P> loader)`: sets a new [`AssetLoader`] for the given type.
    pub fn set_loader(&mut self, type_: AssetType, loader: LoaderRef) {
        self.set_loader_suffix(type_, None, loader);
    }

    /// `setLoader(Class<T> type, String suffix, AssetLoader<T, P> loader)`: sets a new [`AssetLoader`] for the given type.
    /// `suffix`: the suffix the filename must have for this loader to be used or null to specify the default loader.
    pub fn set_loader_suffix(&mut self, type_: AssetType, suffix: Option<&str>, loader: LoaderRef) {
        if self.loaders.get(&type_).is_none() {
            self.loaders.put(type_, ObjectMap::new());
        }
        self.loaders.get_mut(&type_).unwrap().put(suffix.unwrap_or("").to_string(), loader);
    }

    /// The number of loaded assets
    pub fn get_loaded_assets(&self) -> i32 {
        self.asset_types.size()
    }

    /// The number of currently queued assets
    pub fn get_queued_assets(&self) -> i32 {
        self.load_queue.size() + self.tasks.size()
    }

    /// The progress in percent of completion.
    pub fn get_progress(&self) -> f32 {
        if self.to_load == 0 {
            return 1.0;
        }
        let mut fractional_loaded = self.loaded as f32;
        if self.peak_tasks > 0 {
            fractional_loaded += (self.peak_tasks - self.tasks.size()) as f32 / self.peak_tasks as f32;
        }
        f32::min(1.0, fractional_loaded / self.to_load as f32)
    }

    /// Sets an [`AssetErrorListener`] to be invoked in case loading an asset failed.
    pub fn set_error_listener(&mut self, listener: Option<Rc<dyn AssetErrorListener>>) {
        self.listener = listener;
    }

    /// Disposes all assets in the manager and stops all asynchronous loading.
    pub fn dispose(&mut self) {
        self.clear();
    }

    /// Clears and disposes all assets and the preloading queue.
    pub fn clear(&mut self) {
        self.load_queue.clear();
        while !self.update() {}

        let mut dependency_count: ObjectIntMap<String> = ObjectIntMap::new();
        while self.asset_types.size() > 0 {
            // for each asset, figure out how often it was referenced
            dependency_count.clear();
            let assets: Vec<String> = self.asset_types.keys().cloned().collect();
            for asset in &assets {
                dependency_count.put(asset.clone(), 0);
            }

            for asset in &assets {
                let Some(dependencies) = self.asset_dependencies.get(asset) else { continue };
                for dependency in dependencies.iter() {
                    let mut count = dependency_count.get_or(dependency, 0);
                    count += 1;
                    dependency_count.put(dependency.clone(), count);
                }
            }

            // only dispose of assets that are root assets (not referenced)
            for asset in &assets {
                if dependency_count.get_or(asset, 0) == 0 {
                    self.unload(asset);
                }
            }
        }

        self.assets.clear();
        self.asset_types.clear();
        self.asset_dependencies.clear();
        self.loaded = 0;
        self.to_load = 0;
        self.peak_tasks = 0;
        self.load_queue.clear();
        self.tasks.clear();
    }

    /// Returns the reference count of an asset.
    pub fn get_reference_count(&self, file_name: &str) -> i32 {
        let key = file_name.to_string();
        let Some(type_) = self.asset_types.get(&key) else { Self::not_loaded(file_name) };
        self.assets.get(type_).unwrap().get(&key).unwrap().count
    }

    /// Sets the reference count of an asset.
    pub fn set_reference_count(&mut self, file_name: &str, ref_count: i32) {
        let key = file_name.to_string();
        let Some(type_) = self.asset_types.get(&key).copied() else { Self::not_loaded(file_name) };
        self.assets.get_mut(&type_).unwrap().get_mut(&key).unwrap().count = ref_count;
    }

    /// A string containing ref count and dependency information for all assets.
    pub fn get_diagnostics(&self) -> String {
        let mut sb = String::new();
        for file_name in self.asset_types.keys() {
            sb.push_str(file_name);
            sb.push_str(", ");

            let type_ = self.asset_types.get(file_name).unwrap();
            let asset_ref = self.assets.get(type_).unwrap().get(file_name).unwrap();
            let dependencies = self.asset_dependencies.get(file_name);

            sb.push_str(type_.simple_name);

            sb.push_str(", refs: ");
            sb.push_str(&asset_ref.count.to_string());

            if let Some(dependencies) = dependencies {
                sb.push_str(", deps: [");
                for dep in dependencies.iter() {
                    sb.push_str(dep);
                    sb.push(',');
                }
                sb.push(']');
            }
            sb.push('\n');
        }
        sb
    }

    /// The file names of all loaded assets.
    pub fn get_asset_names(&self) -> Seq<String> {
        self.asset_types.keys().cloned().collect()
    }

    /// The dependencies of an asset or null if the asset has no dependencies.
    pub fn get_dependencies(&self, file_name: &str) -> Option<&Seq<String>> {
        self.asset_dependencies.get(&file_name.to_string())
    }

    /// The type of a loaded asset.
    pub fn get_asset_type(&self, file_name: &str) -> Option<AssetType> {
        self.asset_types.get(&file_name.to_string()).copied()
    }
}

/// The anonymous `AsynchronousAssetLoader` created by `load(Loadable)`.
struct LoadableLoader<T: Loadable + Asset> {
    resolver: FileHandleResolver,
    load: Rc<T>,
}

impl<T: Loadable + Asset> AssetLoader for LoadableLoader<T> {
    fn resolver(&self) -> &FileHandleResolver {
        &self.resolver
    }

    fn get_dependencies(&mut self, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) -> Option<Seq<AssetDescriptorRef>> {
        self.load.get_dependencies()
    }

    fn as_async(&mut self) -> Option<&mut dyn AsynchronousAssetLoader> {
        Some(self)
    }
}

impl<T: Loadable + Asset> AsynchronousAssetLoader for LoadableLoader<T> {
    fn load_async(&mut self, _manager: &mut AssetManager, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) {
        self.load.load_async();
    }

    fn load_sync(&mut self, _manager: &mut AssetManager, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) -> AssetRef {
        self.load.load_sync();
        self.load.clone() as Rc<dyn Any>
    }
}
