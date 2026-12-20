// port of: Mindustry-160.8/core/src/mindustry/io/versions/Save12.java

use std::io;

use arc_core::events::Events;
use arc_core::rt::jio::DataInput;

use crate::game::event_type::DataPatchLoadEvent;
use crate::io::save_file_reader::SaveFileReaderT;
use crate::io::save_read_state::SaveReadState;
use crate::io::save_version::SaveVersionT;
use crate::mod_::data::image_asset::ImageAsset;
use crate::mod_::data::patch_asset::PatchAsset;
use crate::mod_::data_manager::DataManager;
use crate::vars::Vars;

/// Changes data patches to be read before content, and adds support for more complex data patch IO.
/// `Save12`
pub struct Save12;

impl SaveFileReaderT for Save12 {}

impl SaveVersionT for Save12 {
    fn version(&self) -> i32 {
        12
    }

    fn read_data_patches(&self, stream: &mut dyn DataInput, _save_state: &mut SaveReadState) -> io::Result<()> {
        stream.read_int()?; // version - ignored for now

        let mut assets = Vec::new();

        let patch_amount = stream.read_int()?;
        for _ in 0..patch_amount {
            let len = stream.read_int()?;
            let mut bytes = vec![0u8; len as usize];
            stream.read_fully(&mut bytes)?;
            assets.push(DataManager::wrap(PatchAsset::new(&String::from_utf8_lossy(&bytes))));
        }

        let image_amount = stream.read_int()?;
        for _ in 0..image_amount {
            let name = stream.read_utf()?;
            // width/height ignored
            stream.read_short()?;
            stream.read_short()?;
            let mut bytes = vec![0u8; stream.read_int()? as usize];
            stream.read_fully(&mut bytes)?;
            assets.push(DataManager::wrap(ImageAsset::new(&name, &Vars::asset_cache().add(&bytes))));
        }

        let event = DataPatchLoadEvent { assets: std::cell::RefCell::new(assets) };
        Events::fire(&event);

        Vars::state().data.load(event.assets.into_inner());
        Ok(())
    }
}
