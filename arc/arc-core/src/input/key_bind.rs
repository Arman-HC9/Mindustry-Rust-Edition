// port of: Arc-160.8/arc-core/src/arc/input/KeyBind.java

//! A named, rebindable key or axis, saved in `Core.settings`.
//!
//! Port notes: key binds are shared (`Rc<KeyBind>`, registered in the thread-local `KeyBind.all`); the current `value` is
//! a `Cell<Axis>`. `KeybindValue` (implemented by `KeyCode` and `Axis` in Java) is the enum [`KeybindValue`].

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::key_code::KeyCode;
use crate::core::Core;
use crate::struct_::seq::Seq;

thread_local! {
    /// `KeyBind.all`
    static ALL: RefCell<Seq<Rc<KeyBind>>> = RefCell::new(Seq::new());
}

/// `KeyBind.KeybindValue`: a `KeyCode` or an `Axis`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeybindValue {
    Key(KeyCode),
    Axis(Axis),
}

impl From<KeyCode> for KeybindValue {
    fn from(keycode: KeyCode) -> Self {
        KeybindValue::Key(keycode)
    }
}

impl From<Axis> for KeybindValue {
    fn from(a: Axis) -> Self {
        KeybindValue::Axis(a)
    }
}

/// A key, or a pair of keys forming an axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Axis {
    pub min: Option<KeyCode>,
    pub max: Option<KeyCode>,
    pub key: Option<KeyCode>,
}

impl Axis {
    /// `Axis(KeyCode key)`
    pub fn new_key(key: KeyCode) -> Self {
        Axis { key: Some(key), min: None, max: None }
    }

    /// `Axis(KeyCode min, KeyCode max)`
    pub fn new_axis(min: KeyCode, max: KeyCode) -> Self {
        Axis { min: Some(min), max: Some(max), key: None }
    }
}

pub struct KeyBind {
    pub name: String,
    pub default_value: KeybindValue,
    pub category: Option<String>,
    pub value: Cell<Axis>,
}

impl KeyBind {
    /// `KeyBind.all`
    pub fn all() -> Vec<Rc<KeyBind>> {
        ALL.with(|a| a.borrow().items.clone())
    }

    /// `add(String name, KeybindValue defaultValue, String category)`
    pub fn add_category(name: &str, default_value: impl Into<KeybindValue>, category: &str) -> Rc<KeyBind> {
        Self::new(name, default_value.into(), Some(category.to_string()))
    }

    /// `add(String name, KeybindValue defaultValue)`
    pub fn add(name: &str, default_value: impl Into<KeybindValue>) -> Rc<KeyBind> {
        Self::new(name, default_value.into(), None)
    }

    pub fn reset_all() {
        for def in Self::all() {
            def.reset_to_default();
        }
    }

    fn new(name: &str, default_value: KeybindValue, category: Option<String>) -> Rc<KeyBind> {
        let value = match default_value {
            KeybindValue::Axis(a) => a,
            KeybindValue::Key(keycode) => Axis::new_key(keycode),
        };
        let bind = Rc::new(KeyBind { name: name.to_string(), default_value, category, value: Cell::new(value) });
        ALL.with(|a| {
            a.borrow_mut().add(bind.clone());
        });
        bind.load();
        bind
    }

    pub fn save(&self) {
        let name = self.settings_key();
        let value = self.value.get();
        let settings = Core::settings();
        settings.put(&format!("{name}-single"), value.key.is_some());
        match value.key {
            Some(keycode) => settings.put(&format!("{name}-key"), keycode.ordinal()),
            None => {
                settings.put(&format!("{name}-min"), value.min.unwrap().ordinal());
                settings.put(&format!("{name}-max"), value.max.unwrap().ordinal());
            }
        }
    }

    pub fn load(&self) {
        if !Core::has_settings() {
            return; //headless usage
        }

        let name = self.settings_key();
        let settings = Core::settings();
        let loaded = if settings.get_bool_or(&format!("{name}-single"), true) {
            let ordinal = settings.get_int_or(&format!("{name}-key"), -1);
            if ordinal < 0 { None } else { Some(Axis::new_key(KeyCode::by_ordinal(ordinal))) }
        } else {
            let min = KeyCode::by_ordinal(settings.get_int_or(&format!("{name}-min"), KeyCode::unset.ordinal()));
            let max = KeyCode::by_ordinal(settings.get_int_or(&format!("{name}-max"), KeyCode::unset.ordinal()));
            if min == KeyCode::unset || max == KeyCode::unset { None } else { Some(Axis::new_axis(min, max)) }
        };

        if let Some(loaded) = loaded {
            self.value.set(loaded);
        }
    }

    pub fn reset_to_default(&self) {
        let name = self.settings_key();
        let settings = Core::settings();
        settings.remove(&format!("{name}-single"));
        settings.remove(&format!("{name}-key"));
        settings.remove(&format!("{name}-min"));
        settings.remove(&format!("{name}-max"));
        self.value.set(match self.default_value {
            KeybindValue::Axis(a) => match a.min {
                None => Axis { key: a.key, min: None, max: None },
                Some(min) => Axis { min: Some(min), max: a.max, key: None },
            },
            KeybindValue::Key(keycode) => Axis::new_key(keycode),
        });
    }

    pub fn unset(&self) {
        self.value.set(Axis::new_key(KeyCode::unset));
    }

    pub fn is_default(&self) -> bool {
        let value = self.value.get();
        match self.default_value {
            KeybindValue::Axis(a) => {
                if a.min.is_none() {
                    a.key == value.key
                } else {
                    a.max == value.max && a.min == value.min
                }
            }
            KeybindValue::Key(keycode) => Some(keycode) == value.key,
        }
    }

    pub fn is_unset(&self) -> bool {
        self.value.get().key == Some(KeyCode::unset)
    }

    fn settings_key(&self) -> String {
        format!("keybind-default-keyboard-{}", self.name)
    }
}
