// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/BansDialog.java

use std::rc::Rc;

use arc_core::scene::element::ElementExt;

use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;

use crate::gen_::{Icon, Tex};
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::vars::Vars;

/// `BansDialog`
pub struct BansDialog {
    pub dialog: Rc<BaseDialog>,
}

impl BansDialog {
    /// `new BansDialog()`
    pub fn new() -> BansDialog {
        let dialog = BaseDialog::new("@server.bans");

        dialog.add_close_button();

        Self::setup(&dialog);

        let w = Rc::downgrade(&dialog);
        dialog.shown(Rc::new(move || {
            if let Some(d) = w.upgrade() {
                Self::setup(&d);
            }
        }));
        BansDialog { dialog }
    }

    /// `setup()`
    fn setup(dialog: &Rc<BaseDialog>) {
        dialog.cont.clear();

        let (w, h) = (400.0f32, 80.0f32);

        let table = Table::create();

        let pane = ScrollPane::new(Some(table.clone()));
        pane.set_fade_scroll_bars(false);

        let banned = Vars::net_server().admins().get_banned();
        if banned.is_empty() {
            table.add_str("@server.bans.none");
        }

        for info in banned {
            let res = Table::create_background(Some(Tex::button()));
            res.margin(14.0);

            {
                let i = info.borrow();
                res.label_wrap(&format!("IP: [lightgray]{}\n[]Name: [lightgray]{}", i.last_ip, i.last_name)).width(w - h - 24.0);
            }
            res.add_empty().grow_x();
            let (weak, id) = (Rc::downgrade(dialog), info.borrow().id.clone());
            res.button_icon(Some(Icon::cancel()), Some(Rc::new(move || {
                let (weak, id) = (weak.clone(), id.clone());
                Vars::ui().show_confirm("@confirm", "@confirmunban", Rc::new(move || {
                    Vars::net_server().admins().unban_player_id(&id);
                    if let Some(d) = weak.upgrade() {
                        Self::setup(&d);
                    }
                }));
            }))).size(h).pad(-14.0);

            table.add(res).width(w).height(h);
            table.row();
        }

        dialog.cont.add(pane);
    }
}

impl Default for BansDialog {
    fn default() -> Self {
        Self::new()
    }
}
