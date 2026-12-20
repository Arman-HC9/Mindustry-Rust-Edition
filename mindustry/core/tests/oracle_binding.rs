//! Oracle for input/Binding (golden: oracle/golden/BindingOracle.txt): the key binds in registration order.
use arc_core::input::key_bind::{KeyBind, KeybindValue};
use mindustry::input::binding::Binding;

const GOLDEN: &str = include_str!("../../../oracle/golden/BindingOracle.txt");

#[test]
fn oracle_binding() {
    Binding::init();
    let out: Vec<String> = KeyBind::all()
        .iter()
        .map(|k| {
            let v = match &k.default_value {
                KeybindValue::Axis(a) => match a.key {
                    Some(key) => format!("key:{key}"),
                    None => format!("axis:{},{}", a.min.unwrap(), a.max.unwrap()),
                },
                KeybindValue::Key(c) => format!("code:{c}"),
            };
            format!("{} {} {}", k.name, k.category.as_deref().unwrap_or("null"), v)
        })
        .collect();
    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out, golden);
}
