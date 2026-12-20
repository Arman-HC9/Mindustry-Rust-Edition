// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/CustomGameDialog.java

use std::rc::Rc;

use crate::ui::dialogs::map_list_dialog::MapListDialog;
use crate::ui::dialogs::map_play_dialog::MapPlayDialog;

/// `CustomGameDialog`
pub struct CustomGameDialog {
    pub list: MapListDialog,
    pub play: Rc<MapPlayDialog>,
}

impl CustomGameDialog {
    /// `new CustomGameDialog()`
    pub fn new() -> CustomGameDialog {
        let play = Rc::new(MapPlayDialog::new());
        let p2 = play.clone();
        let list = MapListDialog::new("@customgame", false, Rc::new(move |map| p2.show(map)));
        CustomGameDialog { list, play }
    }

    /// `show()`
    pub fn show(&self) {
        self.list.show();
    }

    /// `hide()`
    pub fn hide(&self) {
        self.list.hide();
    }
}

impl Default for CustomGameDialog {
    fn default() -> Self {
        Self::new()
    }
}
