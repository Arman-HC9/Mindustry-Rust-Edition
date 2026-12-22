// port of: Mindustry-160.8/core/src/mindustry/type/TeamEntry.java

use crate::ctype::content::{leak, ContentT, ContentVt};
use crate::ctype::content_type::ContentType;
use crate::ctype::unlockable_content::UnlockableContent;
use crate::game::team::Team;

/// This class is only for displaying team lore in the content database.
pub struct TeamEntry {
    pub unlockable: UnlockableContent,
    pub team: &'static Team,
}

impl std::ops::Deref for TeamEntry {
    type Target = UnlockableContent;

    fn deref(&self) -> &UnlockableContent {
        &self.unlockable
    }
}

crate::impl_content!(TeamEntry, unlockable, TeamEntry::VT, unlockable);

impl TeamEntry {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.type.TeamEntry", get_content_type: |_| ContentType::team, display_extra: Self::display_extra, ..UnlockableContent::VT };

    /// `displayExtra(Table table)`
    fn display_extra(this: &dyn ContentT, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        table.add_str(&format!("@team.{}.log", Self::of(this).name)).pad(6.0).pad_top(20.0).width(400.0).wrap().fill_x();
    }

    /// `TeamEntry(String name, Team team)`
    pub fn new_name(name: &str, team: &'static Team) -> &'static TeamEntry {
        let e = leak(TeamEntry { unlockable: UnlockableContent::new_part(name), team });
        UnlockableContent::init(e);
        e
    }

    /// `TeamEntry(Team team)`
    pub fn new(team: &'static Team) -> &'static TeamEntry {
        let name = team.name.borrow().clone();
        Self::new_name(&name, team)
    }

    /// `(TeamEntry)content`
    pub fn of(this: &dyn ContentT) -> &TeamEntry {
        this.find_class::<TeamEntry>().unwrap_or_else(|| panic!("ClassCastException: not a TeamEntry"))
    }
}
