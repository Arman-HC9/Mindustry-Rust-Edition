// port of: Arc-160.8/arc-core/src/arc/scene/ui/layout/Collapser.java

//! A widget group that shows or hides a table, animating its height.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use super::table::Table;
use super::widget_group::WidgetGroup;
use crate::func::boolp::Boolp;
use crate::graphics::g2d::draw::Draw;
use crate::scene::action::{Action, ActionBase, ActionRef};
use crate::scene::element::{new_element, Element, ElementExt, ElementRef, ElementVt};
use crate::scene::event::touchable::Touchable;

pub struct Collapser {
    pub widget: WidgetGroup,
    table: RefCell<Option<Rc<Table>>>,
    pub(crate) collapsed_func: RefCell<Option<Boolp>>,
    collapse_action: RefCell<Option<ActionRef>>,
    collapsed: Cell<bool>,
    pub(crate) auto_animate: Cell<bool>,
    pub(crate) enforce_min_size: Cell<bool>,
    action_running: Cell<bool>,
    current_height: Cell<f32>,
    pub(crate) seconds: Cell<f32>,
}

/// The animation of the collapser height.
struct CollapseAction {
    base: ActionBase,
    collapser: Weak<dyn Element>,
}

impl Action for CollapseAction {
    fn base(&self) -> &ActionBase {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn class_name(&self) -> &'static str {
        "arc.scene.ui.layout.Collapser$CollapseAction"
    }

    fn act(&self, delta: f32) -> bool {
        let Some(e) = self.collapser.upgrade() else { return true };
        let s = Collapser::c(&*e);
        let table = s.table();
        if s.collapsed.get() {
            s.current_height.set(s.current_height.get() - delta * table.get_pref_height() / s.seconds.get());
            if s.current_height.get() <= 0.0 {
                s.current_height.set(0.0);
                s.action_running.set(false);
            }
        } else {
            s.current_height.set(s.current_height.get() + delta * table.get_pref_height() / s.seconds.get());
            if s.current_height.get() > table.get_pref_height() {
                s.current_height.set(table.get_pref_height());
                s.action_running.set(false);
            }
        }
        e.invalidate_hierarchy();
        !s.action_running.get()
    }
}

impl Collapser {
    pub const VT: ElementVt = ElementVt {
        class_name: "arc.scene.ui.layout.Collapser",
        draw: Self::draw,
        act: Self::act,
        layout: Self::layout,
        get_pref_width: Self::get_pref_width,
        get_pref_height: Self::get_pref_height,
        get_min_width: Self::get_min_width,
        get_min_height: Self::get_min_height,
        children_changed: Self::children_changed,
        ..WidgetGroup::VT
    };

    /// `new Collapser(Cons<Table> cons, boolean collapsed)`
    pub fn new_cons(cons: impl FnOnce(&Rc<Table>), collapsed: bool) -> Rc<Collapser> {
        let table = Table::create();
        let c = Self::new(table.clone(), collapsed);
        cons(&table);
        c
    }

    /// `new Collapser(Table table, boolean collapsed)`
    pub fn new(table: Rc<Table>, collapsed: bool) -> Rc<Collapser> {
        let c = new_element(Collapser {
            widget: WidgetGroup::new(),
            table: RefCell::new(Some(table.clone())),
            collapsed_func: RefCell::new(None),
            collapse_action: RefCell::new(None),
            collapsed: Cell::new(collapsed),
            auto_animate: Cell::new(false),
            enforce_min_size: Cell::new(false),
            action_running: Cell::new(false),
            current_height: Cell::new(0.0),
            seconds: Cell::new(0.4),
        });
        let action: ActionRef = Rc::new(CollapseAction { base: ActionBase::new(), collapser: Rc::downgrade(&(c.clone() as ElementRef)) });
        *c.collapse_action.borrow_mut() = Some(action);
        c.set_transform(true);
        c.update_touchable();
        c.add_child(table);
        c
    }

    fn c(this: &dyn Element) -> &Collapser {
        this.find_class::<Collapser>().unwrap()
    }

    fn table(&self) -> Rc<Table> {
        self.table.borrow().clone().unwrap_or_else(|| panic!("NullPointerException: table is null"))
    }

    pub fn set_duration(&self, seconds: f32) -> &Self {
        self.seconds.set(seconds);
        self
    }

    /// `setCollapsed(Boolp collapsed)`
    pub fn set_collapsed_by(&self, collapsed: Boolp) -> &Self {
        *self.collapsed_func.borrow_mut() = Some(collapsed);
        self
    }

    /// `setCollapsed(boolean autoAnimate, Boolp collapsed)`
    pub fn set_collapsed_animate_by(&self, auto_animate: bool, collapsed: Boolp) -> &Self {
        *self.collapsed_func.borrow_mut() = Some(collapsed);
        self.auto_animate.set(auto_animate);
        self
    }

    pub fn toggle(&self) {
        self.set_collapsed(!self.is_collapsed());
    }

    /// `toggle(boolean animated)`
    pub fn toggle_animated(&self, animated: bool) {
        self.set_collapsed_animated(!self.is_collapsed(), animated);
    }

    /// `setCollapsed(boolean collapse, boolean withAnimation)`
    pub fn set_collapsed_animated(&self, collapse: bool, with_animation: bool) {
        self.collapsed.set(collapse);
        self.update_touchable();

        let Some(table) = self.table.borrow().clone() else { return };

        self.action_running.set(true);

        if with_animation {
            let action = self.collapse_action.borrow().clone().unwrap();
            self.self_ref().add_action(action);
        } else {
            if collapse {
                self.current_height.set(0.0);
                self.collapsed.set(true);
            } else {
                self.current_height.set(table.get_pref_height());
                self.collapsed.set(false);
            }

            self.action_running.set(false);
            self.self_ref().invalidate_hierarchy();
        }
    }

    pub fn set_collapsed(&self, collapse: bool) {
        self.set_collapsed_animated(collapse, true);
    }

    pub fn is_collapsed(&self) -> bool {
        self.collapsed.get()
    }

    fn update_touchable(&self) {
        let touchable = if self.collapsed.get() { Touchable::disabled } else { Touchable::enabled };
        self.widget.group.element.touchable.set(touchable);
    }

    pub fn set_enforce_min_size(&self, enforce_min_size: bool) -> &Self {
        self.enforce_min_size.set(enforce_min_size);
        self
    }

    fn draw(this: &dyn Element) {
        let s = Self::c(this);
        if s.current_height.get() > 1.0 {
            Draw::flush();
            let b = this.base();
            if this.clip_begin(b.x.get(), b.y.get(), this.get_width(), s.current_height.get()) {
                WidgetGroup::draw(this);
                Draw::flush();
                this.clip_end();
            }
        }
    }

    fn act(this: &dyn Element, delta: f32) {
        crate::scene::group::Group::act(this, delta);

        let s = Self::c(this);
        let func = s.collapsed_func.borrow().clone();
        if let Some(func) = func {
            let col = func();
            if col != s.collapsed.get() {
                s.set_collapsed_animated(col, s.auto_animate.get());
            }
        }
    }

    fn layout(this: &dyn Element) {
        let s = Self::c(this);
        let Some(table) = s.table.borrow().clone() else { return };

        table.set_bounds(0.0, 0.0, this.get_width(), this.get_height());

        if !s.action_running.get() {
            if s.collapsed.get() {
                s.current_height.set(0.0);
            } else {
                s.current_height.set(table.get_pref_height());
            }
        }
    }

    fn get_pref_width(this: &dyn Element) -> f32 {
        Self::c(this).table.borrow().as_ref().map_or(0.0, |t| t.get_pref_width())
    }

    fn get_pref_height(this: &dyn Element) -> f32 {
        let s = Self::c(this);
        let Some(table) = s.table.borrow().clone() else { return 0.0 };

        if !s.action_running.get() {
            if s.collapsed.get() {
                return 0.0;
            } else {
                return table.get_pref_height();
            }
        }

        s.current_height.get()
    }

    pub fn set_table(&self, table: Rc<Table>) {
        *self.table.borrow_mut() = Some(table.clone());
        let this = self.self_ref();
        this.clear_children();
        this.add_child(table);
    }

    fn get_min_width(this: &dyn Element) -> f32 {
        if Self::c(this).enforce_min_size.get() {
            WidgetGroup::get_min_width(this)
        } else {
            0.0
        }
    }

    fn get_min_height(this: &dyn Element) -> f32 {
        if Self::c(this).enforce_min_size.get() {
            WidgetGroup::get_min_height(this)
        } else {
            0.0
        }
    }

    fn children_changed(this: &dyn Element) {
        WidgetGroup::children_changed(this);
        if this.get_children().len() > 1 {
            panic!("ArcRuntimeException: Only one actor can be added to CollapsibleWidget");
        }
    }
}

crate::impl_element!(Collapser, widget, Collapser::VT);
