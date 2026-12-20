// port of: Arc-160.8/arc-core/src/arc/assets/loaders/FileHandleResolver.java

//! Interface for classes the can map a file name to a [`Fi`]. Used to allow the `AssetManager` to load resources
//! from anywhere or implement caching strategies.
//! @author mzechner

use std::rc::Rc;

use crate::core::Core;
use crate::files::fi::Fi;

/// `Fi resolve(String fileName)` (a functional interface in Java).
pub type FileHandleResolver = Rc<dyn Fn(&str) -> Fi>;

/// `Core.files::internal`
pub fn internal_resolver() -> FileHandleResolver {
    Rc::new(|name: &str| Core::files().internal(name))
}
