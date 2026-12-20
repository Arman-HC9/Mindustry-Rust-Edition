// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/AdminsDialog.java

use std::rc::Rc;

use arc_core::scene::element::ElementExt;

use arc_core::core::Core;
use arc_core::rt::message_format::FmtArg;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;

use crate::gen_::{Groups, Icon, Tex};
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::vars::Vars;

/// `AdminsDialog`
pub struct AdminsDialog {
    pub dialog: Rc<BaseDialog>,
}

impl AdminsDialog {
    /// `new AdminsDialog()`
    pub fn new() -> AdminsDialog {
        let dialog = BaseDialog::new("@server.admins");

        dialog.add_close_button();

        Self::setup(&dialog);
        let w = Rc::downgrade(&dialog);
        dialog.shown(Rc::new(move || {
            if let Some(d) = w.upgrade() {
                Self::setup(&d);
            }
        }));
        AdminsDialog { dialog }
    }

    /// `setup()`
    fn setup(dialog: &Rc<BaseDialog>) {
        dialog.cont.clear();

        let (w, h) = (400.0f32, 80.0f32);

        let table = Table::create();

        let pane = ScrollPane::new(Some(table.clone()));
        pane.set_fade_scroll_bars(false);

        let admins = Vars::net_server().admins().get_admins();
        if admins.is_empty() {
            table.add_str("@server.admins.none");
        }

        for info in admins {
            let res = Table::create_background(Some(Tex::button()));
            res.margin(14.0);

            res.label_wrap(&format!("[lightgray]{}", info.borrow().last_name)).width(w - h - 24.0);
            res.add_empty().grow_x();
            let (weak, id, name) = (Rc::downgrade(dialog), info.borrow().id.clone(), info.borrow().last_name.clone());
            res.button_icon(Some(Icon::cancel()), Some(Rc::new(move || {
                let (weak, id) = (weak.clone(), id.clone());
                let text = Core::bundle().format("@confirmunadmin", &[FmtArg::Str(name.clone())]);
                Vars::ui().show_confirm("@confirm", &text, Rc::new(move || {
                    Vars::net_server().admins().un_admin_player(&id);
                    Groups::player().each(|player| {
                        if !player.is_local() && player.uuid() == id {
                            player.set_admin(false);
                        }
                    });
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

impl Default for AdminsDialog {
    fn default() -> Self {
        Self::new()
    }
}
