// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/SaveDialog.java

//! Port notes: `SaveDialog extends LoadDialog` is the same struct built with `LoadKind::Save` (`addSetup`, `modifyButton` and
//! `save(slot)` live in `load_dialog.rs`, selected by the kind).

use crate::ui::dialogs::load_dialog::LoadDialog;

/// `SaveDialog`
pub type SaveDialog = LoadDialog;

/// `new SaveDialog()`
pub fn new_save_dialog() -> SaveDialog {
    LoadDialog::new_save()
}
