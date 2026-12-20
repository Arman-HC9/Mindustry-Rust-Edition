// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/DiscordDialog.java

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::scene::ui::dialog::Dialog;

use crate::gen_::{Icon, Tex};
use crate::graphics::pal::Pal;
use crate::vars::Vars;

/// `DiscordDialog`
pub struct DiscordDialog {
    pub dialog: Rc<Dialog>,
}

impl DiscordDialog {
    /// `new DiscordDialog()`
    pub fn new() -> DiscordDialog {
        let dialog = Dialog::new("");

        let h = 70.0f32;

        dialog.cont.margin(12.0);

        let color = Color::value_of("7289da");

        dialog.cont.table_cons(|t| {
            t.background(Some(Tex::button()));
            t.margin(0.0);

            t.table_cons(|img| {
                img.image_color(Some(Tex::whiteui()), color).height(h - 5.0).width(40.0);
                img.row();
                let mut c2 = color.cpy();
                c2.mul_rgba(0.8, 0.8, 0.8, 1.0);
                img.image_color(Some(Tex::whiteui()), c2).height(5.0).width(40.0);
            })
            .expand_y();

            t.table_cons(|i| {
                i.image(Some(Icon::discord()));
            })
            .size(h)
            .left();

            t.add_str("@discord").color(&Pal::accent).grow_x().pad_left(10.0);
        })
        .size_wh(520.0, h)
        .pad(10.0);

        dialog.buttons.defaults().size_wh(170.0, 50.0);

        let w = Rc::downgrade(&dialog);
        dialog.buttons.button_image("@back", Icon::left(), Rc::new(move || {
            if let Some(d) = w.upgrade() {
                d.hide();
            }
        }));
        dialog.buttons.button_image("@copylink", Icon::copy(), Rc::new(|| {
            Core::app().set_clipboard_text(Vars::discordURL);
            Vars::ui().show_info_fade("@copied");
        }));
        dialog.buttons.button_image("@openlink", Icon::discord(), Rc::new(|| {
            if !Core::app().open_uri(Vars::discordURL) {
                Vars::ui().show_error_message("@linkfail");
                Core::app().set_clipboard_text(Vars::discordURL);
            }
        }));

        DiscordDialog { dialog }
    }
}

impl Default for DiscordDialog {
    fn default() -> Self {
        Self::new()
    }
}
