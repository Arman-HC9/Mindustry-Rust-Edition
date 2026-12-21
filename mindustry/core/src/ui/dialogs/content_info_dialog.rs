// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/ContentInfoDialog.java

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::input::key_code::KeyCode;
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::scaling::Scaling;

use crate::core::ui::UI;
use crate::ctype::unlockable_content::{UnlockableExt, UnlockableT};
use crate::gen_::Iconc;
use crate::graphics::pal::Pal;
use crate::input::binding::Binding;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;
use crate::world::meta::stats::Stats;

/// `ContentInfoDialog`
pub struct ContentInfoDialog {
    pub dialog: Rc<BaseDialog>,
}

impl ContentInfoDialog {
    /// `new ContentInfoDialog()`
    pub fn new() -> ContentInfoDialog {
        let dialog = BaseDialog::new("@info.title");

        dialog.add_close_button();

        let dw = Rc::downgrade(&dialog);
        dialog.key_down(move |key: KeyCode| {
            if Binding::block_info().value.get().key == Some(key) {
                let dw = dw.clone();
                arc_core::rt::main_post::post(move || {
                    if let Some(d) = dw.upgrade() {
                        d.hide();
                    }
                });
            }
        });

        ContentInfoDialog { dialog }
    }

    /// `show(UnlockableContent content)`
    pub fn show(&self, content: &'static dyn UnlockableT) {
        let dialog = &self.dialog;
        dialog.cont.clear();

        let table = Table::create();
        table.margin(10.0);

        // compute stats every time
        content.compute_stats();
        let stats_cell = &content.unlockable_part().stats;
        let use_categories = stats_cell.borrow().use_categories;
        // the stat map, copied out so that the stat values can build UI without holding the borrow
        let stat_map: Vec<(&'static crate::world::meta::stat_cat::StatCat, Vec<(&'static crate::world::meta::stat::Stat, Vec<crate::world::meta::stat_values::StatValueRef>)>)> = {
            let mut st = stats_cell.borrow_mut();
            let map = st.to_map();
            map.ordered_keys().iter().map(|cat| (*cat, map.get(cat).map(|m| m.ordered_keys().iter().map(|stat| (*stat, m.get(stat).cloned().unwrap_or_default())).collect()).unwrap_or_default())).collect()
        };

        let name = content.localized_name.borrow().clone();
        let cname = content.name.clone();
        table.table_cons(move |title1| {
            if let Some(icon) = content.ui_icon.borrow().clone() {
                title1.image_region(&icon).size(Vars::iconXLarge).scaling(Scaling::fit);
            }
            title1.add_str(&format!("[accent]{}{}", name, if Core::settings().get_bool("console") { format!("\n[gray]{cname}") } else { String::new() })).pad_left(5.0);
        });

        table.row();

        if Vars::state().is_game() && Vars::state().data.is_patched(content) {
            table
                .table_cons(|t| {
                    t.image(Some(crate::gen_::Icon::info())).color(&Pal::lightishGray);
                    t.add_str("@database.patched").color(&Pal::lightishGray).pad_left(4.0);
                })
                .pad(4.0)
                .left();

            table.row();
        }

        let description = content.description.borrow().is_some().then(|| content.display_description()).flatten();
        if let Some(description) = description {
            let any = !stat_map.is_empty() && stat_map.iter().any(|(_, m)| !m.is_empty());

            if any {
                table.add_str("@category.purpose").color(&Pal::accent).fill_x().pad_top(10.0);
                table.row();
            }

            table.add_str(&format!("[lightgray]{}", UI::format_icons(&description))).wrap().fill_x().pad_left(if any { 10.0 } else { 0.0 }).width(500.0).pad_top(if any { 0.0 } else { 10.0 }).left();
            table.row();

            if !use_categories && any {
                table.add_str("@category.general").fill_x().color(&Pal::accent);
                table.row();
            }
        }

        for (cat, map) in stat_map {
            if map.is_empty() {
                continue;
            }

            if use_categories {
                table.add_str(&cat.localized()).color(&Pal::accent).fill_x();
                table.row();
            }

            for (stat, values) in map {
                table
                    .table_cons(move |inset| {
                        inset.left();
                        let cell = inset.add_str(&format!("[lightgray]{}:[] ", stat.localized())).left().top();
                        Stats::stat_info(Some(&cell), Some(stat));
                        for value in &values {
                            value.display(inset);
                            inset.add_empty().size(10.0);
                        }
                    })
                    .fill_x()
                    .pad_left(10.0);
                table.row();
            }
        }

        if let Some(details) = content.details.borrow().clone() {
            let shown = content.unlocked() || !content.hide_details.get();
            table
                .add_str(&format!("[gray]{}", if shown { UI::format_icons(&details) } else { format!("{} {}", char::from_u32(Iconc::lock as u32).unwrap_or(' '), Core::bundle().get("unlock.incampaign")) }))
                .pad(6.0)
                .pad_top(20.0)
                .width(400.0)
                .wrap()
                .fill_x();
            table.row();
        }

        // TODO: move this into a final end-game credit sequence. this is temporary and thus not localized
        if let Some(credit) = content.credit.borrow().clone() {
            table.row();
            table.add_str(&Core::bundle().format("content.createdby", &[arc_core::rt::message_format::FmtArg::Str(credit)])).color(&Color::gray).pad_top(40.0).row();
        }

        if Core::settings().get_bool("console") {
            table.button_image_style("@viewfields", crate::gen_::Icon::link(), Styles::grayt(), Rc::new(move || {
                // (the class table of an anonymous subclass has the name of its superclass)
                let name = content.vt().class_name;
                let simple_name = name.rsplit(['.', '$']).next().unwrap_or(name);
                Core::app().open_uri(&format!("https://mindustrygame.github.io/wiki/Modding%20Classes/{simple_name}"));
            }))
            .margin(8.0)
            .pad(4.0)
            .pad_top(16.0)
            .size_wh(300.0, 50.0)
            .row();
        }

        content.display_extra(&table);

        let pane = ScrollPane::new(Some(table.clone()));
        table.margin_right(30.0);
        // TODO: some things (e.g. reconstructor requirements) are too long and screw up the layout
        // pane.setScrollingDisabled(true, false);
        dialog.cont.add(pane);

        if dialog.is_shown() {
            dialog.show_action(&Core::scene(), Some(Actions::fade_in(0.0)));
        } else {
            dialog.show();
        }
    }
}

impl Default for ContentInfoDialog {
    fn default() -> Self {
        Self::new()
    }
}
