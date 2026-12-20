// port of: Mindustry-160.8/core/src/mindustry/ui/Displayable.java

use arc_core::scene::ui::layout::table::Table;

/// An interface for things that can be displayed when hovered over.
pub trait Displayable {
    /// `displayable()`
    fn displayable(&self) -> bool {
        true
    }

    /// `display(Table table)`
    fn display(&self, table: &Table);
}
