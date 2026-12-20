// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/KeybindDialog.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::input::key_bind::{Axis, KeyBind, KeybindValue};
use arc_core::input::key_code::KeyCode;
use arc_core::scene::element::ElementExt;
use arc_core::scene::event::input_event::InputEvent;
use arc_core::scene::event::input_listener::InputListener;
use arc_core::scene::ui::dialog::Dialog;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::util::align::Align;
use arc_core::util::strings::Strings;
use arc_core::util::time::Time;

use crate::gen_::Icon;
use crate::graphics::pal::Pal;
use crate::input::binding::Binding;
use crate::ui::styles::Styles;

struct State {
    rebind_key: RefCell<Option<Rc<KeyBind>>>,
    rebind_axis: Cell<bool>,
    rebind_min: Cell<bool>,
    min_key: Cell<Option<KeyCode>>,
    rebind_dialog: RefCell<Option<Rc<Dialog>>>,
    binds_table: Rc<Table>,
    search_text: RefCell<String>,
}

/// `KeybindDialog`
pub struct KeybindDialog {
    pub dialog: Rc<Dialog>,
    s: Rc<State>,
}

/// A listener that cancels the touch events (`blocker`)
struct Blocker;

impl InputListener for Blocker {
    fn touch_down(&self, event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) -> bool {
        event.base.cancel();
        true
    }
}

/// The listener of the rebind dialog.
struct RebindListener {
    s: Rc<State>,
    key_bind: Rc<KeyBind>,
}

impl InputListener for RebindListener {
    fn touch_down(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, button: KeyCode) -> bool {
        if Core::app().is_android() {
            return false;
        }
        KeybindDialog::rebind(&self.s, &self.key_bind, button);
        false
    }

    fn key_down(&self, _event: &InputEvent, keycode: KeyCode) -> bool {
        if let Some(d) = self.s.rebind_dialog.borrow().clone() {
            d.hide();
        }
        KeybindDialog::rebind(&self.s, &self.key_bind, keycode);
        false
    }

    fn scrolled(&self, _event: &InputEvent, _x: f32, _y: f32, _amount_x: f32, _amount_y: f32) -> bool {
        if !self.s.rebind_axis.get() {
            return false;
        }
        if let Some(d) = self.s.rebind_dialog.borrow().clone() {
            d.hide();
        }
        KeybindDialog::rebind(&self.s, &self.key_bind, KeyCode::scroll);
        false
    }
}

impl KeybindDialog {
    /// `new KeybindDialog()`
    pub fn new() -> KeybindDialog {
        let dialog = Dialog::new(&Core::bundle().get("keybind.title"));
        let s = Rc::new(State {
            rebind_key: RefCell::new(None),
            rebind_axis: Cell::new(false),
            rebind_min: Cell::new(true),
            min_key: Cell::new(None),
            rebind_dialog: RefCell::new(None),
            binds_table: Table::create(),
            search_text: RefCell::new(String::new()),
        });
        let this = KeybindDialog { dialog: dialog.clone(), s: s.clone() };

        Self::add_close_button(&dialog);
        dialog.set_fill_parent(true);
        dialog.title.set_alignment(Align::center);
        dialog.title_table.row();
        dialog.title_table.add(Image::new()).grow_x().height(3.0).pad(4.0).get().set_color(&Pal::accent);
        let pane = ScrollPane::new(Some(s.binds_table.clone()));
        pane.set_fade_scroll_bars(false);

        dialog.top();

        {
            let (s2, dw) = (s.clone(), Rc::downgrade(&dialog));
            dialog
                .cont
                .table_cons(move |table| {
                    table.left();
                    table.image(Some(Icon::zoom()));
                    let s3 = s2.clone();
                    let field = table
                        .field(
                            Some(&s2.search_text.borrow()),
                            Some(Rc::new(move |res: String| {
                                *s3.search_text.borrow_mut() = res;
                                Self::rebuild_binds(&s3);
                            })),
                        )
                        .grow_x()
                        .get();

                    let (s3, fw) = (s2.clone(), Rc::downgrade(&field));
                    if let Some(d) = dw.upgrade() {
                        d.shown(Rc::new(move || {
                            let Some(f) = fw.upgrade() else { return };
                            *s3.search_text.borrow_mut() = String::new();
                            f.set_text(Some(""));
                            Self::rebuild_binds(&s3);
                            let fw = fw.clone();
                            arc_core::rt::main_post::post(move || {
                                if let Some(f) = fw.upgrade() {
                                    f.request_keyboard();
                                }
                            });
                        }));
                    }
                })
                .fill_x()
                .pad_bottom(4.0)
                .top();
        }

        dialog.cont.row();
        dialog.cont.add(pane).grow();

        Self::rebuild_binds(&s);
        this
    }

    /// `addCloseButton()`
    fn add_close_button(dialog: &Rc<Dialog>) {
        let w = Rc::downgrade(dialog);
        dialog
            .buttons
            .button_image(
                "@back",
                Icon::left(),
                {
                    let w = w.clone();
                    Rc::new(move || {
                        if let Some(d) = w.upgrade() {
                            d.hide();
                        }
                    })
                },
            )
            .size_wh(210.0, 64.0);

        dialog.key_down(move |key| {
            if key == KeyCode::escape || key == KeyCode::back {
                if let Some(d) = w.upgrade() {
                    d.hide();
                }
            }
        });
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }

    /// `rebuildBinds()`
    fn rebuild_binds(s: &Rc<State>) {
        let table = s.binds_table.clone();
        table.clear();

        table.add_empty().height(10.0);
        table.row();

        let mut last_category: Option<String> = None;
        let tstyle = Styles::grayt();

        let (bw, bh) = (140.0f32, 40.0f32);
        let bundle = Core::bundle();

        for keybind in KeyBind::all() {
            let search = s.search_text.borrow().clone();
            if !search.is_empty() && !bundle.get_or(&format!("keybind.{}.name", keybind.name), &keybind.name).to_lowercase().contains(&search.to_lowercase()) {
                continue;
            }

            if let Some(cat) = &keybind.category {
                if last_category.as_ref() != Some(cat) {
                    table.add_str(&bundle.get_or(&format!("category.{}.name", cat), &Strings::capitalize(cat))).color(&Color::gray).colspan(4).pad(10.0).pad_bottom(4.0).row();
                    table.image_empty().color(&Color::gray).fill_x().height(3.0).pad(6.0).colspan(4).pad_top(0.0).pad_bottom(10.0).row();
                    last_category = Some(cat.clone());
                }
            }

            let name = bundle.get_or(&format!("keybind.{}.name", keybind.name), &Strings::capitalize(&keybind.name));
            if matches!(keybind.default_value, KeybindValue::Axis(_)) {
                table.add_str_color(&name, Color::white).left().pad_right(40.0).pad_left(8.0);

                let kb = keybind.clone();
                table
                    .label_wrap_prov(Rc::new(move || {
                        let axis = kb.value.get();
                        match axis.key {
                            Some(key) => key.get_name(),
                            None => format!("{} [red]/[] {}", axis.min.map(|lo| lo.get_name()).unwrap_or_default(), axis.max.map(|hi| hi.get_name()).unwrap_or_default()),
                        }
                    }))
                    .color(&Pal::accent)
                    .left()
                    .min_width(90.0)
                    .fill_x()
                    .pad_right(20.0);

                let (s2, kb) = (s.clone(), keybind.clone());
                table
                    .button_style(
                        "@settings.rebind",
                        tstyle.clone(),
                        Some(Rc::new(move || {
                            s2.rebind_axis.set(true);
                            s2.rebind_min.set(true);
                            Self::open_dialog(&s2, &kb);
                        })),
                    )
                    .size_wh(bw, bh);
            } else {
                table.add_str_color(&name, Color::white).left().pad_right(40.0).pad_left(8.0);
                let kb = keybind.clone();
                let cell = table.add_str(&keybind.value.get().key.map(|kc| kc.get_name()).unwrap_or_default());
                cell.update({
                    let kb = kb.clone();
                    move |l| {
                        let key = kb.value.get().key;
                        l.set_text(&key.map(|kc| kc.get_name()).unwrap_or_default());
                        l.set_color(&if key == Some(KeyCode::unset) { Color::darkGray } else { Pal::accent });
                    }
                })
                .color(&Pal::accent)
                .left()
                .min_width(90.0)
                .pad_right(20.0);

                let (s2, kb) = (s.clone(), keybind.clone());
                table
                    .button_style(
                        "@settings.rebind",
                        tstyle.clone(),
                        Some(Rc::new(move || {
                            s2.rebind_axis.set(false);
                            s2.rebind_min.set(false);
                            Self::open_dialog(&s2, &kb);
                        })),
                    )
                    .size_wh(bw, bh);
            }
            if !Rc::ptr_eq(&keybind, &Binding::menu()) {
                let kb = keybind.clone();
                let kb2 = keybind.clone();
                table
                    .button_style("@settings.resetKey", tstyle.clone(), Some(Rc::new(move || kb.reset_to_default())))
                    .disabled_by(move |_| kb2.is_default())
                    .size_wh(bw, bh)
                    .pad(2.0)
                    .pad_left(4.0);
            }
            table.row();
        }

        table
            .button_image_style("@settings.reset", Icon::refresh(), tstyle, Rc::new(KeyBind::reset_all))
            .min_width(200.0)
            .colspan(4)
            .pad_top(4.0)
            .margin(10.0)
            .height(50.0)
            .fill();
    }

    /// `rebind(KeyBind bind, KeyCode newKey)`
    fn rebind(s: &Rc<State>, bind: &Rc<KeyBind>, new_key: KeyCode) {
        if s.rebind_key.borrow().is_none() {
            return;
        }
        if let Some(d) = s.rebind_dialog.borrow().clone() {
            d.hide();
        }
        let is_axis = matches!(bind.default_value, KeybindValue::Axis(_));

        if is_axis {
            if new_key.axis() || !s.rebind_min.get() {
                bind.value.set(if new_key.axis() { Axis::new_key(new_key) } else { Axis::new_axis(s.min_key.get().unwrap_or(KeyCode::unset), new_key) });
            }
        } else {
            bind.value.set(Axis::new_key(new_key));
        }
        bind.save();

        if s.rebind_axis.get() && is_axis && s.rebind_min.get() && !new_key.axis() {
            s.rebind_min.set(false);
            s.min_key.set(Some(new_key));
            let k = s.rebind_key.borrow().clone();
            if let Some(k) = k {
                Self::open_dialog(s, &k);
            }
        } else {
            *s.rebind_key.borrow_mut() = None;
            s.rebind_axis.set(false);
        }
    }

    /// `openDialog(KeyBind keyBind)`
    fn open_dialog(s: &Rc<State>, key_bind: &Rc<KeyBind>) {
        let blocker = Rc::new(Blocker);

        let (bw, bh) = (210.0f32, 64.0f32);
        let bundle = Core::bundle();
        let rebind_dialog = Dialog::new(&bundle.get_or(&format!("keybind.{}.name", key_bind.name), &Strings::capitalize(&key_bind.name)));
        rebind_dialog.title.set_alignment(Align::center);
        rebind_dialog.cont.add_str(&if s.rebind_axis.get() { bundle.get("keybind.press.axis") } else { bundle.get("keybind.press") }).pad(40.0);

        let dw = Rc::downgrade(&rebind_dialog);
        let back = rebind_dialog
            .buttons
            .button_image(
                "@back",
                Icon::left(),
                {
                    let dw = dw.clone();
                    Rc::new(move || {
                        if let Some(d) = dw.upgrade() {
                            d.hide();
                        }
                    })
                },
            )
            .size_wh(bw, bh)
            .get();
        back.add_listener(blocker.clone());
        let kb = key_bind.clone();
        let unbind = rebind_dialog
            .buttons
            .button_image(
                "@settings.unbindKey",
                Icon::cancel(),
                Rc::new(move || {
                    kb.unset();
                    kb.save();
                    if let Some(d) = dw.upgrade() {
                        d.hide();
                    }
                }),
            )
            .size_wh(bw, bh)
            .get();
        unbind.add_listener(blocker);

        *s.rebind_key.borrow_mut() = Some(key_bind.clone());
        *s.rebind_dialog.borrow_mut() = Some(rebind_dialog.clone());

        {
            let first = {
                let cells = rebind_dialog.title_table.get_cells();
                if cells.size() > 0 { Some(cells.first().clone()) } else { None }
            };
            if let Some(c) = first {
                arc_core::scene::ui::layout::cell::Cell::<dyn arc_core::scene::element::Element>::from_data(c).pad(4.0);
            }
        }
        rebind_dialog.add_listener(Rc::new(RebindListener { s: s.clone(), key_bind: key_bind.clone() }));

        rebind_dialog.show();
        let rd = rebind_dialog.clone();
        Time::run_task(1.0, move || {
            if let Some(scene) = rd.get_scene() {
                scene.set_scroll_focus(Some(rd.clone()));
            }
        });
    }
}

impl Default for KeybindDialog {
    fn default() -> Self {
        Self::new()
    }
}
