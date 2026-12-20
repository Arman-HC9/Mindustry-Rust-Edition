// port of: Mindustry-160.8/core/src/mindustry/ui/ItemsDisplay.java

//! Displays a list of items, e.g. launched items. Port notes: composition, see `CoreItemsDisplay`.

use std::cell::Cell;
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::math::interp;
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::layout::collapser::Collapser;
use arc_core::scene::ui::layout::table::Table;

use crate::core::ui::UI;
use crate::gen_::{Icon, Tex};
use crate::graphics::pal::Pal;
use crate::type_::item_seq::ItemSeq;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `ItemsDisplay`
pub struct ItemsDisplay {
    pub table: Rc<Table>,
    collapsed: Rc<Cell<bool>>,
}

impl ItemsDisplay {
    /// `new ItemsDisplay()`
    pub fn new() -> ItemsDisplay {
        let this = ItemsDisplay { table: Table::create(), collapsed: Rc::new(Cell::new(false)) };
        this.rebuild(Some(&ItemSeq::new()));
        this
    }

    /// `rebuild(ItemSeq items)`
    pub fn rebuild(&self, items: Option<&ItemSeq>) {
        self.rebuild_shine(items, None);
    }

    /// `rebuild(ItemSeq items, boolean[] shine)`
    pub fn rebuild_shine(&self, items: Option<&ItemSeq>, shine: Option<&[bool]>) {
        let table = &self.table;
        table.clear();
        table.top().left();
        table.margin(0.0);

        let Some(items) = items else { return };

        let (items, shine, collapsed) = (items.clone(), shine.map(|s| s.to_vec()), self.collapsed.clone());
        table.table_background_cons(Some(Tex::button()), move |c| {
            c.margin(10.0).margin_left(12.0).margin_top(15.0);
            c.margin_right(12.0);
            c.left();

            let col = {
                let (items, shine) = (items.clone(), shine.clone());
                Collapser::new_cons(
                    move |base| {
                        let (items, shine) = (items.clone(), shine.clone());
                        base.pane_cons(move |t| {
                            t.margin_right(30.0);
                            t.left();
                            for item in Vars::content().items() {
                                if !items.has(item) {
                                    continue;
                                }

                                let label = t.add_str(&UI::format_amount(items.get(item) as i64)).left().get();
                                if let Some(icon) = item.ui_icon.borrow().clone() {
                                    t.image_region(&icon).size(8.0 * 3.0).pad_left(4.0).pad_right(4.0);
                                }
                                t.add_str_color(&item.localized_name.borrow().clone(), Color::lightGray).left();
                                t.row();

                                if shine.as_ref().is_some_and(|s| s.get(item.id.get() as usize).copied().unwrap_or(false)) {
                                    label.set_color(&Pal::accent);
                                    label.actions(vec![Actions::color_interp(&Color::white, 0.75, Some(&interp::fade)) as _]);
                                }
                            }
                        })
                        .scroll_x(false);
                    },
                    false,
                )
            };
            col.set_duration(0.3);

            col.set_collapsed_animated(collapsed.get(), false);

            let (c1, c2, c3) = (col.clone(), col.clone(), collapsed.clone());
            c.button_image_style(
                "@globalitems",
                Icon::downOpen(),
                Styles::flat_togglet(),
                Rc::new(move || c1.toggle()),
            )
            .update(move |t| {
                t.set_checked(c2.is_collapsed());
                c3.set(c2.is_collapsed());
                let child = t.get_children().get(1).cloned();
                if let Some(img) = child.as_ref().and_then(|e| e.find_class::<Image>()) {
                    img.set_drawable(Some(if c2.is_collapsed() { Icon::upOpen() } else { Icon::downOpen() }));
                }
            })
            .pad_bottom(4.0)
            .left()
            .fill_x()
            .margin(12.0)
            .min_width(200.0);
            c.row();
            c.add(col);
        });
    }
}

impl Default for ItemsDisplay {
    fn default() -> Self {
        Self::new()
    }
}
