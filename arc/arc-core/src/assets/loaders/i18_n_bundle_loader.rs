// port of: Arc-160.8/arc-core/src/arc/assets/loaders/I18NBundleLoader.java

//! `AssetLoader` for `I18NBundle` instances. The I18NBundle is loaded asynchronously.
//!
//! Notice that you can't load two bundles with the same base name and different locale or encoding using the same
//! `AssetManager`. For example, if you try to load the 2 bundles below
//!
//! ```text
//! manager.load(&quot;i18n/message&quot;, I18NBundle.class, new I18NBundleParameter(Locale.ITALIAN));
//! manager.load(&quot;i18n/message&quot;, I18NBundle.class, new I18NBundleParameter(Locale.ENGLISH));
//! ```
//!
//! the English bundle won't be loaded because the asset manager thinks they are the same bundle in spite of the different
//! locale. To load the English bundle correctly you have to use another manager.
//! @author davebaol

use std::any::Any;
use std::rc::Rc;

use super::asset_loader::AssetLoader;
use super::asynchronous_asset_loader::AsynchronousAssetLoader;
use super::file_handle_resolver::FileHandleResolver;
use crate::assets::asset_descriptor::{Asset, AssetDescriptorRef, AssetRef};
use crate::assets::asset_loader_parameters::{AssetLoaderParameters, AssetParams, ParamsRef};
use crate::assets::asset_manager::AssetManager;
use crate::files::fi::Fi;
use crate::rt::locale::Locale;
use crate::struct_::seq::Seq;
use crate::util::i18_n_bundle::I18NBundle;

impl Asset for I18NBundle {
    const NAME: &'static str = "arc.util.I18NBundle";
    const SIMPLE_NAME: &'static str = "I18NBundle";
}

#[derive(Default)]
pub struct I18NBundleParameter {
    pub base: AssetLoaderParameters,
    pub locale: Option<Locale>,
    pub encoding: Option<String>,
}

impl I18NBundleParameter {
    pub fn new() -> Self {
        Self::default()
    }

    /// `I18NBundleParameter(Locale locale)`
    pub fn new_locale(locale: Option<Locale>) -> Self {
        Self::new_locale_encoding(locale, None)
    }

    /// `I18NBundleParameter(Locale locale, String encoding)`
    pub fn new_locale_encoding(locale: Option<Locale>, encoding: Option<String>) -> Self {
        I18NBundleParameter { base: AssetLoaderParameters::new(), locale, encoding }
    }
}

impl AssetParams for I18NBundleParameter {
    fn base(&self) -> &AssetLoaderParameters {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub struct I18NBundleLoader {
    resolver: FileHandleResolver,
    bundle: Option<I18NBundle>,
}

impl I18NBundleLoader {
    pub fn new(resolver: FileHandleResolver) -> Self {
        I18NBundleLoader { resolver, bundle: None }
    }
}

impl AssetLoader for I18NBundleLoader {
    fn resolver(&self) -> &FileHandleResolver {
        &self.resolver
    }

    fn get_dependencies(&mut self, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) -> Option<Seq<AssetDescriptorRef>> {
        None
    }

    fn as_async(&mut self) -> Option<&mut dyn AsynchronousAssetLoader> {
        Some(self)
    }
}

impl AsynchronousAssetLoader for I18NBundleLoader {
    fn load_async(&mut self, _manager: &mut AssetManager, _file_name: &str, file: &Fi, parameter: Option<&ParamsRef>) {
        self.bundle = None;
        let parameter = parameter.and_then(|p| p.as_any().downcast_ref::<I18NBundleParameter>());
        let (locale, encoding) = match parameter {
            None => (Locale::get_default(), None),
            Some(p) => (p.locale.clone().unwrap_or_else(Locale::get_default), p.encoding.clone()),
        };
        self.bundle = Some(match encoding {
            None => I18NBundle::create_bundle_locale(file, &locale),
            Some(encoding) => I18NBundle::create_bundle_locale_encoding(file, &locale, &encoding),
        });
    }

    fn load_sync(&mut self, _manager: &mut AssetManager, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) -> AssetRef {
        let bundle = self.bundle.take().unwrap_or_else(|| panic!("NullPointerException: no bundle"));
        Rc::new(bundle)
    }
}
