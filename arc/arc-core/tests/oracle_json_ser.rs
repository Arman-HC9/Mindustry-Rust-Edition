//! Oracle for arc.util.serialization.Json (reflection-driven serialization) (golden: oracle/golden/JsonSerOracle.txt).
//! The Java test classes are described by hand with `rt::reflect` descriptors.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;

use arc_core::rt::java::{double_to_string, float_to_string, from_utf16, parse_int};
use arc_core::rt::reflect::{self as r, modifier as m, Class, ClassKind, DynList, DynMap, Field, Reflect, Value};
use arc_core::rt::throwable::Throwable;
use arc_core::util::serialization::json::{Json, JsonSerializable, JResult, Serializer, ALLOW_SERIALIZATION, JSON_SERIALIZABLE};
use arc_core::util::serialization::json_reader::JsonReader;
use arc_core::util::serialization::json_value::JsonValue;
use arc_core::util::serialization::json_writer::{JsonWriter, OutputType};
use arc_core::util::serialization::serialization_exception::SerializationException;

const GOLDEN: &str = include_str!("../../../oracle/golden/JsonSerOracle.txt");

const P: i32 = m::PUBLIC;

/// A JVM class that is neither JsonSerializable nor AllowSerialization.
static THREAD: Class = Class::plain("java.lang.Thread", Some(&r::OBJECT));
static COLOR: Class = Class::enumeration("JsonSerOracle$Color", &["red", "green", "blue"]);
static INT_ARRAY: Class = Class { kind: ClassKind::Array, component: Some(&r::INT_P), ..Class::plain("[I", Some(&r::OBJECT)) };

const fn field(name: &'static str, type_: &'static Class, modifiers: i32, declaring_class: &'static Class) -> Field {
    Field { name, type_, generic_args: &[], modifiers, deprecated: false, declaring_class, static_access: None }
}

static BASE_FIELDS: [Field; 5] = [
    field("a", &r::INT_P, P, &BASE),
    field("f", &r::FLOAT_P, P, &BASE),
    field("s", &r::STRING, P, &BASE),
    field("t", &r::INT_P, P | m::TRANSIENT, &BASE),
    field("st", &r::INT_P, P | m::STATIC, &BASE),
];
static BASE: Class = Class {
    interfaces: &[&ALLOW_SERIALIZATION],
    fields: &BASE_FIELDS,
    new_instance: Some(|| new_obj(&BASE)),
    ..Class::plain("JsonSerOracle$Base", Some(&r::OBJECT))
};

static INNER_FIELDS: [Field; 2] = [field("x", &r::INT_P, P, &INNER), field("name", &r::STRING, P, &INNER)];
static INNER: Class = Class {
    interfaces: &[&ALLOW_SERIALIZATION],
    fields: &INNER_FIELDS,
    new_instance: Some(|| new_obj(&INNER)),
    ..Class::plain("JsonSerOracle$Inner", Some(&r::OBJECT))
};

static THING_FIELDS: [Field; 14] = [
    field("b", &r::BOOLEAN_P, P, &THING),
    field("d", &r::DOUBLE_P, P, &THING),
    field("l", &r::LONG_P, P, &THING),
    field("color", &COLOR, P, &THING),
    Field { generic_args: &[&r::STRING], ..field("tags", &r::SEQ, P, &THING) },
    Field { generic_args: &[&r::STRING, &r::INTEGER], ..field("counts", &r::OBJECT_MAP, P, &THING) },
    field("arr", &INT_ARRAY, P, &THING),
    field("inner", &INNER, P, &THING),
    field("any", &r::OBJECT, P, &THING),
    field("ints", &r::INT_SEQ, P, &THING),
    field("ch", &r::CHAR_P, P, &THING),
    Field { generic_args: &[&INNER], ..field("inners", &r::SEQ, P, &THING) },
    field("sh", &r::SHORT_P, P, &THING),
    field("by", &r::BYTE_P, P, &THING),
];
static THING: Class = Class { fields: &THING_FIELDS, new_instance: Some(|| new_obj(&THING)), ..Class::plain("JsonSerOracle$Thing", Some(&BASE)) };

static CUSTOM_FIELDS: [Field; 1] = [field("v", &r::INT_P, P, &CUSTOM)];
static CUSTOM: Class = Class {
    interfaces: &[&JSON_SERIALIZABLE],
    fields: &CUSTOM_FIELDS,
    new_instance: Some(|| Value::obj(Custom { v: 0 })),
    ..Class::plain("JsonSerOracle$Custom", Some(&r::OBJECT))
};

/// An instance of Base/Inner/Thing: field values by name.
struct JObj {
    class: &'static Class,
    fields: Vec<(&'static str, Value)>,
}

impl Reflect for JObj {
    fn get_class(&self) -> &'static Class {
        self.class
    }

    fn get_field(&self, name: &str) -> Value {
        self.fields.iter().find(|(n, _)| *n == name).map(|(_, v)| v.clone()).unwrap()
    }

    fn set_field(&mut self, name: &str, value: Value) {
        self.fields.iter_mut().find(|(n, _)| *n == name).unwrap().1 = value;
    }
}

fn new_obj(class: &'static Class) -> Value {
    let mut fields: Vec<(&'static str, Value)> = Vec::new();
    if class == &INNER {
        fields.push(("x", Value::Int(0)));
        fields.push(("name", Value::Null));
    } else {
        fields.extend([("a", Value::Int(1)), ("f", Value::Float(2.5)), ("s", Value::str("def")), ("t", Value::Int(5))]);
        if class == &THING {
            fields.extend([
                ("b", Value::Bool(false)),
                ("d", Value::Double(1.0)),
                ("l", Value::Long(7)),
                ("color", Value::Enum(&COLOR, 0)),
                ("tags", DynList::new_value(&r::SEQ)),
                ("counts", DynMap::new_value(&r::OBJECT_MAP)),
                ("arr", DynList::with_items(&INT_ARRAY, vec![Value::Int(1), Value::Int(2)])),
                ("inner", Value::Null),
                ("any", Value::Null),
                ("ints", DynList::new_value(&r::INT_SEQ)),
                ("ch", Value::Char('x' as u16)),
                ("inners", DynList::new_value(&r::SEQ)),
                ("sh", Value::Short(0)),
                ("by", Value::Byte(0)),
            ]);
        }
    }
    Value::obj(JObj { class, fields })
}

struct Custom {
    v: i32,
}

impl Reflect for Custom {
    fn get_class(&self) -> &'static Class {
        &CUSTOM
    }

    fn get_field(&self, _name: &str) -> Value {
        Value::Int(self.v)
    }

    fn set_field(&mut self, _name: &str, value: Value) {
        self.v = value.to_int().unwrap();
    }

    fn as_json_serializable(&mut self) -> Option<&mut dyn JsonSerializable> {
        Some(self)
    }
}

impl JsonSerializable for Custom {
    fn write(&mut self, json: &mut Json) -> JResult<()> {
        json.write_value_named("v", &Value::Int(self.v))?;
        json.write_value_named("doubled", &Value::Int(self.v * 2))
    }

    fn read(&mut self, _json: &mut Json, data: &JsonValue) -> JResult<()> {
        self.v = data.get_int_or("v", -1) + 100;
        Ok(())
    }
}

fn get(o: &Value, name: &str) -> Value {
    o.as_obj().unwrap().borrow().get_field(name)
}

fn set(o: &Value, name: &str, v: Value) {
    o.as_obj().unwrap().borrow_mut().set_field(name, v);
}

fn items(v: &Value) -> Vec<Value> {
    v.as_obj().unwrap().borrow().downcast_ref::<DynList>().unwrap().items.clone()
}

fn add(v: &Value, x: Value) {
    v.as_obj().unwrap().borrow_mut().downcast_mut::<DynList>().unwrap().add(x);
}

fn put(v: &Value, k: Value, x: Value) {
    v.as_obj().unwrap().borrow_mut().downcast_mut::<DynMap>().unwrap().put(k, x);
}

fn inner(x: i32, name: Option<&str>) -> Value {
    let i = new_obj(&INNER);
    set(&i, "x", Value::Int(x));
    set(&i, "name", name.map_or(Value::Null, Value::str));
    i
}

fn join(parts: impl Iterator<Item = String>) -> String {
    parts.collect::<Vec<_>>().join(", ")
}

fn canon(o: &Value) -> String {
    let Some(class) = o.get_class() else { return "null".into() };
    if r::SEQ.is_assignable_from(class) {
        return format!("[{}]", join(items(o).iter().map(canon)));
    }
    if r::OBJECT_MAP.is_assignable_from(class) || class == &r::INT_MAP {
        let int_keys = class == &r::INT_MAP;
        let b = o.as_obj().unwrap().borrow();
        let m = b.downcast_ref::<DynMap>().unwrap();
        let k = |k: &Value| if int_keys { k.to_java_string() } else { canon(k) };
        return format!("{{{}}}", join(m.entries.iter().map(|(a, v)| format!("{}={}", k(a), canon(v)))));
    }
    if class == &INNER {
        return format!("Inner:{}/{}", get(o, "x"), get(o, "name"));
    }
    if class.is_array() {
        if class.component.unwrap().is_primitive() {
            return format!("[{}]", join(items(o).iter().map(|v| v.to_java_string())));
        }
        return format!("[{}]", join(items(o).iter().map(canon)));
    }
    format!("{}:{}", class.get_simple_name(), o.to_java_string())
}

fn dump(t: &Value) -> String {
    let g = |n: &str| get(t, n);
    let inner = g("inner");
    let inners = items(&g("inners"));
    format!(
        "a={} f={} s={} t={} b={} d={} l={} color={} tags={} counts={} arr=[{}] inner={} any={} ints={} ch={} inners={}{} sh={} by={}",
        g("a"),
        g("f"),
        g("s"),
        g("t"),
        g("b"),
        g("d"),
        g("l"),
        g("color"),
        canon(&g("tags")),
        canon(&g("counts")),
        join(items(&g("arr")).iter().map(|v| v.to_java_string())),
        if inner.is_null() { "null".into() } else { format!("{}/{}", get(&inner, "x"), get(&inner, "name")) },
        canon(&g("any")),
        g("ints"),
        g("ch"),
        inners.len(),
        inners.first().map_or(String::new(), |i| format!(":{}", get(i, "x"))),
        g("sh"),
        g("by"),
    )
}

fn throwable_chain(simple: &str, message: &str, mut cause: Option<&Throwable>) -> String {
    let mut s = format!("ERR {simple}: {message}");
    while let Some(c) = cause {
        s += &format!(" | cause {}: {}", c.simple_name(), c.get_message().unwrap_or("null"));
        cause = c.get_cause();
    }
    s.replace('\n', "\\n")
}

fn err(e: &SerializationException) -> String {
    throwable_chain("SerializationException", &e.get_message().unwrap_or_default(), e.get_cause())
}

fn p(out: &mut Vec<String>, label: &str, f: impl FnOnce() -> JResult<String>) {
    let s = match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(s)) => s,
        Ok(Err(e)) => err(&e),
        Err(payload) => {
            let t = Throwable::from_panic(&*payload);
            throwable_chain(t.simple_name(), t.get_message().unwrap_or("null"), t.get_cause())
        }
    };
    out.push(format!("{label} {}", s.replace('\n', "\\n").replace('\t', "\\t")));
}

struct InnerSerializer;

impl Serializer for InnerSerializer {
    fn write(&self, json: &mut Json, object: &Value, _known_type: Option<&'static Class>) -> JResult<()> {
        json.write_value(&Value::str(&format!("I{}", get(object, "x"))))
    }

    fn read(&self, _json: &mut Json, json_data: &JsonValue, _type: Option<&'static Class>) -> JResult<Value> {
        let s = json_data.as_string().unwrap();
        Ok(inner(parse_int(&s[1..], 10).unwrap(), None))
    }
}

fn run() -> Vec<String> {
    for c in [&BASE, &INNER, &THING, &CUSTOM, &COLOR, &THREAD] {
        Class::register(c);
    }
    let mut o = Vec::new();
    let mut json = Json::new();
    p(&mut o, "default", || json.to_json(&new_obj(&THING)));

    let t = new_obj(&THING);
    set(&t, "a", Value::Int(5));
    set(&t, "f", Value::Float(0.1));
    set(&t, "s", Value::str("hello world"));
    set(&t, "t", Value::Int(9));
    set(&t, "b", Value::Bool(true));
    set(&t, "d", Value::Double(1e20));
    set(&t, "l", Value::Long(-3));
    set(&t, "color", Value::Enum(&COLOR, 2));
    add(&g(&t, "tags"), Value::str("x"));
    add(&g(&t, "tags"), Value::str("y z"));
    put(&g(&t, "counts"), Value::str("k1"), Value::Int(1));
    put(&g(&t, "counts"), Value::str("k2"), Value::Int(22));
    set(&t, "arr", DynList::with_items(&INT_ARRAY, vec![Value::Int(3)]));
    set(&t, "inner", inner(4, Some("in")));
    set(&t, "any", new_obj(&INNER));
    add(&g(&t, "ints"), Value::Int(5));
    add(&g(&t, "ints"), Value::Int(6));
    set(&t, "ch", Value::Char('q' as u16));
    add(&g(&t, "inners"), inner(8, None));
    set(&t, "sh", Value::Short(300));
    set(&t, "by", Value::Byte(-2));
    fn g(o: &Value, n: &str) -> Value {
        get(o, n)
    }

    for &ot in OutputType::values() {
        json.set_output_type(ot);
        p(&mut o, &format!("thing {ot}"), || json.to_json(&t));
    }
    json.set_output_type(OutputType::minimal);
    let text = json.to_json(&t).unwrap();
    p(&mut o, "roundtrip", || Ok(dump(&json.from_json(Some(&THING), &text)?)));
    p(&mut o, "known-object", || json.to_json_known(&t, Some(&r::OBJECT)));
    p(&mut o, "known-base", || json.to_json_known(&t, Some(&BASE)));
    p(&mut o, "noproto", || {
        let mut j = Json::new();
        j.set_use_prototypes(false);
        j.to_json(&new_obj(&INNER))
    });
    p(&mut o, "typename-null", || {
        let mut j = Json::new();
        j.set_type_name(None);
        j.to_json_known(&t, Some(&r::OBJECT))
    });
    p(&mut o, "tag", || {
        let mut j = Json::new();
        j.add_class_tag("inner", &INNER);
        let a = j.to_json_known(&t, Some(&r::OBJECT))?;
        let b = j.from_json(Some(&r::OBJECT), "{class:inner,x:3}")?;
        Ok(format!("{a} | {}", get(&b, "x")))
    });
    p(&mut o, "read-partial", || {
        Ok(dump(&json.from_json(
            Some(&THING),
            "{a:2, s:null, color:green, tags:[a,b], counts:{q:5}, arr:[9,8,7], inner:{x:1}, any:{class:JsonSerOracle$Inner,x:2}, ints:[1,2], ch:z, inners:[{x:3}], sh:\"12\", by:7, d:\"2.5\", l:1.9, f:\"1.5f\", unknown:1}",
        )?))
    });
    p(&mut o, "read-number-as-string", || Ok(dump(&json.from_json(Some(&THING), "{s:12, b:\"true\", a:\"7\"}")?)));
    p(&mut o, "read-bad-int", || Ok(dump(&json.from_json(Some(&THING), "{a:hello}")?)));
    p(&mut o, "read-bad-enum", || Ok(dump(&json.from_json(Some(&THING), "{color:purple}")?)));
    p(&mut o, "read-bad-nested", || Ok(dump(&json.from_json(Some(&THING), "{inners:[{x:oops}]}")?)));
    p(&mut o, "read-unknown-strict", || {
        let mut j = Json::new();
        j.set_ignore_unknown_fields(false);
        Ok(dump(&j.from_json(Some(&THING), "{a:1, zzz:2}")?))
    });
    p(&mut o, "read-space-name", || {
        let mut j = Json::new();
        Ok(get(&j.from_json(Some(&INNER), "{\"x\":1,\"name\":n}")?, "name").to_java_string())
    });
    p(&mut o, "read-badclass", || Ok(canon(&json.from_json(Some(&r::OBJECT), "{class:java.lang.Thread}")?)));
    p(&mut o, "read-noclass", || Ok(canon(&json.from_json(Some(&r::OBJECT), "{class:does.not.Exist}")?)));
    p(&mut o, "read-untyped", || Ok(canon(&json.from_json(None, "{a:1,b:[1,2]}")?)));
    p(&mut o, "read-seq", || Ok(canon(&json.from_json_elem(Some(&r::SEQ), Some(&r::INTEGER), "[1,2,3]")?)));
    p(&mut o, "read-seq-untyped", || Ok(canon(&json.from_json(Some(&r::SEQ), "[1,b,true,null,2.5]")?)));
    p(&mut o, "read-array", || {
        let a = canon(&json.from_json(Some(Class::array_of(&r::INT_P)), "[1,2,3]")?);
        let b = canon(&json.from_json(Some(Class::array_of(&r::STRING)), "[a,b]")?);
        Ok(format!("{a} {b}"))
    });
    p(&mut o, "read-map", || Ok(canon(&json.from_json_elem(Some(&r::OBJECT_MAP), Some(&r::INTEGER), "{a:1,b:2}")?)));
    p(&mut o, "read-intmap", || Ok(canon(&json.from_json_elem(Some(&r::INT_MAP), Some(&r::STRING), "{1:a,2:b}")?)));
    p(&mut o, "read-set", || Ok(items(&json.from_json_elem(Some(&r::OBJECT_SET), Some(&r::STRING), "{values:[a,b,a]}")?).len().to_string()));
    p(&mut o, "read-wrapped", || {
        let a = canon(&json.from_json(Some(&r::OBJECT), "{class:java.lang.Integer,value:5}")?);
        let b = canon(&json.from_json(Some(&r::OBJECT), "{class:java.lang.String,value:hi}")?);
        Ok(format!("{a} {b}"))
    });
    p(&mut o, "read-enum", || {
        Ok(format!("{} {}", canon(&json.from_json(Some(&COLOR), "green")?), canon(&json.from_json(Some(&COLOR), "{value:blue}")?)))
    });
    p(&mut o, "read-prims", || {
        let parts = [
            canon(&json.from_json(Some(&r::FLOAT_P), "1.5")?),
            canon(&json.from_json(Some(&r::INT_P), "2.9")?),
            canon(&json.from_json(Some(&r::STRING), "3")?),
            canon(&json.from_json(None, "4")?),
            canon(&json.from_json(Some(&r::BOOLEAN_P), "true")?),
            canon(&json.from_json(Some(&r::STRING), "true")?),
            canon(&json.from_json(Some(&r::CHAR_P), "\"c\"")?),
            canon(&json.from_json(Some(&r::LONG_P), "\"12\"")?),
            canon(&json.from_json(Some(&r::SHORT_P), "x")?),
        ];
        Ok(parts.join(" "))
    });
    p(&mut o, "read-bad-convert", || Ok(canon(&json.from_json(Some(Class::array_of(&r::INT_P)), "\"x\"")?)));
    p(&mut o, "read-bad-array", || Ok(canon(&json.from_json(Some(&INNER), "[1]")?)));
    p(&mut o, "write-prims", || {
        let parts = [
            json.to_json(&Value::Int(5))?,
            json.to_json(&Value::str("s"))?,
            json.to_json(&Value::Enum(&COLOR, 1))?,
            json.to_json_known(&Value::Enum(&COLOR, 1), Some(&COLOR))?,
            json.to_json_known(&Value::Float(1.5), Some(&r::OBJECT))?,
            json.to_json(&Value::Null)?,
        ];
        Ok(parts.join(" "))
    });
    p(&mut o, "write-colls", || {
        let s = DynList::new_value(&r::SEQ);
        for v in [Value::Int(1), Value::str("a"), Value::Enum(&COLOR, 0), new_obj(&INNER)] {
            add(&s, v);
        }
        let set = DynList::new_value(&r::OBJECT_SET);
        add(&set, Value::str("only"));
        let im = DynMap::new_value(&r::INT_MAP);
        put(&im, Value::Int(3), Value::str("c"));
        let oim = DynMap::new_value(&r::OBJECT_INT_MAP);
        put(&oim, Value::str("z"), Value::Int(26));
        let am = DynMap::new_value(&r::ARRAY_MAP);
        put(&am, Value::str("k"), Value::Int(1));
        let is = DynList::new_value(&r::INT_SET);
        add(&is, Value::Int(42));
        let parts = [
            json.to_json(&s)?,
            json.to_json(&set)?,
            json.to_json(&im)?,
            json.to_json(&oim)?,
            json.to_json(&am)?,
            json.to_json(&is)?,
            json.to_json(&DynList::with_items(&INT_ARRAY, vec![Value::Int(1), Value::Int(2)]))?,
            json.to_json_known(&DynList::with_items(Class::array_of(&r::STRING), vec![Value::str("a")]), Some(&r::OBJECT))?,
        ];
        Ok(parts.join(" | "))
    });
    p(&mut o, "custom", || {
        let c = Value::obj(Custom { v: 21 });
        let a = json.to_json(&c)?;
        let b = json.to_json_known(&c, Some(&r::OBJECT))?;
        let x = get(&json.from_json(Some(&CUSTOM), "{v:4}")?, "v");
        let y = get(&json.from_json(Some(&CUSTOM), "[1]")?, "v");
        Ok(format!("{a} | {b} | {x} | {y}"))
    });
    p(&mut o, "serializer", || {
        let mut j = Json::new();
        j.set_serializer(&INNER, Rc::new(InnerSerializer));
        let a = j.to_json(&t)?;
        let b = dump(&j.from_json(Some(&THING), "{inner:I77, inners:[I1]}")?);
        Ok(format!("{a} | {b}"))
    });
    p(&mut o, "pretty", || json.pretty_print_object(&t));
    p(&mut o, "pretty-json", || Json::with_output_type(OutputType::json).pretty_print_columns("{a:1,b:[1,2,{c:d}]}", 20));
    p(&mut o, "copy", || {
        let c = new_obj(&THING);
        json.copy_fields(&t, &c)?;
        Ok(dump(&c))
    });
    p(&mut o, "writefield", || {
        let buf = arc_core::util::serialization::json::SharedBuf::default();
        json.set_writer(Box::new(JsonWriter::new(buf.clone())));
        json.write_object_start()?;
        json.write_field_named(&t, "a")?;
        json.write_field(&t, "tags", "renamed", None)?;
        json.write_value_named_typed("extra", &get(&t, "inner"), Some(&INNER), None)?;
        json.write_object_end()?;
        let mut r = String::from_utf8(buf.0.borrow().clone()).unwrap();
        if let Err(e) = json.write_field_named(&t, "nope") {
            r += &format!(" | {}", err(&e));
        }
        Ok(r)
    });
    p(&mut o, "readfield", || {
        let c = new_obj(&THING);
        let v = JsonReader::new().parse("{a:42, renamed:[q], bad:x}");
        json.read_field_named(&c, "a", &v)?;
        json.read_field(&c, "tags", "renamed", None, &v)?;
        let mut r = dump(&c);
        if let Err(e) = json.read_field(&c, "a", "bad", None, &v) {
            r += &format!(" | {}", err(&e));
        }
        Ok(r)
    });
    o
}

#[test]
fn oracle_json_ser() {
    let _ = (double_to_string(0.0), float_to_string(0.0), from_utf16(&[]));
    std::panic::set_hook(Box::new(|_| {}));
    let out = run();
    let _ = std::panic::take_hook();
    let golden: Vec<&str> = GOLDEN.lines().collect();
    let mut bad = 0;
    for (i, (a, b)) in out.iter().zip(&golden).enumerate() {
        if a != b {
            bad += 1;
            if bad <= 8 {
                eprintln!("line {}:\n  rust: {a}\n  java: {b}", i + 1);
            }
        }
    }
    assert_eq!(out.len(), golden.len(), "line count");
    assert_eq!(bad, 0, "{bad} mismatching lines");
}
