// port of: Mindustry-160.8/core/src/mindustry/mod/Scripts.java

// PORT-INCOMPLETE: the JavaScript engine (the plan is `rquickjs` with bindings generated from the class descriptors): `run`, `runConsole`,
// `getScope`, `hasErrored` report no script. Only the state the mod loader reads exists.

use std::cell::Cell;
use std::rc::Rc;

use arc_core::files::fi::Fi;

use crate::mod_::mods::LoadedMod;

/// `Scripts`
pub struct Scripts {
    errored: Cell<bool>,
}

impl Scripts {
    /// `Scripts()`
    pub fn new() -> Scripts {
        Scripts { errored: Cell::new(false) }
    }

    /// `hasErrored()`
    pub fn has_errored(&self) -> bool {
        self.errored.get()
    }

    /// `runConsole(String text)`: the result of a line typed in the console.
    pub fn run_console(&self, _text: &str) -> String {
        "JavaScript is not supported yet.".to_string()
    }

    /// `run(LoadedMod mod, Fi file)`: JS mods cannot run until the scripting engine is ported.
    pub fn run(&self, mod_: &Rc<LoadedMod>, _file: &Fi) {
        self.errored.set(true);
        panic!("RuntimeException: JavaScript mods are not supported yet (mod '{}')", mod_.name);
    }
}

impl Default for Scripts {
    fn default() -> Self {
        Self::new()
    }
}
