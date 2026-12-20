// port of: Arc-160.8/arc-core/src/arc/assets/loaders/SoundLoader.java

//! `AssetLoader` to load `Sound` instances.
//! @author mzechner
//!
//! Port notes: sounds are `Arc<Sound>` (shared with worker threads); the asset is an `Rc<Arc<Sound>>`
//! (`get_typed::<Arc<Sound>>`).

use std::any::Any;
use std::rc::Rc;
use std::sync::Arc;

use super::asset_loader::AssetLoader;
use super::asynchronous_asset_loader::AsynchronousAssetLoader;
use super::file_handle_resolver::FileHandleResolver;
use crate::assets::asset_descriptor::{Asset, AssetDescriptorRef, AssetRef};
use crate::assets::asset_loader_parameters::{AssetLoaderParameters, AssetParams, LoadedCallback, ParamsRef};
use crate::assets::asset_manager::AssetManager;
use crate::audio::audio_source::AudioSource;
use crate::audio::sound::Sound;
use crate::core::Core;
use crate::files::fi::Fi;
use crate::struct_::seq::Seq;

impl Asset for Arc<Sound> {
    const NAME: &'static str = "arc.audio.Sound";
    const SIMPLE_NAME: &'static str = "Sound";

    fn dispose_fn() -> Option<fn(&dyn Any)> {
        Some(|a| a.downcast_ref::<Arc<Sound>>().unwrap().dispose())
    }
}

#[derive(Default)]
pub struct SoundParameter {
    pub base: AssetLoaderParameters,
    /// Sound instance to load the file into. (Optional)
    pub sound: Option<Arc<Sound>>,
}

impl SoundParameter {
    pub fn new() -> Self {
        Self::default()
    }

    /// `SoundParameter(@Nullable Sound sound)`
    pub fn new_sound(sound: Option<Arc<Sound>>) -> Self {
        SoundParameter { base: AssetLoaderParameters::new(), sound }
    }

    /// `SoundParameter(LoadedCallback loadedCallback)`
    pub fn new_callback(loaded_callback: LoadedCallback) -> Self {
        SoundParameter { base: AssetLoaderParameters::with_callback(loaded_callback), sound: None }
    }
}

impl AssetParams for SoundParameter {
    fn base(&self) -> &AssetLoaderParameters {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub struct SoundLoader {
    resolver: FileHandleResolver,
    sound: Option<Arc<Sound>>,
}

impl SoundLoader {
    pub fn new(resolver: FileHandleResolver) -> Self {
        SoundLoader { resolver, sound: None }
    }

    /// Returns the `Sound` instance currently loaded by this `SoundLoader`.
    /// @return the currently loaded `Sound`, otherwise `null` if no `Sound` has been loaded yet.
    pub fn get_loaded_sound(&self) -> Option<&Arc<Sound>> {
        self.sound.as_ref()
    }
}

impl AssetLoader for SoundLoader {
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

impl AsynchronousAssetLoader for SoundLoader {
    fn load_async(&mut self, _manager: &mut AssetManager, _file_name: &str, file: &Fi, parameter: Option<&ParamsRef>) {
        match parameter.and_then(|p| p.as_any().downcast_ref::<SoundParameter>()).and_then(|p| p.sound.clone()) {
            Some(sound) => {
                sound.load_file(file);
                self.sound = Some(sound);
            }
            None => self.sound = Some(Core::audio().new_sound(file)),
        }
    }

    fn load_sync(&mut self, _manager: &mut AssetManager, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) -> AssetRef {
        let sound = self.sound.take().unwrap_or_else(|| panic!("NullPointerException: no sound"));
        Rc::new(sound)
    }
}
