// port of: Arc-160.8/extensions/freetype/src/arc/freetype/FreetypeFontLoader.java

//! Creates `Font` instances from FreeType font files. Requires a `FreeTypeFontLoaderParameter` to be passed to
//! `AssetManager#load(String, Class, AssetLoaderParameters)` which specifies the name of the TTF file as well the parameters
//! used to generate the BitmapFont (size, characters, etc.)
//!
//! Port notes: the parameters are shared (`Rc`) and generation updates them (`kerning`), so `font_parameters` is a
//! `RefCell`.

use std::any::Any;
use std::cell::RefCell;

use arc_core::assets::asset_descriptor::{AssetDescriptor, AssetDescriptorRef, AssetRef, AssetType};
use arc_core::assets::asset_loader_parameters::{AssetLoaderParameters, AssetParams, ParamsRef};
use arc_core::assets::asset_manager::AssetManager;
use arc_core::assets::loaders::asset_loader::AssetLoader;
use arc_core::assets::loaders::asynchronous_asset_loader::AsynchronousAssetLoader;
use arc_core::assets::loaders::file_handle_resolver::FileHandleResolver;
use arc_core::files::fi::Fi;
use arc_core::struct_::seq::Seq;

use super::free_type_font_generator::{FreeTypeFontGenerator, FreeTypeFontParameter};

pub struct FreetypeFontLoader {
    resolver: FileHandleResolver,
}

impl FreetypeFontLoader {
    pub fn new(resolver: FileHandleResolver) -> Self {
        FreetypeFontLoader { resolver }
    }

    fn param(parameter: Option<&ParamsRef>) -> &FreeTypeFontLoaderParameter {
        parameter
            .and_then(|p| p.as_any().downcast_ref::<FreeTypeFontLoaderParameter>())
            .unwrap_or_else(|| panic!("RuntimeException: FreetypeFontParameter must be set in AssetManager#load to point at a TTF file!"))
    }
}

impl AssetLoader for FreetypeFontLoader {
    fn resolver(&self) -> &FileHandleResolver {
        &self.resolver
    }

    fn get_dependencies(&mut self, _file_name: &str, _file: &Fi, parameter: Option<&ParamsRef>) -> Option<Seq<AssetDescriptorRef>> {
        let parameter = parameter
            .and_then(|p| p.as_any().downcast_ref::<FreeTypeFontLoaderParameter>())
            .unwrap_or_else(|| panic!("NullPointerException: parameter is null"));
        let mut deps = Seq::new();
        deps.add(AssetDescriptor::new(&format!("{}.gen", parameter.font_file_name), AssetType::of::<FreeTypeFontGenerator>()).into_ref());
        Some(deps)
    }

    fn as_async(&mut self) -> Option<&mut dyn AsynchronousAssetLoader> {
        Some(self)
    }
}

impl AsynchronousAssetLoader for FreetypeFontLoader {
    fn load_async(&mut self, _manager: &mut AssetManager, _file_name: &str, _file: &Fi, parameter: Option<&ParamsRef>) {
        Self::param(parameter);
    }

    fn load_sync(&mut self, manager: &mut AssetManager, _file_name: &str, _file: &Fi, parameter: Option<&ParamsRef>) -> AssetRef {
        let parameter = Self::param(parameter);
        let generator = manager.get_typed::<FreeTypeFontGenerator>(&format!("{}.gen", parameter.font_file_name));
        generator.generate_font(&mut parameter.font_parameters.borrow_mut())
    }
}

pub struct FreeTypeFontLoaderParameter {
    pub base: AssetLoaderParameters,
    /// the name of the TTF file to be used to load the font
    pub font_file_name: String,
    /// the parameters used to generate the font, e.g. size, characters, etc.
    pub font_parameters: RefCell<FreeTypeFontParameter>,
}

impl Default for FreeTypeFontLoaderParameter {
    fn default() -> Self {
        FreeTypeFontLoaderParameter { base: AssetLoaderParameters::new(), font_file_name: String::new(), font_parameters: RefCell::new(FreeTypeFontParameter::default()) }
    }
}

impl FreeTypeFontLoaderParameter {
    pub fn new(font_file_name: &str, font_parameters: FreeTypeFontParameter) -> Self {
        FreeTypeFontLoaderParameter { base: AssetLoaderParameters::new(), font_file_name: font_file_name.to_string(), font_parameters: RefCell::new(font_parameters) }
    }
}

impl AssetParams for FreeTypeFontLoaderParameter {
    fn base(&self) -> &AssetLoaderParameters {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
