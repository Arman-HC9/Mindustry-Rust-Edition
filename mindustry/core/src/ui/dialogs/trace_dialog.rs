// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/TraceDialog.java

use std::rc::Rc;

use arc_core::scene::element::ElementExt;

use arc_core::core::Core;
use arc_core::rt::message_format::FmtArg;
use arc_core::scene::ui::layout::table::Table;

use crate::gen_::{Icon, Playerc, Tex};
use crate::net::administration::TraceInfo;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `TraceDialog`
pub struct TraceDialog {
    pub dialog: Rc<BaseDialog>,
}

impl TraceDialog {
    /// `new TraceDialog()`
    pub fn new() -> TraceDialog {
        let dialog = BaseDialog::new("@trace");

        dialog.add_close_button();
        TraceDialog { dialog }
    }

    /// `show(Player player, TraceInfo info)`
    pub fn show(&self, player: &dyn Playerc, info: &TraceInfo) {
        let d = &self.dialog;
        d.cont.clear();

        let table = Table::create_background(Some(Tex::clear()));
        table.margin(14.0);
        table.defaults().pad(1.0);

        table.defaults().left();

        let style = Styles::emptyi();
        let s = 28.0f32;

        let name = player.name();
        let (ip, locale, uuid) = (info.ip.clone().unwrap_or_default(), info.locale.clone().unwrap_or_default(), info.uuid.clone().unwrap_or_default());
        let bundle = |key: &str, v: &str| Core::bundle().format(key, &[FmtArg::Str(v.to_string())]);
        let (l1, l2, l3, l4) = (bundle("trace.playername", &name), bundle("trace.ip", &ip), bundle("trace.language", &locale), bundle("trace.id", &uuid));
        table.table_cons(|c| {
            c.left().defaults().left();
            for (copy, label) in [(name.clone(), l1), (ip.clone(), l2), (locale.clone(), l3), (uuid.clone(), l4)] {
                c.button_icon_style(Icon::copySmall(), style.clone(), Rc::new(move || Self::copy(&copy))).size(s).pad_right(4.0);
                c.add_str(&label).row();
            }
        })
        .row();

        table.add_str(&Core::bundle().format("trace.modclient", &[FmtArg::Str(info.modded.to_string())])).row();
        table.add_str(&Core::bundle().format("trace.mobile", &[FmtArg::Str(info.mobile.to_string())])).row();
        table.add_str(&Core::bundle().format("trace.times.joined", &[FmtArg::Long(info.times_joined as i64)])).row();
        table.add_str(&Core::bundle().format("trace.times.kicked", &[FmtArg::Long(info.times_kicked as i64)])).row();

        for i in 0..2 {
            table.add_str(if i == 0 { "@trace.ips" } else { "@trace.names" }).row();
            let list = if i == 0 { &info.ips } else { &info.names };

            table
                .pane_cons(|t| {
                    t.left();
                    for val in list {
                        t.add_str(&format!("[lightgray]{}", val.clone().unwrap_or_else(|| "null".into()))).left().row();
                    }
                })
                .pad_left(20.0)
                .fill()
                .left()
                .row();
        }

        table.add_empty().pad(5.0);
        table.row();

        d.cont.add(table);

        d.show();
    }

    /// `copy(String content)`
    fn copy(content: &str) {
        Core::app().set_clipboard_text(content);
        Vars::ui().show_info_fade("@copied");
    }
}

impl Default for TraceDialog {
    fn default() -> Self {
        Self::new()
    }
}
