// port of: Arc-160.8/arc-core/src/arc/scene/ui/layout/Cell.java

//! A cell for a `Table`.
//! @author Nathan Sweet
//!
//! Port notes:
//! - The cell data ([`CellData`]) is shared between the table and the user code (`Rc`); a [`Cell<T>`] is a typed handle on
//!   it (Java's generic `Cell<T>`), whose builder methods return the handle so calls can be chained. `Cell` (no type
//!   parameter) is the untyped `Cell<dyn Element>`.
//! - Cells are not pooled (a new cell has the state of a pooled one after `reset()`).
//! - `defaults()` is the static default cell (a thread-local).

use std::any::Any;
use std::cell::{Cell as SCell, RefCell};
use std::marker::PhantomData;
use std::rc::{Rc, Weak};

use super::scl::Scl;
use crate::func::boolp::Boolp;
use crate::func::prov::Prov;
use crate::graphics::color::Color;
use crate::scene::element::{Element, ElementExt, ElementRef};
use crate::scene::event::touchable::Touchable;
use crate::util::align::Align;

pub(crate) const UNSET: f32 = f32::NEG_INFINITY;

/// The fields of a Java `Cell`.
pub struct CellData {
    pub(crate) min_width: SCell<f32>,
    pub(crate) min_height: SCell<f32>,
    pub(crate) max_width: SCell<f32>,
    pub(crate) max_height: SCell<f32>,
    pub(crate) pad_top: SCell<f32>,
    pub(crate) pad_left: SCell<f32>,
    pub(crate) pad_bottom: SCell<f32>,
    pub(crate) pad_right: SCell<f32>,
    pub(crate) fill_x: SCell<f32>,
    pub(crate) fill_y: SCell<f32>,
    pub(crate) align: SCell<i32>,
    pub(crate) expand_x: SCell<i32>,
    pub(crate) expand_y: SCell<i32>,
    pub(crate) colspan: SCell<i32>,
    pub(crate) uniform_x: SCell<bool>,
    pub(crate) uniform_y: SCell<bool>,
    pub(crate) element: RefCell<Option<ElementRef>>,
    pub(crate) element_x: SCell<f32>,
    pub(crate) element_y: SCell<f32>,
    pub(crate) element_width: SCell<f32>,
    pub(crate) element_height: SCell<f32>,
    pub(crate) end_row: SCell<bool>,
    pub(crate) column: SCell<i32>,
    pub(crate) row: SCell<i32>,
    pub(crate) cell_above_index: SCell<i32>,
    pub(crate) computed_pad_top: SCell<f32>,
    pub(crate) computed_pad_left: SCell<f32>,
    pub(crate) computed_pad_bottom: SCell<f32>,
    pub(crate) computed_pad_right: SCell<f32>,
    table: RefCell<Option<Weak<dyn Element>>>,
}

thread_local! {
    static DEFAULTS: Rc<CellData> = {
        // `defaults()` while the static is being created returns null (the Java `dset` reentrancy), so the default cell
        // keeps the plain field values before its own fields are set.
        let d = CellData::raw();
        d.min_width.set(UNSET);
        d.min_height.set(UNSET);
        d.max_width.set(UNSET);
        d.max_height.set(UNSET);
        d.pad_top.set(0.0);
        d.pad_left.set(0.0);
        d.pad_bottom.set(0.0);
        d.pad_right.set(0.0);
        d.fill_x.set(0.0);
        d.fill_y.set(0.0);
        d.align.set(0);
        d.expand_x.set(0);
        d.expand_y.set(0);
        d.colspan.set(1);
        d.uniform_x.set(false);
        d.uniform_y.set(false);
        Rc::new(d)
    };
}

impl CellData {
    fn raw() -> CellData {
        CellData {
            min_width: SCell::new(0.0),
            min_height: SCell::new(0.0),
            max_width: SCell::new(0.0),
            max_height: SCell::new(0.0),
            pad_top: SCell::new(0.0),
            pad_left: SCell::new(0.0),
            pad_bottom: SCell::new(0.0),
            pad_right: SCell::new(0.0),
            fill_x: SCell::new(0.0),
            fill_y: SCell::new(0.0),
            align: SCell::new(0),
            expand_x: SCell::new(0),
            expand_y: SCell::new(0),
            colspan: SCell::new(0),
            uniform_x: SCell::new(false),
            uniform_y: SCell::new(false),
            element: RefCell::new(None),
            element_x: SCell::new(0.0),
            element_y: SCell::new(0.0),
            element_width: SCell::new(0.0),
            element_height: SCell::new(0.0),
            end_row: SCell::new(false),
            column: SCell::new(0),
            row: SCell::new(0),
            cell_above_index: SCell::new(0),
            computed_pad_top: SCell::new(0.0),
            computed_pad_left: SCell::new(0.0),
            computed_pad_bottom: SCell::new(0.0),
            computed_pad_right: SCell::new(0.0),
            table: RefCell::new(None),
        }
    }

    /// `new Cell()`
    pub fn new() -> CellData {
        let c = CellData::raw();
        c.reset();
        c
    }

    /// The table this cell belongs to.
    pub fn table(&self) -> Option<ElementRef> {
        self.table.borrow().as_ref().and_then(Weak::upgrade)
    }

    /// `setLayout(Table table)`
    pub fn set_layout(&self, table: &ElementRef) {
        *self.table.borrow_mut() = Some(Rc::downgrade(table));
    }

    pub fn element(&self) -> Option<ElementRef> {
        self.element.borrow().clone()
    }

    pub fn has_element(&self) -> bool {
        self.element.borrow().is_some()
    }

    /// Sets the element in this cell and adds the element to the cell's table. If null, removes any current element.
    pub fn set_element(&self, new_element: Option<ElementRef>) {
        let same = match (self.element(), &new_element) {
            (Some(a), Some(b)) => crate::scene::element::same(&*a, &**b),
            (None, None) => true,
            _ => false,
        };
        if !same {
            if let Some(old) = self.element() {
                old.remove();
            }
            *self.element.borrow_mut() = new_element.clone();
            if let Some(e) = new_element {
                self.table().unwrap_or_else(|| panic!("NullPointerException: cell table is null")).add_child(e);
            }
        }
    }

    pub fn pref_width(&self) -> f32 {
        self.element().map_or(0.0, |e| e.get_pref_width())
    }

    pub fn pref_height(&self) -> f32 {
        self.element().map_or(0.0, |e| e.get_pref_height())
    }

    pub fn max_width(&self) -> f32 {
        if self.max_width.get() == UNSET {
            self.element().map_or(0.0, |e| e.get_max_width())
        } else {
            self.max_width.get()
        }
    }

    pub fn max_height(&self) -> f32 {
        if self.max_height.get() == UNSET {
            self.element().map_or(0.0, |e| e.get_max_height())
        } else {
            self.max_height.get()
        }
    }

    pub fn min_width(&self) -> f32 {
        if self.min_width.get() == UNSET {
            self.element().map_or(0.0, |e| e.get_min_width())
        } else {
            self.min_width.get()
        }
    }

    pub fn min_height(&self) -> f32 {
        if self.min_height.get() == UNSET {
            self.element().map_or(0.0, |e| e.get_min_height())
        } else {
            self.min_height.get()
        }
    }

    pub fn set_bounds(&self, x: f32, y: f32, width: f32, height: f32) {
        self.element_x.set(x);
        self.element_y.set(y);
        self.element_width.set(width);
        self.element_height.set(height);
    }

    pub fn is_end_row(&self) -> bool {
        self.end_row.get()
    }

    /// Sets all constraint fields to null.
    pub(crate) fn clear(&self) {
        self.min_width.set(UNSET);
        self.min_height.set(UNSET);
        self.max_width.set(UNSET);
        self.max_height.set(UNSET);
        self.pad_top.set(0.0);
        self.pad_left.set(0.0);
        self.pad_bottom.set(0.0);
        self.pad_right.set(0.0);
        self.fill_x.set(0.0);
        self.fill_y.set(0.0);
        self.align.set(0);
        self.expand_x.set(0);
        self.expand_y.set(0);
        self.colspan.set(1);
        self.uniform_x.set(false);
        self.uniform_y.set(false);
    }

    /// Reset state so the cell can be reused, setting all constraints to their `defaults() default` values.
    pub fn reset(&self) {
        *self.element.borrow_mut() = None;
        *self.table.borrow_mut() = None;
        self.end_row.set(false);
        self.cell_above_index.set(-1);
        let defaults = DEFAULTS.with(Rc::clone);
        self.set(&defaults);
    }

    /// `set(Cell cell)`: copies the constraints of another cell.
    pub fn set(&self, cell: &CellData) {
        self.min_width.set(cell.min_width.get());
        self.min_height.set(cell.min_height.get());
        self.max_width.set(cell.max_width.get());
        self.max_height.set(cell.max_height.get());
        self.pad_top.set(cell.pad_top.get());
        self.pad_left.set(cell.pad_left.get());
        self.pad_bottom.set(cell.pad_bottom.get());
        self.pad_right.set(cell.pad_right.get());
        self.fill_x.set(cell.fill_x.get());
        self.fill_y.set(cell.fill_y.get());
        self.align.set(cell.align.get());
        self.expand_x.set(cell.expand_x.get());
        self.expand_y.set(cell.expand_y.get());
        self.colspan.set(cell.colspan.get());
        self.uniform_x.set(cell.uniform_x.get());
        self.uniform_y.set(cell.uniform_y.get());
    }

    /// `toString()`
    pub fn to_java_string(&self) -> String {
        match self.element() {
            Some(e) => e.to_java_string(),
            None => format!("arc.scene.ui.layout.Cell@{:x}", self as *const CellData as usize),
        }
    }
}

impl Default for CellData {
    fn default() -> Self {
        Self::new()
    }
}

/// A typed handle on a table cell (Java `Cell<T>`).
pub struct Cell<T: ?Sized + 'static = dyn Element> {
    pub data: Rc<CellData>,
    _t: PhantomData<fn() -> Rc<T>>,
}

impl<T: ?Sized + 'static> Clone for Cell<T> {
    fn clone(&self) -> Self {
        Cell { data: self.data.clone(), _t: PhantomData }
    }
}

fn scl(value: f32) -> f32 {
    Scl::scl(value)
}

impl Cell<dyn Element> {
    /// The static default cell (`Cell.defaults()`).
    pub fn defaults() -> Rc<CellData> {
        DEFAULTS.with(Rc::clone)
    }
}

impl<T: ?Sized + 'static> Cell<T> {
    /// Wraps shared cell data.
    pub fn from_data(data: Rc<CellData>) -> Self {
        Cell { data, _t: PhantomData }
    }

    /// The untyped cell.
    pub fn erase(&self) -> Cell {
        Cell::from_data(self.data.clone())
    }

    /// Reinterprets the cell's element type (Java unchecked cast).
    pub fn cast<A: ?Sized + 'static>(&self) -> Cell<A> {
        Cell::from_data(self.data.clone())
    }

    /// Sets the element in this cell and adds the element to the cell's table. If null, removes any current element.
    pub fn set_element<A: Element>(&self, new_element: Option<Rc<A>>) -> Cell<A> {
        self.data.set_element(new_element.map(|e| e as ElementRef));
        self.cast()
    }

    /// Removes the current element for the cell, if any.
    pub fn clear_element(&self) -> Self {
        self.data.set_element(None);
        self.clone()
    }

    /// `self(Cons<Cell<T>> c)`
    pub fn self_(&self, c: impl FnOnce(&Cell<T>)) -> Self {
        c(self);
        self.clone()
    }

    /// The element as an untyped reference.
    pub fn element(&self) -> Option<ElementRef> {
        self.data.element()
    }

    pub fn has_element(&self) -> bool {
        self.data.has_element()
    }

    pub fn pref_width(&self) -> f32 {
        self.data.pref_width()
    }

    pub fn pref_height(&self) -> f32 {
        self.data.pref_height()
    }

    pub fn max_width_value(&self) -> f32 {
        self.data.max_width()
    }

    pub fn max_height_value(&self) -> f32 {
        self.data.max_height()
    }

    pub fn min_width_value(&self) -> f32 {
        self.data.min_width()
    }

    pub fn min_height_value(&self) -> f32 {
        self.data.min_height()
    }

    fn elem(&self) -> ElementRef {
        self.element().unwrap_or_else(|| panic!("NullPointerException: cell element is null"))
    }

    /// Sets the minWidth, prefWidth, maxWidth, minHeight, prefHeight, and maxHeight to the specified value.
    /// (Java: `size(float size)`)
    pub fn size(&self, size: f32) -> Self {
        let s = scl(size);
        let d = &self.data;
        d.min_width.set(s);
        d.min_height.set(s);
        d.max_width.set(s);
        d.max_height.set(s);
        self.clone()
    }

    /// Sets the minWidth, prefWidth, maxWidth, minHeight, prefHeight, and maxHeight to the specified values.
    /// (Java: `size(float width, float height)`)
    pub fn size_wh(&self, width: f32, height: f32) -> Self {
        let d = &self.data;
        d.min_width.set(scl(width));
        d.max_width.set(scl(width));
        d.min_height.set(scl(height));
        d.max_height.set(scl(height));
        self.clone()
    }

    pub fn name(&self, name: &str) -> Self {
        self.elem().set_name(Some(name));
        self.clone()
    }

    /// `disabled(boolean disabled)`
    pub fn disabled(&self, disabled: bool) -> Self {
        if let Some(e) = self.element() {
            if let Some(f) = e.vt().set_disabled {
                f(&*e, disabled);
            }
        }
        self.clone()
    }

    /// `touchable(Touchable touchable)`
    pub fn touchable(&self, touchable: Touchable) -> Self {
        self.elem().base().touchable.set(touchable);
        self.clone()
    }

    /// `touchable(Prov<Touchable> touchable)`
    pub fn touchable_by(&self, touchable: Prov<Touchable>) -> Self {
        self.elem().touchable_by(touchable);
        self.clone()
    }

    /// `visible(Boolp prov)`
    pub fn visible_by(&self, prov: Boolp) -> Self {
        self.elem().visible_by(prov);
        self.clone()
    }

    /// `visible(boolean visible)`
    pub fn visible(&self, visible: bool) -> Self {
        self.elem().base().visible.set(visible);
        self.clone()
    }

    pub fn color(&self, color: &Color) -> Self {
        self.elem().set_color(color);
        self.clone()
    }

    /// Sets the minWidth, prefWidth, and maxWidth to the specified value.
    pub fn width(&self, width: f32) -> Self {
        self.data.min_width.set(scl(width));
        self.data.max_width.set(scl(width));
        self.clone()
    }

    /// Sets the minHeight, prefHeight, and maxHeight to the specified value.
    pub fn height(&self, height: f32) -> Self {
        self.data.min_height.set(scl(height));
        self.data.max_height.set(scl(height));
        self.clone()
    }

    /// Sets the minWidth and minHeight to the specified value. (Java: `minSize(float size)`)
    pub fn min_size(&self, size: f32) -> Self {
        self.data.min_width.set(scl(size));
        self.data.min_height.set(scl(size));
        self.clone()
    }

    /// Sets the minWidth and minHeight to the specified values. (Java: `minSize(float width, float height)`)
    pub fn min_size_wh(&self, width: f32, height: f32) -> Self {
        self.data.min_width.set(scl(width));
        self.data.min_height.set(scl(height));
        self.clone()
    }

    pub fn min_width(&self, min_width: f32) -> Self {
        self.data.min_width.set(scl(min_width));
        self.clone()
    }

    pub fn min_height(&self, min_height: f32) -> Self {
        self.data.min_height.set(scl(min_height));
        self.clone()
    }

    /// Sets the maxWidth and maxHeight to the specified value. (Java: `maxSize(float size)`)
    pub fn max_size(&self, size: f32) -> Self {
        self.data.max_width.set(scl(size));
        self.data.max_height.set(scl(size));
        self.clone()
    }

    /// Sets the maxWidth and maxHeight to the specified values. (Java: `maxSize(float width, float height)`)
    pub fn max_size_wh(&self, width: f32, height: f32) -> Self {
        self.data.max_width.set(scl(width));
        self.data.max_height.set(scl(height));
        self.clone()
    }

    pub fn max_width(&self, max_width: f32) -> Self {
        self.data.max_width.set(scl(max_width));
        self.clone()
    }

    pub fn max_height(&self, max_height: f32) -> Self {
        self.data.max_height.set(scl(max_height));
        self.clone()
    }

    /// Sets the padTop, padLeft, padBottom, and padRight to the specified value. (Java: `pad(float pad)`)
    pub fn pad(&self, pad: f32) -> Self {
        let p = scl(pad);
        self.data.pad_top.set(p);
        self.data.pad_left.set(p);
        self.data.pad_bottom.set(p);
        self.data.pad_right.set(p);
        self.clone()
    }

    /// `pad(float top, float left, float bottom, float right)`
    pub fn pad4(&self, top: f32, left: f32, bottom: f32, right: f32) -> Self {
        self.data.pad_top.set(scl(top));
        self.data.pad_left.set(scl(left));
        self.data.pad_bottom.set(scl(bottom));
        self.data.pad_right.set(scl(right));
        self.clone()
    }

    pub fn pad_top(&self, pad_top: f32) -> Self {
        self.data.pad_top.set(scl(pad_top));
        self.clone()
    }

    pub fn pad_left(&self, pad_left: f32) -> Self {
        self.data.pad_left.set(scl(pad_left));
        self.clone()
    }

    pub fn pad_bottom(&self, pad_bottom: f32) -> Self {
        self.data.pad_bottom.set(scl(pad_bottom));
        self.clone()
    }

    pub fn pad_right(&self, pad_right: f32) -> Self {
        self.data.pad_right.set(scl(pad_right));
        self.clone()
    }

    /// Sets fillX and fillY to 1.
    pub fn fill(&self) -> Self {
        self.data.fill_x.set(1.0);
        self.data.fill_y.set(1.0);
        self.clone()
    }

    /// Sets fillX to 1.
    pub fn fill_x(&self) -> Self {
        self.data.fill_x.set(1.0);
        self.clone()
    }

    /// Sets fillY to 1.
    pub fn fill_y(&self) -> Self {
        self.data.fill_y.set(1.0);
        self.clone()
    }

    /// `fill(float x, float y)`
    pub fn fill_xy(&self, x: f32, y: f32) -> Self {
        self.data.fill_x.set(x);
        self.data.fill_y.set(y);
        self.clone()
    }

    /// Sets fillX and fillY to 1 if true, 0 if false. (Java: `fill(boolean x, boolean y)`)
    pub fn fill_bool(&self, x: bool, y: bool) -> Self {
        self.data.fill_x.set(if x { 1.0 } else { 0.0 });
        self.data.fill_y.set(if y { 1.0 } else { 0.0 });
        self.clone()
    }

    /// Sets fillX and fillY to 1 if true, 0 if false. (Java: `fill(boolean fill)`)
    pub fn fill1(&self, fill: bool) -> Self {
        let f = if fill { 1.0 } else { 0.0 };
        self.data.fill_x.set(f);
        self.data.fill_y.set(f);
        self.clone()
    }

    /// Sets the alignment of the element within the cell. Set to `Align#center`, `Align#top`, `Align#bottom`,
    /// `Align#left`, `Align#right`, or any combination of those.
    pub fn align(&self, align: i32) -> Self {
        self.data.align.set(align);
        self.clone()
    }

    /// Sets the alignment of the element within the cell to `Align#center`. This clears any other alignment.
    pub fn center(&self) -> Self {
        self.data.align.set(Align::center);
        self.clone()
    }

    /// Adds `Align#top` and clears `Align#bottom` for the alignment of the element within the cell.
    pub fn top(&self) -> Self {
        self.data.align.set((self.data.align.get() | Align::top) & !Align::bottom);
        self.clone()
    }

    /// Adds `Align#left` and clears `Align#right` for the alignment of the element within the cell.
    pub fn left(&self) -> Self {
        self.data.align.set((self.data.align.get() | Align::left) & !Align::right);
        self.clone()
    }

    /// Adds `Align#bottom` and clears `Align#top` for the alignment of the element within the cell.
    pub fn bottom(&self) -> Self {
        self.data.align.set((self.data.align.get() | Align::bottom) & !Align::top);
        self.clone()
    }

    /// Adds `Align#right` and clears `Align#left` for the alignment of the element within the cell.
    pub fn right(&self) -> Self {
        self.data.align.set((self.data.align.get() | Align::right) & !Align::left);
        self.clone()
    }

    /// Sets expandX, expandY, fillX, and fillY to 1.
    pub fn grow(&self) -> Self {
        self.data.expand_x.set(1);
        self.data.expand_y.set(1);
        self.data.fill_x.set(1.0);
        self.data.fill_y.set(1.0);
        self.clone()
    }

    /// Sets expandX and fillX to 1.
    pub fn grow_x(&self) -> Self {
        self.data.expand_x.set(1);
        self.data.fill_x.set(1.0);
        self.clone()
    }

    /// Sets expandY and fillY to 1.
    pub fn grow_y(&self) -> Self {
        self.data.expand_y.set(1);
        self.data.fill_y.set(1.0);
        self.clone()
    }

    /// Sets expandX and expandY to 1.
    pub fn expand(&self) -> Self {
        self.data.expand_x.set(1);
        self.data.expand_y.set(1);
        self.clone()
    }

    /// Sets expandX to 1.
    pub fn expand_x(&self) -> Self {
        self.data.expand_x.set(1);
        self.clone()
    }

    /// Sets expandY to 1.
    pub fn expand_y(&self) -> Self {
        self.data.expand_y.set(1);
        self.clone()
    }

    /// `expand(int x, int y)`
    pub fn expand_int(&self, x: i32, y: i32) -> Self {
        self.data.expand_x.set(x);
        self.data.expand_y.set(y);
        self.clone()
    }

    /// Sets expandX and expandY to 1 if true, 0 if false. (Java: `expand(boolean x, boolean y)`)
    pub fn expand_bool(&self, x: bool, y: bool) -> Self {
        self.data.expand_x.set(x as i32);
        self.data.expand_y.set(y as i32);
        self.clone()
    }

    pub fn colspan(&self, colspan: i32) -> Self {
        self.data.colspan.set(colspan);
        self.clone()
    }

    /// Sets uniformX and uniformY to true.
    pub fn uniform(&self) -> Self {
        self.data.uniform_x.set(true);
        self.data.uniform_y.set(true);
        self.clone()
    }

    /// Sets uniformX to true.
    pub fn uniform_x(&self) -> Self {
        self.data.uniform_x.set(true);
        self.clone()
    }

    /// Sets uniformY to true.
    pub fn uniform_y(&self) -> Self {
        self.data.uniform_y.set(true);
        self.clone()
    }

    /// `uniform(boolean x, boolean y)`
    pub fn uniform_bool(&self, x: bool, y: bool) -> Self {
        self.data.uniform_x.set(x);
        self.data.uniform_y.set(y);
        self.clone()
    }

    pub fn set_bounds(&self, x: f32, y: f32, width: f32, height: f32) {
        self.data.set_bounds(x, y, width, height);
    }

    pub fn is_end_row(&self) -> bool {
        self.data.is_end_row()
    }

    /// Starts a new row in the table.
    pub fn row(&self) {
        let table = self.data.table().unwrap_or_else(|| panic!("NullPointerException: cell table is null"));
        table.find_class::<super::table::Table>().unwrap().row();
    }

    /// The table this cell belongs to.
    pub fn get_table(&self) -> Option<ElementRef> {
        self.data.table()
    }

    /// `set(Cell cell)`
    pub fn set(&self, cell: &CellData) -> Self {
        self.data.set(cell);
        self.clone()
    }

    /// `toString()`
    pub fn to_java_string(&self) -> String {
        self.data.to_java_string()
    }
}

impl<T: Element> Cell<T> {
    /// Returns the element for this cell casted to T, or null.
    pub fn get(&self) -> Rc<T> {
        let e: Rc<dyn Any> = self.data.element().unwrap_or_else(|| panic!("NullPointerException: cell element is null"));
        e.downcast::<T>().unwrap_or_else(|_| panic!("ClassCastException: cell element is not a {}", std::any::type_name::<T>()))
    }

    /// `with(Cons<T> c)`
    pub fn with(&self, c: impl FnOnce(&Rc<T>)) -> Self {
        c(&self.get());
        self.clone()
    }

    /// `update(Cons<T> updater)`: the element's update runnable calls `updater` with the element.
    pub fn update(&self, updater: impl Fn(&T) + 'static) -> Self {
        let t = self.get();
        let weak = Rc::downgrade(&t);
        t.update(Rc::new(move || {
            if let Some(t) = weak.upgrade() {
                updater(&t);
            }
        }));
        self.clone()
    }

    /// `disabled(Boolf<T> vis)`
    pub fn disabled_by(&self, vis: impl Fn(&T) -> bool + 'static) -> Self {
        if !self.has_element() {
            return self.clone();
        }
        let t = self.get();
        let e: ElementRef = t.clone();
        if let Some(button) = e.find_class::<crate::scene::ui::button::Button>() {
            let weak = Rc::downgrade(&t);
            button.set_disabled_by(Some(Rc::new(move || weak.upgrade().is_some_and(|t| vis(&t)))));
        } else if let Some(f) = e.vt().set_disabled {
            let weak = Rc::downgrade(&t);
            e.update(Rc::new(move || {
                if let Some(t) = weak.upgrade() {
                    let v = vis(&t);
                    let e: &dyn Element = &*t;
                    f(e, v);
                }
            }));
        }
        self.clone()
    }
}

/// The widget-specific `Cell` methods (they act only when the element has the right class, like the Java `instanceof`
/// checks).
impl<T: ?Sized + 'static> Cell<T> {
    /// (a cell without element, such as `table.defaults()`, is accepted: `null instanceof C` is false)
    fn with_class<C: std::any::Any>(&self, f: impl FnOnce(&C)) -> Self {
        if let Some(e) = self.element() {
            if let Some(c) = e.find_class::<C>() {
                f(c);
            }
        }
        self.clone()
    }

    /// `wrap()`
    pub fn wrap(&self) -> Self {
        self.wrap_fit(false)
    }

    /// `wrap(boolean wrapFit)`
    pub fn wrap_fit(&self, wrap_fit: bool) -> Self {
        let Some(e) = self.element() else { return self.clone() };
        if let Some(label) = e.find_class::<crate::scene::ui::label::Label>() {
            label.set_wrap_fit(true, wrap_fit);
        } else if let Some(tb) = e.find_class::<crate::scene::ui::text_button::TextButton>() {
            tb.get_label().set_wrap_fit(true, wrap_fit);
        }
        self.clone()
    }

    pub fn ellipsis(&self, ellipsis: bool) -> Self {
        let Some(e) = self.element() else { return self.clone() };
        if let Some(label) = e.find_class::<crate::scene::ui::label::Label>() {
            label.set_ellipsis(ellipsis);
        } else if let Some(tb) = e.find_class::<crate::scene::ui::text_button::TextButton>() {
            tb.get_label().set_ellipsis(ellipsis);
        }
        self.clone()
    }

    /// `labelAlign(int label, int line)`
    pub fn label_align2(&self, label: i32, line: i32) -> Self {
        self.with_class::<crate::scene::ui::label::Label>(|l| l.set_alignment2(label, line))
    }

    /// `labelAlign(int label)`
    pub fn label_align(&self, label: i32) -> Self {
        self.label_align2(label, label)
    }

    /// `group(ButtonGroup<N> group)`
    pub fn group<N: Element + ?Sized>(&self, group: &Rc<crate::scene::ui::button_group::ButtonGroup<N>>) -> Self {
        let Some(e) = self.element() else { return self.clone() };
        if e.is::<crate::scene::ui::button::Button>() {
            group.add_element(e);
        }
        self.clone()
    }

    /// `wrapLabel(boolean toggle)`
    pub fn wrap_label(&self, toggle: bool) -> Self {
        self.with_class::<crate::scene::ui::text_button::TextButton>(|tb| tb.get_label().set_wrap(toggle))
    }

    /// `checked(boolean toggle)`
    pub fn checked(&self, toggle: bool) -> Self {
        self.with_class::<crate::scene::ui::button::Button>(|b| b.set_checked(toggle))
    }

    pub fn font_scale(&self, scale: f32) -> Self {
        self.with_class::<crate::scene::ui::label::Label>(|l| l.set_font_scale(scale))
    }

    /// `margin(float margin)` (for a `Table` element)
    pub fn margin(&self, margin: f32) -> Self {
        self.with_class::<super::table::Table>(|t| {
            t.margin(margin);
        })
    }

    pub fn margin_top(&self, margin: f32) -> Self {
        self.with_class::<super::table::Table>(|t| {
            t.margin_top(margin);
        })
    }

    pub fn margin_bottom(&self, margin: f32) -> Self {
        self.with_class::<super::table::Table>(|t| {
            t.margin_bottom(margin);
        })
    }

    pub fn margin_left(&self, margin: f32) -> Self {
        self.with_class::<super::table::Table>(|t| {
            t.margin_left(margin);
        })
    }

    pub fn margin_right(&self, margin: f32) -> Self {
        self.with_class::<super::table::Table>(|t| {
            t.margin_right(margin);
        })
    }

    pub fn scaling(&self, scaling: crate::util::scaling::Scaling) -> Self {
        self.with_class::<crate::scene::ui::image::Image>(|i| {
            i.set_scaling(scaling);
        })
    }

    /// `style(Style style)` for a `Label` (the style is copied).
    pub fn style_label(&self, style: &crate::scene::ui::label::LabelStyle) -> Self {
        self.with_class::<crate::scene::ui::label::Label>(|l| l.set_style(Rc::new(style.clone())))
    }

    /// `style(Style style)` for a `Button` (the style is copied).
    pub fn style_button(&self, style: &crate::scene::ui::button::ButtonStyle) -> Self {
        self.with_class::<crate::scene::ui::button::Button>(|b| b.set_style(Rc::new(style.clone())))
    }

    /// `style(Style style)` for a `ScrollPane` (the style is copied).
    pub fn style_scroll_pane(&self, style: &crate::scene::ui::scroll_pane::ScrollPaneStyle) -> Self {
        self.with_class::<crate::scene::ui::scroll_pane::ScrollPane>(|p| p.set_style(Rc::new(crate::scene::ui::scroll_pane::ScrollPaneStyle::copy(style))))
    }

    /// `style(Style style)`: dispatches on the element class like Java (`Label`, `Button`, `ScrollPane`); the style must
    /// be of the matching class (Java `ClassCastException` otherwise). Null does nothing.
    pub fn style(&self, style: Option<&dyn std::any::Any>) -> Self {
        let (Some(style), Some(e)) = (style, self.element()) else { return self.clone() };
        let cce = || -> ! { panic!("ClassCastException: style does not match the element class") };
        if e.find_class::<crate::scene::ui::label::Label>().is_some() {
            self.style_label(style.downcast_ref().unwrap_or_else(|| cce()))
        } else if e.find_class::<crate::scene::ui::button::Button>().is_some() {
            self.style_button(style.downcast_ref().unwrap_or_else(|| cce()))
        } else if e.find_class::<crate::scene::ui::scroll_pane::ScrollPane>().is_some() {
            self.style_scroll_pane(style.downcast_ref().unwrap_or_else(|| cce()))
        } else {
            self.clone()
        }
    }

    /// `tooltip(String text)`
    pub fn tooltip(&self, text: &str) -> Self {
        self.tooltip_mobile(text, false)
    }

    /// `tooltip(String text, boolean mobile)`
    pub fn tooltip_mobile(&self, text: &str, mobile: bool) -> Self {
        let tt = crate::scene::ui::tooltip::Tooltips::get_instance().create_mobile(text, mobile);
        self.elem().add_listener(tt);
        self.clone()
    }

    /// `tooltip(Cons<Table> builder)`
    pub fn tooltip_cons(&self, builder: impl FnOnce(&super::table::Table)) -> Self {
        self.elem().add_listener(crate::scene::ui::tooltip::Tooltip::new(builder));
        self.clone()
    }

    /// `tooltip(boolean mobile, Cons<Table> builder)`
    pub fn tooltip_mobile_cons(&self, mobile: bool, builder: impl FnOnce(&super::table::Table)) -> Self {
        let tt = crate::scene::ui::tooltip::Tooltip::new(builder);
        tt.allow_mobile.set(mobile);
        self.elem().add_listener(tt);
        self.clone()
    }

    /// `scrollX(boolean allowScrollX)`
    pub fn scroll_x(&self, allow_scroll_x: bool) -> Self {
        self.with_class::<crate::scene::ui::scroll_pane::ScrollPane>(|p| p.set_scrolling_disabled_x(!allow_scroll_x))
    }

    /// `scrollY(boolean allowScrollY)`
    pub fn scroll_y(&self, allow_scroll_y: bool) -> Self {
        self.with_class::<crate::scene::ui::scroll_pane::ScrollPane>(|p| p.set_scrolling_disabled_y(!allow_scroll_y))
    }

    /// `valid(TextFieldValidator val)`
    pub fn valid(&self, val: crate::scene::ui::text_field::TextFieldValidator) -> Self {
        self.with_class::<crate::scene::ui::text_field::TextField>(|f| f.set_validator(Some(val)))
    }

    /// For text fields.
    pub fn max_text_length(&self, length: i32) -> Self {
        self.with_class::<crate::scene::ui::text_field::TextField>(|f| f.set_max_length(length))
    }
}

impl<T: Element> Cell<T> {
    /// `checked(Boolf<T> toggle)`
    pub fn checked_by(&self, toggle: impl Fn(&T) -> bool + 'static) -> Self {
        if !self.has_element() {
            return self.clone();
        }
        let t = self.get();
        if t.find_class::<crate::scene::ui::button::Button>().is_some() {
            let weak = Rc::downgrade(&t);
            t.update(Rc::new(move || {
                if let Some(t) = weak.upgrade() {
                    let v = toggle(&t);
                    t.find_class::<crate::scene::ui::button::Button>().unwrap().set_checked(v);
                }
            }));
        }
        self.clone()
    }
}
