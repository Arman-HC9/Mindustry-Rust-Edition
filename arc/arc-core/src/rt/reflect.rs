//! Runtime stand-in for `java.lang.Class` / `java.lang.reflect`, used by the ported reflection-driven code
//! (`arc.util.serialization.Json`, `Settings.getJson`, Mindustry's `ContentParser`/`JsonIO`, mod scripting).
//!
//! - [`Class`]: a `static` descriptor per Java class (name, superclass, interfaces, declared fields, no-arg
//!   constructor, enum constants, array component). Identity is the address of the static (`==` compares pointers).
//! - [`Value`]: a Java value as seen through reflection (boxed primitives, strings, enum constants, classes,
//!   or an object reference [`Obj`]).
//! - [`Reflect`]: implemented by Rust types that stand for Java objects: field access by name, `equals`, `toString`.
//! - [`DynList`] / [`DynMap`]: type-erased collections (`Seq`, `ObjectSet`, `IntSeq`, `ObjectMap`, arrays…) used when
//!   a value crosses the reflection boundary. Typed fields convert to and from them through [`ToValue`]/[`FromValue`]
//!   (snapshot semantics: reflection reads a copy of a collection field and writes a new one, which is all `Json` needs).

use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;
use std::sync::{LazyLock, RwLock};

use crate::rt::java::{double_to_long_bits, double_to_string, float_to_int_bits, float_to_string, from_utf16, long_hash, string_hash, JavaHash};
use crate::struct_::int_map::IntMap;
use crate::struct_::int_set::IntSet;
use crate::struct_::object_map::ObjectMap;
use crate::struct_::object_set::ObjectSet;

/// `java.lang.reflect.Modifier` constants.
pub mod modifier {
    pub const PUBLIC: i32 = 0x0001;
    pub const PRIVATE: i32 = 0x0002;
    pub const PROTECTED: i32 = 0x0004;
    pub const STATIC: i32 = 0x0008;
    pub const FINAL: i32 = 0x0010;
    pub const TRANSIENT: i32 = 0x0080;
    pub const SYNTHETIC: i32 = 0x1000;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassKind {
    Class,
    Interface,
    Primitive,
    Enum,
    Array,
}

/// A declared field (`java.lang.reflect.Field`).
#[derive(Debug)]
pub struct Field {
    pub name: &'static str,
    pub type_: &'static Class,
    /// Actual type arguments of the field's generic type (`Seq<String>` → `[String]`,
    /// `ObjectMap<String, Integer>` → `[String, Integer]`); raw classes for nested parameterized types.
    pub generic_args: &'static [&'static Class],
    pub modifiers: i32,
    /// `@Deprecated`
    pub deprecated: bool,
    pub declaring_class: &'static Class,
    /// The accessors of a static field (`None` for instance fields).
    pub static_access: Option<StaticAccess>,
}

/// The value of a static field: its getter, and its setter unless it is final.
#[derive(Clone, Copy, Debug)]
pub struct StaticAccess {
    pub get: fn() -> Value,
    pub set: Option<fn(Value)>,
}

/// A declared method (`java.lang.reflect.Method`): `invoke(object, args)` (the object is ignored by static methods).
pub struct Method {
    pub name: &'static str,
    pub parameter_types: &'static [&'static Class],
    pub modifiers: i32,
    pub invoke: fn(&Value, &[Value]) -> Value,
}

impl Method {
    pub fn is_static(&self) -> bool {
        self.modifiers & modifier::STATIC != 0
    }

    /// `method.invoke(object, args)`
    pub fn call(&self, object: &Value, args: &[Value]) -> Value {
        if !self.is_static() && object.is_null() {
            panic!("NullPointerException: Cannot invoke instance method {} on null", self.name);
        }
        if args.len() != self.parameter_types.len() {
            panic!("IllegalArgumentException: wrong number of arguments: {} expected: {}", args.len(), self.parameter_types.len());
        }
        (self.invoke)(object, args)
    }
}

impl Field {
    pub fn is_transient(&self) -> bool {
        self.modifiers & modifier::TRANSIENT != 0
    }

    pub fn is_static(&self) -> bool {
        self.modifiers & modifier::STATIC != 0
    }

    pub fn is_final(&self) -> bool {
        self.modifiers & modifier::FINAL != 0
    }

    pub fn is_synthetic(&self) -> bool {
        self.modifiers & modifier::SYNTHETIC != 0
    }

    pub fn get_name(&self) -> &'static str {
        self.name
    }

    pub fn get_type(&self) -> &'static Class {
        self.type_
    }

    /// `field.get(object)` (the object is ignored for a static field).
    pub fn get(&self, object: &Value) -> Value {
        if let Some(access) = &self.static_access {
            return (access.get)();
        }
        match object {
            Value::Null => panic!("NullPointerException: Cannot get instance field {} on null", self.name),
            Value::Obj(o) => o.borrow().get_field(self.name),
            _ => panic!("IllegalArgumentException: Can not get field {} on {}", self.name, object.type_name()),
        }
    }

    /// `field.set(object, value)` (the object is ignored for a static field; a static final field cannot be set).
    pub fn set(&self, object: &Value, value: Value) {
        if let Some(access) = &self.static_access {
            match access.set {
                Some(set) => return set(value),
                None => panic!("IllegalAccessException: Can not set static final field {}.{}", self.declaring_class.name, self.name),
            }
        }
        match object {
            Value::Null => panic!("NullPointerException: Cannot set instance field {} on null", self.name),
            Value::Obj(o) => o.borrow_mut().set_field(self.name, value),
            _ => panic!("IllegalArgumentException: Can not set field {} on {}", self.name, object.type_name()),
        }
    }
}

impl fmt::Display for Field {
    /// `Field.toString()`: modifiers, type name, declaring class and name.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let m = self.modifiers;
        let mut s = String::new();
        for (bit, word) in [
            (modifier::PUBLIC, "public "),
            (modifier::PROTECTED, "protected "),
            (modifier::PRIVATE, "private "),
            (modifier::STATIC, "static "),
            (modifier::FINAL, "final "),
            (modifier::TRANSIENT, "transient "),
        ] {
            if m & bit != 0 {
                s.push_str(word);
            }
        }
        write!(f, "{s}{} {}.{}", self.type_.get_type_name(), self.declaring_class.name, self.name)
    }
}

/// A Java class descriptor. Define one `static` per class; compare with `==` (identity).
pub struct Class {
    /// `getName()`: binary name (`java.lang.String`, `arc.struct.Seq`, `[I`, `pkg.Outer$Inner`).
    pub name: &'static str,
    pub kind: ClassKind,
    pub superclass: Option<&'static Class>,
    pub interfaces: &'static [&'static Class],
    /// `getDeclaredFields()`, in declaration order.
    pub fields: &'static [Field],
    /// `getDeclaredMethods()` (the reflectable ones).
    pub methods: &'static [Method],
    /// The no-arg constructor (`getDeclaredConstructor().newInstance()`), if any.
    pub new_instance: Option<fn() -> Value>,
    /// Constant names for enums (`getEnumConstants()`, in ordinal order).
    pub enum_names: &'static [&'static str],
    /// Array component type.
    pub component: Option<&'static Class>,
    /// The array class whose component is this class, when it is a constant (`ClassOf for Vec<T>`); [`Class::array_of`]
    /// returns it so that both ways give the same identity.
    pub array_class: Option<&'static Class>,
    pub anonymous: bool,
    /// A non-static inner class.
    pub member_non_static: bool,
}

impl Class {
    /// A plain class descriptor with no fields; fill in the rest with struct update syntax.
    pub const fn plain(name: &'static str, superclass: Option<&'static Class>) -> Class {
        Class {
            name,
            kind: ClassKind::Class,
            superclass,
            interfaces: &[],
            fields: &[],
            methods: &[],
            new_instance: None,
            enum_names: &[],
            component: None,
            array_class: None,
            anonymous: false,
            member_non_static: false,
        }
    }

    /// A constant array class (`name` is the binary name, `[Lpkg.Type;`).
    pub const fn array(name: &'static str, component: &'static Class) -> Class {
        Class { kind: ClassKind::Array, component: Some(component), interfaces: &ARRAY_INTERFACES, ..Class::plain(name, Some(&OBJECT)) }
    }

    pub const fn interface(name: &'static str, interfaces: &'static [&'static Class]) -> Class {
        Class { kind: ClassKind::Interface, interfaces, ..Class::plain(name, None) }
    }

    const fn primitive(name: &'static str) -> Class {
        Class { kind: ClassKind::Primitive, ..Class::plain(name, None) }
    }

    pub const fn enumeration(name: &'static str, enum_names: &'static [&'static str]) -> Class {
        Class { kind: ClassKind::Enum, enum_names, ..Class::plain(name, Some(&ENUM)) }
    }

    pub fn get_name(&self) -> &'static str {
        self.name
    }

    /// `getSimpleName()`
    pub fn get_simple_name(&self) -> String {
        if let Some(c) = self.component {
            return format!("{}[]", c.get_simple_name());
        }
        match self.name.rfind(['.', '$']) {
            Some(i) => self.name[i + 1..].to_string(),
            None => self.name.to_string(),
        }
    }

    /// `getTypeName()`: `int[]` for arrays, the name otherwise.
    pub fn get_type_name(&self) -> String {
        match self.component {
            Some(c) => format!("{}[]", c.get_type_name()),
            None => self.name.to_string(),
        }
    }

    pub fn is_primitive(&self) -> bool {
        self.kind == ClassKind::Primitive
    }

    pub fn is_interface(&self) -> bool {
        self.kind == ClassKind::Interface
    }

    pub fn is_enum(&self) -> bool {
        self.kind == ClassKind::Enum
    }

    pub fn is_array(&self) -> bool {
        self.kind == ClassKind::Array
    }

    pub fn is_anonymous_class(&self) -> bool {
        self.anonymous
    }

    pub fn get_superclass(&self) -> Option<&'static Class> {
        self.superclass
    }

    pub fn get_component_type(&self) -> Option<&'static Class> {
        self.component
    }

    /// `getEnumConstants()`; `None` for non-enums.
    pub fn get_enum_constants(&'static self) -> Option<Vec<Value>> {
        if !self.is_enum() {
            return None;
        }
        Some((0..self.enum_names.len() as i32).map(|i| Value::Enum(self, i)).collect())
    }

    /// `isAssignableFrom(other)`: `other` is this class, a subclass or an implementation.
    pub fn is_assignable_from(&'static self, other: &'static Class) -> bool {
        if self == other {
            return true;
        }
        if self.is_primitive() || other.is_primitive() {
            return false;
        }
        if self == &OBJECT {
            return true;
        }
        if other.interfaces.iter().any(|i| self.is_assignable_from(i)) {
            return true;
        }
        match other.superclass {
            Some(s) => self.is_assignable_from(s),
            None => false,
        }
    }

    /// `Class.forName(name)`: built-in and [`Class::register`]ed classes (arrays by their `[` names).
    pub fn for_name(name: &str) -> Option<&'static Class> {
        if let Some(c) = REGISTRY.read().unwrap().get(name) {
            return Some(c);
        }
        let comp_name = name.strip_prefix('[')?;
        let component = match comp_name.as_bytes().first()? {
            b'Z' => &BOOLEAN_P,
            b'B' => &BYTE_P,
            b'S' => &SHORT_P,
            b'I' => &INT_P,
            b'J' => &LONG_P,
            b'F' => &FLOAT_P,
            b'D' => &DOUBLE_P,
            b'C' => &CHAR_P,
            b'[' => Class::for_name(comp_name)?,
            b'L' => Class::for_name(comp_name.strip_prefix('L')?.strip_suffix(';')?)?,
            _ => return None,
        };
        Some(Class::array_of(component))
    }

    /// Makes a class known to [`Class::for_name`].
    pub fn register(class: &'static Class) {
        REGISTRY.write().unwrap().insert(class.name.to_string(), class);
    }

    /// The array class with this component (`Array.newInstance(component, 0).getClass()`), interned.
    pub fn array_of(component: &'static Class) -> &'static Class {
        if let Some(c) = component.array_class {
            return c;
        }
        let key = component as *const Class as usize;
        if let Some(c) = ARRAYS.read().unwrap().get(&key) {
            return c;
        }
        let mut arrays = ARRAYS.write().unwrap();
        arrays.entry(key).or_insert_with(|| {
            let name: &'static str = Box::leak(
                match component.kind {
                    ClassKind::Primitive => format!("[{}", primitive_code(component)),
                    ClassKind::Array => format!("[{}", component.name),
                    _ => format!("[L{};", component.name),
                }
                .into_boxed_str(),
            );
            Box::leak(Box::new(Class {
                kind: ClassKind::Array,
                component: Some(component),
                interfaces: &ARRAY_INTERFACES,
                ..Class::plain(name, Some(&OBJECT))
            }))
        })
    }
}

static ARRAY_INTERFACES: [&Class; 2] = [&CLONEABLE, &SERIALIZABLE];

fn primitive_code(c: &Class) -> char {
    match c.name {
        "boolean" => 'Z',
        "byte" => 'B',
        "short" => 'S',
        "int" => 'I',
        "long" => 'J',
        "float" => 'F',
        "double" => 'D',
        "char" => 'C',
        _ => 'V',
    }
}

impl PartialEq for Class {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

impl Eq for Class {}

impl fmt::Debug for Class {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Class({})", self.name)
    }
}

impl fmt::Display for Class {
    /// `Class.toString()`
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            ClassKind::Interface => write!(f, "interface {}", self.name),
            ClassKind::Primitive => f.write_str(self.name),
            _ => write!(f, "class {}", self.name),
        }
    }
}

/// `Reflect.isWrapper(type)`
pub fn is_wrapper(type_: Option<&'static Class>) -> bool {
    match type_ {
        Some(t) => [&BYTE, &SHORT, &INTEGER, &LONG, &CHARACTER, &BOOLEAN, &FLOAT, &DOUBLE].contains(&t),
        None => false,
    }
}

pub static OBJECT: Class = Class { new_instance: Some(|| Value::Obj(Rc::new(RefCell::new(PlainObject)))), ..Class::plain("java.lang.Object", None) };
pub static CLONEABLE: Class = Class::interface("java.lang.Cloneable", &[]);
pub static SERIALIZABLE: Class = Class::interface("java.io.Serializable", &[]);
pub static COMPARABLE: Class = Class::interface("java.lang.Comparable", &[]);
pub static CHAR_SEQUENCE: Class = Class::interface("java.lang.CharSequence", &[]);
pub static ITERABLE: Class = Class::interface("java.lang.Iterable", &[]);
pub static STRING_ARRAY: Class = Class::array("[Ljava.lang.String;", &STRING);
pub static FLOAT_P_ARRAY: Class = Class::array("[F", &FLOAT_P);
pub static STRING: Class =
    Class { array_class: Some(&STRING_ARRAY), interfaces: &[&SERIALIZABLE, &COMPARABLE, &CHAR_SEQUENCE], ..Class::plain("java.lang.String", Some(&OBJECT)) };
pub static NUMBER: Class = Class { interfaces: &[&SERIALIZABLE], ..Class::plain("java.lang.Number", Some(&OBJECT)) };
pub static ENUM: Class = Class { interfaces: &[&COMPARABLE, &SERIALIZABLE], ..Class::plain("java.lang.Enum", Some(&OBJECT)) };
pub static CLASS: Class = Class::plain("java.lang.Class", Some(&OBJECT));

pub static BOOLEAN_P: Class = Class::primitive("boolean");
pub static BYTE_P: Class = Class::primitive("byte");
pub static SHORT_P: Class = Class::primitive("short");
pub static INT_P: Class = Class::primitive("int");
pub static LONG_P: Class = Class::primitive("long");
pub static FLOAT_P: Class = Class { array_class: Some(&FLOAT_P_ARRAY), ..Class::primitive("float") };
pub static DOUBLE_P: Class = Class::primitive("double");
pub static CHAR_P: Class = Class::primitive("char");

pub static BOOLEAN: Class = Class { interfaces: &[&SERIALIZABLE, &COMPARABLE], ..Class::plain("java.lang.Boolean", Some(&OBJECT)) };
pub static BYTE: Class = Class { interfaces: &[&COMPARABLE], ..Class::plain("java.lang.Byte", Some(&NUMBER)) };
pub static SHORT: Class = Class { interfaces: &[&COMPARABLE], ..Class::plain("java.lang.Short", Some(&NUMBER)) };
pub static INTEGER: Class = Class { interfaces: &[&COMPARABLE], ..Class::plain("java.lang.Integer", Some(&NUMBER)) };
pub static LONG: Class = Class { interfaces: &[&COMPARABLE], ..Class::plain("java.lang.Long", Some(&NUMBER)) };
pub static FLOAT: Class = Class { interfaces: &[&COMPARABLE], ..Class::plain("java.lang.Float", Some(&NUMBER)) };
pub static DOUBLE: Class = Class { interfaces: &[&COMPARABLE], ..Class::plain("java.lang.Double", Some(&NUMBER)) };
pub static CHARACTER: Class = Class { interfaces: &[&SERIALIZABLE, &COMPARABLE], ..Class::plain("java.lang.Character", Some(&OBJECT)) };

pub static COLLECTION: Class = Class::interface("java.util.Collection", &[&ITERABLE]);
pub static LIST: Class = Class::interface("java.util.List", &[&COLLECTION]);
pub static MAP: Class = Class::interface("java.util.Map", &[]);
pub static ARRAY_LIST: Class = Class {
    interfaces: &[&LIST],
    new_instance: Some(|| DynList::new_value(&ARRAY_LIST)),
    ..Class::plain("java.util.ArrayList", Some(&OBJECT))
};
pub static HASH_MAP: Class = Class {
    interfaces: &[&MAP],
    new_instance: Some(|| DynMap::new_value(&HASH_MAP)),
    ..Class::plain("java.util.HashMap", Some(&OBJECT))
};

pub static SEQ: Class =
    Class { interfaces: &[&ITERABLE], new_instance: Some(|| DynList::new_value(&SEQ)), ..Class::plain("arc.struct.Seq", Some(&OBJECT)) };
pub static OBJECT_SET: Class = Class {
    interfaces: &[&ITERABLE],
    new_instance: Some(|| DynList::new_value(&OBJECT_SET)),
    ..Class::plain("arc.struct.ObjectSet", Some(&OBJECT))
};
pub static ORDERED_SET: Class =
    Class { new_instance: Some(|| DynList::new_value(&ORDERED_SET)), ..Class::plain("arc.struct.OrderedSet", Some(&OBJECT_SET)) };
pub static INT_SET: Class = Class { new_instance: Some(|| DynList::new_value(&INT_SET)), ..Class::plain("arc.struct.IntSet", Some(&OBJECT)) };
pub static INT_SEQ: Class = Class { new_instance: Some(|| DynList::new_value(&INT_SEQ)), ..Class::plain("arc.struct.IntSeq", Some(&OBJECT)) };
pub static QUEUE: Class =
    Class { interfaces: &[&ITERABLE], new_instance: Some(|| DynList::new_value(&QUEUE)), ..Class::plain("arc.struct.Queue", Some(&OBJECT)) };
pub static OBJECT_MAP: Class = Class {
    interfaces: &[&ITERABLE],
    new_instance: Some(|| DynMap::new_value(&OBJECT_MAP)),
    ..Class::plain("arc.struct.ObjectMap", Some(&OBJECT))
};
pub static ORDERED_MAP: Class =
    Class { new_instance: Some(|| DynMap::new_value(&ORDERED_MAP)), ..Class::plain("arc.struct.OrderedMap", Some(&OBJECT_MAP)) };
pub static OBJECT_INT_MAP: Class = Class {
    interfaces: &[&ITERABLE],
    new_instance: Some(|| DynMap::new_value(&OBJECT_INT_MAP)),
    ..Class::plain("arc.struct.ObjectIntMap", Some(&OBJECT))
};
pub static OBJECT_FLOAT_MAP: Class = Class {
    interfaces: &[&ITERABLE],
    new_instance: Some(|| DynMap::new_value(&OBJECT_FLOAT_MAP)),
    ..Class::plain("arc.struct.ObjectFloatMap", Some(&OBJECT))
};
pub static INT_MAP: Class =
    Class { interfaces: &[&ITERABLE], new_instance: Some(|| DynMap::new_value(&INT_MAP)), ..Class::plain("arc.struct.IntMap", Some(&OBJECT)) };
pub static ARRAY_MAP: Class = Class {
    interfaces: &[&ITERABLE],
    new_instance: Some(|| DynMap::new_value(&ARRAY_MAP)),
    ..Class::plain("arc.struct.ArrayMap", Some(&OBJECT))
};

static REGISTRY: LazyLock<RwLock<HashMap<String, &'static Class>>> = LazyLock::new(|| {
    let builtins: [&'static Class; 38] = [
        &OBJECT, &CLONEABLE, &SERIALIZABLE, &COMPARABLE, &CHAR_SEQUENCE, &ITERABLE, &STRING, &NUMBER, &ENUM, &CLASS, &BOOLEAN_P,
        &BYTE_P, &SHORT_P, &INT_P, &LONG_P, &FLOAT_P, &DOUBLE_P, &CHAR_P, &BOOLEAN, &BYTE, &SHORT, &INTEGER, &LONG, &FLOAT,
        &DOUBLE, &CHARACTER, &COLLECTION, &LIST, &MAP, &ARRAY_LIST, &HASH_MAP, &SEQ, &OBJECT_SET, &ORDERED_SET, &INT_SET,
        &INT_SEQ, &QUEUE, &OBJECT_MAP,
    ];
    let more: [&'static Class; 5] = [&ORDERED_MAP, &OBJECT_INT_MAP, &OBJECT_FLOAT_MAP, &INT_MAP, &ARRAY_MAP];
    // (primitive classes are not found by Class.forName; keep them out)
    let map = builtins.iter().chain(more.iter()).filter(|c| !c.is_primitive()).map(|c| (c.name.to_string(), *c)).collect();
    RwLock::new(map)
});

static ARRAYS: LazyLock<RwLock<HashMap<usize, &'static Class>>> = LazyLock::new(|| RwLock::new(HashMap::new()));

/// Object reference (`Object` that is not a boxed primitive, string, enum constant or class).
pub type Obj = Rc<RefCell<dyn Reflect>>;

/// A Java value seen through reflection. Primitives are boxed (`getClass()` is the wrapper class).
#[derive(Clone)]
pub enum Value {
    Null,
    Bool(bool),
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    Char(u16),
    Str(Rc<str>),
    /// An enum constant: its enum class and ordinal.
    Enum(&'static Class, i32),
    Class(&'static Class),
    Obj(Obj),
}

impl Value {
    pub fn obj(o: impl Reflect + 'static) -> Value {
        Value::Obj(Rc::new(RefCell::new(o)))
    }

    pub fn str(s: &str) -> Value {
        Value::Str(Rc::from(s))
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }

    /// `getClass()`; `None` for null.
    pub fn get_class(&self) -> Option<&'static Class> {
        Some(match self {
            Value::Null => return None,
            Value::Bool(_) => &BOOLEAN,
            Value::Byte(_) => &BYTE,
            Value::Short(_) => &SHORT,
            Value::Int(_) => &INTEGER,
            Value::Long(_) => &LONG,
            Value::Float(_) => &FLOAT,
            Value::Double(_) => &DOUBLE,
            Value::Char(_) => &CHARACTER,
            Value::Str(_) => &STRING,
            Value::Enum(c, _) => c,
            Value::Class(_) => &CLASS,
            Value::Obj(o) => o.borrow().get_class(),
        })
    }

    fn type_name(&self) -> &'static str {
        self.get_class().map_or("null", |c| c.name)
    }

    /// `instanceof`
    pub fn instance_of(&self, class: &'static Class) -> bool {
        self.get_class().is_some_and(|c| class.is_assignable_from(c))
    }

    pub fn is_number(&self) -> bool {
        matches!(self, Value::Byte(_) | Value::Short(_) | Value::Int(_) | Value::Long(_) | Value::Float(_) | Value::Double(_))
    }

    /// The enum constant's `name()`.
    pub fn enum_name(&self) -> Option<&'static str> {
        match self {
            Value::Enum(c, o) => c.enum_names.get(*o as usize).copied(),
            _ => None,
        }
    }

    pub fn as_obj(&self) -> Option<&Obj> {
        match self {
            Value::Obj(o) => Some(o),
            _ => None,
        }
    }

    /// `String.valueOf(value)` (`toString()`).
    pub fn to_java_string(&self) -> String {
        match self {
            Value::Null => "null".into(),
            Value::Bool(b) => b.to_string(),
            Value::Byte(v) => v.to_string(),
            Value::Short(v) => v.to_string(),
            Value::Int(v) => v.to_string(),
            Value::Long(v) => v.to_string(),
            Value::Float(v) => float_to_string(*v),
            Value::Double(v) => double_to_string(*v),
            Value::Char(c) => from_utf16(&[*c]),
            Value::Str(s) => s.to_string(),
            Value::Enum(..) => self.enum_name().unwrap_or("?").to_string(),
            Value::Class(c) => c.to_string(),
            Value::Obj(o) => o.borrow().java_to_string(),
        }
    }

    /// `equals(Object)`: boxed values compare by type and value (`Float`/`Double` by bits), enums and classes
    /// by identity, objects through [`Reflect::java_equals`].
    pub fn java_equals(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Null, Value::Null) => true,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Byte(a), Value::Byte(b)) => a == b,
            (Value::Short(a), Value::Short(b)) => a == b,
            (Value::Int(a), Value::Int(b)) => a == b,
            (Value::Long(a), Value::Long(b)) => a == b,
            (Value::Float(a), Value::Float(b)) => float_to_int_bits(*a) == float_to_int_bits(*b),
            (Value::Double(a), Value::Double(b)) => double_to_long_bits(*a) == double_to_long_bits(*b),
            (Value::Char(a), Value::Char(b)) => a == b,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::Enum(c1, o1), Value::Enum(c2, o2)) => c1 == c2 && o1 == o2,
            (Value::Class(a), Value::Class(b)) => a == b,
            (Value::Obj(a), Value::Obj(b)) => Rc::ptr_eq(a, b) || a.borrow().java_equals(&*b.borrow()),
            _ => false,
        }
    }

    /// `Arrays.deepEquals(new Object[]{a}, new Object[]{b})`
    pub fn deep_equals(&self, other: &Value) -> bool {
        if let (Value::Obj(a), Value::Obj(b)) = (self, other) {
            let (ab, bb) = (a.borrow(), b.borrow());
            if let (Some(x), Some(y)) = (ab.downcast_ref::<DynList>(), bb.downcast_ref::<DynList>()) {
                if x.class.is_array() && y.class.is_array() {
                    return x.class == y.class
                        && x.items.len() == y.items.len()
                        && x.items.iter().zip(&y.items).all(|(p, q)| p.deep_equals(q));
                }
            }
        }
        self.java_equals(other)
    }

    /// Unboxing to the `JsonWriter.value(Object)` argument.
    pub fn to_int(&self) -> Option<i32> {
        match self {
            Value::Int(v) => Some(*v),
            _ => None,
        }
    }
}

impl JavaHash for Value {
    /// `hashCode()` of the boxed value. (Enum constants hash by ordinal: Java uses the identity hash, which is not
    /// deterministic.)
    fn java_hash(&self) -> i32 {
        match self {
            Value::Null => 0,
            Value::Bool(b) => if *b { 1231 } else { 1237 },
            Value::Byte(v) => *v as i32,
            Value::Short(v) => *v as i32,
            Value::Int(v) => *v,
            Value::Long(v) => long_hash(*v),
            Value::Float(v) => float_to_int_bits(*v),
            Value::Double(v) => long_hash(double_to_long_bits(*v)),
            Value::Char(c) => *c as i32,
            Value::Str(s) => string_hash(s),
            Value::Enum(_, o) => *o,
            Value::Class(c) => *c as *const Class as usize as i32,
            Value::Obj(o) => o.borrow().java_hash_code(),
        }
    }
}

/// `equals`, so values can key the ported hash collections.
impl PartialEq for Value {
    fn eq(&self, other: &Value) -> bool {
        self.java_equals(other)
    }
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_java_string())
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_java_string())
    }
}

/// `Any` access for trait objects.
pub trait AsAny {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T: Any> AsAny for T {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// A Rust type standing for a Java object, accessible through reflection.
pub trait Reflect: AsAny + 'static {
    fn get_class(&self) -> &'static Class;

    /// `Field.get` for a field of this object's class hierarchy.
    fn get_field(&self, name: &str) -> Value {
        panic!("IllegalArgumentException: no field {name} in {}", self.get_class().name)
    }

    /// `Field.set`; the value is already of the field's type (boxed).
    fn set_field(&mut self, name: &str, _value: Value) {
        panic!("IllegalArgumentException: no field {name} in {}", self.get_class().name)
    }

    /// `equals(Object)`; the default is identity (`Object.equals`), checked by [`Value::java_equals`] before this.
    /// `hashCode()`. Default: an identity hash (the object's address), like `Object.hashCode`.
    fn java_hash_code(&self) -> i32 {
        self as *const Self as *const u8 as usize as i32
    }

    fn java_equals(&self, _other: &dyn Reflect) -> bool {
        false
    }

    /// `toString()`; the default is `Object.toString` (class name and an address).
    fn java_to_string(&self) -> String {
        format!("{}@{:x}", self.get_class().name, self as *const Self as *const u8 as usize & 0xffff_ffff)
    }

    /// `arc.util.serialization.Json.JsonSerializable`, when implemented.
    fn as_json_serializable(&mut self) -> Option<&mut dyn crate::util::serialization::json::JsonSerializable> {
        None
    }
}

impl dyn Reflect {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        AsAny::as_any(self).downcast_ref()
    }

    pub fn downcast_mut<T: 'static>(&mut self) -> Option<&mut T> {
        AsAny::as_any_mut(self).downcast_mut()
    }
}

/// `new Object()`
pub struct PlainObject;

impl Reflect for PlainObject {
    fn get_class(&self) -> &'static Class {
        &OBJECT
    }
}

/// A type-erased list-like collection: `Seq`, `ObjectSet`/`OrderedSet`, `IntSet`, `IntSeq`, `Queue`, `ArrayList`
/// or a Java array (`class.is_array()`), with its elements in iteration order.
pub struct DynList {
    pub class: &'static Class,
    /// The elements in iteration order (kept in sync with the hash table of `ObjectSet`/`IntSet`).
    pub items: Vec<Value>,
    hash: Option<ObjectSet<Value>>,
    ints: Option<IntSet>,
}

impl DynList {
    pub fn new(class: &'static Class) -> Self {
        let hashed = OBJECT_SET.is_assignable_from(class) && !ORDERED_SET.is_assignable_from(class);
        DynList {
            class,
            items: Vec::new(),
            hash: hashed.then(ObjectSet::new),
            ints: (class == &INT_SET).then(IntSet::new),
        }
    }

    pub fn new_value(class: &'static Class) -> Value {
        Value::obj(DynList::new(class))
    }

    pub fn with_items(class: &'static Class, items: Vec<Value>) -> Value {
        let mut l = DynList::new(class);
        for v in items {
            l.add(v);
        }
        Value::obj(l)
    }

    fn is_set(&self) -> bool {
        OBJECT_SET.is_assignable_from(self.class) || self.class == &INT_SET
    }

    /// `add`: sets ignore duplicates.
    pub fn add(&mut self, v: Value) {
        if let Some(h) = &mut self.hash {
            if h.add(v) {
                self.items = h.iter().cloned().collect();
            }
            return;
        }
        if let Some(h) = &mut self.ints {
            let Value::Int(i) = v else { panic!("ClassCastException: {} cannot be cast to java.lang.Integer", v.type_name()) };
            if h.add(i) {
                self.items = h.iter().map(Value::Int).collect();
            }
            return;
        }
        if self.is_set() && self.items.iter().any(|x| x.java_equals(&v)) {
            return;
        }
        self.items.push(v);
    }
}

impl Reflect for DynList {
    fn get_class(&self) -> &'static Class {
        self.class
    }

    fn java_equals(&self, other: &dyn Reflect) -> bool {
        let Some(o) = other.downcast_ref::<DynList>() else { return false };
        if self.class.is_array() || o.class.is_array() {
            return false; // arrays compare by identity
        }
        if self.is_set() {
            return o.is_set() && o.items.len() == self.items.len() && self.items.iter().all(|v| o.items.iter().any(|w| w.java_equals(v)));
        }
        let family = |c: &'static Class| {
            if SEQ.is_assignable_from(c) {
                1
            } else if c == &INT_SEQ {
                2
            } else if QUEUE.is_assignable_from(c) {
                3
            } else {
                4
            }
        };
        family(self.class) == family(o.class)
            && self.items.len() == o.items.len()
            && self.items.iter().zip(&o.items).all(|(a, b)| a.java_equals(b))
    }

    fn java_to_string(&self) -> String {
        if self.class.is_array() {
            return format!("{}@{:x}", self.class.name, self as *const Self as usize & 0xffff_ffff);
        }
        let parts: Vec<String> = self.items.iter().map(|v| v.to_java_string()).collect();
        if self.is_set() {
            format!("{{{}}}", parts.join(", "))
        } else {
            format!("[{}]", parts.join(", "))
        }
    }
}

/// A type-erased map: `ObjectMap`/`OrderedMap`, `ObjectIntMap`, `ObjectFloatMap`, `IntMap`, `ArrayMap` or `HashMap`,
/// with its entries in iteration order.
pub struct DynMap {
    pub class: &'static Class,
    /// The entries in iteration order (kept in sync with the hash table of hashed map classes).
    pub entries: Vec<(Value, Value)>,
    hash: Option<ObjectMap<Value, Value>>,
    ints: Option<IntMap<Value>>,
}

impl DynMap {
    /// `ObjectMap` (not `OrderedMap`), `ObjectIntMap` and `ObjectFloatMap` iterate in hash table order (all three
    /// place keys the same way), `IntMap` too (key 0 first). `OrderedMap`/`ArrayMap` keep insertion order.
    /// (`java.util.HashMap` order is not reproduced: insertion order.)
    pub fn new(class: &'static Class) -> Self {
        let hashed = (OBJECT_MAP.is_assignable_from(class) && !ORDERED_MAP.is_assignable_from(class))
            || OBJECT_INT_MAP.is_assignable_from(class)
            || OBJECT_FLOAT_MAP.is_assignable_from(class);
        DynMap {
            class,
            entries: Vec::new(),
            hash: hashed.then(ObjectMap::new),
            ints: INT_MAP.is_assignable_from(class).then(IntMap::new),
        }
    }

    pub fn new_value(class: &'static Class) -> Value {
        Value::obj(DynMap::new(class))
    }

    /// `put`: replaces the value of an existing key in place.
    pub fn put(&mut self, k: Value, v: Value) {
        if let Some(h) = &mut self.hash {
            h.put(k, v);
            self.entries = h.entries().map(|(k, v)| (k.clone(), v.clone())).collect();
            return;
        }
        if let Some(h) = &mut self.ints {
            let Value::Int(i) = k else { panic!("ClassCastException: {} cannot be cast to java.lang.Integer", k.type_name()) };
            h.put(i, v);
            self.entries = h.entries().map(|(k, v)| (Value::Int(k), v.clone())).collect();
            return;
        }
        match self.entries.iter_mut().find(|(x, _)| x.java_equals(&k)) {
            Some(e) => e.1 = v,
            None => self.entries.push((k, v)),
        }
    }

    pub fn get(&self, k: &Value) -> Option<&Value> {
        self.entries.iter().find(|(x, _)| x.java_equals(k)).map(|(_, v)| v)
    }
}

impl Reflect for DynMap {
    fn get_class(&self) -> &'static Class {
        self.class
    }

    fn java_equals(&self, other: &dyn Reflect) -> bool {
        let Some(o) = other.downcast_ref::<DynMap>() else { return false };
        o.entries.len() == self.entries.len() && self.entries.iter().all(|(k, v)| o.get(k).is_some_and(|w| w.java_equals(v)))
    }

    fn java_to_string(&self) -> String {
        let parts: Vec<String> = self.entries.iter().map(|(k, v)| format!("{}={}", k.to_java_string(), v.to_java_string())).collect();
        format!("{{{}}}", parts.join(", "))
    }
}

/// A Rust type with a fixed Java class (for typed conversions).
pub trait HasClass {
    fn class() -> &'static Class;
}

/// Conversion of a typed Rust value to a reflection [`Value`].
pub trait ToValue {
    fn to_value(&self) -> Value;
}

/// Conversion of a reflection [`Value`] (of the right type) back to a typed Rust value.
pub trait FromValue: Sized {
    fn from_value(v: &Value) -> Self;
}

fn type_error(expected: &str, v: &Value) -> ! {
    panic!("IllegalArgumentException: expected {expected}, got {}", v.type_name())
}

macro_rules! prim_value {
    ($($t:ty => $var:ident, $class:ident);* $(;)?) => {$(
        impl HasClass for $t {
            fn class() -> &'static Class {
                &$class
            }
        }
        impl ToValue for $t {
            fn to_value(&self) -> Value {
                Value::$var(*self)
            }
        }
        impl FromValue for $t {
            fn from_value(v: &Value) -> Self {
                match v {
                    Value::$var(x) => *x,
                    _ => type_error(stringify!($t), v),
                }
            }
        }
    )*};
}
prim_value! {
    bool => Bool, BOOLEAN_P;
    i8 => Byte, BYTE_P;
    i16 => Short, SHORT_P;
    i32 => Int, INT_P;
    i64 => Long, LONG_P;
    f32 => Float, FLOAT_P;
    f64 => Double, DOUBLE_P;
    u16 => Char, CHAR_P;
}

impl HasClass for String {
    fn class() -> &'static Class {
        &STRING
    }
}

impl ToValue for String {
    fn to_value(&self) -> Value {
        Value::str(self)
    }
}

impl FromValue for String {
    fn from_value(v: &Value) -> Self {
        match v {
            Value::Str(s) => s.to_string(),
            _ => type_error("String", v),
        }
    }
}

impl<T: ToValue> ToValue for Option<T> {
    fn to_value(&self) -> Value {
        match self {
            Some(v) => v.to_value(),
            None => Value::Null,
        }
    }
}

impl<T: FromValue> FromValue for Option<T> {
    fn from_value(v: &Value) -> Self {
        match v {
            Value::Null => None,
            _ => Some(T::from_value(v)),
        }
    }
}

/// Java arrays (`T[]`) are `Vec<T>`.
impl<T: ToValue + HasClass> ToValue for Vec<T> {
    fn to_value(&self) -> Value {
        DynList::with_items(Class::array_of(T::class()), self.iter().map(ToValue::to_value).collect())
    }
}

impl<T: FromValue> FromValue for Vec<T> {
    fn from_value(v: &Value) -> Self {
        let Value::Obj(o) = v else { type_error("array", v) };
        let b = o.borrow();
        let Some(l) = b.downcast_ref::<DynList>() else { type_error("array", v) };
        l.items.iter().map(T::from_value).collect()
    }
}

impl<T: ToValue> ToValue for crate::struct_::seq::Seq<T> {
    fn to_value(&self) -> Value {
        DynList::with_items(&SEQ, self.iter().map(ToValue::to_value).collect())
    }
}

impl<T: FromValue> FromValue for crate::struct_::seq::Seq<T> {
    fn from_value(v: &Value) -> Self {
        let Value::Obj(o) = v else { type_error("Seq", v) };
        let b = o.borrow();
        let Some(l) = b.downcast_ref::<DynList>() else { type_error("Seq", v) };
        let mut s = crate::struct_::seq::Seq::new();
        for x in &l.items {
            s.add(T::from_value(x));
        }
        s
    }
}

/// The class of a Rust type as a constant, for the static descriptors of `#[derive(Reflect)]`
/// (`Field.type_`, `Field.generic_args`). `BOXED` is the class used as a generic argument (the wrapper of a
/// primitive), `ARGS` the generic arguments of a field of this type.
pub trait ClassOf {
    const CLASS: &'static Class;
    const BOXED: &'static Class = Self::CLASS;
    const ARGS: &'static [&'static Class] = &[];
}

macro_rules! prim_class_of {
    ($($t:ty => $class:ident, $boxed:ident);* $(;)?) => {$(
        impl ClassOf for $t {
            const CLASS: &'static Class = &$class;
            const BOXED: &'static Class = &$boxed;
        }
    )*};
}
prim_class_of! {
    bool => BOOLEAN_P, BOOLEAN;
    i8 => BYTE_P, BYTE;
    i16 => SHORT_P, SHORT;
    i32 => INT_P, INTEGER;
    i64 => LONG_P, LONG;
    f32 => FLOAT_P, FLOAT;
    f64 => DOUBLE_P, DOUBLE;
    u16 => CHAR_P, CHARACTER;
}

impl ClassOf for String {
    const CLASS: &'static Class = &STRING;
}

/// A nullable field has the class of its value.
impl<T: ClassOf> ClassOf for Option<T> {
    const CLASS: &'static Class = T::CLASS;
    const BOXED: &'static Class = T::BOXED;
    const ARGS: &'static [&'static Class] = T::ARGS;
}

impl<T: ClassOf> ClassOf for crate::struct_::seq::Seq<T> {
    const CLASS: &'static Class = &SEQ;
    const ARGS: &'static [&'static Class] = &[T::BOXED];
}

impl<T: ClassOf> ClassOf for crate::struct_::object_set::ObjectSet<T> {
    const CLASS: &'static Class = &OBJECT_SET;
    const ARGS: &'static [&'static Class] = &[T::BOXED];
}

pub static STRING_MAP: Class =
    Class { new_instance: Some(|| DynMap::new_value(&STRING_MAP)), ..Class::plain("arc.struct.StringMap", Some(&OBJECT_MAP)) };

impl ClassOf for crate::struct_::string_map::StringMap {
    const CLASS: &'static Class = &STRING_MAP;
}

impl HasClass for crate::struct_::string_map::StringMap {
    fn class() -> &'static Class {
        &STRING_MAP
    }
}

impl ToValue for crate::struct_::string_map::StringMap {
    fn to_value(&self) -> Value {
        let mut m = DynMap::new(&STRING_MAP);
        for (k, v) in self.entries() {
            m.put(Value::str(k), Value::str(v));
        }
        Value::obj(m)
    }
}

impl FromValue for crate::struct_::string_map::StringMap {
    fn from_value(v: &Value) -> Self {
        let Value::Obj(o) = v else { type_error("StringMap", v) };
        let b = o.borrow();
        let Some(m) = b.downcast_ref::<DynMap>() else { type_error("StringMap", v) };
        let mut out = crate::struct_::string_map::StringMap::new();
        for (k, v) in &m.entries {
            out.put(String::from_value(k), String::from_value(v));
        }
        out
    }
}

impl<T: ToValue + JavaHash + PartialEq> ToValue for crate::struct_::object_set::ObjectSet<T> {
    fn to_value(&self) -> Value {
        DynList::with_items(&OBJECT_SET, self.iter().map(ToValue::to_value).collect())
    }
}

impl<T: FromValue + JavaHash + PartialEq> FromValue for crate::struct_::object_set::ObjectSet<T> {
    fn from_value(v: &Value) -> Self {
        let Value::Obj(o) = v else { type_error("ObjectSet", v) };
        let b = o.borrow();
        let Some(l) = b.downcast_ref::<DynList>() else { type_error("ObjectSet", v) };
        let mut s = crate::struct_::object_set::ObjectSet::new();
        for x in &l.items {
            s.add(T::from_value(x));
        }
        s
    }
}

static COLOR_FIELDS: [Field; 4] = [
    Field { name: "r", type_: &FLOAT_P, generic_args: &[], modifiers: modifier::PUBLIC, deprecated: false, declaring_class: &COLOR, static_access: None },
    Field { name: "g", type_: &FLOAT_P, generic_args: &[], modifiers: modifier::PUBLIC, deprecated: false, declaring_class: &COLOR, static_access: None },
    Field { name: "b", type_: &FLOAT_P, generic_args: &[], modifiers: modifier::PUBLIC, deprecated: false, declaring_class: &COLOR, static_access: None },
    Field { name: "a", type_: &FLOAT_P, generic_args: &[], modifiers: modifier::PUBLIC, deprecated: false, declaring_class: &COLOR, static_access: None },
];

/// `arc.graphics.Color`
pub static COLOR: Class = Class {
    fields: &COLOR_FIELDS,
    new_instance: Some(|| Value::obj(crate::graphics::color::Color::new())),
    ..Class::plain("arc.graphics.Color", Some(&OBJECT))
};

impl Reflect for crate::graphics::color::Color {
    fn get_class(&self) -> &'static Class {
        &COLOR
    }

    fn get_field(&self, name: &str) -> Value {
        match name {
            "r" => Value::Float(self.r),
            "g" => Value::Float(self.g),
            "b" => Value::Float(self.b),
            "a" => Value::Float(self.a),
            _ => panic!("IllegalArgumentException: no field {name} in arc.graphics.Color"),
        }
    }

    fn set_field(&mut self, name: &str, value: Value) {
        let v = f32::from_value(&value);
        match name {
            "r" => self.r = v,
            "g" => self.g = v,
            "b" => self.b = v,
            "a" => self.a = v,
            _ => panic!("IllegalArgumentException: no field {name} in arc.graphics.Color"),
        }
    }

    fn java_to_string(&self) -> String {
        self.to_string()
    }

    /// `equals(Object)`: same `abgr()`.
    fn java_equals(&self, other: &dyn Reflect) -> bool {
        other.downcast_ref::<crate::graphics::color::Color>().is_some_and(|o| o.abgr() == self.abgr())
    }

    /// `hashCode()`
    fn java_hash_code(&self) -> i32 {
        let bits = |f: f32| if f != 0.0 { crate::rt::java::float_to_int_bits(f) } else { 0 };
        let mut result = bits(self.r);
        result = result.wrapping_mul(31).wrapping_add(bits(self.g));
        result = result.wrapping_mul(31).wrapping_add(bits(self.b));
        result.wrapping_mul(31).wrapping_add(bits(self.a))
    }
}

impl ClassOf for crate::graphics::color::Color {
    const CLASS: &'static Class = &COLOR;
}

impl HasClass for crate::graphics::color::Color {
    fn class() -> &'static Class {
        &COLOR
    }
}

impl ToValue for crate::graphics::color::Color {
    fn to_value(&self) -> Value {
        Value::obj(*self)
    }
}

impl FromValue for crate::graphics::color::Color {
    fn from_value(v: &Value) -> Self {
        match v {
            Value::Obj(o) => *o.borrow().downcast_ref::<crate::graphics::color::Color>().expect("ClassCastException: not a Color"),
            _ => type_error("Color", v),
        }
    }
}


macro_rules! xy_array {
    (POINT2) => {
        Some(&POINT2_ARRAY)
    };
    ($other:ident) => {
        None
    };
}

/// The reflection view of the vector classes: public fields of type `$prim`, value equality.
macro_rules! vector_class {
    ($ty:ty, $class:ident, $fields:ident, $n:expr, $name:expr, $prim:expr, $conv:ty, $val:ident, $sep:expr, $show:expr, [$($f:ident),*]) => {
        static $fields: [Field; $n] = [
            $(Field { name: stringify!($f), type_: $prim, generic_args: &[], modifiers: modifier::PUBLIC, deprecated: false, declaring_class: &$class, static_access: None },)*
        ];

        #[doc = concat!("`", $name, "`")]
        pub static $class: Class = Class {
            fields: &$fields,
            new_instance: Some(|| Value::obj(<$ty>::default())),
            array_class: xy_array!($class),
            ..Class::plain($name, Some(&OBJECT))
        };

        impl Reflect for $ty {
            fn get_class(&self) -> &'static Class {
                &$class
            }

            fn get_field(&self, name: &str) -> Value {
                match name {
                    $(stringify!($f) => Value::$val(self.$f),)*
                    _ => panic!("IllegalArgumentException: no field {name} in {}", $name),
                }
            }

            fn set_field(&mut self, name: &str, value: Value) {
                let v = <$conv>::from_value(&value);
                match name {
                    $(stringify!($f) => self.$f = v,)*
                    _ => panic!("IllegalArgumentException: no field {name} in {}", $name),
                }
            }

            fn java_hash_code(&self) -> i32 {
                JavaHash::java_hash(self)
            }

            fn java_equals(&self, other: &dyn Reflect) -> bool {
                other.downcast_ref::<$ty>().is_some_and(|o| self == o)
            }

            fn java_to_string(&self) -> String {
                format!("({})", [$($show(self.$f)),*].join($sep))
            }
        }

        impl ClassOf for $ty {
            const CLASS: &'static Class = &$class;
        }

        impl HasClass for $ty {
            fn class() -> &'static Class {
                &$class
            }
        }

        impl ToValue for $ty {
            fn to_value(&self) -> Value {
                Value::obj(*self)
            }
        }

        impl FromValue for $ty {
            fn from_value(v: &Value) -> Self {
                match v {
                    Value::Obj(o) => *o.borrow().downcast_ref::<$ty>().expect("ClassCastException"),
                    _ => type_error($name, v),
                }
            }
        }
    };
}

vector_class!(crate::math::geom::vec2::Vec2, VEC2, VEC2_FIELDS, 2, "arc.math.geom.Vec2", &FLOAT_P, f32, Float, ",", float_to_string, [x, y]);
vector_class!(crate::math::geom::vec3::Vec3, VEC3, VEC3_FIELDS, 3, "arc.math.geom.Vec3", &FLOAT_P, f32, Float, ",", float_to_string, [x, y, z]);
vector_class!(crate::math::geom::point2::Point2, POINT2, POINT2_FIELDS, 2, "arc.math.geom.Point2", &INT_P, i32, Int, ", ", |v: i32| v.to_string(), [x, y]);
pub static POINT2_ARRAY: Class = Class::array("[Larc.math.geom.Point2;", &POINT2);

/// A shared static Java object (a team, a content) seen as a reflection value: equality and hash are identity, like
/// a Java object that does not override them.
pub struct StaticRef {
    pub class: &'static Class,
    pub ptr: &'static dyn Any,
}

impl Reflect for StaticRef {
    fn get_class(&self) -> &'static Class {
        self.class
    }

    fn java_hash_code(&self) -> i32 {
        self.ptr as *const dyn Any as *const u8 as usize as i32
    }

    fn java_equals(&self, other: &dyn Reflect) -> bool {
        other.downcast_ref::<StaticRef>().is_some_and(|o| std::ptr::addr_eq(o.ptr as *const dyn Any, self.ptr as *const dyn Any))
    }
}

impl StaticRef {
    pub fn value<T: Any>(class: &'static Class, t: &'static T) -> Value {
        Value::obj(StaticRef { class, ptr: t })
    }

    /// The object of a value made by [`StaticRef::value`].
    pub fn get<T: Any>(v: &Value) -> &'static T {
        match v {
            Value::Obj(o) => {
                let ptr = o.borrow().downcast_ref::<StaticRef>().expect("ClassCastException: not a static reference").ptr;
                ptr.downcast_ref::<T>().expect("ClassCastException")
            }
            _ => type_error("static object", v),
        }
    }
}

/// `ClassOf`/`HasClass`/`ToValue`/`FromValue` for `&'static T` through [`StaticRef`], with the Java class `$class`.
#[macro_export]
macro_rules! static_ref_value {
    ($t:ty, $class:expr) => {
        impl $crate::rt::reflect::ClassOf for &'static $t {
            const CLASS: &'static $crate::rt::reflect::Class = $class;
        }
        impl $crate::rt::reflect::HasClass for &'static $t {
            fn class() -> &'static $crate::rt::reflect::Class {
                $class
            }
        }
        impl $crate::rt::reflect::ToValue for &'static $t {
            fn to_value(&self) -> $crate::rt::reflect::Value {
                $crate::rt::reflect::StaticRef::value($class, *self)
            }
        }
        impl $crate::rt::reflect::FromValue for &'static $t {
            fn from_value(v: &$crate::rt::reflect::Value) -> Self {
                $crate::rt::reflect::StaticRef::get::<$t>(v)
            }
        }
    };
}

/// Element types of a Java array field constant (`T[]` = `Vec<T>`).
pub trait HasArrayClass {
    const ARRAY_CLASS: &'static Class;
}

impl<T: HasArrayClass> ClassOf for Vec<T> {
    const CLASS: &'static Class = T::ARRAY_CLASS;
}

impl HasArrayClass for String {
    const ARRAY_CLASS: &'static Class = &STRING_ARRAY;
}

impl HasArrayClass for f32 {
    const ARRAY_CLASS: &'static Class = &FLOAT_P_ARRAY;
}

impl HasArrayClass for crate::math::geom::point2::Point2 {
    const ARRAY_CLASS: &'static Class = &POINT2_ARRAY;
}
