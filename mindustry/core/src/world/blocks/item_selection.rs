// port of: Mindustry-160.8/core/src/mindustry/world/blocks/ItemSelection.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::math::mathf::Mathf;
use arc_core::scene::element::ElementExt;
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::button_group::ButtonGroup;
use arc_core::scene::ui::image_button::ImageButton;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::scene::ui::text_field::TextField;

use crate::ctype::unlockable_content::{UnlockableExt, UnlockableT};
use crate::gen_::{Icon, Tex};
use crate::ui::styles::Styles;
use crate::vars::Vars;
use crate::world::block::BlockT;

thread_local! {
    static SEARCH: RefCell<Option<Rc<TextField>>> = const { RefCell::new(None) };
    static ROW_COUNT: std::cell::Cell<i32> = const { std::cell::Cell::new(0) };
}

/// `ItemSelection`
pub struct ItemSelection;

impl ItemSelection {
    /// `buildTable(Table table, Seq<T> items, Prov<T> holder, Cons<T> consumer)`
    pub fn build_table(table: &Rc<Table>, items: Vec<&'static dyn UnlockableT>, holder: Rc<dyn Fn() -> Option<&'static dyn UnlockableT>>, consumer: Rc<dyn Fn(Option<&'static dyn UnlockableT>)>) {
        Self::build_table_close(table, items, holder, consumer, true);
    }

    /// `buildTable(Table table, Seq<T> items, Prov<T> holder, Cons<T> consumer, boolean closeSelect)`
    pub fn build_table_close(table: &Rc<Table>, items: Vec<&'static dyn UnlockableT>, holder: Rc<dyn Fn() -> Option<&'static dyn UnlockableT>>, consumer: Rc<dyn Fn(Option<&'static dyn UnlockableT>)>, close_select: bool) {
        Self::build_table_full(None, table, items, holder, consumer, close_select, 5, 4);
    }

    /// `buildTable(Table table, Seq<T> items, Prov<T> holder, Cons<T> consumer, int columns)`
    pub fn build_table_columns(table: &Rc<Table>, items: Vec<&'static dyn UnlockableT>, holder: Rc<dyn Fn() -> Option<&'static dyn UnlockableT>>, consumer: Rc<dyn Fn(Option<&'static dyn UnlockableT>)>, columns: i32) {
        Self::build_table_full(None, table, items, holder, consumer, true, 5, columns);
    }

    /// `buildTable(Block block, Table table, Seq<T> items, Prov<T> holder, Cons<T> consumer)`
    pub fn build_table_block(block: &'static dyn BlockT, table: &Rc<Table>, items: Vec<&'static dyn UnlockableT>, holder: Rc<dyn Fn() -> Option<&'static dyn UnlockableT>>, consumer: Rc<dyn Fn(Option<&'static dyn UnlockableT>)>) {
        Self::build_table_full(Some(block), table, items, holder, consumer, true, 5, 4);
    }

    /// `buildTable(Block block, Table table, Seq<T> items, Prov<T> holder, Cons<T> consumer, int rows, int columns)`
    #[allow(clippy::too_many_arguments)]
    pub fn build_table_block_size(block: &'static dyn BlockT, table: &Rc<Table>, items: Vec<&'static dyn UnlockableT>, holder: Rc<dyn Fn() -> Option<&'static dyn UnlockableT>>, consumer: Rc<dyn Fn(Option<&'static dyn UnlockableT>)>, rows: i32, columns: i32) {
        Self::build_table_full(Some(block), table, items, holder, consumer, true, rows, columns);
    }

    /// `buildTable(Table table, Seq<T> items, Prov<T> holder, Cons<T> consumer, int rows, int columns)`
    pub fn build_table_size(table: &Rc<Table>, items: Vec<&'static dyn UnlockableT>, holder: Rc<dyn Fn() -> Option<&'static dyn UnlockableT>>, consumer: Rc<dyn Fn(Option<&'static dyn UnlockableT>)>, rows: i32, columns: i32) {
        Self::build_table_full(None, table, items, holder, consumer, true, rows, columns);
    }

    /// `buildTable(Block block, Table table, Seq<T> items, Prov<T> holder, Cons<T> consumer, boolean closeSelect, int rows, int columns)`
    #[allow(clippy::too_many_arguments)]
    pub fn build_table_full(
        block: Option<&'static dyn BlockT>,
        table: &Rc<Table>,
        items: Vec<&'static dyn UnlockableT>,
        holder: Rc<dyn Fn() -> Option<&'static dyn UnlockableT>>,
        consumer: Rc<dyn Fn(Option<&'static dyn UnlockableT>)>,
        close_select: bool,
        rows: i32,
        columns: i32,
    ) {
        let group = ButtonGroup::<ImageButton>::new();
        group.set_min_check_count(0);
        let cont = Table::create();
        cont.top();
        cont.defaults().size(40.0);

        SEARCH.with(|s| {
            if let Some(s) = s.borrow().as_ref() {
                s.clear_text();
            }
        });

        let rebuild: Rc<dyn Fn()> = {
            let (group, cont) = (group.clone(), cont.clone());
            Rc::new(move || {
                group.clear();
                cont.clear_children();

                let text = SEARCH.with(|s| s.borrow().as_ref().map(|s| s.get_text()).unwrap_or_default());
                let mut i = 0;
                ROW_COUNT.with(|r| r.set(0));

                let lower = text.to_lowercase();
                let list: Vec<_> = items.iter().filter(|u| text.is_empty() || u.unlockable_part().localized_name.borrow().to_lowercase().contains(&lower)).collect();
                for item in list {
                    let item: &'static dyn UnlockableT = *item;
                    if !item.unlocked_now() || !item.is_on_planet(Vars::state().get_planet()) || item.is_hidden() {
                        continue;
                    }

                    let sel = item.unlockable_part().selection_size.get().clamp(0.0, 40.0);
                    let button = cont
                        .button_icon_style_size(Some(Tex::whiteui()), Styles::clear_none_togglei(), sel, Rc::new(move || {
                            if close_select {
                                // PORT-INCOMPLETE: `control.input.config.hideConfig()` (BlockConfigFragment on the input handler)
                                crate::ui::fragments::block_config_fragment::BlockConfigFragment::hide_current();
                            }
                        }))
                        .tooltip(&item.unlockable_part().localized_name.borrow())
                        .group(&group)
                        .get();
                    {
                        let (b, consumer) = (Rc::downgrade(&button), consumer.clone());
                        button.changed(Rc::new(move || {
                            if let Some(b) = b.upgrade() {
                                consumer(if b.is_checked() { Some(item) } else { None });
                            }
                        }));
                    }
                    let mut style = (*button.get_style()).clone();
                    style.image_up = Some(Rc::new(TextureRegionDrawable::new_region(&item.unlockable_part().ui_icon.borrow().clone().unwrap_or_default())));
                    button.set_style(Rc::new(style));
                    {
                        let (b, holder) = (Rc::downgrade(&button), holder.clone());
                        button.update(Rc::new(move || {
                            if let Some(b) = b.upgrade() {
                                b.set_checked(holder().is_some_and(|h| std::ptr::addr_eq(h as *const dyn UnlockableT, item as *const dyn UnlockableT)));
                            }
                        }));
                    }

                    i += 1;
                    if (i - 1) % columns == columns - 1 {
                        cont.row();
                        ROW_COUNT.with(|r| r.set(r.get() + 1));
                    }
                }
            })
        };

        rebuild();

        let main = Table::create_background(Some(Styles::black6()));
        if ROW_COUNT.with(|r| r.get()) as f32 > rows as f32 * 1.5 {
            let rb = rebuild.clone();
            main.table_cons(|s| {
                s.image(Some(Icon::zoom())).pad_left(4.0);
                let f = s.field(None, Some(Rc::new(move |_| rb()))).pad_bottom(4.0).left().grow_x().get();
                f.set_message_text(Some("@players.search"));
                SEARCH.with(|x| *x.borrow_mut() = Some(f));
            })
            .fill_x()
            .row();
        }

        let pane = ScrollPane::new_style(Some(cont.clone()), Styles::small_pane());
        pane.set_scrolling_disabled(true, false);
        {
            let p = Rc::downgrade(&pane);
            pane.exited(Rc::new(move || {
                if let Some(p) = p.upgrade() {
                    if p.has_scroll() {
                        Core::scene().set_scroll_focus(None);
                    }
                }
            }));
        }

        if let Some(block) = block {
            pane.set_scroll_y_force(block.block().select_scroll.get());
            let p = Rc::downgrade(&pane);
            pane.update(Rc::new(move || {
                if let Some(p) = p.upgrade() {
                    block.block().select_scroll.set(p.get_scroll_y());
                }
            }));
        }

        pane.set_overscroll(false, false);
        main.add(pane).max_height(40.0 * rows as f32);
        table.top();
        table.add(main);
        let _ = Mathf::clamp01;
    }

    /// `buildTable(block, table, content.items(), () -> item, this::configure, rows, columns)` of a building that selects an item.
    pub fn build_items(block: &'static dyn BlockT, table: &Rc<Table>, build: &dyn crate::gen_::Buildingc, current: Rc<dyn Fn() -> Option<&'static crate::type_::item::Item>>, rows: i32, columns: i32) {
        let items: Vec<&'static dyn UnlockableT> = Vars::content().items().iter().map(|i| *i as &'static dyn UnlockableT).collect();
        let b = build.rc_buildingc();
        Self::build_table_full(
            Some(block),
            table,
            items,
            Rc::new(move || current().map(|i| i as &'static dyn UnlockableT)),
            Rc::new(move |c| {
                if let Some(b) = &b {
                    b.configure(c.map(|c| crate::io::type_io::JObj::Content(c.content())));
                }
            }),
            true,
            rows,
            columns,
        );
    }

    /// `buildTable(block, table, content.liquids(), () -> liquid, this::configure, rows, columns)` of a building that selects a liquid.
    pub fn build_liquids(block: &'static dyn BlockT, table: &Rc<Table>, build: &dyn crate::gen_::Buildingc, current: Rc<dyn Fn() -> Option<&'static dyn crate::type_::liquid::LiquidT>>, rows: i32, columns: i32) {
        let items: Vec<&'static dyn UnlockableT> = Vars::content().liquids().iter().map(|l| *l as &'static dyn UnlockableT).collect();
        let b = build.rc_buildingc();
        Self::build_table_full(
            Some(block),
            table,
            items,
            Rc::new(move || current().map(|l| l as &'static dyn UnlockableT)),
            Rc::new(move |c| {
                if let Some(b) = &b {
                    b.configure(c.map(|c| crate::io::type_io::JObj::Content(c.content())));
                }
            }),
            true,
            rows,
            columns,
        );
    }
}
