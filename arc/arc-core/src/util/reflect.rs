// port of: Arc-160.8/arc-core/src/arc/util/Reflect.java

//! Reflection helpers (`arc.util.Reflect`), built on the runtime reflection model of [`crate::rt::reflect`]
//! (`Class`/`Field`/`Method`/`Value`). Java's checked reflection exceptions are wrapped in `RuntimeException`, as in the Java
//! code. Static fields are the fields with [`StaticAccess`](crate::rt::reflect::StaticAccess); methods are the declared
//! [`Method`](crate::rt::reflect::Method)s of a class.

use std::rc::Rc;

use crate::rt::reflect::{self, Class, ClassKind, DynList, Field, Value};

pub struct Reflect;

/// The default value of an array element of this component type (`0`, `false`, `'\0'` or `null`).
fn default_value(component: &'static Class) -> Value {
    if component.kind != ClassKind::Primitive {
        return Value::Null;
    }
    match component.name {
        "boolean" => Value::Bool(false),
        "byte" => Value::Byte(0),
        "short" => Value::Short(0),
        "int" => Value::Int(0),
        "long" => Value::Long(0),
        "float" => Value::Float(0.0),
        "double" => Value::Double(0.0),
        "char" => Value::Char(0),
        _ => Value::Null,
    }
}

impl Reflect {
    /// `newArray(Class<T> type, int length)`
    pub fn new_array(type_: &'static Class, length: i32) -> Value {
        if length < 0 {
            panic!("NegativeArraySizeException: {length}");
        }
        DynList::with_items(Class::array_of(type_), vec![default_value(type_); length as usize])
    }

    /// `newArray(T[] oldType, int length)`: an array with the component type of `old_type`.
    pub fn new_array_like(old_type: &Value, length: i32) -> Value {
        let class = old_type.get_class().unwrap_or_else(|| panic!("NullPointerException"));
        let component = class.get_component_type().unwrap_or_else(|| panic!("IllegalArgumentException: Argument is not an array"));
        Self::new_array(component, length)
    }

    /// `isWrapper(Class<?> type)`
    pub fn is_wrapper(type_: Option<&'static Class>) -> bool {
        reflect::is_wrapper(type_)
    }

    /// `cons(Class<T> type)`: a provider calling the no-arg constructor.
    pub fn cons(type_: &'static Class) -> Rc<dyn Fn() -> Value> {
        match type_.new_instance {
            Some(c) => Rc::new(c),
            None => panic!("RuntimeException: java.lang.NoSuchMethodException: {}.<init>()", type_.name),
        }
    }

    fn declared_field(type_: &'static Class, name: &str) -> &'static Field {
        match type_.fields.iter().find(|f| f.name == name) {
            Some(f) => f,
            None => panic!("RuntimeException: java.lang.NoSuchFieldException: {name}"),
        }
    }

    /// `get(Field field)`: a static field.
    pub fn get_static(field: &Field) -> Value {
        Self::get_field(&Value::Null, field)
    }

    /// `get(Object object, Field field)`
    pub fn get_field(object: &Value, field: &Field) -> Value {
        field.get(object)
    }

    /// `get(Class<?> type, Object object, String name)`
    pub fn get_typed(type_: &'static Class, object: &Value, name: &str) -> Value {
        let field = Self::declared_field(type_, name);
        Self::get_field(object, field)
    }

    /// `get(Object object, String name)`
    pub fn get(object: &Value, name: &str) -> Value {
        let class = object.get_class().unwrap_or_else(|| panic!("NullPointerException"));
        Self::get_typed(class, object, name)
    }

    /// `get(Class<?> type, String name)`: a static field.
    pub fn get_static_named(type_: &'static Class, name: &str) -> Value {
        Self::get_typed(type_, &Value::Null, name)
    }

    /// `set(Class<?> type, Object object, String name, Object value)`
    pub fn set_typed(type_: &'static Class, object: &Value, name: &str, value: Value) {
        let field = Self::declared_field(type_, name);
        Self::set_field(object, field, value);
    }

    /// `set(Object object, Field field, Object value)`
    pub fn set_field(object: &Value, field: &Field, value: Value) {
        field.set(object, value);
    }

    /// `set(Object object, String name, Object value)`
    pub fn set(object: &Value, name: &str, value: Value) {
        let class = object.get_class().unwrap_or_else(|| panic!("NullPointerException"));
        Self::set_typed(class, object, name, value);
    }

    /// `set(Class<?> type, String name, Object value)`: a static field.
    pub fn set_static(type_: &'static Class, name: &str, value: Value) {
        Self::set_typed(type_, &Value::Null, name, value);
    }

    /// `invoke(Class<?> type, Object object, String name, Object[] args, Class<?>... parameterTypes)`
    /// (`getDeclaredMethod(name, parameterTypes)`: the exact parameter types, declared by `type` itself.)
    pub fn invoke_typed(type_: &'static Class, object: &Value, name: &str, args: &[Value], parameter_types: &[&'static Class]) -> Value {
        let method = type_.methods.iter().find(|m| {
            m.name == name && m.parameter_types.len() == parameter_types.len() && m.parameter_types.iter().zip(parameter_types).all(|(a, b)| std::ptr::eq(*a, *b))
        });
        match method {
            Some(m) => m.call(object, args),
            None => {
                let params: Vec<&str> = parameter_types.iter().map(|c| c.name).collect();
                panic!("RuntimeException: java.lang.NoSuchMethodException: {}.{}({})", type_.name, name, params.join(", "))
            }
        }
    }

    /// `invoke(Class<?> type, String name, Object[] args, Class<?>... parameterTypes)`
    pub fn invoke_static(type_: &'static Class, name: &str, args: &[Value], parameter_types: &[&'static Class]) -> Value {
        Self::invoke_typed(type_, &Value::Null, name, args, parameter_types)
    }

    /// `invoke(Class<?> type, String name)`
    pub fn invoke_static_noargs(type_: &'static Class, name: &str) -> Value {
        Self::invoke_static(type_, name, &[], &[])
    }

    /// `invoke(Object object, String name, Object[] args, Class<?>... parameterTypes)`
    pub fn invoke(object: &Value, name: &str, args: &[Value], parameter_types: &[&'static Class]) -> Value {
        let class = object.get_class().unwrap_or_else(|| panic!("NullPointerException"));
        Self::invoke_typed(class, object, name, args, parameter_types)
    }

    /// `invoke(Object object, String name)`
    pub fn invoke_noargs(object: &Value, name: &str) -> Value {
        Self::invoke(object, name, &[], &[])
    }

    /// `make(String type)`: `Class.forName(type).getDeclaredConstructor().newInstance()`.
    pub fn make(type_: &str) -> Value {
        let class = Class::for_name(type_).unwrap_or_else(|| panic!("RuntimeException: java.lang.ClassNotFoundException: {type_}"));
        match class.new_instance {
            Some(c) => c(),
            None => panic!("RuntimeException: java.lang.NoSuchMethodException: {}.<init>()", class.name),
        }
    }
}
