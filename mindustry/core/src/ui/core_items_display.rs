// port of: Mindustry-160.8/core/src/mindustry/ui/CoreItemsDisplay.java

//! Port notes: `CoreItemsDisplay extends Table` is composition: the table is [`CoreItemsDisplay::table`], added to the HUD like the Java object.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::layout::table::Table;

use crate::core::ui::UI;
use crate::gen_::Buildingc;
use crate::type_::item::Item;
use crate::ui::styles::Styles;
use crate::vars::Vars;

struct State {
    used_items: RefCell<Vec<&'static Item>>,
    core: RefCell<Option<Rc<dyn Buildingc>>>,
}

/// `CoreItemsDisplay`
pub struct CoreItemsDisplay {
    pub table: Rc<Table>,
    s: Rc<State>,
}

impl CoreItemsDisplay {
    /// `new CoreItemsDisplay()`
    pub fn new() -> CoreItemsDisplay {
        let this = CoreItemsDisplay { table: Table::create(), s: Rc::new(State { used_items: RefCell::new(Vec::new()), core: RefCell::new(None) }) };
        Self::rebuild(&this.table, &this.s);
        this
    }

    /// `resetUsed()`
    pub fn reset_used(&self) {
        self.s.used_items.borrow_mut().clear();
        self.table.background(None);
    }

    /// `clear()`
    pub fn clear(&self) {
        self.table.clear();
    }

    /// `rebuild()`
    fn rebuild(table: &Rc<Table>, s: &Rc<State>) {
        table.clear();
        if !s.used_items.borrow().is_empty() {
            table.background(Some(Styles::black6()));
            table.margin(4.0);
        }

        {
            let (tw, s2): (Weak<Table>, Rc<State>) = (Rc::downgrade(table), s.clone());
            table.update(Rc::new(move || {
                let core = Vars::player().team().core();
                *s2.core.borrow_mut() = core.clone();

                let mut rebuild = false;
                for item in Vars::content().items() {
                    if core.as_ref().is_some_and(|c| c.items().as_ref().is_some_and(|i| i.get(item) > 0)) && !s2.used_items.borrow().iter().any(|u| std::ptr::eq(*u, item)) {
                        s2.used_items.borrow_mut().push(item);
                        rebuild = true;
                        break;
                    }
                }
                if rebuild {
                    if let Some(t) = tw.upgrade() {
                        Self::rebuild(&t, &s2);
                    }
                }
            }));
        }

        let mut i = 0;

        for item in Vars::content().items() {
            if s.used_items.borrow().iter().any(|u| std::ptr::eq(*u, item)) {
                let name = item.localized_name.borrow().clone();
                if let Some(icon) = item.ui_icon.borrow().clone() {
                    table.image_region(&icon).size(Vars::iconSmall).pad_right(3.0).tooltip_cons(move |t| {
                        t.background(Some(Styles::black6())).margin(4.0).add_str(&name).style_label(&Styles::outline_label());
                    });
                }
                let (s2, s3) = (s.clone(), s.clone());
                table
                    .label(Rc::new(move || match s2.core.borrow().as_ref() {
                        None => "0".to_string(),
                        Some(c) => UI::format_amount(c.items().as_ref().map(|i| i.get(item)).unwrap_or(0) as i64),
                    }))
                    .pad_right(3.0)
                    .min_width(52.0)
                    .left()
                    .tooltip_cons(move |t| {
                        let s4 = s3.clone();
                        t.background(Some(Styles::black6()))
                            .margin(4.0)
                            .label(Rc::new(move || match s4.core.borrow().as_ref() {
                                None => "0".to_string(),
                                Some(c) => c.items().as_ref().map(|i| i.get(item)).unwrap_or(0).to_string(),
                            }))
                            .style_label(&Styles::outline_label());
                    });

                i += 1;
                if i % 4 == 0 {
                    table.row();
                }
            }
        }
    }
}

impl Default for CoreItemsDisplay {
    fn default() -> Self {
        Self::new()
    }
}
