// port of: Mindustry-160.8/core/src/mindustry/io/SavePreviewLoader.java

use std::rc::Rc;

use arc_core::assets::asset_descriptor::AssetDescriptorRef;
use arc_core::assets::asset_loader_parameters::ParamsRef;
use arc_core::assets::asset_manager::AssetManager;
use arc_core::assets::loaders::asset_loader::AssetLoader;
use arc_core::assets::loaders::asynchronous_asset_loader::AsynchronousAssetLoader;
use arc_core::assets::asset_descriptor::AssetRef;
use arc_core::assets::loaders::file_handle_resolver::FileHandleResolver;
use arc_core::assets::loaders::texture_loader::TextureLoader;
use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::struct_::seq::Seq;

/// `SavePreviewLoader`
pub struct SavePreviewLoader {
    base: TextureLoader,
}

impl SavePreviewLoader {
    /// `new SavePreviewLoader()`
    pub fn new() -> SavePreviewLoader {
        let resolver: FileHandleResolver = Rc::new(|p: &str| Core::files().absolute(p));
        SavePreviewLoader { base: TextureLoader::new(resolver) }
    }
}

impl Default for SavePreviewLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl AssetLoader for SavePreviewLoader {
    fn resolver(&self) -> &FileHandleResolver {
        self.base.resolver()
    }

    fn get_dependencies(&mut self, file_name: &str, file: &Fi, parameter: Option<&ParamsRef>) -> Option<Seq<AssetDescriptorRef>> {
        self.base.get_dependencies(file_name, file, parameter)
    }

    fn as_async(&mut self) -> Option<&mut dyn AsynchronousAssetLoader> {
        Some(self)
    }
}

impl AsynchronousAssetLoader for SavePreviewLoader {
    fn load_async(&mut self, manager: &mut AssetManager, file_name: &str, file: &Fi, parameter: Option<&ParamsRef>) {
        let sibling = file.sibling(&file.name_without_extension());
        let r = arc_core::rt::throwable::try_catch(std::panic::AssertUnwindSafe(|| self.base.load_async(manager, file_name, &sibling, parameter)));
        if let Err(e) = r {
            eprintln!("{e:?}");
            file.sibling(&file.name_without_extension()).delete();
        }
    }

    fn load_sync(&mut self, manager: &mut AssetManager, file_name: &str, file: &Fi, parameter: Option<&ParamsRef>) -> AssetRef {
        self.base.load_sync(manager, file_name, file, parameter)
    }
}
