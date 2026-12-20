// port of: Mindustry-160.8/core/src/mindustry/world/meta/StatValue.java

//! A base interface for a value of a stat that is displayed.

use std::rc::Rc;

use arc_core::scene::ui::layout::table::Table;

pub trait StatValue {
    /// This method should provide all elements necessary to display this stat to the specified table.
    /// For example, a stat that is just text would add a label to the table.
    fn display(&self, table: &Rc<Table>);
}

/// A stat value from a closure (Java lambdas implementing `StatValue`).
impl<F: Fn(&Rc<Table>)> StatValue for F {
    fn display(&self, table: &Rc<Table>) {
        self(table)
    }
}
