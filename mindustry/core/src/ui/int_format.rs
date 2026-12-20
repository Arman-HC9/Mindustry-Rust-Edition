// port of: Mindustry-160.8/core/src/mindustry/ui/IntFormat.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;

/// A low-garbage way to format bundle strings.
pub struct IntFormat {
    builder: RefCell<String>,
    text: String,
    last_value: Cell<i32>,
    last_value2: Cell<i32>,
    converter: Rc<dyn Fn(i32) -> String>,
}

impl IntFormat {
    /// `IntFormat(String text)`
    pub fn new(text: &str) -> IntFormat {
        Self::new_converter(text, Rc::new(|v| v.to_string()))
    }

    /// `IntFormat(String text, Func<Integer, String> converter)`
    pub fn new_converter(text: &str, converter: Rc<dyn Fn(i32) -> String>) -> IntFormat {
        IntFormat { builder: RefCell::new(String::new()), text: text.to_string(), last_value: Cell::new(i32::MIN), last_value2: Cell::new(i32::MIN), converter }
    }

    /// `get(int value)`
    pub fn get(&self, value: i32) -> String {
        if self.last_value.get() != value {
            let mut b = self.builder.borrow_mut();
            b.clear();
            b.push_str(&Core::bundle().format(&self.text, &[(self.converter)(value).into()]));
        }
        self.last_value.set(value);
        self.builder.borrow().clone()
    }

    /// `get(int value1, int value2)`
    pub fn get2(&self, value1: i32, value2: i32) -> String {
        if self.last_value.get() != value1 || self.last_value2.get() != value2 {
            let mut b = self.builder.borrow_mut();
            b.clear();
            b.push_str(&Core::bundle().format(&self.text, &[value1.into(), value2.into()]));
        }
        self.last_value.set(value1);
        self.last_value2.set(value2);
        self.builder.borrow().clone()
    }
}
