// port of: Arc-160.8/extensions/freetype/src/arc/freetype/FreeTypeFontGeneratorLoader.java

//! Makes `FreeTypeFontGenerator` managable via `AssetManager`.
//!
//! Do `assetManager.setLoader(FreeTypeFontGenerator.class, new FreeTypeFontGeneratorLoader(new InternalFileHandleResolver()))`
//! to register it.
//! @author Daniel Holderbaum

use std::any::Any;

use arc_core::assets::asset_descriptor::{Asset, AssetDescriptorRef, AssetRef};
use arc_core::assets::asset_loader_parameters::{AssetLoaderParameters, AssetParams, ParamsRef};
use arc_core::assets::asset_manager::AssetManager;
use arc_core::assets::loaders::asset_loader::AssetLoader;
use arc_core::assets::loaders::file_handle_resolver::FileHandleResolver;
use arc_core::assets::loaders::synchronous_asset_loader::SynchronousAssetLoader;
use arc_core::files::fi::Fi;
use arc_core::struct_::seq::Seq;

use super::free_type_font_generator::FreeTypeFontGenerator;

impl Asset for FreeTypeFontGenerator {
    const NAME: &'static str = "arc.freetype.FreeTypeFontGenerator";
    const SIMPLE_NAME: &'static str = "FreeTypeFontGenerator";

    fn dispose_fn() -> Option<fn(&dyn Any)> {
        Some(|a| a.downcast_ref::<FreeTypeFontGenerator>().unwrap().dispose())
    }
}

pub struct FreeTypeFontGeneratorLoader {
    resolver: FileHandleResolver,
}

impl FreeTypeFontGeneratorLoader {
    pub fn new(resolver: FileHandleResolver) -> Self {
        FreeTypeFontGeneratorLoader { resolver }
    }
}

impl AssetLoader for FreeTypeFontGeneratorLoader {
    fn resolver(&self) -> &FileHandleResolver {
        &self.resolver
    }

    fn get_dependencies(&mut self, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) -> Option<Seq<AssetDescriptorRef>> {
        None
    }

    fn as_sync(&mut self) -> Option<&mut dyn SynchronousAssetLoader> {
        Some(self)
    }
}

impl SynchronousAssetLoader for FreeTypeFontGeneratorLoader {
    fn load(&mut self, _asset_manager: &mut AssetManager, _file_name: &str, file: &Fi, _parameter: Option<&ParamsRef>) -> AssetRef {
        if file.extension() == "gen" {
            FreeTypeFontGenerator::new(&file.sibling(&file.name_without_extension()))
        } else {
            FreeTypeFontGenerator::new(file)
        }
    }
}

#[derive(Default)]
pub struct FreeTypeFontGeneratorParameters {
    pub base: AssetLoaderParameters,
}

impl AssetParams for FreeTypeFontGeneratorParameters {
    fn base(&self) -> &AssetLoaderParameters {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
