// port of: Mindustry-160.8/core/src/mindustry/mod/DataAudioLoader.java

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use arc_core::assets::asset_descriptor::AssetType;
use arc_core::audio::audio_source::AudioSource;
use arc_core::audio::music::Music;
use arc_core::audio::sound::Sound;
use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::util::log::Log;

use crate::mod_::data::data_asset::DataAssetRef;
use crate::vars::Vars;

const SOUND_ID_OFFSET: i32 = 100_000;
pub const PREFIX: &str = "dp-";

/// `DataAudioLoader`
#[derive(Default)]
pub struct DataAudioLoader {
    loaded_sounds: Vec<Arc<Sound>>,
    loaded_music: Vec<Arc<Music>>,
    registered: HashSet<String>,
    file_to_name: HashMap<String, String>,
}

impl DataAudioLoader {
    pub fn new() -> DataAudioLoader {
        DataAudioLoader::default()
    }

    /// `load(Seq<SoundAsset> sounds, Seq<MusicAsset> musics)`
    pub fn load(&mut self, sounds: &[DataAssetRef], musics: &[DataAssetRef]) {
        let mut next_sound_id = SOUND_ID_OFFSET + 1;

        for asset in sounds {
            let (name, file) = {
                let a = asset.borrow();
                (a.base().name.clone(), a.base().get_cache_file())
            };
            let real_name = format!("{PREFIX}{}", name.replace(' ', "_"));
            if self.registered.contains(&real_name) {
                Log::warn("Duplicate audio file: @", &[&name]);
                continue;
            }

            //large sounds become streams, standard ones don't
            let sound = Arc::new(match &file {
                Some(f) if !Vars::headless() => {
                    if f.length() > 100_000 {
                        Sound::create_stream(f)
                    } else {
                        Sound::create_lazy(f)
                    }
                }
                _ => Sound::new(),
            });
            self.loaded_sounds.push(sound.clone());

            crate::gen_::Sounds::register_sound(sound.clone(), next_sound_id);
            next_sound_id += 1;

            if Vars::headless() || !Core::audio().initialized() || sound.file.read().unwrap().is_none() {
                continue;
            }

            Vars::logic_vars().put(&format!("@sfx-{real_name}"), (next_sound_id - 1) as f64);

            Core::assets().add_asset(&real_name, AssetType::of::<Arc<Sound>>(), Rc::new(sound.clone()));
            self.registered.insert(real_name.clone());
            self.file_to_name.insert(file.unwrap().path(), real_name);
        }

        for asset in musics {
            let (name, file) = {
                let a = asset.borrow();
                (a.base().name.clone(), a.base().get_cache_file())
            };
            let real_name = format!("{PREFIX}{}", name.replace(' ', "_"));
            if self.registered.contains(&real_name) {
                Log::warn("Duplicate audio file: @", &[&name]);
                continue;
            }
            let music = Arc::new(match &file {
                Some(f) if !Vars::headless() => Music::create(f),
                _ => Music::new(),
            });
            self.loaded_music.push(music.clone());

            if Vars::headless() || !Core::audio().initialized() || music.file.read().unwrap().is_none() {
                continue;
            }

            Core::assets().add_asset(&real_name, AssetType::of::<Arc<Music>>(), Rc::new(music.clone()));
            self.registered.insert(real_name.clone());
            self.file_to_name.insert(file.unwrap().path(), real_name);
        }
    }

    /// @return proper extension-less audio name of the specified cached file, including prefix
    /// `getName(Fi file)`
    pub fn get_name(&self, file: &Fi) -> Option<String> {
        self.file_to_name.get(&file.path()).cloned()
    }

    /// `unload()`
    pub fn unload(&mut self) {
        for sound in &self.loaded_sounds {
            sound.dispose();
            crate::gen_::Sounds::unregister_sound(sound);
        }

        for music in &self.loaded_music {
            music.dispose();
        }

        if !Vars::headless() {
            for reg in &self.registered {
                Vars::logic_vars().remove(&format!("@sfx-{reg}"));
                //unloading shouldn't throw an error, but ignore it just in case
                let _ = arc_core::rt::throwable::try_catch(|| Core::assets().unload(reg));
            }
        }

        self.loaded_sounds.clear();
        self.loaded_music.clear();
        self.registered.clear();
        self.file_to_name.clear();
    }
}
