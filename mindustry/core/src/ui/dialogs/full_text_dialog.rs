// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/FullTextDialog.java

use std::rc::Rc;

use arc_core::scene::element::ElementExt;

use arc_core::util::align::Align;

use crate::ui::dialogs::base_dialog::BaseDialog;

/// `FullTextDialog`
pub struct FullTextDialog {
    pub dialog: Rc<BaseDialog>,
}

impl FullTextDialog {
    /// `new FullTextDialog()`
    pub fn new() -> FullTextDialog {
        let dialog = BaseDialog::new("");
        dialog.should_pause.set(true);
        dialog.add_close_button();
        FullTextDialog { dialog }
    }

    /// `show(String titleText, String text)`
    pub fn show(&self, title_text: &str, text: &str) {
        let d = &self.dialog;
        d.title.set_text(title_text);
        d.cont.clear();
        d.cont.add_str(text).grow().wrap().label_align(Align::center);

        d.show();
    }
}

impl Default for FullTextDialog {
    fn default() -> Self {
        Self::new()
    }
}
