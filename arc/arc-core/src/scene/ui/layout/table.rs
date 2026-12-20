// port of: Arc-160.8/arc-core/src/arc/scene/ui/layout/Table.java

//! A group that sizes and positions children using table constraints. By default, `getTouchable()` is
//! `Touchable#childrenOnly`.
//!
//! The preferred and minimum sizes are that of the children when laid out in columns and rows.
//! @author Nathan Sweet
//!
//! Port notes:
//! - `Table` methods take `&self`; the virtual calls they make (`invalidate`, `addChild`...) go through the outermost
//!   object (`self.self_ref()`), so a subclass (`Button`, `Dialog`...) keeps its overrides.
//! - `add(T element)` is [`Table::add`] (typed [`Cell<T>`]); `add()` (empty cell) is [`Table::add_empty`].
//! - The static `columnWeightedWidth`/`rowWeightedHeight` scratch arrays are thread-locals.
//!

use std::cell::{Cell as SCell, RefCell};
use std::rc::Rc;

use super::cell::{Cell, CellData, UNSET};
use super::scl::Scl;
use super::spacer::Spacer;
use super::widget_group::WidgetGroup;
use crate::core::Core;
use crate::func::boolc::Boolc;
use crate::func::boolp::Boolp;
use crate::func::cons::Cons;
use crate::func::floatc::Floatc;
use crate::func::floatp::Floatp;
use crate::func::prov::Prov;
use crate::graphics::color::Color;
use crate::graphics::g2d::batch::Runnable;
use crate::graphics::g2d::texture_region::TextureRegion;
use crate::scene::element::FnElement;
use crate::scene::style::texture_region_drawable::TextureRegionDrawable;
use crate::scene::ui::button::{Button, ButtonStyle};
use crate::scene::ui::check_box::CheckBox;
use crate::scene::ui::image::Image;
use crate::scene::ui::image_button::{ImageButton, ImageButtonStyle};
use crate::scene::ui::label::{Label, LabelStyle};
use crate::scene::ui::layout::collapser::Collapser;
use crate::scene::ui::layout::stack::Stack;
use crate::scene::ui::layout::wrap_table::WrapTable;
use crate::scene::ui::scroll_pane::{ScrollPane, ScrollPaneStyle};
use crate::scene::ui::slider::Slider;
use crate::scene::ui::text_area::TextArea;
use crate::scene::ui::text_button::{TextButton, TextButtonStyle};
use crate::scene::ui::text_field::{TextField, TextFieldFilter, TextFieldStyle};
use crate::scene::utils::elem::Elem;
use crate::graphics::g2d::draw::Draw;
use crate::rt::java::math_round_f;
use crate::scene::element::{new_element, same, Element, ElementExt, ElementRef, ElementVt};
use crate::scene::event::touchable::Touchable;
use crate::scene::group::Group;
use crate::scene::style::drawable::DrawableRef;
use crate::struct_::seq::Seq;
use crate::util::align::Align;

thread_local! {
    static COLUMN_WEIGHTED_WIDTH: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
    static ROW_WEIGHTED_HEIGHT: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
}

/// `Table.DrawRect`
pub type DrawRect = Rc<dyn Fn(f32, f32, f32, f32)>;

#[derive(Default)]
struct Sizes {
    column_min_width: Vec<f32>,
    row_min_height: Vec<f32>,
    column_pref_width: Vec<f32>,
    row_pref_height: Vec<f32>,
    column_width: Vec<f32>,
    row_height: Vec<f32>,
    expand_width: Vec<f32>,
    expand_height: Vec<f32>,
}

/// The overridable protected methods of `Table` (`computeSize`, `layout(float, float, float, float)`), replaced by
/// `WrapTable`.
#[derive(Clone, Copy)]
pub struct TableHooks {
    pub compute_size: fn(&dyn Element),
    pub layout_area: fn(&dyn Element, f32, f32, f32, f32),
}

pub struct Table {
    pub(crate) hooks: SCell<TableHooks>,
    pub widget: WidgetGroup,
    pub(crate) cells: RefCell<Seq<Rc<CellData>>>,
    pub(crate) cell_defaults: Rc<CellData>,
    pub(crate) margin_top: SCell<f32>,
    pub(crate) margin_left: SCell<f32>,
    pub(crate) margin_bot: SCell<f32>,
    pub(crate) margin_right: SCell<f32>,
    pub(crate) align: SCell<i32>,
    pub(crate) background: RefCell<Option<DrawableRef>>,
    pub(crate) round: SCell<bool>,
    pub(crate) columns: SCell<i32>,
    pub(crate) rows: SCell<i32>,
    pub(crate) implicit_end_row: SCell<bool>,
    pub(crate) row_defaults: RefCell<Option<Rc<CellData>>>,
    pub(crate) size_invalid: SCell<bool>,
    sizes: RefCell<Sizes>,
    pub(crate) table_min_width: SCell<f32>,
    pub(crate) table_min_height: SCell<f32>,
    pub(crate) table_pref_width: SCell<f32>,
    pub(crate) table_pref_height: SCell<f32>,
    pub(crate) clip: SCell<bool>,
}

impl Default for Table {
    fn default() -> Self {
        Self::new()
    }
}

/// `ensureSize(float[] array, int size)`: a new zeroed array if too small, else the array zeroed.
fn ensure_size(array: &mut Vec<f32>, size: i32) {
    let size = size.max(0) as usize;
    if array.len() < size {
        *array = vec![0.0; size];
    } else {
        array.iter_mut().for_each(|v| *v = 0.0);
    }
}

impl Table {
    pub const VT: ElementVt = ElementVt {
        class_name: "arc.scene.ui.layout.Table",
        draw: Self::draw,
        hit: Self::hit,
        invalidate: Self::invalidate,
        remove_child: Self::remove_child,
        clear_children: Self::clear_children,
        get_pref_width: Self::get_pref_width,
        get_pref_height: Self::get_pref_height,
        get_min_width: Self::get_min_width,
        get_min_height: Self::get_min_height,
        layout: Self::layout,
        ..WidgetGroup::VT
    };

    /// The `Table` part of a new table (Java `new Table()` without the `Rc`; see [`Table::create`]).
    pub fn new() -> Self {
        let t = Table {
            widget: WidgetGroup::new(),
            cells: RefCell::new(Seq::with_capacity(4)),
            cell_defaults: Rc::new(CellData::new()),
            margin_top: SCell::new(UNSET),
            margin_left: SCell::new(UNSET),
            margin_bot: SCell::new(UNSET),
            margin_right: SCell::new(UNSET),
            align: SCell::new(Align::center),
            background: RefCell::new(None),
            round: SCell::new(true),
            columns: SCell::new(0),
            rows: SCell::new(0),
            implicit_end_row: SCell::new(false),
            row_defaults: RefCell::new(None),
            size_invalid: SCell::new(true),
            sizes: RefCell::new(Sizes::default()),
            table_min_width: SCell::new(0.0),
            table_min_height: SCell::new(0.0),
            table_pref_width: SCell::new(0.0),
            table_pref_height: SCell::new(0.0),
            clip: SCell::new(false),
            hooks: SCell::new(TableHooks { compute_size: Table::compute_size_base, layout_area: Table::layout_area_base }),
        };
        t.widget.group.transform.set(false);
        t.widget.group.element.touchable.set(Touchable::childrenOnly);
        t
    }

    /// `new Table()`
    pub fn create() -> Rc<Table> {
        let t = new_element(Table::new());
        Table::init(&*t);
        t
    }

    /// The body of the `Table` constructor, once the element exists (links the default cell to the table).
    pub fn init(this: &dyn Element) {
        Self::t(this).cell_defaults.set_layout(&this.self_ref());
    }

    /// `new Table(Drawable background)`
    pub fn create_background(background: Option<DrawableRef>) -> Rc<Table> {
        let t = Self::create();
        t.background(background);
        t
    }

    /// `new Table(Drawable background, Cons<Table> cons)`
    pub fn create_background_cons(background: Option<DrawableRef>, cons: impl FnOnce(&Rc<Table>)) -> Rc<Table> {
        let t = Self::create_background(background);
        cons(&t);
        t
    }

    /// `new Table(Cons<Table> cons)`
    pub fn create_cons(cons: impl FnOnce(&Rc<Table>)) -> Rc<Table> {
        let t = Self::create();
        cons(&t);
        t
    }

    fn t(this: &dyn Element) -> &Table {
        this.find_class::<Table>().unwrap()
    }

    fn this(&self) -> ElementRef {
        let e: &dyn Element = self;
        e.self_ref()
    }

    fn obtain_cell(&self) -> Rc<CellData> {
        let cell = Rc::new(CellData::new());
        cell.set_layout(&self.this());
        cell
    }

    /// `fill()`: adds a table that fills this one.
    pub fn fill_table(&self) -> Rc<Table> {
        let table = Table::create();
        table.set_fill_parent(true);
        self.add(table.clone());
        table
    }

    pub fn draw(this: &dyn Element) {
        let t = Self::t(this);
        this.validate();
        if t.widget.group.is_transform() {
            let transform = Group::compute_transform(this);
            t.widget.group.apply_transform(&transform);
            t.draw_background(this, 0.0, 0.0);
            if t.clip.get() {
                Draw::flush();
                let pad_left = t.get_margin_left();
                let pad_bottom = t.get_margin_bottom();
                if this.clip_begin(pad_left, pad_bottom, this.get_width() - pad_left - t.get_margin_right(), this.get_height() - pad_bottom - t.get_margin_top()) {
                    this.draw_children();
                    Draw::flush();
                    this.clip_end();
                }
            } else {
                this.draw_children();
            }
            t.widget.group.reset_transform();
        } else {
            let b = this.base();
            t.draw_background(this, b.x.get(), b.y.get());
            WidgetGroup::draw(this);
        }
    }

    /// Called to draw the background, before clipping is applied (if enabled). Default implementation draws the background
    /// drawable.
    pub fn draw_background(&self, this: &dyn Element, x: f32, y: f32) {
        let Some(background) = self.background.borrow().clone() else { return };
        let b = this.base();
        let color = b.color.get();
        Draw::color_rgba(color.r, color.g, color.b, color.a * b.parent_alpha.get());
        background.draw(x, y, b.width.get(), b.height.get());
    }

    /// `background(Drawable background)`
    pub fn background(&self, background: Option<DrawableRef>) -> &Self {
        self.set_background(background);
        self
    }

    pub fn get_background(&self) -> Option<DrawableRef> {
        self.background.borrow().clone()
    }

    /// Sets the background drawable from the skin and adjusts the table's padding to match the background.
    pub fn set_background(&self, background: Option<DrawableRef>) {
        let same_bg = match (&*self.background.borrow(), &background) {
            (Some(a), Some(b)) => std::ptr::addr_eq(Rc::as_ptr(a), Rc::as_ptr(b)),
            (None, None) => true,
            _ => false,
        };
        if same_bg {
            return;
        }
        let pad_top_old = self.get_margin_top();
        let pad_left_old = self.get_margin_left();
        let pad_bottom_old = self.get_margin_bottom();
        let pad_right_old = self.get_margin_right();
        *self.background.borrow_mut() = background; // The default margin values use the background's padding.
        let pad_top_new = self.get_margin_top();
        let pad_left_new = self.get_margin_left();
        let pad_bottom_new = self.get_margin_bottom();
        let pad_right_new = self.get_margin_right();
        if pad_top_old + pad_bottom_old != pad_top_new + pad_bottom_new || pad_left_old + pad_right_old != pad_left_new + pad_right_new {
            self.this().invalidate_hierarchy();
        } else if pad_top_old != pad_top_new || pad_left_old != pad_left_new || pad_bottom_old != pad_bottom_new || pad_right_old != pad_right_new {
            self.this().invalidate();
        }
    }

    pub fn hit(this: &dyn Element, x: f32, y: f32, touchable: bool) -> Option<ElementRef> {
        let t = Self::t(this);
        if t.clip.get() {
            if touchable && this.base().touchable.get() == Touchable::disabled {
                return None;
            }
            if x < 0.0 || x >= this.get_width() || y < 0.0 || y >= this.get_height() {
                return None;
            }
        }
        Group::hit(this, x, y, touchable)
    }

    pub fn get_clip(&self) -> bool {
        self.clip.get()
    }

    /// Causes the contents to be clipped if they exceed the table element's bounds. Enabling clipping will set
    /// `setTransform(boolean)` to true.
    pub fn set_clip(&self, enabled: bool) {
        self.clip.set(enabled);
        let this = self.this();
        this.set_transform(enabled);
        this.invalidate();
    }

    pub fn invalidate(this: &dyn Element) {
        Self::t(this).size_invalid.set(true);
        WidgetGroup::invalidate(this);
    }

    /// Adds a new cell to the table with the specified element. (Java: `add(T element)`)
    pub fn add<T: Element>(&self, element: Rc<T>) -> Cell<T> {
        self.add_opt(Some(element as ElementRef)).cast()
    }

    /// Adds a new cell with an element given as an untyped reference.
    pub fn add_ref(&self, element: ElementRef) -> Cell {
        self.add_opt(Some(element))
    }

    /// Adds a cell without an element. (Java: `add()`)
    pub fn add_empty(&self) -> Cell {
        self.add_opt(None)
    }

    fn add_opt(&self, element: Option<ElementRef>) -> Cell {
        let cell = self.obtain_cell();
        *cell.element.borrow_mut() = element.clone();

        // The row was ended for layout, not by the user, so revert it.
        if self.implicit_end_row.get() {
            self.implicit_end_row.set(false);
            self.rows.set(self.rows.get() - 1);
            self.cells.borrow().peek().end_row.set(false);
        }

        {
            let cells = self.cells.borrow();
            let cell_count = cells.size();
            if cell_count > 0 {
                // Set cell column and row.
                let last_cell = cells.peek();
                if !last_cell.end_row.get() {
                    cell.column.set(last_cell.column.get() + last_cell.colspan.get());
                    cell.row.set(last_cell.row.get());
                } else {
                    cell.column.set(0);
                    cell.row.set(last_cell.row.get() + 1);
                }
                // Set the index of the cell above.
                if cell.row.get() > 0 {
                    'outer: for i in (0..cell_count).rev() {
                        let other = cells.get(i);
                        let mut column = other.column.get();
                        let nn = column + other.colspan.get();
                        while column < nn {
                            if column == cell.column.get() {
                                cell.cell_above_index.set(i);
                                break 'outer;
                            }
                            column += 1;
                        }
                    }
                }
            } else {
                cell.column.set(0);
                cell.row.set(0);
            }
        }
        self.cells.borrow_mut().add(cell.clone());

        cell.set(&self.cell_defaults);
        if let Some(element) = element {
            self.this().add_child(element);
        }
        Cell::from_data(cell)
    }

    /// `add(Element... elements)`
    pub fn add_all(&self, elements: Vec<ElementRef>) {
        for element in elements {
            self.add_ref(element);
        }
    }

    /// `table()`: adds a new empty table.
    pub fn table(&self) -> Cell<Table> {
        self.table_background(None)
    }

    /// `table(Drawable background)`
    pub fn table_background(&self, background: Option<DrawableRef>) -> Cell<Table> {
        let table = Table::create_background(background);
        self.add(table)
    }

    /// `table(Cons<Table> cons)`
    pub fn table_cons(&self, cons: impl FnOnce(&Rc<Table>)) -> Cell<Table> {
        let table = Table::create();
        cons(&table);
        self.add(table)
    }

    /// `table(Drawable background, Cons<Table> cons)`
    pub fn table_background_cons(&self, background: Option<DrawableRef>, cons: impl FnOnce(&Rc<Table>)) -> Cell<Table> {
        self.table_background_align_cons(background, Align::center, cons)
    }

    /// `table(Drawable background, int align, Cons<Table> cons)`
    pub fn table_background_align_cons(&self, background: Option<DrawableRef>, align: i32, cons: impl FnOnce(&Rc<Table>)) -> Cell<Table> {
        let table = Table::create_background(background);
        table.align(align);
        cons(&table);
        self.add(table)
    }

    pub fn spacer(&self, width: Floatp, height: Floatp) -> Cell<Spacer> {
        self.add(Spacer::new(width, height))
    }

    /// `spacerX(Floatp width)`
    pub fn spacer_x(&self, width: Floatp) -> Cell<Spacer> {
        self.add(Spacer::new(width, Rc::new(|| 0.0)))
    }

    /// `spacerY(Floatp height)`
    pub fn spacer_y(&self, height: Floatp) -> Cell<Spacer> {
        self.add(Spacer::new(Rc::new(|| 0.0), height))
    }

    pub fn remove_child(this: &dyn Element, element: &ElementRef, unfocus: bool) -> bool {
        if !Group::remove_child(this, element, unfocus) {
            return false;
        }
        if let Some(cell) = Self::t(this).get_cell(&**element) {
            *cell.element.borrow_mut() = None;
        }
        true
    }

    /// Removes all elements and cells from the table.
    pub fn clear_children(this: &dyn Element) {
        let t = Self::t(this);
        let cells: Vec<Rc<CellData>> = t.cells.borrow().iter().cloned().collect();
        for cell in cells.iter().rev() {
            if let Some(actor) = cell.element() {
                actor.remove();
            }
        }
        t.cells.borrow_mut().clear();
        t.rows.set(0);
        t.columns.set(0);
        *t.row_defaults.borrow_mut() = None;
        t.implicit_end_row.set(false);

        Group::clear_children(this);
    }

    /// Removes all elements and cells from the table (same as `clear()`) and additionally resets all table properties and
    /// cell, column, and row defaults.
    pub fn reset(&self) {
        self.this().clear_children();
        self.margin_top.set(UNSET);
        self.margin_left.set(UNSET);
        self.margin_bot.set(UNSET);
        self.margin_right.set(UNSET);
        self.align.set(Align::center);
        self.cell_defaults.reset();
    }

    /// Indicates that subsequent cells should be added to a new row and returns the cell values that will be used as the
    /// defaults for all cells in the new row.
    pub fn row(&self) -> &Self {
        if self.cells.borrow().size() > 0 {
            if !self.implicit_end_row.get() {
                self.end_row();
            }
            self.this().invalidate();
        }
        self.implicit_end_row.set(false);
        let row_defaults = self.obtain_cell();
        row_defaults.clear();
        *self.row_defaults.borrow_mut() = Some(row_defaults);
        self
    }

    pub(crate) fn end_row(&self) {
        let cells = self.cells.borrow();
        let mut row_columns = 0;
        for cell in cells.iter().rev() {
            if cell.end_row.get() {
                break;
            }
            row_columns += cell.colspan.get();
        }
        self.columns.set(self.columns.get().max(row_columns));
        self.rows.set(self.rows.get() + 1);
        cells.peek().end_row.set(true);
    }

    /// Returns the cell for the specified element in this table, or null.
    pub fn get_cell(&self, actor: &dyn Element) -> Option<Rc<CellData>> {
        self.cells.borrow().iter().find(|c| c.element().is_some_and(|e| same(&*e, actor))).cloned()
    }

    /// Returns the cells for this table.
    pub fn get_cells(&self) -> std::cell::RefMut<'_, Seq<Rc<CellData>>> {
        self.cells.borrow_mut()
    }

    pub fn get_pref_width(this: &dyn Element) -> f32 {
        let t = Self::t(this);
        if t.size_invalid.get() {
            (t.hooks.get().compute_size)(this);
        }
        let width = t.table_pref_width.get();
        match t.background.borrow().as_ref() {
            Some(bg) => width.max(bg.get_min_width()),
            None => width,
        }
    }

    pub fn get_pref_height(this: &dyn Element) -> f32 {
        let t = Self::t(this);
        if t.size_invalid.get() {
            (t.hooks.get().compute_size)(this);
        }
        let height = t.table_pref_height.get();
        match t.background.borrow().as_ref() {
            Some(bg) => height.max(bg.get_min_height()),
            None => height,
        }
    }

    pub fn get_min_width(this: &dyn Element) -> f32 {
        let t = Self::t(this);
        if t.size_invalid.get() {
            (t.hooks.get().compute_size)(this);
        }
        t.table_min_width.get()
    }

    pub fn get_min_height(this: &dyn Element) -> f32 {
        let t = Self::t(this);
        if t.size_invalid.get() {
            (t.hooks.get().compute_size)(this);
        }
        t.table_min_height.get()
    }

    /// The cell values that will be used as the defaults for all cells.
    pub fn defaults(&self) -> Cell {
        Cell::from_data(self.cell_defaults.clone())
    }

    /// Sets the margin of the top, left, bottom, and right sides of the table to the specified value.
    /// (Java: `margin(float pad)`)
    pub fn margin(&self, pad: f32) -> &Self {
        self.margin4(pad, pad, pad, pad);
        self
    }

    /// `margin(float top, float left, float bottom, float right)`
    pub fn margin4(&self, top: f32, left: f32, bottom: f32, right: f32) -> &Self {
        self.margin_top.set(Scl::scl(top));
        self.margin_left.set(Scl::scl(left));
        self.margin_bot.set(Scl::scl(bottom));
        self.margin_right.set(Scl::scl(right));
        self.size_invalid.set(true);
        self
    }

    /// Margin at the top edge of the table.
    pub fn margin_top(&self, pad_top: f32) -> &Self {
        self.margin_top.set(Scl::scl(pad_top));
        self.size_invalid.set(true);
        self
    }

    /// Margin at the left edge of the table.
    pub fn margin_left(&self, pad_left: f32) -> &Self {
        self.margin_left.set(Scl::scl(pad_left));
        self.size_invalid.set(true);
        self
    }

    /// Margin at the bottom edge of the table.
    pub fn margin_bottom(&self, pad_bottom: f32) -> &Self {
        self.margin_bot.set(Scl::scl(pad_bottom));
        self.size_invalid.set(true);
        self
    }

    /// Margin at the right edge of the table.
    pub fn margin_right(&self, pad_right: f32) -> &Self {
        self.margin_right.set(Scl::scl(pad_right));
        self.size_invalid.set(true);
        self
    }

    /// Alignment of the logical table within the table element. Set to `Align#center`, `Align#top`, `Align#bottom`,
    /// `Align#left`, `Align#right`, or any combination of those.
    pub fn align(&self, align: i32) -> &Self {
        self.align.set(align);
        self
    }

    /// Sets the alignment of the logical table within the table element to `Align#center`. This clears any other
    /// alignment.
    pub fn center(&self) -> &Self {
        self.align.set(Align::center);
        self
    }

    /// Adds `Align#top` and clears `Align#bottom` for the alignment of the logical table within the table element.
    pub fn top(&self) -> &Self {
        self.align.set((self.align.get() | Align::top) & !Align::bottom);
        self
    }

    /// Adds `Align#left` and clears `Align#right` for the alignment of the logical table within the table element.
    pub fn left(&self) -> &Self {
        self.align.set((self.align.get() | Align::left) & !Align::right);
        self
    }

    /// Adds `Align#bottom` and clears `Align#top` for the alignment of the logical table within the table element.
    pub fn bottom(&self) -> &Self {
        self.align.set((self.align.get() | Align::bottom) & !Align::top);
        self
    }

    /// Adds `Align#right` and clears `Align#left` for the alignment of the logical table within the table element.
    pub fn right(&self) -> &Self {
        self.align.set((self.align.get() | Align::right) & !Align::left);
        self
    }

    pub fn get_margin_top(&self) -> f32 {
        if self.margin_top.get() != UNSET {
            self.margin_top.get()
        } else {
            self.background.borrow().as_ref().map_or(0.0, |b| b.get_top_height())
        }
    }

    pub fn get_margin_left(&self) -> f32 {
        if self.margin_left.get() != UNSET {
            self.margin_left.get()
        } else {
            self.background.borrow().as_ref().map_or(0.0, |b| b.get_left_width())
        }
    }

    pub fn get_margin_bottom(&self) -> f32 {
        if self.margin_bot.get() != UNSET {
            self.margin_bot.get()
        } else {
            self.background.borrow().as_ref().map_or(0.0, |b| b.get_bottom_height())
        }
    }

    pub fn get_margin_right(&self) -> f32 {
        if self.margin_right.get() != UNSET {
            self.margin_right.get()
        } else {
            self.background.borrow().as_ref().map_or(0.0, |b| b.get_right_width())
        }
    }

    pub fn get_align(&self) -> i32 {
        self.align.get()
    }

    /// Returns the row index for the y coordinate, or -1 if there are no cells.
    /// @param y The y coordinate, where 0 is the top of the table.
    pub fn get_row(&self, mut y: f32) -> i32 {
        let cells = self.cells.borrow();
        let mut row = 0;
        y += self.get_margin_top();
        let n = cells.size();
        if n == 0 {
            return -1;
        }
        if n == 1 {
            return 0;
        }
        let mut i = 0;
        while i < n {
            let c = cells.get(i);
            i += 1;
            if c.element_y.get() + c.computed_pad_top.get() < y {
                break;
            }
            if c.end_row.get() {
                row += 1;
            }
        }
        row
    }

    /// If true (the default), positions and sizes are rounded to integers.
    pub fn set_round(&self, round: bool) {
        self.round.set(round);
    }

    pub fn get_rows(&self) -> i32 {
        self.rows.get()
    }

    pub fn get_columns(&self) -> i32 {
        self.columns.get()
    }

    /// @return The height of the specified row.
    pub fn get_row_height(&self, row_index: i32) -> f32 {
        self.sizes.borrow().row_height[row_index as usize]
    }

    /// @return The width of the specified column.
    pub fn get_column_width(&self, column_index: i32) -> f32 {
        self.sizes.borrow().column_width[column_index as usize]
    }

    pub fn layout(this: &dyn Element) {
        let t = Self::t(this);
        let width = this.get_width();
        let height = this.get_height();

        (t.hooks.get().layout_area)(this, 0.0, 0.0, width, height);

        let cells: Vec<Rc<CellData>> = t.cells.borrow().iter().cloned().collect();
        if t.round.get() {
            for c in &cells {
                let actor_width = math_round_f(c.element_width.get()) as f32;
                let actor_height = math_round_f(c.element_height.get()) as f32;
                let actor_x = math_round_f(c.element_x.get()) as f32;
                let actor_y = height - math_round_f(c.element_y.get()) as f32 - actor_height;
                c.set_bounds(actor_x, actor_y, actor_width, actor_height);
                if let Some(actor) = c.element() {
                    actor.set_bounds(actor_x, actor_y, actor_width, actor_height);
                }
            }
        } else {
            for c in &cells {
                let actor_height = c.element_height.get();
                let actor_y = height - c.element_y.get() - actor_height;
                c.element_y.set(actor_y);
                if let Some(actor) = c.element() {
                    actor.set_bounds(c.element_x.get(), actor_y, c.element_width.get(), actor_height);
                }
            }
        }
        // Validate children separately from sizing actors to ensure actors without a cell are validated.
        for child in this.get_children() {
            child.validate();
        }
    }

    /// `computeSize()` of `Table`.
    pub(crate) fn compute_size_base(this: &dyn Element) {
        let self_ = Self::t(this);
        self_.size_invalid.set(false);

        let cells: Vec<Rc<CellData>> = self_.cells.borrow().iter().cloned().collect();
        let cell_count = cells.len();

        // Implicitly End the row for layout purposes.
        if cell_count > 0 && !cells[cell_count - 1].end_row.get() {
            self_.end_row();
            self_.implicit_end_row.set(true);
        }

        let columns = self_.columns.get();
        let rows = self_.rows.get();
        let mut s = self_.sizes.borrow_mut();
        ensure_size(&mut s.column_min_width, columns);
        ensure_size(&mut s.row_min_height, rows);
        ensure_size(&mut s.column_pref_width, columns);
        ensure_size(&mut s.row_pref_height, rows);
        ensure_size(&mut s.column_width, columns);
        ensure_size(&mut s.row_height, rows);
        ensure_size(&mut s.expand_width, columns);
        ensure_size(&mut s.expand_height, rows);
        drop(s);

        for c in &cells {
            let column = c.column.get() as usize;
            let row = c.row.get() as usize;
            let colspan = c.colspan.get();

            {
                let mut s = self_.sizes.borrow_mut();
                // Collect rows that expand and colspan=1 columns that expand.
                if c.expand_y.get() != 0 && s.expand_height[row] == 0.0 {
                    s.expand_height[row] = c.expand_y.get() as f32;
                }
                if colspan == 1 && c.expand_x.get() != 0 && s.expand_width[column] == 0.0 {
                    s.expand_width[column] = c.expand_x.get() as f32;
                }
            }

            // Compute padding for cells.
            c.computed_pad_left.set(c.pad_left.get());
            c.computed_pad_top.set(c.pad_top.get());
            c.computed_pad_right.set(c.pad_right.get());
            c.computed_pad_bottom.set(c.pad_bottom.get());

            // Determine minimum and preferred cell sizes.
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

            let mut s = self_.sizes.borrow_mut();
            if colspan == 1 {
                // Spanned column min and pref width is added later.
                let hpadding = c.computed_pad_left.get() + c.computed_pad_right.get();
                s.column_pref_width[column] = s.column_pref_width[column].max(pref_width + hpadding);
                s.column_min_width[column] = s.column_min_width[column].max(min_width + hpadding);
            }
            let vpadding = c.computed_pad_top.get() + c.computed_pad_bottom.get();
            s.row_pref_height[row] = s.row_pref_height[row].max(pref_height + vpadding);
            s.row_min_height[row] = s.row_min_height[row].max(min_height + vpadding);
        }

        let mut uniform_min_width = 0.0f32;
        let mut uniform_min_height = 0.0f32;
        let mut uniform_pref_width = 0.0f32;
        let mut uniform_pref_height = 0.0f32;
        {
            let mut s = self_.sizes.borrow_mut();
            for c in &cells {
                let column = c.column.get() as usize;

                // Colspan with expand will expand all spanned columns if none of the spanned columns have expand.
                let expand_x = c.expand_x.get();
                if expand_x != 0 {
                    let nn = column + c.colspan.get() as usize;
                    if !(column..nn).any(|ii| s.expand_width[ii] != 0.0) {
                        for ii in column..nn {
                            s.expand_width[ii] = expand_x as f32;
                        }
                    }
                }

                // Collect uniform sizes.
                if c.uniform_x.get() && c.colspan.get() == 1 {
                    let hpadding = c.computed_pad_left.get() + c.computed_pad_right.get();
                    uniform_min_width = uniform_min_width.max(s.column_min_width[column] - hpadding);
                    uniform_pref_width = uniform_pref_width.max(s.column_pref_width[column] - hpadding);
                }
                if c.uniform_y.get() {
                    let vpadding = c.computed_pad_top.get() + c.computed_pad_bottom.get();
                    let row = c.row.get() as usize;
                    uniform_min_height = uniform_min_height.max(s.row_min_height[row] - vpadding);
                    uniform_pref_height = uniform_pref_height.max(s.row_pref_height[row] - vpadding);
                }
            }

            // Size uniform cells to the same width/height.
            if uniform_pref_width > 0.0 || uniform_pref_height > 0.0 {
                for c in &cells {
                    if uniform_pref_width > 0.0 && c.uniform_x.get() && c.colspan.get() == 1 {
                        let hpadding = c.computed_pad_left.get() + c.computed_pad_right.get();
                        let column = c.column.get() as usize;
                        s.column_min_width[column] = uniform_min_width + hpadding;
                        s.column_pref_width[column] = uniform_pref_width + hpadding;
                    }
                    if uniform_pref_height > 0.0 && c.uniform_y.get() {
                        let vpadding = c.computed_pad_top.get() + c.computed_pad_bottom.get();
                        let row = c.row.get() as usize;
                        s.row_min_height[row] = uniform_min_height + vpadding;
                        s.row_pref_height[row] = uniform_pref_height + vpadding;
                    }
                }
            }
        }

        // Distribute any additional min and pref width added by colspanned cells to the columns spanned.
        for c in &cells {
            let colspan = c.colspan.get();
            if colspan == 1 {
                continue;
            }
            let column = c.column.get() as usize;

            let min_width = c.min_width();
            let mut pref_width = c.pref_width();
            let max_width = c.max_width();
            if pref_width < min_width {
                pref_width = min_width;
            }
            if max_width > 0.0 && pref_width > max_width {
                pref_width = max_width;
            }

            let mut s = self_.sizes.borrow_mut();
            let mut spanned_min_width = -(c.computed_pad_left.get() + c.computed_pad_right.get());
            let mut spanned_pref_width = spanned_min_width;
            let mut total_expand_width = 0.0f32;
            for ii in column..column + colspan as usize {
                spanned_min_width += s.column_min_width[ii];
                spanned_pref_width += s.column_pref_width[ii];
                total_expand_width += s.expand_width[ii]; // Distribute extra space using expand, if any columns have expand.
            }

            let extra_min_width = (min_width - spanned_min_width).max(0.0);
            let extra_pref_width = (pref_width - spanned_pref_width).max(0.0);
            for ii in column..column + colspan as usize {
                let ratio = if total_expand_width == 0.0 { 1.0 / colspan as f32 } else { s.expand_width[ii] / total_expand_width };
                s.column_min_width[ii] += extra_min_width * ratio;
                s.column_pref_width[ii] += extra_pref_width * ratio;
            }
        }

        // Determine table min and pref size.
        let mut table_min_width = 0.0f32;
        let mut table_min_height = 0.0f32;
        let mut table_pref_width = 0.0f32;
        let mut table_pref_height = 0.0f32;
        {
            let s = self_.sizes.borrow();
            for i in 0..columns as usize {
                table_min_width += s.column_min_width[i];
                table_pref_width += s.column_pref_width[i];
            }
            for i in 0..rows as usize {
                table_min_height += s.row_min_height[i];
                table_pref_height += s.row_min_height[i].max(s.row_pref_height[i]);
            }
        }
        let hpadding = self_.get_margin_left() + self_.get_margin_right();
        let vpadding = self_.get_margin_top() + self_.get_margin_bottom();
        table_min_width += hpadding;
        table_min_height += vpadding;
        self_.table_min_width.set(table_min_width);
        self_.table_min_height.set(table_min_height);
        self_.table_pref_width.set((table_pref_width + hpadding).max(table_min_width));
        self_.table_pref_height.set((table_pref_height + vpadding).max(table_min_height));
    }

    /// Positions and sizes children of the table using the cell associated with each child. The values given are the
    /// position within the parent and size of the table. (Java: `layout(float, float, float, float)`)
    pub(crate) fn layout_area_base(this: &dyn Element, layout_x: f32, layout_y: f32, layout_width: f32, layout_height: f32) {
        let self_ = Self::t(this);
        let cells: Vec<Rc<CellData>> = self_.cells.borrow().iter().cloned().collect();

        if self_.size_invalid.get() {
            (self_.hooks.get().compute_size)(this);
        }

        let pad_left = self_.get_margin_left();
        let hpadding = pad_left + self_.get_margin_right();
        let pad_top = self_.get_margin_top();
        let vpadding = pad_top + self_.get_margin_bottom();

        let columns = self_.columns.get() as usize;
        let rows = self_.rows.get() as usize;
        let mut s = self_.sizes.borrow_mut();
        let s = &mut *s;

        let mut total_expand_width = 0.0f32;
        let mut total_expand_height = 0.0f32;
        for i in 0..columns {
            total_expand_width += s.expand_width[i];
        }
        for i in 0..rows {
            total_expand_height += s.expand_height[i];
        }

        // Size columns and rows between min and pref size using (preferred - min) size to weight distribution of extra space.
        let table_min_width = self_.table_min_width.get();
        let table_min_height = self_.table_min_height.get();
        let total_grow_width = self_.table_pref_width.get() - table_min_width;
        let column_weighted_width: Vec<f32> = if total_grow_width == 0.0 {
            s.column_min_width.clone()
        } else {
            let extra_width = total_grow_width.min((layout_width - table_min_width).max(0.0));
            COLUMN_WEIGHTED_WIDTH.with(|w| {
                let mut w = w.borrow_mut();
                ensure_size(&mut w, columns as i32);
                for i in 0..columns {
                    let grow_width = s.column_pref_width[i] - s.column_min_width[i];
                    let grow_ratio = grow_width / total_grow_width;
                    w[i] = s.column_min_width[i] + extra_width * grow_ratio;
                }
                w.clone()
            })
        };

        let total_grow_height = self_.table_pref_height.get() - table_min_height;
        let row_weighted_height: Vec<f32> = if total_grow_height == 0.0 {
            s.row_min_height.clone()
        } else {
            ROW_WEIGHTED_HEIGHT.with(|w| {
                let mut w = w.borrow_mut();
                ensure_size(&mut w, rows as i32);
                let extra_height = total_grow_height.min((layout_height - table_min_height).max(0.0));
                for i in 0..rows {
                    let grow_height = s.row_pref_height[i] - s.row_min_height[i];
                    let grow_ratio = grow_height / total_grow_height;
                    w[i] = s.row_min_height[i] + extra_height * grow_ratio;
                }
                w.clone()
            })
        };

        // Determine actor and cell sizes (before expand or fill).
        for c in &cells {
            let column = c.column.get() as usize;
            let row = c.row.get() as usize;

            let mut spanned_weighted_width = 0.0f32;
            let colspan = c.colspan.get() as usize;
            for w in &column_weighted_width[column..column + colspan] {
                spanned_weighted_width += *w;
            }
            let weighted_height = row_weighted_height[row];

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

            c.element_width.set((spanned_weighted_width - c.computed_pad_left.get() - c.computed_pad_right.get()).min(pref_width));
            c.element_height.set((weighted_height - c.computed_pad_top.get() - c.computed_pad_bottom.get()).min(pref_height));

            if colspan == 1 {
                s.column_width[column] = s.column_width[column].max(spanned_weighted_width);
            }
            s.row_height[row] = s.row_height[row].max(weighted_height);
        }

        // Distribute remaining space to any expanding columns/rows.
        if total_expand_width > 0.0 {
            let mut extra = layout_width - hpadding;
            for i in 0..columns {
                extra -= s.column_width[i];
            }
            let mut used = 0.0f32;
            let mut last_index = 0;
            for i in 0..columns {
                if s.expand_width[i] == 0.0 {
                    continue;
                }
                let amount = extra * s.expand_width[i] / total_expand_width;
                s.column_width[i] += amount;
                used += amount;
                last_index = i;
            }
            s.column_width[last_index] += extra - used;
        }
        if total_expand_height > 0.0 {
            let mut extra = layout_height - vpadding;
            for i in 0..rows {
                extra -= s.row_height[i];
            }
            let mut used = 0.0f32;
            let mut last_index = 0;
            for i in 0..rows {
                if s.expand_height[i] == 0.0 {
                    continue;
                }
                let amount = extra * s.expand_height[i] / total_expand_height;
                s.row_height[i] += amount;
                used += amount;
                last_index = i;
            }
            s.row_height[last_index] += extra - used;
        }

        // Distribute any additional width added by colspanned cells to the columns spanned.
        for c in &cells {
            let colspan = c.colspan.get();
            if colspan == 1 {
                continue;
            }

            let mut extra_width = 0.0f32;
            let start = c.column.get() as usize;
            for column in start..start + colspan as usize {
                extra_width += column_weighted_width[column] - s.column_width[column];
            }
            extra_width -= (c.computed_pad_left.get() + c.computed_pad_right.get()).max(0.0);

            extra_width /= colspan as f32;
            if extra_width > 0.0 {
                for column in start..start + colspan as usize {
                    s.column_width[column] += extra_width;
                }
            }
        }

        // Determine table size.
        let mut table_width = hpadding;
        let mut table_height = vpadding;
        for i in 0..columns {
            table_width += s.column_width[i];
        }
        for i in 0..rows {
            table_height += s.row_height[i];
        }

        // Position table within the container.
        let align = self_.align.get();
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

        // Position actors within cells.
        let mut current_x = x;
        let mut current_y = y;
        for c in &cells {
            let mut spanned_cell_width = 0.0f32;
            let start = c.column.get() as usize;
            for column in start..start + c.colspan.get() as usize {
                spanned_cell_width += s.column_width[column];
            }
            spanned_cell_width -= c.computed_pad_left.get() + c.computed_pad_right.get();

            current_x += c.computed_pad_left.get();

            let fill_x = c.fill_x.get();
            let fill_y = c.fill_y.get();
            if fill_x > 0.0 {
                c.element_width.set((spanned_cell_width * fill_x).max(c.min_width()));
                // (Java reads the raw `maxWidth` field here, not `maxWidth()`.)
                let max_width = c.max_width.get();
                if max_width > 0.0 {
                    c.element_width.set(c.element_width.get().min(max_width));
                }
            }
            let row_height = s.row_height[c.row.get() as usize];
            if fill_y > 0.0 {
                c.element_height.set((row_height * fill_y - c.computed_pad_top.get() - c.computed_pad_bottom.get()).max(c.min_height()));
                let max_height = c.max_height();
                if max_height > 0.0 {
                    c.element_height.set(c.element_height.get().min(max_height));
                }
            }

            let align = c.align.get();
            if (align & Align::left) != 0 {
                c.element_x.set(current_x);
            } else if (align & Align::right) != 0 {
                c.element_x.set(current_x + spanned_cell_width - c.element_width.get());
            } else {
                c.element_x.set(current_x + (spanned_cell_width - c.element_width.get()) / 2.0);
            }

            if (align & Align::top) != 0 {
                c.element_y.set(current_y + c.computed_pad_top.get());
            } else if (align & Align::bottom) != 0 {
                c.element_y.set(current_y + row_height - c.element_height.get() - c.computed_pad_bottom.get());
            } else {
                c.element_y.set(current_y + (row_height - c.element_height.get() + c.computed_pad_top.get() - c.computed_pad_bottom.get()) / 2.0);
            }

            if c.end_row.get() {
                current_x = x;
                current_y += row_height;
            } else {
                current_x += spanned_cell_width + c.computed_pad_right.get();
            }
        }
    }

    /// `Group.fill(DrawRect rect)`: adds an element filling the group that draws `rect` (it does not capture touches).
    pub fn fill_group(group: &dyn Element, rect: DrawRect) -> ElementRef {
        let gweak = std::rc::Rc::downgrade(&group.self_ref());
        let e = crate::scene::element::FnElement::new(move |_this| {
            if let Some(g) = gweak.upgrade() {
                rect(0.0, 0.0, g.base().width.get(), g.base().height.get());
            }
        });
        e.set_fill_parent(true);
        //usually this area is used for drawing, and should not capture touch events
        e.base().touchable.set(Touchable::disabled);
        let e: ElementRef = e;
        group.add_child(e.clone());
        e
    }

    /// `Group.fill(Drawable background, Cons<Table> cons)`: adds a table that fills the group.
    pub fn fill_group_table(group: &dyn Element, background: Option<DrawableRef>, cons: impl FnOnce(&Rc<Table>)) {
        let table = match background {
            None => Table::create(),
            Some(b) => Table::create_background(Some(b)),
        };
        table.set_fill_parent(true);
        group.add_child(table.clone());
        cons(&table);
    }
}

/// The widget helpers of `Table` (Java overloads are suffixed).
impl Table {
    /// `collapser(Cons<Table> cons, Boolp shown)`
    pub fn collapser_cons(&self, cons: impl FnOnce(&Rc<Table>), shown: Boolp) -> Cell<Collapser> {
        self.collapser_cons_animate(cons, false, shown)
    }

    /// `collapser(Table table, Boolp shown)`
    pub fn collapser(&self, table: Rc<Table>, shown: Boolp) -> Cell<Collapser> {
        self.collapser_animate(table, false, shown)
    }

    /// `collapser(Cons<Table> cons, boolean animate, Boolp shown)`
    pub fn collapser_cons_animate(&self, cons: impl FnOnce(&Rc<Table>), animate: bool, shown: Boolp) -> Cell<Collapser> {
        let col = Collapser::new_cons(cons, !shown());
        col.set_collapsed_animate_by(animate, Rc::new(move || !shown()));
        self.add(col)
    }

    /// `collapser(Table table, boolean animate, Boolp shown)`
    pub fn collapser_animate(&self, table: Rc<Table>, animate: bool, shown: Boolp) -> Cell<Collapser> {
        let col = Collapser::new(table, !shown());
        col.set_collapsed_animate_by(animate, Rc::new(move || !shown()));
        self.add(col)
    }

    /// `wrapTable(Cons<WrapTable> cons)`
    pub fn wrap_table(&self, cons: impl FnOnce(&Rc<WrapTable>)) -> Cell<WrapTable> {
        let table = WrapTable::new();
        cons(&table);
        self.add(table)
    }

    /// `label(Prov<CharSequence> text)`
    pub fn label(&self, text: Prov<String>) -> Cell<Label> {
        self.add(Label::new_prov(text))
    }

    /// `labelWrap(Prov<CharSequence> text)`
    pub fn label_wrap_prov(&self, text: Prov<String>) -> Cell<Label> {
        let label = Label::new_prov(text);
        label.set_wrap(true);
        self.add(label)
    }

    /// `labelWrap(String text)`
    pub fn label_wrap(&self, text: &str) -> Cell<Label> {
        let label = Label::new(text);
        label.set_wrap(true);
        self.add(label)
    }

    /// `pane(Cons<Table> consumer)`
    pub fn pane_cons(&self, consumer: impl FnOnce(&Rc<Table>)) -> Cell<ScrollPane> {
        self.pane_style_cons(Core::scene().get_style::<ScrollPaneStyle>(), consumer)
    }

    /// `pane(ScrollPaneStyle style, Cons<Table> consumer)`
    pub fn pane_style_cons(&self, style: Rc<ScrollPaneStyle>, consumer: impl FnOnce(&Rc<Table>)) -> Cell<ScrollPane> {
        let table = Table::create();
        consumer(&table);
        let pane = ScrollPane::new_style(Some(table), style);
        self.add(pane)
    }

    /// `pane(ScrollPaneStyle style, Element element)`
    pub fn pane_style(&self, style: Rc<ScrollPaneStyle>, element: ElementRef) -> Cell<ScrollPane> {
        let pane = ScrollPane::new_style(Some(element), style);
        self.add(pane)
    }

    /// `pane(Element element)`
    pub fn pane(&self, element: ElementRef) -> Cell<ScrollPane> {
        self.pane_style(Core::scene().get_style::<ScrollPaneStyle>(), element)
    }

    /// `add(CharSequence text)`
    pub fn add_str(&self, text: &str) -> Cell<Label> {
        self.add(Label::new(text))
    }

    /// `add(CharSequence text, float scl)`
    pub fn add_str_scl(&self, text: &str, scl: f32) -> Cell<Label> {
        let l = Label::new(text);
        l.set_font_scale(scl);
        self.add(l)
    }

    /// `add(CharSequence text, LabelStyle labelStyle, float scl)`
    pub fn add_str_style_scl(&self, text: &str, label_style: &LabelStyle, scl: f32) -> Cell<Label> {
        let l = Label::new_style(Some(text), Some(label_style));
        l.set_font_scale(scl);
        self.add(l)
    }

    /// `add(CharSequence text, Color color, float scl)`
    pub fn add_str_color_scl(&self, text: &str, color: Color, scl: f32) -> Cell<Label> {
        let l = Label::new(text);
        l.set_color(&color);
        l.set_font_scale(scl);
        self.add(l)
    }

    /// `add(CharSequence text, LabelStyle labelStyle)`
    pub fn add_str_style(&self, text: &str, label_style: &LabelStyle) -> Cell<Label> {
        self.add(Label::new_style(Some(text), Some(label_style)))
    }

    /// `add(CharSequence text, Color color)`
    pub fn add_str_color(&self, text: &str, color: Color) -> Cell<Label> {
        let font = Core::scene().get_style::<LabelStyle>().font.clone();
        self.add(Label::new_style(Some(text), Some(&LabelStyle::new_font(font, Some(color)))))
    }

    /// `stack(Element... elements)`
    pub fn stack(&self, elements: Vec<ElementRef>) -> Cell<Stack> {
        let stack = Stack::new(Vec::new());
        for e in elements {
            stack.add_child(e);
        }
        self.add(stack)
    }

    /// `image(Prov<TextureRegion> reg)`
    pub fn image_prov(&self, reg: Prov<TextureRegion>) -> Cell<Image> {
        let first = reg();
        self.add(Image::new_region(&first)).update(move |i| {
            if let Some(d) = i.get_drawable() {
                d.as_any().downcast_ref::<TextureRegionDrawable>().unwrap_or_else(|| panic!("ClassCastException: not a TextureRegionDrawable")).set_region(&reg());
            }
            i.layout();
        })
    }

    /// `imageDraw(Prov<Drawable> reg)`
    pub fn image_draw(&self, reg: Prov<DrawableRef>) -> Cell<Image> {
        self.add(Image::new_drawable(Some(reg()))).update(move |i| {
            i.set_drawable(Some(reg()));
            i.layout();
        })
    }

    /// `image()`
    pub fn image_empty(&self) -> Cell<Image> {
        self.add(Image::new())
    }

    /// `image(Drawable name)`
    pub fn image(&self, name: Option<DrawableRef>) -> Cell<Image> {
        self.add(Image::new_drawable(name))
    }

    /// `image(Drawable name, Color color)`
    pub fn image_color(&self, name: Option<DrawableRef>, color: Color) -> Cell<Image> {
        let image = Image::new_drawable(name);
        image.set_color(&color);
        self.add(image)
    }

    /// `image(TextureRegion region)`
    pub fn image_region(&self, region: &TextureRegion) -> Cell<Image> {
        self.add(Image::new_region(region))
    }

    /// `check(String text, Boolc listener)`
    pub fn check(&self, text: &str, listener: Option<Boolc>) -> Cell<CheckBox> {
        let button = Elem::new_check(text, listener);
        self.add(button)
    }

    /// `check(String text, boolean checked, Boolc listener)`
    pub fn check_checked(&self, text: &str, checked: bool, listener: Option<Boolc>) -> Cell<CheckBox> {
        let button = Elem::new_check(text, listener);
        button.set_checked(checked);
        self.add(button)
    }

    /// `check(String text, float imagesize, boolean checked, Boolc listener)`
    pub fn check_size(&self, text: &str, imagesize: f32, checked: bool, listener: Option<Boolc>) -> Cell<CheckBox> {
        let button = Elem::new_check(text, listener);
        button.get_image_cell().size(imagesize);
        button.set_checked(checked);
        self.add(button)
    }

    /// `button(Cons<Button> cons, Runnable listener)`
    pub fn button_cons(&self, cons: impl FnOnce(&Rc<Button>), listener: Runnable) -> Cell<Button> {
        let button = Button::new();
        button.clear_children();
        button.clicked(listener);
        cons(&button);
        self.add(button)
    }

    /// `button(Cons<Button> cons, ButtonStyle style, Runnable listener)`
    pub fn button_cons_style(&self, cons: impl FnOnce(&Rc<Button>), style: Rc<ButtonStyle>, listener: Runnable) -> Cell<Button> {
        let button = Button::new_style(style);
        button.clear_children();
        button.clicked(listener);
        cons(&button);
        self.add(button)
    }

    /// `button(String text, Runnable listener)`
    pub fn button(&self, text: &str, listener: Option<Runnable>) -> Cell<TextButton> {
        let button = Elem::new_button(text, listener);
        self.add(button)
    }

    /// `button(String text, TextButtonStyle style, Runnable listener)`
    pub fn button_style(&self, text: &str, style: Rc<TextButtonStyle>, listener: Option<Runnable>) -> Cell<TextButton> {
        let button = Elem::new_button_style(text, style, listener);
        self.add(button)
    }

    /// `button(Drawable icon, Runnable listener)`
    pub fn button_icon(&self, icon: Option<DrawableRef>, listener: Option<Runnable>) -> Cell<ImageButton> {
        let button = Elem::new_image_button(icon, listener);
        self.add(button)
    }

    /// `button(Drawable icon, float isize, Runnable listener)`
    pub fn button_icon_size(&self, icon: Option<DrawableRef>, isize: f32, listener: Option<Runnable>) -> Cell<ImageButton> {
        let button = Elem::new_image_button(icon, listener);
        button.resize_image(isize);
        self.add(button)
    }

    /// `button(Drawable icon, ImageButtonStyle style, float isize, Runnable listener)`
    pub fn button_icon_style_size(&self, icon: Option<DrawableRef>, style: Rc<ImageButtonStyle>, isize: f32, listener: Runnable) -> Cell<ImageButton> {
        let button = ImageButton::new_icon_style(icon, style);
        button.clicked(listener);
        button.resize_image(isize);
        self.add(button)
    }

    /// `button(Drawable icon, ImageButtonStyle style, Runnable listener)`
    pub fn button_icon_style(&self, icon: DrawableRef, style: Rc<ImageButtonStyle>, listener: Runnable) -> Cell<ImageButton> {
        let size = icon.image_size();
        let button = ImageButton::new_icon_style(Some(icon), style);
        button.clicked(listener);
        button.resize_image(size);
        self.add(button)
    }

    /// `field(String text, Cons<String> listener)`
    pub fn field(&self, text: Option<&str>, listener: Option<Cons<String>>) -> Cell<TextField> {
        let field = Elem::new_field(text, listener);
        self.add(field)
    }

    /// `area(String text, Cons<String> listener)`
    pub fn area(&self, text: Option<&str>, listener: Cons<String>) -> Cell<TextArea> {
        let area = TextArea::new(text);
        let w = Rc::downgrade(&area);
        area.changed(Rc::new(move || {
            if let Some(a) = w.upgrade() {
                listener(a.get_text());
            }
        }));
        self.add(area)
    }

    /// `area(String text, TextFieldStyle style, Cons<String> listener)`
    pub fn area_style(&self, text: Option<&str>, style: Rc<TextFieldStyle>, listener: Cons<String>) -> Cell<TextArea> {
        let area = TextArea::new_style(text, style);
        let w = Rc::downgrade(&area);
        area.changed(Rc::new(move || {
            if let Some(a) = w.upgrade() {
                listener(a.get_text());
            }
        }));
        self.add(area)
    }

    /// `field(String text, TextFieldFilter filter, Cons<String> listener)`
    pub fn field_filter(&self, text: Option<&str>, filter: Option<TextFieldFilter>, listener: Option<Cons<String>>) -> Cell<TextField> {
        let field = Elem::new_field(text, listener);
        field.set_filter(filter);
        self.add(field)
    }

    /// `field(String text, TextFieldStyle style, Cons<String> listener)`
    pub fn field_style(&self, text: Option<&str>, style: Rc<TextFieldStyle>, listener: Option<Cons<String>>) -> Cell<TextField> {
        let field = Elem::new_field(text, listener);
        field.set_style(style);
        self.add(field)
    }

    /// `rect(DrawRect draw)`
    pub fn rect(&self, draw: DrawRect) -> Cell {
        let e = FnElement::new(move |this| {
            let b = this.base();
            draw(b.x.get(), b.y.get(), this.get_width(), this.get_height());
        });
        self.add_ref(e)
    }

    /// `buttonRow(String text, Drawable image, Runnable clicked)`
    pub fn button_row(&self, text: &str, image: Option<DrawableRef>, clicked: Runnable) -> Cell<TextButton> {
        let button = TextButton::new(text);
        button.clear_children();
        let bw = Rc::downgrade(&button);
        button.add(Image::new_drawable(image)).update(move |i| {
            if let Some(b) = bw.upgrade() {
                i.set_color(if b.is_disabled() { &Color::gray } else { &Color::white });
            }
        });
        button.row();
        button.add(button.get_label()).pad_top(4.0).pad_left(4.0).pad_right(4.0).wrap().grow_x();
        button.clicked(clicked);
        self.add(button)
    }

    /// `button(String text, Drawable image, Runnable clicked)`
    pub fn button_image(&self, text: &str, image: DrawableRef, clicked: Runnable) -> Cell<TextButton> {
        let size = image.image_size();
        self.button_image_size(text, image, size, clicked)
    }

    /// `button(String text, Drawable image, float imagesize, Runnable clicked)`
    pub fn button_image_size(&self, text: &str, image: DrawableRef, imagesize: f32, clicked: Runnable) -> Cell<TextButton> {
        self.button_image_style_size(text, image, Core::scene().get_style::<TextButtonStyle>(), imagesize, clicked)
    }

    /// `button(String text, Drawable image, TextButtonStyle style, float imagesize, Runnable clicked)`
    pub fn button_image_style_size(&self, text: &str, image: DrawableRef, style: Rc<TextButtonStyle>, imagesize: f32, clicked: Runnable) -> Cell<TextButton> {
        let button = TextButton::new_style(text, style);
        button.add(Image::new_drawable(Some(image))).size(imagesize);
        button.get_cells().reverse();
        button.clicked(clicked);
        self.add(button)
    }

    /// `button(String text, Drawable image, TextButtonStyle style, Runnable clicked)`
    pub fn button_image_style(&self, text: &str, image: DrawableRef, style: Rc<TextButtonStyle>, clicked: Runnable) -> Cell<TextButton> {
        let size = image.image_size();
        self.button_image_style_size(text, image, style, size, clicked)
    }

    /// `buttonCenter(String text, Drawable image, float imagesize, Runnable clicked)`
    pub fn button_center_size(&self, text: &str, image: DrawableRef, imagesize: f32, clicked: Runnable) -> Cell<TextButton> {
        self.button_center_style_size(text, image, Core::scene().get_style::<TextButtonStyle>(), imagesize, clicked)
    }

    /// `buttonCenter(String text, Drawable image, Runnable clicked)`
    pub fn button_center(&self, text: &str, image: DrawableRef, clicked: Runnable) -> Cell<TextButton> {
        let size = image.image_size();
        self.button_center_style_size(text, image, Core::scene().get_style::<TextButtonStyle>(), size, clicked)
    }

    /// `buttonCenter(String text, Drawable image, TextButtonStyle style, float imagesize, Runnable clicked)`
    pub fn button_center_style_size(&self, text: &str, image: DrawableRef, style: Rc<TextButtonStyle>, imagesize: f32, clicked: Runnable) -> Cell<TextButton> {
        let button = TextButton::new_style(text, style);
        button.add(Image::new_drawable(Some(image))).size(imagesize);
        button.get_cells().reverse();
        button.clicked(clicked);
        if let Some(cell) = button.get_label_cell() {
            cell.pad_left(-imagesize);
        }
        self.add(button)
    }

    /// `slider(float min, float max, float step, Floatc listener)`
    pub fn slider(&self, min: f32, max: f32, step: f32, listener: Option<Floatc>) -> Cell<Slider> {
        self.slider_def(min, max, step, 0.0, listener)
    }

    /// `slider(float min, float max, float step, float defvalue, Floatc listener)`
    pub fn slider_def(&self, min: f32, max: f32, step: f32, defvalue: f32, listener: Option<Floatc>) -> Cell<Slider> {
        let slider = Slider::new(min, max, step, false);
        slider.set_value(defvalue);
        if let Some(listener) = listener {
            slider.moved(listener);
        }
        self.add(slider)
    }

    /// `slider(float min, float max, float step, float defvalue, boolean onUp, Floatc listener)`
    pub fn slider_def_up(&self, min: f32, max: f32, step: f32, defvalue: f32, on_up: bool, listener: Option<Floatc>) -> Cell<Slider> {
        let slider = Slider::new(min, max, step, false);
        slider.set_value(defvalue);
        if let Some(listener) = listener {
            if !on_up {
                slider.moved(listener);
            } else {
                let w = Rc::downgrade(&slider);
                slider.released(Rc::new(move || {
                    if let Some(s) = w.upgrade() {
                        listener(s.get_value());
                    }
                }));
            }
        }
        self.add(slider)
    }
}

crate::impl_element!(Table, widget, Table::VT);

impl std::ops::Deref for Table {
    type Target = WidgetGroup;

    fn deref(&self) -> &WidgetGroup {
        &self.widget
    }
}
