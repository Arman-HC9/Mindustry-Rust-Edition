// port of: Mindustry-160.8/core/src/mindustry/ctype/MappableContent.java

use crate::ctype::content::{Content, ContentT, ContentVt};
use crate::vars::Vars;

pub struct MappableContent {
    pub content: Content,
    pub name: String,
}

impl std::ops::Deref for MappableContent {
    type Target = Content;

    fn deref(&self) -> &Content {
        &self.content
    }
}

crate::impl_content!(MappableContent, content, MappableContent::VT);

impl MappableContent {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.ctype.MappableContent", to_string: Self::to_string, ..Content::VT };

    /// The fields: `name = Vars.content.transformName(name)`.
    pub fn new_part(name: &str) -> MappableContent {
        MappableContent { content: Content::new_part(), name: Vars::content().transform_name(name) }
    }

    /// The constructor body.
    pub fn init(this: &'static dyn ContentT) {
        Content::init(this);
        Vars::content().handle_mappable_content(this);
    }

    fn to_string(this: &dyn ContentT) -> String {
        this.find_class::<MappableContent>().unwrap().name.clone()
    }
}

/// The `MappableContent` part of a content object (`(MappableContent)content`).
pub fn mappable(this: &dyn ContentT) -> &MappableContent {
    this.as_mappable().unwrap_or_else(|| panic!("ClassCastException: {} is not MappableContent", this.vt().class_name))
}

