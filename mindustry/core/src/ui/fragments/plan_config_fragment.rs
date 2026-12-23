// port of: Mindustry-160.8/core/src/mindustry/ui/fragments/PlanConfigFragment.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::element::{Element, ElementExt};
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::align::Align;

use crate::ctype::unlockable_content::UnlockableT;
use crate::entities::units::build_plan::BuildPlan;
use crate::game::event_type::ResetEvent;
use crate::io::type_io::JObj;
use crate::vars::Vars;
use crate::world::blocks::item_selection::ItemSelection;

/// Displays the configuration UI for build plans before they have been placed.
/// Shamelessly stolen from Foo's Client.
/// `PlanConfigFragment`
pub struct PlanConfigFragment {
    table: Rc<Table>,
    selected: RefCell<Option<Rc<BuildPlan>>>,
}

impl PlanConfigFragment {
    /// `new PlanConfigFragment()`
    pub fn new() -> Rc<PlanConfigFragment> {
        Rc::new(PlanConfigFragment { table: Table::create(), selected: RefCell::new(None) })
    }

    /// `build(Group parent)`
    pub fn build(this: &Rc<PlanConfigFragment>, parent: &dyn Element) {
        this.table.set_visible(false);
        parent.add_child(this.table.clone());

        let w = Rc::downgrade(this);
        std::mem::forget(Events::on(move |_: &ResetEvent| {
            if let Some(t) = w.upgrade() {
                t.force_hide();
            }
        }));
    }

    /// `showConfig(BuildPlan plan)`; `select_plans` stands for `control.input.selectPlans`.
    pub fn show_config(this: &Rc<PlanConfigFragment>, plan: Rc<BuildPlan>, select_plans: Rc<RefCell<Vec<Rc<BuildPlan>>>>) {
        if this.selected.borrow().as_ref().is_some_and(|s| Rc::ptr_eq(s, &plan)) || plan.block.get().is_none() {
            this.hide();
            return;
        }
        let block = plan.block();
        if !block.block().configurable.get() {
            return;
        }
        *this.selected.borrow_mut() = Some(plan.clone());
        this.table.clear();

        let mut options: Vec<&'static dyn UnlockableT> = Vec::new();
        block.block().get_plan_configs(&mut options);

        if options.is_empty() {
            return;
        }

        let (w1, w2) = (Rc::downgrade(this), Rc::downgrade(this));
        ItemSelection::build_table_size(
            &this.table,
            options,
            Rc::new(move || {
                let t = w1.upgrade()?;
                let sel = t.selected.borrow().clone()?;
                match &*sel.config.borrow() {
                    Some(JObj::Content(c)) => c.as_unlockable(),
                    _ => None,
                }
            }),
            Rc::new(move |content| {
                if let Some(t) = w2.upgrade() {
                    if let Some(sel) = t.selected.borrow().as_ref() {
                        *sel.config.borrow_mut() = content.map(|c| JObj::Content(c.content()));
                    }
                    t.hide();
                }
            }),
            block.block().selection_rows.get(),
            block.block().selection_columns.get(),
        );
        let table = &this.table;
        table.pack();
        table.set_transform(true);
        table.set_visible(true);
        table.actions(vec![Actions::scale_to(0.0, 1.0) as _, Actions::visible(true) as _, Actions::scale_to_interp(1.0, 1.0, 0.07, Some(&arc_core::math::interp::pow3Out)) as _]);
        let w = Rc::downgrade(this);
        table.update(Rc::new(move || {
            let Some(this) = w.upgrade() else { return };
            this.table.set_origin_align(Align::center);
            let player = Vars::player();
            if plan.is_done() || !(select_plans.borrow().iter().any(|p| Rc::ptr_eq(p, &plan)) || player.dead() || player.unit().is_some_and(|u| u.plans().iter().any(|p| Rc::ptr_eq(p, &plan)))) {
                this.hide();
                return;
            }
            let ts = Vars::tilesize as f32;
            let pos = Core::input().mouse_screen(plan.drawx(), plan.drawy() - (plan.block().block().size.get() as f32 * ts) / 2.0 - 1.0);
            this.table.set_position_align(pos.x, pos.y, Align::top);
        }));
    }

    /// Whether the panel is on the screen.
    pub fn is_visible(&self) -> bool {
        self.table.visible()
    }

    /// `forceHide()`
    pub fn force_hide(&self) {
        self.table.set_visible(false);
        *self.selected.borrow_mut() = None;
    }

    /// `hide()`
    pub fn hide(&self) {
        *self.selected.borrow_mut() = None;
        self.table.actions(vec![Actions::scale_to_interp(0.0, 1.0, 0.06, Some(&arc_core::math::interp::pow3Out)) as _, Actions::visible(false) as _]);
    }
}
