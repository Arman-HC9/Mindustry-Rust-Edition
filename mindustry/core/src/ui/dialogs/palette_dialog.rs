// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/PaletteDialog.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::scene::ui::dialog::Dialog;
use arc_core::scene::ui::image_button::ImageButton;

use crate::gen_::Tex;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `PaletteDialog`
pub struct PaletteDialog {
    pub dialog: Rc<Dialog>,
    cons: Rc<RefCell<Option<Rc<dyn Fn(Color)>>>>,
}

impl PaletteDialog {
    /// `new PaletteDialog()`
    pub fn new() -> PaletteDialog {
        let dialog = Dialog::new("");
        let cons: Rc<RefCell<Option<Rc<dyn Fn(Color)>>>> = Rc::new(RefCell::new(None));
        let (w, c) = (Rc::downgrade(&dialog), cons.clone());
        dialog.cont.table_cons(|table| {
            for (i, color) in Vars::playerColors.iter().copied().enumerate() {
                let (w, c) = (w.clone(), c.clone());
                let button: Rc<ImageButton> = table
                    .button_icon_style_size(Some(Tex::whiteui()), Styles::square_togglei(), 34.0, Rc::new(move || {
                        let __tmp = c.borrow().clone();
                        if let Some(cb) = __tmp {
                            cb(color);
                        }
                        if let Some(d) = w.upgrade() {
                            d.hide();
                        }
                    }))
                    .size(48.0)
                    .get();
                button.set_checked(*Vars::player().color() == color);
                let mut style = (*button.get_style()).clone();
                style.image_up_color = Some(color);
                button.set_style(Rc::new(style));

                if i % 4 == 3 {
                    table.row();
                }
            }
        });

        dialog.close_on_back();
        PaletteDialog { dialog, cons }
    }

    /// `show(Cons<Color> cons)`
    pub fn show(&self, cons: Rc<dyn Fn(Color)>) {
        *self.cons.borrow_mut() = Some(cons);
        self.dialog.show();
    }
}

impl Default for PaletteDialog {
    fn default() -> Self {
        Self::new()
    }
}
