// port of: Arc-160.8/arc-core/src/arc/assets/AssetDescriptor.java

//! Describes an asset to be loaded by its filename, type and [`AssetLoaderParameters`]. Instances of this are used in
//! [`AssetLoadingTask`](super::asset_loading_task::AssetLoadingTask) to load the actual asset.
//!
//! Port notes:
//! - `Class<T>` becomes [`AssetType`] (a `TypeId` with the Java class names, and the `Disposable` behavior of the type).
//!   Loaded assets are `Rc<dyn Any>`; typed accessors downcast them.
//! - Descriptors are shared and mutated after `load()` returns (`loaded`, `errored`, `file`): they are handled as
//!   [`AssetDescriptorRef`] (`Rc<RefCell<…>>`).
//!
//! @author mzechner

use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use super::asset_loader_parameters::ParamsRef;
use crate::files::fi::Fi;
use crate::rt::java::{JavaHash, string_hash};
use crate::rt::throwable::Throwable;

/// A loaded asset (Java `Object`).
pub type AssetRef = Rc<dyn Any>;

/// A type that the asset manager can store: its Java class names and, for `Disposable` types, how to dispose it.
pub trait Asset: Any {
    /// `Class.getName()`
    const NAME: &'static str;
    /// `Class.getSimpleName()`
    const SIMPLE_NAME: &'static str;

    /// `Disposable.dispose()`, called when the asset is unloaded (assets are shared: use interior mutability).
    /// `None` (the default) for types that are not `Disposable`.
    fn dispose_fn() -> Option<fn(&dyn Any)> {
        None
    }
}

/// `Class<T>` of an asset.
#[derive(Clone, Copy)]
pub struct AssetType {
    pub id: TypeId,
    /// `getName()`
    pub name: &'static str,
    /// `getSimpleName()`
    pub simple_name: &'static str,
    /// Set for `Disposable` types.
    pub dispose: Option<fn(&dyn Any)>,
}

impl AssetType {
    pub fn of<T: Asset>() -> AssetType {
        AssetType { id: TypeId::of::<T>(), name: T::NAME, simple_name: T::SIMPLE_NAME, dispose: T::dispose_fn() }
    }

    /// A type key for any Rust type (e.g. the class given to `loadRun`).
    pub fn new<T: Any>(name: &'static str, simple_name: &'static str) -> AssetType {
        AssetType { id: TypeId::of::<T>(), name, simple_name, dispose: None }
    }

    pub fn get_name(&self) -> &'static str {
        self.name
    }

    pub fn get_simple_name(&self) -> &'static str {
        self.simple_name
    }
}

impl PartialEq for AssetType {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for AssetType {}

impl JavaHash for AssetType {
    /// Java hashes classes by identity (the order varies between runs); the class name stands in for it.
    fn java_hash(&self) -> i32 {
        string_hash(self.name)
    }
}

impl fmt::Debug for AssetType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "class {}", self.name)
    }
}

/// `Cons<T>` called with the loaded asset.
pub type LoadedCons = Rc<dyn Fn(&AssetRef)>;
/// `Cons<Throwable>`
pub type ErroredCons = Rc<dyn Fn(&Throwable)>;

pub type AssetDescriptorRef = Rc<RefCell<AssetDescriptor>>;

pub struct AssetDescriptor {
    pub file_name: String,
    pub type_: AssetType,
    pub params: Option<ParamsRef>,
    /// The resolved file. May be null if the fileName has not been resolved yet.
    pub file: Option<Fi>,
    /// Callback for when this asset is loaded.
    pub loaded: LoadedCons,
    /// Callback for when this asset has an error.
    pub errored: Option<ErroredCons>,
}

impl AssetDescriptor {
    /// `new AssetDescriptor(Class<T> assetType)`
    pub fn of_type(asset_type: AssetType) -> AssetDescriptor {
        Self::with_params(asset_type.simple_name, asset_type, None)
    }

    /// `new AssetDescriptor(String fileName, Class<T> assetType)`
    pub fn new(file_name: &str, asset_type: AssetType) -> AssetDescriptor {
        Self::with_params(file_name, asset_type, None)
    }

    /// `new AssetDescriptor(Fi file, Class<T> assetType)`: creates an AssetDescriptor with an already resolved name.
    pub fn from_file(file: Fi, asset_type: AssetType) -> AssetDescriptor {
        Self::from_file_params(file, asset_type, None)
    }

    /// `new AssetDescriptor(String fileName, Class<T> assetType, AssetLoaderParameters<T> params)`
    pub fn with_params(file_name: &str, asset_type: AssetType, params: Option<ParamsRef>) -> AssetDescriptor {
        AssetDescriptor { file_name: file_name.replace('\\', "/"), type_: asset_type, params, file: None, loaded: Rc::new(|_| {}), errored: None }
    }

    /// `new AssetDescriptor(Fi file, Class<T> assetType, AssetLoaderParameters<T> params)`: creates an AssetDescriptor with an
    /// already resolved name.
    pub fn from_file_params(file: Fi, asset_type: AssetType, params: Option<ParamsRef>) -> AssetDescriptor {
        AssetDescriptor {
            file_name: file.path().replace('\\', "/"),
            file: Some(file),
            type_: asset_type,
            params,
            loaded: Rc::new(|_| {}),
            errored: None,
        }
    }

    /// Wraps the descriptor in a shared reference.
    pub fn into_ref(self) -> AssetDescriptorRef {
        Rc::new(RefCell::new(self))
    }
}

impl fmt::Display for AssetDescriptor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, {}", self.file_name, self.type_.name)
    }
}
