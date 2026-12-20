// port of: Arc-160.8/arc-core/src/arc/assets/AssetLoadingTask.java

//! Responsible for loading an asset through an [`AssetLoader`] based on an [`AssetDescriptor`].
//!
//! Port notes:
//! - Loaders, the manager and loaded assets are main-thread objects (`Rc`), so the executor of the manager runs a
//!   submitted `call()` in place: the `Future` is done as soon as it is submitted. This is one of the schedules the Java
//!   code allows (the worker finishing before the next `update()`), and it keeps the order of the task stack.
//! - The mutable state uses `Cell`/`RefCell` so that a loader may query the manager (and its task list) while it runs.
//!
//! @author mzechner

use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

use super::asset_descriptor::{AssetDescriptor, AssetDescriptorRef, AssetRef};
use super::asset_manager::AssetManager;
use super::loaders::asset_loader::LoaderRef;
use crate::files::fi::Fi;
use crate::rt::throwable::Throwable;
use crate::struct_::seq::Seq;
use crate::util::time::Time;

pub type TaskRef = Rc<AssetLoadingTask>;

pub struct AssetLoadingTask {
    pub asset_desc: AssetDescriptorRef,
    pub loader: LoaderRef,
    pub start_time: i64,
    pub async_done: Cell<bool>,
    pub dependencies_loaded: Cell<bool>,
    pub dependencies: RefCell<Option<Seq<AssetDescriptorRef>>>,
    /// `depsFuture`: `Some` once submitted (and done), with the outcome of `call()`.
    deps_future: RefCell<Option<Result<(), Throwable>>>,
    /// `loadFuture`
    load_future: RefCell<Option<Result<(), Throwable>>>,
    pub asset: RefCell<Option<AssetRef>>,
    pub ticks: Cell<i32>,
    pub cancel: Cell<bool>,
}

impl AssetLoadingTask {
    pub fn new(asset_desc: AssetDescriptorRef, loader: LoaderRef) -> Self {
        AssetLoadingTask {
            asset_desc,
            loader,
            start_time: Time::nanos(),
            async_done: Cell::new(false),
            dependencies_loaded: Cell::new(false),
            dependencies: RefCell::new(None),
            deps_future: RefCell::new(None),
            load_future: RefCell::new(None),
            asset: RefCell::new(None),
            ticks: Cell::new(0),
            cancel: Cell::new(false),
        }
    }

    fn name_and_params(&self) -> (String, Option<super::asset_loader_parameters::ParamsRef>) {
        let d = self.asset_desc.borrow();
        (d.file_name.clone(), d.params.clone())
    }

    /// `executor.submit(this)`: runs `call()` and keeps its outcome (`ExecutionException` cause on failure).
    fn submit(&self, manager: &mut AssetManager) -> Result<(), Throwable> {
        match catch_unwind(AssertUnwindSafe(|| self.call(manager))) {
            Ok(()) => Ok(()),
            Err(p) => Err(Throwable::from_panic(p.as_ref())),
        }
    }

    /// Loads parts of the asset asynchronously if the loader is an `AsynchronousAssetLoader`.
    pub fn call(&self, manager: &mut AssetManager) {
        let (file_name, params) = self.name_and_params();
        if !self.dependencies_loaded.get() {
            let file = self.resolve();
            let deps = {
                let mut loader = self.loader.borrow_mut();
                let async_loader = loader.as_async().expect("ClassCastException: not an AsynchronousAssetLoader");
                async_loader.get_dependencies(&file_name, &file, params.as_ref())
            };
            match deps {
                Some(mut deps) => {
                    Self::remove_duplicates(&mut deps);
                    *self.dependencies.borrow_mut() = Some(deps.clone());
                    manager.inject_dependencies(&file_name, &deps);
                }
                None => {
                    *self.dependencies.borrow_mut() = None;
                    // if we have no dependencies, we load the async part of the task immediately.
                    let file = self.resolve();
                    let mut loader = self.loader.borrow_mut();
                    loader.as_async().unwrap().load_async(manager, &file_name, &file, params.as_ref());
                    self.async_done.set(true);
                }
            }
        } else {
            let file = self.resolve();
            let mut loader = self.loader.borrow_mut();
            loader.as_async().expect("ClassCastException: not an AsynchronousAssetLoader").load_async(manager, &file_name, &file, params.as_ref());
        }
    }

    /// Updates the loading of the asset. In case the asset is loaded with an `AsynchronousAssetLoader`, the loaders
    /// `loadAsync` method is first called on a worker thread. Once this method returns, the rest of the asset is loaded on
    /// the rendering thread via `loadSync`.
    /// Returns true in case the asset was fully loaded, false otherwise.
    pub fn update(&self, manager: &mut AssetManager) -> bool {
        self.ticks.set(self.ticks.get() + 1);
        let is_sync = self.loader.borrow_mut().as_sync().is_some();
        if is_sync {
            self.handle_sync_loader(manager);
        } else {
            self.handle_async_loader(manager);
        }
        self.asset.borrow().is_some()
    }

    fn sync_load(&self, manager: &mut AssetManager) {
        let (file_name, params) = self.name_and_params();
        let file = self.resolve();
        let asset = {
            let mut loader = self.loader.borrow_mut();
            loader.as_sync().unwrap().load(manager, &file_name, &file, params.as_ref())
        };
        *self.asset.borrow_mut() = Some(asset);
    }

    fn handle_sync_loader(&self, manager: &mut AssetManager) {
        if !self.dependencies_loaded.get() {
            self.dependencies_loaded.set(true);
            let (file_name, params) = self.name_and_params();
            let file = self.resolve();
            let deps = self.loader.borrow_mut().get_dependencies(&file_name, &file, params.as_ref());
            match deps {
                None => {
                    *self.dependencies.borrow_mut() = None;
                    self.sync_load(manager);
                }
                Some(mut deps) => {
                    Self::remove_duplicates(&mut deps);
                    *self.dependencies.borrow_mut() = Some(deps.clone());
                    manager.inject_dependencies(&file_name, &deps);
                }
            }
        } else {
            self.sync_load(manager);
        }
    }

    fn async_load_sync(&self, manager: &mut AssetManager) {
        let (file_name, params) = self.name_and_params();
        let file = self.resolve();
        let asset = {
            let mut loader = self.loader.borrow_mut();
            loader.as_async().unwrap().load_sync(manager, &file_name, &file, params.as_ref())
        };
        *self.asset.borrow_mut() = Some(asset);
    }

    fn handle_async_loader(&self, manager: &mut AssetManager) {
        if !self.dependencies_loaded.get() {
            if self.deps_future.borrow().is_none() {
                let r = self.submit(manager);
                *self.deps_future.borrow_mut() = Some(r);
            } else {
                //the future is always done
                if let Some(Err(e)) = self.deps_future.borrow().as_ref() {
                    let _ = e;
                    panic!("ArcRuntimeException: Couldn't load dependencies of asset: {}", self.asset_desc.borrow().file_name);
                }
                self.dependencies_loaded.set(true);
                if self.async_done.get() {
                    self.async_load_sync(manager);
                }
            }
        } else if self.load_future.borrow().is_none() && !self.async_done.get() {
            let r = self.submit(manager);
            *self.load_future.borrow_mut() = Some(r);
        } else if self.async_done.get() {
            self.async_load_sync(manager);
        } else {
            if let Some(Err(e)) = self.load_future.borrow().as_ref() {
                let _ = e;
                panic!("ArcRuntimeException: Couldn't load asset: {}", self.asset_desc.borrow().file_name);
            }
            self.async_load_sync(manager);
        }
    }

    /// `resolve(loader, assetDesc)`: resolves and caches the file of the descriptor.
    fn resolve(&self) -> Fi {
        let mut d = self.asset_desc.borrow_mut();
        if d.file.is_none() {
            let name = d.file_name.clone();
            d.file = Some(self.loader.borrow().resolve(&name));
        }
        d.file.clone().unwrap()
    }

    pub fn get_asset(&self) -> Option<AssetRef> {
        self.asset.borrow().clone()
    }

    fn remove_duplicates(array: &mut Seq<AssetDescriptorRef>) {
        let ordered = array.ordered;
        array.ordered = true;
        let mut i = 0;
        while i < array.size() {
            let (fname, type_) = {
                let d: std::cell::Ref<'_, AssetDescriptor> = array.get(i).borrow();
                (d.file_name.clone(), d.type_)
            };
            let mut j = array.size() - 1;
            while j > i {
                let same = {
                    let o = array.get(j).borrow();
                    type_ == o.type_ && fname == o.file_name
                };
                if same {
                    array.remove(j);
                }
                j -= 1;
            }
            i += 1;
        }
        array.ordered = ordered;
    }
}
