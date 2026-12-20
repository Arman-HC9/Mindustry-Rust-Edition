// port of: Mindustry-160.8/core/src/mindustry/io/versions/LegacyRegionSaveVersion.java

use std::cell::RefCell;
use std::io;

use arc_core::rt::jio::DataInput;

use crate::io::save_read_state::SaveReadState;
use crate::io::save_version::SaveVersionT;
use crate::vars::Vars;

/// `LegacyRegionSaveVersion` (this version does not read custom chunk data (<= 6)): its `read`
pub struct LegacyRegionSaveVersion;

impl LegacyRegionSaveVersion {
    /// `read(DataInputStream stream, CounterInputStream counter, SaveReadState saveState)`
    pub fn read(this: &dyn SaveVersionT, stream: &mut dyn DataInput, save_state: &mut SaveReadState) -> io::Result<()> {
        let state_cell = RefCell::new(save_state);
        this.read_region("meta", stream, &mut |in_| this.read_meta(in_, &mut state_cell.borrow_mut()))?;
        this.read_region("content", stream, &mut |in_| this.read_content_header(in_))?;

        let result = (|| -> io::Result<()> {
            this.read_region("map", stream, &mut |in_| this.read_map(in_, &mut state_cell.borrow_mut()))?;
            this.read_region("entities", stream, &mut |in_| this.read_entities(in_, &mut state_cell.borrow_mut()))
        })();
        Vars::content().set_temporary_mapper(None);
        result
    }
}
