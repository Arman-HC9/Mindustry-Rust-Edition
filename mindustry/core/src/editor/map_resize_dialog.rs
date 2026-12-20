// port of: Mindustry-160.8/core/src/mindustry/editor/MapResizeDialog.java

use std::cell::Cell;
use std::rc::Rc;

use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::text_field::digits_only;
use arc_core::util::strings::Strings;

use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::vars::Vars;

/// `MapResizeDialog.ResizeListener`: `(width, height, shiftX, shiftY)`
pub type ResizeListener = Rc<dyn Fn(i32, i32, i32, i32)>;

struct State {
    width: Cell<i32>,
    height: Cell<i32>,
    shift_x: Cell<i32>,
    shift_y: Cell<i32>,
}

/// `MapResizeDialog`
pub struct MapResizeDialog {
    pub dialog: Rc<BaseDialog>,
}

impl MapResizeDialog {
    pub const minSize: i32 = 50;
    pub const maxSize: i32 = 800;
    pub const increment: i32 = 50;

    /// `new MapResizeDialog(ResizeListener cons)`
    pub fn new(cons: ResizeListener) -> MapResizeDialog {
        let dialog = BaseDialog::new("@editor.resizemap");
        let s = Rc::new(State { width: Cell::new(0), height: Cell::new(0), shift_x: Cell::new(0), shift_y: Cell::new(0) });

        dialog.dialog.close_on_back();
        {
            let (d, s) = (dialog.clone(), s.clone());
            dialog.shown(Rc::new(move || {
                d.cont.clear();
                s.width.set(Vars::editor().width());
                s.height.set(Vars::editor().height());

                let table = Table::create();

                for w in [true, false] {
                    table.add_str(if w { "@width" } else { "@height" }).pad_right(8.0);
                    table.defaults().height(60.0).pad_top(8.0);

                    let s2 = s.clone();
                    table
                        .field_filter(
                            Some(&(if w { s.width.get() } else { s.height.get() }).to_string()),
                            Some(digits_only()),
                            Some(Rc::new(move |value: String| {
                                let val: i32 = value.parse().unwrap_or(0);
                                if w {
                                    s2.width.set(val);
                                } else {
                                    s2.height.set(val);
                                }
                            })),
                        )
                        .valid(Rc::new(|value: &str| Strings::can_parse_positive_int(value) && value.parse::<i32>().is_ok_and(|v| (Self::minSize..=Self::maxSize).contains(&v))))
                        .max_text_length(3);

                    table.row();
                }

                for x in [true, false] {
                    table.add_str(if x { "@editor.shiftx" } else { "@editor.shifty" }).pad_right(8.0);
                    table.defaults().height(60.0).pad_top(8.0);

                    let s2 = s.clone();
                    table
                        .field(
                            Some(&(if x { s.shift_x.get() } else { s.shift_y.get() }).to_string()),
                            Some(Rc::new(move |value: String| {
                                let val: i32 = value.parse().unwrap_or(0);
                                if x {
                                    s2.shift_x.set(val);
                                } else {
                                    s2.shift_y.set(val);
                                }
                            })),
                        )
                        .valid(Rc::new(|v: &str| Strings::can_parse_int(v)))
                        .max_text_length(4);

                    table.row();
                }

                d.cont.row();
                d.cont.add(table);
            }));
        }

        dialog.buttons.defaults().size_wh(200.0, 50.0);
        {
            let d = dialog.clone();
            dialog.buttons.button("@cancel", Some(Rc::new(move || d.hide())));
        }
        {
            let (d, s) = (dialog.clone(), s.clone());
            dialog.buttons.button(
                "@ok",
                Some(Rc::new(move || {
                    cons(s.width.get(), s.height.get(), s.shift_x.get(), s.shift_y.get());
                    d.hide();
                })),
            );
        }

        MapResizeDialog { dialog }
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }
}
