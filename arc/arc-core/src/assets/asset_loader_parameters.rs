// port of: Arc-160.8/arc-core/src/arc/assets/AssetLoaderParameters.java

//! Port notes: loader-specific parameters (Java subclasses such as `TextureParameter`) implement [`AssetParams`], which gives
//! access to the base fields and to the concrete type; they are passed around as [`ParamsRef`].

use std::any::Any;
use std::rc::Rc;

use super::asset_descriptor::AssetType;
use super::asset_manager::AssetManager;

/// Callback interface that will be invoked when the [`AssetManager`] loaded an asset.
pub type LoadedCallback = Rc<dyn Fn(&mut AssetManager, &str, AssetType)>;

#[derive(Clone, Default)]
pub struct AssetLoaderParameters {
    pub loaded_callback: Option<LoadedCallback>,
}

impl AssetLoaderParameters {
    pub fn new() -> Self {
        AssetLoaderParameters { loaded_callback: None }
    }

    /// `new AssetLoaderParameters(LoadedCallback loadedCallback)`
    pub fn with_callback(loaded_callback: LoadedCallback) -> Self {
        AssetLoaderParameters { loaded_callback: Some(loaded_callback) }
    }
}

/// An `AssetLoaderParameters` object or one of its subclasses.
pub trait AssetParams: Any {
    fn base(&self) -> &AssetLoaderParameters;
    fn as_any(&self) -> &dyn Any;

    /// `this instanceof TextureParameter` (a Java subclass of `TextureParameter` returns its embedded superclass part)
    fn as_texture_parameter(&self) -> Option<&super::loaders::texture_loader::TextureParameter> {
        None
    }
}

impl AssetParams for AssetLoaderParameters {
    fn base(&self) -> &AssetLoaderParameters {
        self
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub type ParamsRef = Rc<dyn AssetParams>;
