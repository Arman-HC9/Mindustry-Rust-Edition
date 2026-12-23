// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/AboutDialog.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::util::align::Align;

use crate::game::event_type::Trigger;
use crate::gen_::{Icon, Tex};
use crate::graphics::pal::Pal;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::links::Links;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `AboutDialog`
pub struct AboutDialog {
    pub dialog: Rc<BaseDialog>,
    contributors: Rc<RefCell<Vec<String>>>,
}

impl AboutDialog {
    const BANNED_ITEMS: [&'static str; 4] = ["google-play", "itch.io", "dev-builds", "f-droid"];

    /// `new AboutDialog()`
    pub fn new() -> AboutDialog {
        let dialog = BaseDialog::new("@about.button");
        let contributors = Rc::new(RefCell::new(Vec::new()));

        {
            let (w, c) = (Rc::downgrade(&dialog), contributors.clone());
            dialog.shown(Rc::new(move || {
                let text = Core::files().internal("contributors").read_string();
                *c.borrow_mut() = arc_core::rt::java::split_char(&text, '\n').into_iter().map(|s| s.to_string()).collect();
                let (w, c) = (w.clone(), c.clone());
                arc_core::rt::main_post::post(move || {
                    if let Some(d) = w.upgrade() {
                        Self::setup(&d, &c);
                    }
                });
            }));
        }

        {
            let (w, c) = (Rc::downgrade(&dialog), contributors.clone());
            dialog.shown(Rc::new(move || {
                if let Some(d) = w.upgrade() {
                    Self::setup(&d, &c);
                }
            }));
        }
        {
            let (w, c) = (Rc::downgrade(&dialog), contributors.clone());
            BaseDialog::on_resize(&(dialog.clone() as _), Rc::new(move || {
                if let Some(d) = w.upgrade() {
                    Self::setup(&d, &c);
                }
            }));
        }
        AboutDialog { dialog, contributors }
    }

    /// `setup()`
    fn setup(dialog: &Rc<BaseDialog>, contributors: &Rc<RefCell<Vec<String>>>) {
        dialog.cont.clear();
        dialog.buttons.clear();

        let portrait = Core::graphics().is_portrait();
        let h = if portrait { 90.0f32 } else { 80.0 };
        let w = if portrait { 400.0f32 } else { 600.0 };

        let in_ = Table::create();
        let pane = ScrollPane::new(Some(in_.clone()));

        for link in Links::get_links() {
            if (Vars::ios() || Vars::steam()) && Self::BANNED_ITEMS.contains(&link.name.as_str()) {
                continue;
            }

            let table = Table::create_background(Some(Styles::gray_panel()));
            table.margin(0.0);
            let link_color = link.color;
            table.table_cons(|img| {
                img.image_color(Some(Tex::whiteui()), link_color).height(h - 5.0).width(40.0);
                img.row();
                let mut c2 = link_color.cpy();
                c2.mul_rgba(0.6, 0.6, 0.8, 1.0);
                img.image_color(Some(Tex::whiteui()), c2).height(5.0).width(40.0);
            })
            .expand_y();

            {
                let icon = link.icon.clone();
                table
                    .table_cons(|i| {
                        i.background(Some(Styles::gray_panel()));
                        i.image(Some(icon));
                    })
                    .size_wh(h - 5.0, h);
            }

            {
                let (title, desc) = (link.title.clone(), link.description.clone());
                table
                    .table_cons(|inset| {
                        inset.add_str(&format!("[accent]{}", title)).grow_x().left();
                        inset.row();
                        inset.label_wrap(&desc).width(w - 100.0 - h).color(&Color::lightGray).grow_x();
                    })
                    .pad_left(8.0);
            }

            {
                let link = link.clone();
                table
                    .button_icon_style(Icon::link(), Styles::clear_nonei(), Rc::new(move || {
                        if link.name == "wiki" {
                            Events::fire_enum(Trigger::openWiki);
                        }

                        if !Core::app().open_uri(&link.link) {
                            Vars::ui().show_error_message("@linkfail");
                            Core::app().set_clipboard_text(&link.link);
                        }
                    }))
                    .size_wh(h - 5.0, h);
            }

            in_.add(table).size_wh(w, h).pad_top(5.0).row();
        }

        {
            let pane = pane.clone();
            dialog.shown(Rc::new(move || {
                let pane = pane.clone();
                arc_core::util::time::Time::run(1.0, move || {
                    Core::scene().set_scroll_focus(Some(pane.clone()));
                });
            }));
        }

        dialog.cont.add(pane).grow_x();

        dialog.add_close_button();

        let (w2, c2) = (Rc::downgrade(dialog), contributors.clone());
        dialog.buttons.button("@credits", Some(Rc::new(move || {
            if let Some(d) = w2.upgrade() {
                Self::show_credits(&d, &c2);
            }
        }))).size_wh(200.0, 64.0);
    }

    /// `showCredits()`
    pub fn show_credits(_dialog: &Rc<BaseDialog>, contributors: &Rc<RefCell<Vec<String>>>) {
        let dialog = BaseDialog::new("@credits");
        dialog.add_close_button();
        dialog.cont.add_str("@credits.text").fill_x().wrap().get().set_alignment(Align::center);
        dialog.cont.row();
        let list = contributors.borrow().clone();
        if !list.is_empty() {
            dialog.cont.image_color(Some(Tex::whiteui()), Pal::accent).fill_x().height(3.0).pad(3.0);
            dialog.cont.row();
            dialog.cont.add_str("@contributors");
            dialog.cont.row();
            let t = Table::create();
            let mut i = 0;
            t.left();
            for c in &list {
                t.add_str(&format!("[lightgray]{}", c)).left().pad(3.0).pad_left(6.0).pad_right(6.0);
                i += 1;
                if i % 3 == 0 {
                    t.row();
                }
            }
            dialog.cont.pane(t);
        }
        dialog.show();
    }
}

impl Default for AboutDialog {
    fn default() -> Self {
        Self::new()
    }
}
