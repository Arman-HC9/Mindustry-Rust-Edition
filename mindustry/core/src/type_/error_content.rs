// port of: Mindustry-160.8/core/src/mindustry/type/ErrorContent.java

use crate::ctype::content::{leak, Content, ContentVt};
use crate::ctype::content_type::ContentType;

/// Represents a blank type of content that has an error. Replaces anything that failed to parse.
pub struct ErrorContent {
    pub content: Content,
}

crate::impl_content!(ErrorContent, content, ErrorContent::VT);

impl ErrorContent {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.type.ErrorContent", get_content_type: |_| ContentType::error, ..Content::VT };

    /// `new ErrorContent()`
    pub fn new() -> &'static ErrorContent {
        let c = leak(ErrorContent { content: Content::new_part() });
        Content::init(c);
        c
    }
}
