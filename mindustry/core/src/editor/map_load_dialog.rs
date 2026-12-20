// port of: Mindustry-160.8/core/src/mindustry/editor/MapLoadDialog.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::button::Button;
use arc_core::scene::ui::button_group::ButtonGroup;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::util::align::Align;
use arc_core::util::scaling::Scaling;

use crate::gen_::Icon;
use crate::maps::map::Map;
use crate::ui::border_image::BorderImage;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `MapLoadDialog`
pub struct MapLoadDialog {
    pub dialog: Rc<BaseDialog>,
    selected: Rc<RefCell<Option<Rc<Map>>>>,
}

impl MapLoadDialog {
    /// `new MapLoadDialog(Cons<Map> loader)`
    pub fn new(loader: Rc<dyn Fn(Rc<Map>)>) -> MapLoadDialog {
        let dialog = BaseDialog::new("@editor.loadmap");
        let selected: Rc<RefCell<Option<Rc<Map>>>> = Rc::new(RefCell::new(None));
        let this = MapLoadDialog { dialog: dialog.clone(), selected: selected.clone() };

        {
            let (d, s) = (dialog.clone(), selected.clone());
            dialog.shown(Rc::new(move || Self::rebuild(&d, &s)));
        }
        {
            let s = selected.clone();
            dialog.hidden(Rc::new(move || *s.borrow_mut() = None));
        }
        {
            let (d, s) = (dialog.clone(), selected.clone());
            BaseDialog::on_resize(&dialog.dialog.self_ref(), Rc::new(move || Self::rebuild(&d, &s)));
        }

        dialog.buttons.defaults().size_wh(210.0, 64.0);
        {
            let d = dialog.clone();
            dialog.buttons.button_image("@cancel", Icon::cancel(), Rc::new(move || d.hide()));
        }
        {
            let (d, s) = (dialog.clone(), selected.clone());
            dialog
                .buttons
                .button_image(
                    "@load",
                    Icon::ok(),
                    Rc::new(move || {
                        let map = s.borrow().clone();
                        if let Some(map) = map {
                            loader(map);
                            d.hide();
                        }
                    }),
                )
                .update({
                    let s = selected.clone();
                    move |b| b.set_disabled(s.borrow().is_none())
                });
        }
        dialog.add_close_listener();
        dialog.make_button_overlay();

        this
    }

    /// `rebuild()`
    pub fn rebuild(dialog: &Rc<BaseDialog>, selected: &Rc<RefCell<Option<Rc<Map>>>>) {
        dialog.cont.clear();
        let group = ButtonGroup::<Button>::new();

        let mut i = 0;
        let cols = ((Core::graphics().get_width() as f32 / Scl::scl(300.0)) as i32).max(1);

        let table = Table::create();
        table.defaults().size_wh(250.0, 90.0).pad(4.0);
        table.margin(10.0);

        let pane = ScrollPane::new(Some(table.clone()));
        pane.set_fade_scroll_bars(false);
        pane.set_scrolling_disabled_x(true);

        let maps = Vars::maps().all();
        for map in maps.iter() {
            let (m1, m2, m3) = (map.clone(), map.clone(), map.clone());
            let (s1, s2) = (selected.clone(), selected.clone());
            table
                .button_cons_style(
                    move |b| {
                        let img = BorderImage::new_texture_thick(&m1.safe_texture(), 2.0);
                        img.set_scaling(Scaling::fit);
                        b.add(img).pad_left(5.0).size(16.0 * 4.0);
                        b.add_str(&m1.name()).wrap().grow().label_align(Align::center).pad_left(5.0);
                    },
                    Rc::new(Styles::square_togglet().button.clone()),
                    Rc::new(move || *s1.borrow_mut() = Some(m2.clone())),
                )
                .group(&group)
                .margin(8.0)
                .update(move |b| b.set_checked(s2.borrow().as_ref().is_some_and(|s| Rc::ptr_eq(s, &m3))));

            i += 1;
            if i % cols == 0 {
                table.row();
            }
        }

        group.uncheck_all();

        if maps.is_empty() {
            table.add_str("@maps.none").center();
        } else {
            dialog.cont.add_str("@editor.selectmap");
        }

        dialog.cont.row();
        dialog.cont.add(pane);
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }
}
