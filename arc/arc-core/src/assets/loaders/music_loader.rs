// port of: Arc-160.8/arc-core/src/arc/assets/loaders/MusicLoader.java

//! `AssetLoader` for `Music` instances. The Music instance is loaded synchronously.
//! @author mzechner
//!
//! Port notes: music tracks are `Arc<Music>`; the asset is an `Rc<Arc<Music>>` (`get_typed::<Arc<Music>>`).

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
use crate::audio::music::Music;
use crate::core::Core;
use crate::files::fi::Fi;
use crate::struct_::seq::Seq;
use crate::util::log::Log;

impl Asset for Arc<Music> {
    const NAME: &'static str = "arc.audio.Music";
    const SIMPLE_NAME: &'static str = "Music";

    fn dispose_fn() -> Option<fn(&dyn Any)> {
        Some(|a| a.downcast_ref::<Arc<Music>>().unwrap().dispose())
    }
}

#[derive(Default)]
pub struct MusicParameter {
    pub base: AssetLoaderParameters,
    /// Music instance to load the music into.
    pub music: Option<Arc<Music>>,
}

impl MusicParameter {
    pub fn new() -> Self {
        Self::default()
    }

    /// `MusicParameter(@Nullable Music music)`
    pub fn new_music(music: Option<Arc<Music>>) -> Self {
        MusicParameter { base: AssetLoaderParameters::new(), music }
    }

    /// `MusicParameter(LoadedCallback loadedCallback)`
    pub fn new_callback(loaded_callback: LoadedCallback) -> Self {
        MusicParameter { base: AssetLoaderParameters::with_callback(loaded_callback), music: None }
    }
}

impl AssetParams for MusicParameter {
    fn base(&self) -> &AssetLoaderParameters {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub struct MusicLoader {
    resolver: FileHandleResolver,
    music: Option<Arc<Music>>,
}

impl MusicLoader {
    pub fn new(resolver: FileHandleResolver) -> Self {
        MusicLoader { resolver, music: None }
    }

    /// Returns the `Music` instance currently loaded by this `MusicLoader`.
    /// @return the currently loaded `Music`, otherwise `null` if no `Music` has been loaded yet.
    pub fn get_loaded_music(&self) -> Option<&Arc<Music>> {
        self.music.as_ref()
    }
}

impl AssetLoader for MusicLoader {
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

impl AsynchronousAssetLoader for MusicLoader {
    fn load_async(&mut self, _manager: &mut AssetManager, _file_name: &str, file: &Fi, parameter: Option<&ParamsRef>) {
        match parameter.and_then(|p| p.as_any().downcast_ref::<MusicParameter>()).and_then(|p| p.music.clone()) {
            Some(music) => {
                if let Err(e) = music.load(file) {
                    Log::err_throwable(&e);
                }
                self.music = Some(music);
            }
            None => self.music = Some(Core::audio().new_music(file)),
        }
    }

    fn load_sync(&mut self, _manager: &mut AssetManager, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) -> AssetRef {
        let music = self.music.take().unwrap_or_else(|| panic!("NullPointerException: no music"));
        Rc::new(music)
    }
}
