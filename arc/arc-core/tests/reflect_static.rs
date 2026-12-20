//! `arc.util.Reflect` on static fields and declared methods (`rt::reflect::StaticAccess`, `rt::reflect::Method`).
use std::cell::Cell;

use arc_core::rt::reflect::{self as r, modifier, Class, Field, Method, StaticAccess, Value};
use arc_core::util::reflect::Reflect;

thread_local! {
    static COUNTER: Cell<i32> = const { Cell::new(7) };
}

static HOLDER: Class = Class { fields: &HOLDER_FIELDS, methods: &HOLDER_METHODS, ..Class::plain("test.Holder", None) };

static HOLDER_FIELDS: [Field; 2] = [
    Field {
        name: "counter",
        type_: &r::INT_P,
        generic_args: &[],
        modifiers: modifier::PUBLIC | modifier::STATIC,
        deprecated: false,
        declaring_class: &HOLDER,
        static_access: Some(StaticAccess {
            get: || Value::Int(COUNTER.with(|c| c.get())),
            set: Some(|v| {
                if let Value::Int(i) = v {
                    COUNTER.with(|c| c.set(i))
                }
            }),
        }),
    },
    Field {
        name: "LIMIT",
        type_: &r::INT_P,
        generic_args: &[],
        modifiers: modifier::PUBLIC | modifier::STATIC | modifier::FINAL,
        deprecated: false,
        declaring_class: &HOLDER,
        static_access: Some(StaticAccess { get: || Value::Int(100), set: None }),
    },
];

static HOLDER_METHODS: [Method; 2] = [
    Method {
        name: "add",
        parameter_types: &[&r::INT_P],
        modifiers: modifier::PUBLIC | modifier::STATIC,
        invoke: |_o, args| {
            let Value::Int(i) = args[0] else { panic!() };
            COUNTER.with(|c| c.set(c.get() + i));
            Value::Int(COUNTER.with(|c| c.get()))
        },
    },
    Method { name: "reset", parameter_types: &[], modifiers: modifier::PUBLIC | modifier::STATIC, invoke: |_o, _args| {
        COUNTER.with(|c| c.set(0));
        Value::Null
    } },
];

#[test]
fn static_fields_and_methods() {
    assert_eq!(Reflect::get_static_named(&HOLDER, "counter"), Value::Int(7));
    Reflect::set_static(&HOLDER, "counter", Value::Int(3));
    assert_eq!(Reflect::get_static(&HOLDER_FIELDS[0]), Value::Int(3));
    assert_eq!(Reflect::get_static_named(&HOLDER, "LIMIT"), Value::Int(100));
    assert_eq!(Reflect::invoke_static(&HOLDER, "add", &[Value::Int(4)], &[&r::INT_P]), Value::Int(7));
    assert_eq!(Reflect::invoke_static_noargs(&HOLDER, "reset"), Value::Null);
    assert_eq!(Reflect::get_static_named(&HOLDER, "counter"), Value::Int(0));
}

#[test]
#[should_panic(expected = "IllegalAccessException")]
fn static_final_cannot_be_set() {
    Reflect::set_static(&HOLDER, "LIMIT", Value::Int(1));
}

#[test]
#[should_panic(expected = "java.lang.NoSuchMethodException: test.Holder.add()")]
fn method_lookup_uses_exact_parameter_types() {
    Reflect::invoke_static_noargs(&HOLDER, "add");
}
