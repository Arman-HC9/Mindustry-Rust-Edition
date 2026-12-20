// port of: Mindustry-160.8/core/src/mindustry/io/versions/Save11.java

use std::cell::RefCell;
use std::io;

use arc_core::events::Events;
use arc_core::rt::jio::DataInput;

use crate::game::event_type::DataPatchLoadEvent;
use crate::io::save_file_reader::SaveFileReaderT;
use crate::io::save_read_state::SaveReadState;
use crate::io::save_version::SaveVersionT;
use crate::mod_::data::patch_asset::PatchAsset;
use crate::mod_::data_manager::DataManager;
use crate::vars::Vars;

/// Adds patches in content header. Unlike >= 12, this version has patches before the content header.
/// `Save11`
pub struct Save11;

impl SaveFileReaderT for Save11 {}

impl SaveVersionT for Save11 {
    fn version(&self) -> i32 {
        11
    }

    fn read(&self, stream: &mut dyn DataInput, save_state: &mut SaveReadState) -> io::Result<()> {
        let state_cell = RefCell::new(save_state);
        self.read_region("meta", stream, &mut |in_| self.read_meta(in_, &mut state_cell.borrow_mut()))?;
        self.read_region("content", stream, &mut |in_| self.read_content_header(in_))?;

        let result = (|| -> io::Result<()> {
            self.read_region("patches", stream, &mut |in_| self.read_data_patches(in_, &mut state_cell.borrow_mut()))?;
            self.read_region("map", stream, &mut |in_| self.read_map(in_, &mut state_cell.borrow_mut()))?;
            self.read_region("entities", stream, &mut |in_| self.read_entities(in_, &mut state_cell.borrow_mut()))?;
            self.read_region("markers", stream, &mut |in_| self.read_markers(in_))?;
            self.read_region("custom", stream, &mut |in_| self.read_custom_chunks(in_))
        })();
        Vars::content().set_temporary_mapper(None);
        result
    }

    // old, simplified string-only data patches
    fn read_data_patches(&self, stream: &mut dyn DataInput, _save_state: &mut SaveReadState) -> io::Result<()> {
        let mut assets = Vec::new();

        let amount = stream.read_unsigned_byte()?;
        for _ in 0..amount {
            let len = stream.read_int()?;
            let mut bytes = vec![0u8; len as usize];
            stream.read_fully(&mut bytes)?;
            assets.push(DataManager::wrap(PatchAsset::new(&String::from_utf8_lossy(&bytes))));
        }

        let event = DataPatchLoadEvent { assets: std::cell::RefCell::new(assets) };
        Events::fire(&event);

        Vars::state().data.load(event.assets.into_inner());
        Ok(())
    }
}
