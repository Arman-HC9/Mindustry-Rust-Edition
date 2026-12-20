// port of: Mindustry-160.8/core/src/mindustry/mod/ModClassLoader.java

use std::cell::RefCell;

/// The class loader of all mods. JAR mods are not supported, so it has no classes to load: it only keeps its children
/// (the loaders of the JAR files) like the Java class.
pub struct ModClassLoader {
    children: RefCell<Vec<String>>,
}

impl ModClassLoader {
    /// `ModClassLoader(ClassLoader parent)`
    pub fn new() -> ModClassLoader {
        ModClassLoader { children: RefCell::new(Vec::new()) }
    }

    /// `addChild(ClassLoader child)` (a child is identified by the file it loads)
    pub fn add_child(&self, child: String) {
        self.children.borrow_mut().push(child);
    }
}

impl Default for ModClassLoader {
    fn default() -> Self {
        Self::new()
    }
}
