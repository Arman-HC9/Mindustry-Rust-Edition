// port of: Mindustry-160.8/core/src/mindustry/mod/Plugin.java

use crate::mod_::mod_::Mod;

/// Defines a special type of mod that is always hidden: a `Mod` whose `is_plugin()` is true.
pub trait Plugin: Mod {}
