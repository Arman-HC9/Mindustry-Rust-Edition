// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/HostDialog.java

// PORT-INCOMPLETE: the Steam branches (the friends-only checkbox).

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::scene::ui::text_field::TextField;
use arc_core::util::strings::Strings;

use crate::game::event_type::HostEvent;
use crate::gen_::Tex;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::dialogs::palette_dialog::PaletteDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `HostDialog`
pub struct HostDialog {
    pub dialog: Rc<BaseDialog>,
}

impl HostDialog {
    const W: f32 = 300.0;

    /// `new HostDialog()`
    pub fn new() -> HostDialog {
        let dialog = BaseDialog::new("@hostserver");
        let w = Self::W;

        dialog.add_close_button();

        dialog
            .cont
            .table_cons(|t| {
                t.add_str("@name").pad_right(10.0);
                t.field(Core::settings().get_string("name").as_deref(), Some(Rc::new(|text: String| {
                    Vars::player().set_name(text.clone());
                    Core::settings().put("name", text.as_str());
                    if let Some(l) = Vars::ui().listfrag.borrow().as_ref() {
                        l.rebuild();
                    }
                }))).grow().pad(8.0).get().set_max_length(40);

                let button = t
                    .button_icon_style_size(Some(Tex::whiteui()), Styles::squarei(), 40.0, Rc::new(|| {
                        let p = PaletteDialog::new();
                        p.show(Rc::new(|color| {
                            Vars::player().color().set_color(&color);
                            Core::settings().put("color-0", color.rgba());
                        }));
                        std::mem::forget(p);
                    }))
                    .size(54.0)
                    .get();
                arc_core::scene::element::ElementExt::update(&*button, Rc::new({
                    let b = Rc::downgrade(&button);
                    move || {
                        if let Some(b) = b.upgrade() {
                            let mut style = (*b.get_style()).clone();
                            style.image_up_color = Some(*Vars::player().color());
                            b.set_style(Rc::new(style));
                        }
                    }
                }));
            })
            .width(w)
            .height(70.0)
            .pad(4.0)
            .colspan(3);

        dialog.cont.row();

        let port_field: Rc<std::cell::RefCell<Option<Rc<TextField>>>> = Rc::new(std::cell::RefCell::new(None));
        {
            let pf = port_field.clone();
            dialog
                .cont
                .table_cons(|t| {
                    t.add_str("@server.port").pad_right(10.0);
                    let f = t
                        .field(Some(&Core::settings().get_int_or("port", Vars::port).to_string()), Some(Rc::new(|text: String| {
                            Core::settings().put("port", Strings::parse_int_or(&text, 6567));
                        })))
                        .pad(8.0)
                        .grow()
                        .max_text_length(5)
                        .valid(Rc::new(|text: &str| {
                            let port = Strings::parse_int(text);
                            (1..=65535).contains(&port)
                        }))
                        .get();
                    *pf.borrow_mut() = Some(f);
                })
                .width(w)
                .height(70.0)
                .pad(4.0)
                .colspan(3);
        }

        dialog.cont.row();

        dialog.cont.add_empty().width(65.0);

        {
            let (weak, pf) = (Rc::downgrade(&dialog), port_field.clone());
            dialog
                .cont
                .button("@host", Some(Rc::new(move || {
                    if Core::settings().get_string("name").unwrap_or_default().trim().is_empty() {
                        Vars::ui().show_info("@noname");
                        return;
                    }

                    if let Some(d) = weak.upgrade() {
                        Self::run_host(&d);
                    }
                })))
                .width(w)
                .height(70.0)
                .disabled_by(move |_| !pf.borrow().as_ref().is_some_and(|f| f.is_valid()));
        }

        dialog.cont.button("?", Some(Rc::new(|| Vars::ui().show_info("@host.info")))).size_wh(65.0, 70.0).pad_left(6.0);

        dialog.shown(Rc::new(|| {
            arc_core::rt::main_post::post(|| {
                Core::settings().get_bool_once_run("hostinfo", || Vars::ui().show_info("@host.info"));
            });
        }));

        HostDialog { dialog }
    }

    /// `runHost()`
    pub fn run_host(dialog: &Rc<BaseDialog>) {
        Vars::ui().loadfrag.borrow().as_ref().expect("ui.loadfrag").show_text("@hosting");
        let weak = Rc::downgrade(dialog);
        arc_core::util::time::Time::run_task(5.0, move || {
            if Vars::steam() {
                crate::net::steam_admin::fetch();
            }
            match Vars::net().host(Core::settings().get_int_or("port", Vars::port)) {
                Ok(()) => {
                    Vars::player().set_admin(true);
                    Events::fire(&HostEvent);
                }
                Err(e) => {
                    let msg = e.to_string();
                    let key = if msg.to_lowercase().contains("address already in use") { "@server.error.addressinuse" } else { "@server.error" };
                    Vars::ui().show_exception(key, &msg, &msg);
                }
            }
            Vars::ui().loadfrag.borrow().as_ref().expect("ui.loadfrag").hide();
            if let Some(d) = weak.upgrade() {
                d.hide();
            }
        });
    }
}

impl Default for HostDialog {
    fn default() -> Self {
        Self::new()
    }
}
