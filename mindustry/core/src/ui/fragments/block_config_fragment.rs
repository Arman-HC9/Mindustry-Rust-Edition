// port of: Mindustry-160.8/core/src/mindustry/ui/fragments/BlockConfigFragment.java

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::element::{Element, ElementExt};
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::align::Align;

use crate::gen_::Buildingc;
use crate::game::event_type::ResetEvent;
use crate::vars::Vars;

thread_local! {
    /// Stands for `control.input.config` until `Control` is ported.
    static CURRENT: RefCell<Weak<BlockConfigFragment>> = const { RefCell::new(Weak::new()) };
}

/// `BlockConfigFragment`
pub struct BlockConfigFragment {
    table: Rc<Table>,
    selected: RefCell<Option<Rc<dyn Buildingc>>>,
}

impl BlockConfigFragment {
    /// `new BlockConfigFragment()`
    pub fn new() -> Rc<BlockConfigFragment> {
        Rc::new(BlockConfigFragment { table: Table::create(), selected: RefCell::new(None) })
    }

    /// `control.input.config.hideConfig()` (see `CURRENT`)
    pub fn hide_current() {
        if let Some(c) = CURRENT.with(|c| c.borrow().upgrade()) {
            c.hide_config();
        }
    }

    /// Makes this fragment the one of the active input handler.
    pub fn set_current(this: &Rc<BlockConfigFragment>) {
        CURRENT.with(|c| *c.borrow_mut() = Rc::downgrade(this));
    }

    /// `build(Group parent)`
    pub fn build(this: &Rc<BlockConfigFragment>, parent: &dyn Element) {
        this.table.set_visible(false);
        parent.add_child(this.table.clone());

        let w = Rc::downgrade(this);
        std::mem::forget(Events::on(move |_: &ResetEvent| {
            if let Some(t) = w.upgrade() {
                t.force_hide();
            }
        }));
    }

    /// `forceHide()`
    pub fn force_hide(&self) {
        self.table.set_visible(false);
        *self.selected.borrow_mut() = None;
    }

    /// `isShown()`
    pub fn is_shown(&self) -> bool {
        self.table.visible() && self.selected.borrow().is_some()
    }

    /// `getSelected()`
    pub fn get_selected(&self) -> Option<Rc<dyn Buildingc>> {
        self.selected.borrow().clone()
    }

    /// `showConfig(Building tile)`
    pub fn show_config(this: &Rc<BlockConfigFragment>, tile: Rc<dyn Buildingc>) {
        if let Some(s) = this.selected.borrow().as_ref() {
            s.on_configure_closed();
        }
        if tile.config_tapped() {
            *this.selected.borrow_mut() = Some(tile.clone());

            let table = &this.table;
            table.set_visible(true);
            table.clear();
            table.background(None);
            tile.build_configuration(table);
            table.pack();
            table.set_transform(true);
            table.actions(vec![
                Actions::scale_to(0.0, 1.0) as _,
                Actions::visible(true) as _,
                Actions::scale_to_interp(1.0, 1.0, 0.07, Some(&arc_core::math::interp::pow3Out)) as _,
            ]);

            let w = Rc::downgrade(this);
            table.update(Rc::new(move || {
                let Some(this) = w.upgrade() else { return };
                let sel = this.selected.borrow().clone();
                if let Some(s) = &sel {
                    if s.should_hide_configure(&Vars::player()) {
                        this.hide_config();
                        return;
                    }
                }

                this.table.set_origin_align(Align::center);
                match sel {
                    Some(s) if !s.block().is_air() && s.is_valid() => s.update_table_align(&this.table),
                    _ => this.hide_config(),
                }
            }));
        }
    }

    /// `hasConfigMouse()`
    pub fn has_config_mouse(&self) -> bool {
        match Core::scene().get_hover_element() {
            Some(e) => std::ptr::addr_eq(&*e as *const dyn Element, &*self.table as *const Table as *const dyn Element) || e.is_descendant_of(&*self.table),
            None => false,
        }
    }

    /// `hideConfig()`
    pub fn hide_config(&self) {
        if let Some(s) = self.selected.borrow().as_ref() {
            s.on_configure_closed();
        }
        *self.selected.borrow_mut() = None;
        self.table.actions(vec![Actions::scale_to_interp(0.0, 1.0, 0.06, Some(&arc_core::math::interp::pow3Out)) as _, Actions::visible(false) as _]);
    }
}
