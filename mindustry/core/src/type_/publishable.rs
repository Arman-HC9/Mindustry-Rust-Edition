// port of: Mindustry-160.8/core/src/mindustry/type/Publishable.java

//! Defines a piece of content that can be published on the Workshop.

use arc_core::files::fi::Fi;

use crate::vars::Vars;

pub trait Publishable {
    /// @return workshop item ID, or null if this isn't on the workshop.
    fn get_steam_id(&self) -> Option<String>;
    /// adds a steam ID to this item once it's published. should save the item to make sure this change is persisted.
    fn add_steam_id(&self, id: &str);
    /// removes the item ID; called when the item isn't found.
    fn remove_steam_id(&self);
    /// @return default title of the listing.
    fn steam_title(&self) -> String;
    /// @return standard steam listing description, may be null. this is editable by users after release.
    fn steam_description(&self) -> Option<String>;
    /// @return the tag that this content has. e.g. 'schematic' or 'map'.
    fn steam_tag(&self) -> String;
    /// @return a folder with everything needed for this piece of content in it; does not need to be a copy.
    fn create_steam_folder(&self, id: &str) -> Fi;
    /// @return a preview file PNG.
    fn create_steam_preview(&self, id: &str) -> Fi;
    /// @return any extra tags to add to this item.
    fn extra_tags(&self) -> Vec<String> {
        Vec::new()
    }
    /// @return whether this item is or was once on the workshop.
    fn has_steam_id(&self) -> bool {
        self.get_steam_id().is_some() && Vars::steam()
    }
    /// called before this item is published.
    /// @return true to signify that everything is cool and good, or false to significy that the user has done something wrong.
    /// if false is returned, make sure to show a dialog explaining the error.
    fn pre_publish(&self) -> bool {
        true
    }
}
