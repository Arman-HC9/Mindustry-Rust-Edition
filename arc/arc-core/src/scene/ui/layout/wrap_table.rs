// port of: Arc-160.8/arc-core/src/arc/scene/ui/layout/WrapTable.java

//! A table that lays its cells out left to right and wraps them to new rows when the width is exceeded (rows and columns
//! of the cells are ignored).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::table::{Table, TableHooks};
use crate::scene::element::{new_element, Element, ElementExt, ElementVt};
use crate::scene::style::drawable::DrawableRef;
use crate::util::align::Align;

thread_local! {
    static ROW_HEIGHTS: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
    static CELL_ROW: RefCell<Vec<i32>> = const { RefCell::new(Vec::new()) };
}

pub struct WrapTable {
    pub table: Table,
    last_compute_width: Cell<f32>,
}

impl WrapTable {
    pub const VT: ElementVt = ElementVt { class_name: "arc.scene.ui.layout.WrapTable", ..Table::VT };

    pub fn new_part() -> WrapTable {
        let table = Table::new();
        table.hooks.set(TableHooks { compute_size: Self::compute_size, layout_area: Self::layout_area });
        WrapTable { table, last_compute_width: Cell::new(-1.0) }
    }

    /// `new WrapTable()`
    pub fn new() -> Rc<WrapTable> {
        let t = new_element(Self::new_part());
        Table::init(&*t);
        t
    }

    /// `new WrapTable(Drawable background)`
    pub fn new_background(background: Option<DrawableRef>) -> Rc<WrapTable> {
        let t = Self::new();
        t.table.background(background);
        t
    }

    /// `new WrapTable(Drawable background, Cons<Table> cons)`
    pub fn new_background_cons(background: Option<DrawableRef>, cons: impl FnOnce(&WrapTable)) -> Rc<WrapTable> {
        let t = Self::new_background(background);
        cons(&t);
        t
    }

    /// `new WrapTable(Cons<Table> cons)`
    pub fn new_cons(cons: impl FnOnce(&WrapTable)) -> Rc<WrapTable> {
        let t = Self::new();
        cons(&t);
        t
    }

    fn w(this: &dyn Element) -> &WrapTable {
        this.find_class::<WrapTable>().unwrap()
    }

    fn compute_size(this: &dyn Element) {
        let s = Self::w(this);
        let t = &s.table;
        t.size_invalid.set(false);
        let cells: Vec<_> = t.cells.borrow().iter().cloned().collect();

        let mut max_cell_width = 0.0f32;
        let mut total_width = 0.0f32;

        for c in &cells {
            c.computed_pad_left.set(c.pad_left.get());
            c.computed_pad_top.set(c.pad_top.get());
            c.computed_pad_right.set(c.pad_right.get());
            c.computed_pad_bottom.set(c.pad_bottom.get());

            let mut pref_width = c.pref_width();
            let mut pref_height = c.pref_height();
            let min_width = c.min_width();
            let min_height = c.min_height();
            let max_width = c.max_width();
            let max_height = c.max_height();
            if pref_width < min_width {
                pref_width = min_width;
            }
            if pref_height < min_height {
                pref_height = min_height;
            }
            if max_width > 0.0 && pref_width > max_width {
                pref_width = max_width;
            }
            if max_height > 0.0 && pref_height > max_height {
                pref_height = max_height;
            }

            c.element_width.set(pref_width);
            c.element_height.set(pref_height);

            let cell_width = pref_width + c.computed_pad_left.get() + c.computed_pad_right.get();
            max_cell_width = max_cell_width.max(cell_width);
            total_width += cell_width;
        }

        let hpadding = t.get_margin_left() + t.get_margin_right();
        let vpadding = t.get_margin_top() + t.get_margin_bottom();

        t.table_min_width.set(max_cell_width + hpadding);
        t.table_pref_width.set(total_width + hpadding);

        let max_row_width = if s.last_compute_width.get() >= 0.0 { max_cell_width.max(s.last_compute_width.get()) } else { max_cell_width };
        let content_height = s.wrap_height(max_row_width);

        t.table_min_height.set(content_height + vpadding);
        t.table_pref_height.set(t.table_min_height.get());
    }

    fn wrap_height(&self, max_row_width: f32) -> f32 {
        let mut current_x = 0.0f32;
        let mut current_y = 0.0f32;
        let mut row_height = 0.0f32;

        for c in self.table.cells.borrow().iter() {
            let cell_width = c.element_width.get() + c.computed_pad_left.get() + c.computed_pad_right.get();
            let cell_height = c.element_height.get() + c.computed_pad_top.get() + c.computed_pad_bottom.get();

            if current_x > 0.0 && current_x + cell_width > max_row_width {
                current_y += row_height;
                current_x = 0.0;
                row_height = 0.0;
            }

            current_x += cell_width;
            row_height = row_height.max(cell_height);
        }

        current_y + row_height
    }

    fn layout_area(this: &dyn Element, layout_x: f32, layout_y: f32, layout_width: f32, layout_height: f32) {
        let s = Self::w(this);
        let t = &s.table;
        let cells: Vec<_> = t.cells.borrow().iter().cloned().collect();

        if t.size_invalid.get() {
            Self::compute_size(this);
        }

        let pad_left = t.get_margin_left();
        let hpadding = pad_left + t.get_margin_right();
        let pad_top = t.get_margin_top();
        let vpadding = pad_top + t.get_margin_bottom();

        let max_row_width = (layout_width - hpadding).max(0.0);

        // Recheck height against the real width, since computeSize may have guessed before width was set.
        if (max_row_width - s.last_compute_width.get()).abs() > 0.001 {
            s.last_compute_width.set(max_row_width);
            let new_min_height = s.wrap_height(max_row_width) + vpadding;
            if (new_min_height - t.table_min_height.get()).abs() > 0.001 {
                t.table_min_height.set(new_min_height);
                t.table_pref_height.set(new_min_height);
                this.invalidate_hierarchy();
            }
        }

        let (row_heights, cell_row) = {
            let mut row_heights = Vec::new();
            let mut cell_row = Vec::new();

            let mut current_x = 0.0f32;
            let mut row_height = 0.0f32;
            let mut content_width = 0.0f32;
            let mut row = 0;

            for c in &cells {
                let cell_width = c.element_width.get() + c.computed_pad_left.get() + c.computed_pad_right.get();
                let cell_height = c.element_height.get() + c.computed_pad_top.get() + c.computed_pad_bottom.get();

                if current_x > 0.0 && current_x + cell_width > max_row_width {
                    row_heights.push(row_height);
                    content_width = content_width.max(current_x);
                    current_x = 0.0;
                    row_height = 0.0;
                    row += 1;
                }

                cell_row.push(row);
                current_x += cell_width;
                row_height = row_height.max(cell_height);
            }

            row_heights.push(row_height);
            content_width = content_width.max(current_x);
            ROW_HEIGHTS.with(|r| *r.borrow_mut() = row_heights.clone());
            CELL_ROW.with(|r| *r.borrow_mut() = cell_row.clone());
            ((row_heights, content_width), cell_row)
        };
        let (row_heights, content_width) = row_heights;

        let mut content_height = 0.0f32;
        for h in &row_heights {
            content_height += *h;
        }

        let table_width = content_width + hpadding;
        let table_height = content_height + vpadding;

        let align = t.align.get();
        let mut x = layout_x + pad_left;
        if (align & Align::right) != 0 {
            x += layout_width - table_width;
        } else if (align & Align::left) == 0 {
            // Center
            x += (layout_width - table_width) / 2.0;
        }

        let mut y = layout_y + pad_top;
        if (align & Align::bottom) != 0 {
            y += layout_height - table_height;
        } else if (align & Align::top) == 0 {
            // Center
            y += (layout_height - table_height) / 2.0;
        }

        let mut current_x = 0.0f32;
        let mut current_y = y;
        let mut row = 0;

        for (i, c) in cells.iter().enumerate() {
            let cell_width = c.element_width.get() + c.computed_pad_left.get() + c.computed_pad_right.get();

            if cell_row[i] != row {
                current_y += row_heights[row as usize];
                current_x = 0.0;
                row = cell_row[i];
            }

            c.element_x.set(x + current_x + c.computed_pad_left.get());
            c.element_y.set(current_y + (row_heights[row as usize] - c.element_height.get() + c.computed_pad_top.get() - c.computed_pad_bottom.get()) / 2.0);

            current_x += cell_width;
        }
    }
}

crate::impl_element!(WrapTable, table, WrapTable::VT);

impl std::ops::Deref for WrapTable {
    type Target = Table;

    fn deref(&self) -> &Table {
        &self.table
    }
}
