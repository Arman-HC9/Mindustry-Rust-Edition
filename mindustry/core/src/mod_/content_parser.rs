// port of: Mindustry-160.8/core/src/mindustry/mod/ContentParser.java

// PORT-INCOMPLETE: the whole parser. Reading the content of a mod needs the field descriptors of every content class (`rt::reflect`
// descriptors for blocks, units, bullets…) and `ClassMap`; until they exist `parse` reports that mod content cannot be read.

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::files::fi::Fi;

use crate::ctype::content::ContentT;
use crate::ctype::content_type::ContentType;
use crate::mod_::mods::LoadedMod;

/// `ContentParser.ParseListener`: called with the class name and the parsed object of each JSON object.
pub type ParseListener = Rc<dyn Fn(&str)>;

/// `ContentParser`
pub struct ContentParser {
    /// `listeners`
    pub listeners: RefCell<Vec<ParseListener>>,
}

impl ContentParser {
    /// `ContentParser()`
    pub fn new() -> ContentParser {
        ContentParser { listeners: RefCell::new(Vec::new()) }
    }

    /// Parses the content of a JSON file of a mod. `parse(LoadedMod mod, String name, String json, Fi file, ContentType type)`
    pub fn parse(&self, mod_: &Rc<LoadedMod>, name: &str, _json: &str, file: &Fi, type_: ContentType) -> Result<&'static dyn ContentT, String> {
        Err(format!("Cannot load '{}' ({}) of mod '{}': reading mod content is not supported yet.", name, type_.name(), mod_.name).replace('\n', " ") + &format!(" [{}]", file.path()))
    }

    /// `markError(Content content, LoadedMod mod, Fi file, Throwable error)`
    pub fn mark_error_file(&self, content: &'static dyn ContentT, mod_: &Rc<LoadedMod>, file: &Fi, error: &str) {
        let c = content.content();
        {
            let mut minfo = c.minfo.borrow_mut();
            minfo.mod_ = Some(mod_.clone());
            minfo.source_file = Some(file.clone());
        }
        self.mark_error(content, error);
    }

    /// `markError(Content content, Throwable error)`
    pub fn mark_error(&self, content: &'static dyn ContentT, error: &str) {
        let c = content.content();
        let mod_ = {
            let mut minfo = c.minfo.borrow_mut();
            if minfo.error.is_none() {
                minfo.error = Some(error.to_string());
            }
            minfo.mod_.clone()
        };
        if let Some(m) = mod_ {
            if !m.errored_content.borrow().iter().any(|e| crate::ctype::content::same(*e, content)) {
                m.errored_content.borrow_mut().push(content);
            }
        }
    }

    /// `finishParsing()`
    pub fn finish_parsing(&self) {}
}

impl Default for ContentParser {
    fn default() -> Self {
        Self::new()
    }
}
