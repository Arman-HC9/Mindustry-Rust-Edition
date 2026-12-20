// port of: Mindustry-160.8/core/src/mindustry/mod/ClassLoaderCloser.java

use crate::mod_::mod_class_loader::ModClassLoader;

pub struct ClassLoaderCloser;

impl ClassLoaderCloser {
    /// Workaround for the close() method not being available on Android.
    /// (JAR mods are not supported: there is no `URLClassLoader` to close.)
    /// `close(ClassLoader loader)`
    pub fn close(_loader: Option<&ModClassLoader>) {}
}
