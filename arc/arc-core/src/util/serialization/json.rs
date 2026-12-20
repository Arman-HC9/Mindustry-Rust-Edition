// port of: Arc-160.8/arc-core/src/arc/util/serialization/Json.java

//! Reads/writes Java objects to/from JSON, automatically.
//!
//! Java reflection is replaced by [`crate::rt::reflect`]: classes are [`Class`] descriptors, objects are [`Value`]s.
//! The methods anonymous subclasses override in Java (`writeValue`, `convertToString`, `resolveClass`, `newInstance`,
//! `readValue`, `ignoreUnknownField`) go through [`JsonHooks`]; the `*_base` methods are the `super` implementations.
//! `SerializationException`s are returned as `Err`; Java `RuntimeException`s (panics) raised while a field is read or
//! written are caught and wrapped with trace information, like the Java code does.
//! @author Nathan Sweet

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{self, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;

use super::base_json_reader::BaseJsonReader;
use super::base_json_writer::{BaseJsonWriter, JsonPrimitive};
use crate::files::fi::Fi;
use super::json_reader::JsonReader;
use super::json_value::{JsonValue, PrettyPrintSettings};
use super::json_writer::{JsonWriter, OutputType};
use super::serialization_exception::SerializationException;
use crate::rt::java::{parse_byte, parse_double, parse_float, parse_int, parse_long, parse_short};
use crate::rt::reflect::{self as r, is_wrapper, Class, DynList, DynMap, Field, Reflect, Value};
use crate::rt::throwable::Throwable;

pub type JResult<T> = Result<T, SerializationException>;
type ClassRef = &'static Class;

pub static JSON_SERIALIZABLE: Class = Class::interface("arc.util.serialization.Json$JsonSerializable", &[]);
pub static ALLOW_SERIALIZATION: Class = Class::interface("arc.util.serialization.AllowSerialization", &[]);
pub static JSON_VALUE: Class = Class::plain("arc.util.serialization.JsonValue", Some(&r::OBJECT));

/// A [`JsonValue`] passed through reflection (`readValue` with no type returns the JSON data itself).
pub struct JsonValueObj(pub JsonValue);

impl Reflect for JsonValueObj {
    fn get_class(&self) -> &'static Class {
        &JSON_VALUE
    }

    fn java_to_string(&self) -> String {
        self.0.to_string()
    }
}

pub trait Serializer {
    fn write(&self, json: &mut Json, object: &Value, known_type: Option<ClassRef>) -> JResult<()>;
    fn read(&self, json: &mut Json, json_data: &JsonValue, type_: Option<ClassRef>) -> JResult<Value>;
}

/// `ReadOnlySerializer`: writing writes `null`.
pub trait ReadOnlySerializer {
    fn read(&self, json: &mut Json, json_data: &JsonValue, type_: Option<ClassRef>) -> JResult<Value>;
}

pub struct ReadOnly<S: ReadOnlySerializer>(pub S);

impl<S: ReadOnlySerializer> Serializer for ReadOnly<S> {
    fn write(&self, json: &mut Json, _object: &Value, _known_type: Option<ClassRef>) -> JResult<()> {
        json.writer_value(JsonPrimitive::Null)
    }

    fn read(&self, json: &mut Json, json_data: &JsonValue, type_: Option<ClassRef>) -> JResult<Value> {
        self.0.read(json, json_data, type_)
    }
}

pub trait JsonSerializable {
    fn write(&mut self, json: &mut Json) -> JResult<()>;
    fn read(&mut self, json: &mut Json, json_data: &JsonValue) -> JResult<()>;
}

/// The overridable methods of `Json` (anonymous subclasses in Java). Defaults call the base implementations.
pub trait JsonHooks {
    fn write_value(&self, json: &mut Json, value: &Value, known_type: Option<ClassRef>, element_type: Option<ClassRef>) -> JResult<()> {
        json.write_value_base(value, known_type, element_type)
    }

    fn convert_to_string(&self, json: &Json, object: &Value) -> String {
        json.convert_to_string_base(object)
    }

    fn resolve_class(&self, json: &mut Json, class_name: &str) -> JResult<Option<ClassRef>> {
        json.resolve_class_base(class_name)
    }

    fn new_instance(&self, json: &mut Json, type_: ClassRef) -> JResult<Value> {
        json.new_instance_base(type_)
    }

    fn read_value(
        &self,
        json: &mut Json,
        type_: Option<ClassRef>,
        element_type: Option<ClassRef>,
        json_data: Option<&JsonValue>,
        key_type: Option<ClassRef>,
    ) -> JResult<Value> {
        json.read_value_base(type_, element_type, json_data, key_type)
    }

    fn ignore_unknown_field(&self, _json: &Json, _type_: ClassRef, _field_name: &str) -> bool {
        false
    }
}

#[derive(Clone)]
pub struct FieldMetadata {
    pub field: &'static Field,
    pub element_type: Option<ClassRef>,
    pub key_type: Option<ClassRef>,
}

impl FieldMetadata {
    pub fn new(field: &'static Field) -> Self {
        let t = field.type_;
        let is_map = r::OBJECT_MAP.is_assignable_from(t) || r::MAP.is_assignable_from(t) || r::ARRAY_MAP.is_assignable_from(t);
        FieldMetadata {
            field,
            element_type: get_element_type(field, if is_map { 1 } else { 0 }),
            key_type: if is_map { get_element_type(field, 0) } else { None },
        }
    }
}

fn get_element_type(field: &Field, index: usize) -> Option<ClassRef> {
    field.generic_args.get(index).copied()
}

/// `OrderedMap<String, FieldMetadata>`: insertion order kept, a re-put replaces the value in place.
#[derive(Clone, Default)]
pub struct Fields {
    entries: Vec<(&'static str, FieldMetadata)>,
}

impl Fields {
    pub fn get(&self, name: &str) -> Option<&FieldMetadata> {
        self.entries.iter().find(|(n, _)| *n == name).map(|(_, m)| m)
    }

    fn put(&mut self, name: &'static str, m: FieldMetadata) {
        match self.entries.iter_mut().find(|(n, _)| *n == name) {
            Some(e) => e.1 = m,
            None => self.entries.push((name, m)),
        }
    }

    pub fn values(&self) -> impl Iterator<Item = &FieldMetadata> {
        self.entries.iter().map(|(_, m)| m)
    }

    pub fn size(&self) -> usize {
        self.entries.len()
    }
}

/// A `Write` target shared with the caller (the `StringWriter` of `toJson`).
#[derive(Clone, Default)]
pub struct SharedBuf(pub Rc<RefCell<Vec<u8>>>);

impl Write for SharedBuf {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn key(c: ClassRef) -> usize {
    c as *const Class as usize
}

fn io_err(e: io::Error) -> SerializationException {
    SerializationException::from(e)
}

fn class_name(c: Option<ClassRef>) -> String {
    c.map_or("null".to_string(), |c| c.to_string())
}

/// Runs `f`, turning a Java `RuntimeException` (a panic) into an `Err` like `catch(RuntimeException)`.
/// A panic carrying a `SerializationException` comes back as one.
fn catch_runtime<T>(f: impl FnOnce() -> JResult<T>) -> Result<JResult<T>, Throwable> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(r) => Ok(r),
        Err(payload) => {
            let t = Throwable::from_panic(&*payload);
            if t.simple_name() == "SerializationException" {
                Ok(Err(SerializationException::new(t.message.unwrap_or_default())))
            } else {
                Err(t)
            }
        }
    }
}

pub struct Json {
    type_to_fields: HashMap<usize, Rc<RefCell<Fields>>>,
    tag_to_class: HashMap<String, ClassRef>,
    class_to_tag: HashMap<usize, String>,
    class_to_serializer: HashMap<usize, Rc<dyn Serializer>>,
    class_to_default_values: HashMap<usize, Option<Rc<Vec<Value>>>>,
    writer: Option<Box<dyn BaseJsonWriter>>,
    type_name: Option<String>,
    use_prototypes: bool,
    output_type: OutputType,
    quote_long_values: bool,
    ignore_unknown_fields: bool,
    ignore_deprecated: bool,
    read_deprecated: bool,
    enum_names: bool,
    default_serializer: Option<Rc<dyn Serializer>>,
    hooks: Option<Rc<dyn JsonHooks>>,
}

impl Default for Json {
    fn default() -> Self {
        Self::new()
    }
}

impl Json {
    pub fn new() -> Self {
        Self::with_output_type(OutputType::minimal)
    }

    pub fn with_output_type(output_type: OutputType) -> Self {
        Json {
            type_to_fields: HashMap::new(),
            tag_to_class: HashMap::new(),
            class_to_tag: HashMap::new(),
            class_to_serializer: HashMap::new(),
            class_to_default_values: HashMap::new(),
            writer: None,
            type_name: Some("class".into()),
            use_prototypes: true,
            output_type,
            quote_long_values: false,
            ignore_unknown_fields: true,
            ignore_deprecated: false,
            read_deprecated: false,
            enum_names: true,
            default_serializer: None,
            hooks: None,
        }
    }

    /// Installs the overridden methods (Java: `new Json(){ ... }`).
    pub fn set_hooks(&mut self, hooks: Rc<dyn JsonHooks>) {
        self.hooks = Some(hooks);
    }

    pub fn get_ignore_unknown_fields(&self) -> bool {
        self.ignore_unknown_fields
    }

    /// When true, fields in the JSON that are not found on the class will not throw a {@link SerializationException}. Default is
    /// true.
    pub fn set_ignore_unknown_fields(&mut self, ignore_unknown_fields: bool) {
        self.ignore_unknown_fields = ignore_unknown_fields;
    }

    /// When true, fields with the {@link Deprecated} annotation will not be serialized.
    pub fn set_ignore_deprecated(&mut self, ignore_deprecated: bool) {
        self.ignore_deprecated = ignore_deprecated;
    }

    /// When true, fields with the {@link Deprecated} annotation will be read (but not written) when
    /// {@link #setIgnoreDeprecated(boolean)} is true.
    pub fn set_read_deprecated(&mut self, read_deprecated: bool) {
        self.read_deprecated = read_deprecated;
    }

    /// Default is {@link OutputType#minimal}.
    pub fn set_output_type(&mut self, output_type: OutputType) {
        self.output_type = output_type;
    }

    /// Default is false.
    pub fn set_quote_long_values(&mut self, quote_long_values: bool) {
        self.quote_long_values = quote_long_values;
    }

    /// When true, {@link Enum#name()} is used to write enum values. When false, {@link Enum#toString()} is used which may not be
    /// unique. Default is true.
    pub fn set_enum_names(&mut self, enum_names: bool) {
        self.enum_names = enum_names;
    }

    /// Sets a tag to use instead of the fully qualifier class name. This can make the JSON easier to read.
    pub fn add_class_tag(&mut self, tag: &str, type_: ClassRef) {
        self.tag_to_class.insert(tag.to_string(), type_);
        self.class_to_tag.insert(key(type_), tag.to_string());
    }

    /// Returns the class for the specified tag, or null.
    pub fn get_class(&self, tag: &str) -> Option<ClassRef> {
        self.tag_to_class.get(tag).copied()
    }

    /// Returns the tag for the specified class, or null.
    pub fn get_tag(&self, type_: ClassRef) -> Option<&str> {
        self.class_to_tag.get(&key(type_)).map(String::as_str)
    }

    /// Sets the name of the JSON field to store the Java class name or class tag when required to avoid ambiguity during
    /// deserialization. Set to null to never output this information, but be warned that deserialization may fail. Default is
    /// "class".
    pub fn set_type_name(&mut self, type_name: Option<&str>) {
        self.type_name = type_name.map(str::to_string);
    }

    /// Sets the serializer to use when the type being deserialized is not known (null).
    pub fn set_default_serializer(&mut self, default_serializer: Option<Rc<dyn Serializer>>) {
        self.default_serializer = default_serializer;
    }

    /// Registers a serializer to use for the specified type instead of the default behavior of serializing all of an objects
    /// fields.
    pub fn set_serializer(&mut self, type_: ClassRef, serializer: Rc<dyn Serializer>) {
        self.class_to_serializer.insert(key(type_), serializer);
    }

    pub fn get_serializer(&self, type_: ClassRef) -> Option<Rc<dyn Serializer>> {
        self.class_to_serializer.get(&key(type_)).cloned()
    }

    /// When true, field values that are identical to a newly constructed instance are not written. Default is true.
    pub fn set_use_prototypes(&mut self, use_prototypes: bool) {
        self.use_prototypes = use_prototypes;
    }

    /// Sets the type of elements in a collection. When the element type is known, the class for each element in the collection
    /// does not need to be written unless different from the element type.
    pub fn set_element_type(&mut self, type_: ClassRef, field_name: &str, element_type: Option<ClassRef>) -> JResult<()> {
        let fields = self.get_fields(type_);
        let mut f = fields.borrow_mut();
        match f.entries.iter_mut().find(|(n, _)| *n == field_name) {
            Some((_, m)) => {
                m.element_type = element_type;
                Ok(())
            }
            None => Err(SerializationException::new(format!("Field not found: {field_name} ({})", type_.name))),
        }
    }

    /// `getFields(Class type)`: all serializable fields, superclass fields first (cached per class).
    pub fn get_fields(&mut self, type_: ClassRef) -> Rc<RefCell<Fields>> {
        if let Some(f) = self.type_to_fields.get(&key(type_)) {
            return f.clone();
        }

        let mut class_hierarchy: Vec<ClassRef> = Vec::new();
        let mut next_class = Some(type_);
        while let Some(c) = next_class {
            if c == &r::OBJECT {
                break;
            }
            class_hierarchy.push(c);
            next_class = c.superclass;
        }
        let mut all_fields: Vec<&'static Field> = Vec::new();
        for c in class_hierarchy.iter().rev() {
            all_fields.extend(c.fields.iter());
        }

        let mut name_to_field = Fields::default();
        for field in all_fields {
            if field.is_transient() || field.is_static() {
                continue;
            }
            if field.is_synthetic() || type_.is_enum() || is_wrapper(Some(type_)) {
                continue;
            }
            if self.ignore_deprecated && !self.read_deprecated && field.deprecated {
                continue;
            }
            name_to_field.put(field.name, FieldMetadata::new(field));
        }
        let rc = Rc::new(RefCell::new(name_to_field));
        self.type_to_fields.insert(key(type_), rc.clone());
        rc
    }

    /// `toJson(Object object)`
    pub fn to_json(&mut self, object: &Value) -> JResult<String> {
        self.to_json_typed(object, object.get_class(), None)
    }

    /// `toJson(Object object, Class knownType)`
    pub fn to_json_known(&mut self, object: &Value, known_type: Option<ClassRef>) -> JResult<String> {
        self.to_json_typed(object, known_type, None)
    }

    /// `toUBJson(Object object, Class knownType, OutputStream stream)`.
    /// (Java sets a `UBJsonWriter` and then calls `toJson`, which replaces it with a string writer: nothing reaches the
    /// stream. Kept as is.)
    pub fn to_ubjson(&mut self, object: &Value, known_type: Option<ClassRef>, stream: Box<dyn BaseJsonWriter>) -> JResult<()> {
        self.writer = Some(stream);
        self.to_json_typed(object, known_type, None).map(|_| ())
    }

    /// `toJson(Object object, Class knownType, Class elementType)`
    pub fn to_json_typed(&mut self, object: &Value, known_type: Option<ClassRef>, element_type: Option<ClassRef>) -> JResult<String> {
        let buffer = SharedBuf::default();
        self.to_json_writer(object, known_type, element_type, buffer.clone())?;
        let bytes = buffer.0.borrow().clone();
        Ok(String::from_utf8(bytes).expect("JsonWriter writes UTF-8"))
    }

    /// `toJson(Object object, Class knownType, Class elementType, Writer writer)`
    pub fn to_json_writer<W: Write + 'static>(
        &mut self,
        object: &Value,
        known_type: Option<ClassRef>,
        element_type: Option<ClassRef>,
        writer: W,
    ) -> JResult<()> {
        self.set_writer(Box::new(JsonWriter::new(writer)));
        let r = self.write_value_typed(object, known_type, element_type);
        // finally: Streams.close(this.writer) (errors ignored); this.writer = null
        if let Some(mut w) = self.writer.take() {
            let _ = w.close();
        }
        r
    }

    /// `toJson(Object object, Fi file)`
    pub fn to_json_file(&mut self, object: &Value, file: &Fi) -> JResult<()> {
        self.to_json_file_typed(object, object.get_class(), None, file)
    }

    /// `toJson(Object object, Class knownType, Fi file)`
    pub fn to_json_file_known(&mut self, object: &Value, known_type: Option<ClassRef>, file: &Fi) -> JResult<()> {
        self.to_json_file_typed(object, known_type, None, file)
    }

    /// `toJson(Object object, Class knownType, Class elementType, Fi file)`: written as UTF-8.
    pub fn to_json_file_typed(&mut self, object: &Value, known_type: Option<ClassRef>, element_type: Option<ClassRef>, file: &Fi) -> JResult<()> {
        let r = catch_unwind(AssertUnwindSafe(|| {
            let buffer = SharedBuf::default();
            let mut writer = file.writer_charset(false, Some("UTF-8"));
            self.to_json_writer(object, known_type, element_type, buffer.clone())?;
            let bytes = buffer.0.borrow().clone();
            writer.write_str(&String::from_utf8_lossy(&bytes)).and_then(|_| writer.close()).map_err(io_err)
        }));
        let cause = match r {
            Ok(Ok(())) => return Ok(()),
            Ok(Err(e)) => e.to_throwable(),
            Err(p) => Throwable::from_panic(p.as_ref()),
        };
        Err(SerializationException::with_cause(format!("Error writing file: {file}"), cause))
    }

    pub fn get_writer(&mut self) -> Option<&mut (dyn BaseJsonWriter + 'static)> {
        self.writer.as_deref_mut()
    }

    /// Removes and returns the writer.
    pub fn take_writer(&mut self) -> Option<Box<dyn BaseJsonWriter>> {
        self.writer.take()
    }

    /// Sets the writer where JSON output will be written. This is only necessary when not using the toJson methods.
    pub fn set_writer(&mut self, mut writer: Box<dyn BaseJsonWriter>) {
        writer.set_output_type(self.output_type);
        writer.set_quote_long_values(self.quote_long_values);
        self.writer = Some(writer);
    }

    fn w(&mut self) -> &mut dyn BaseJsonWriter {
        self.writer.as_deref_mut().unwrap_or_else(|| panic!("NullPointerException: writer is null"))
    }

    /// `writer.value(value)`
    pub fn writer_value(&mut self, value: JsonPrimitive) -> JResult<()> {
        self.w().value(value).map_err(io_err)
    }

    /// `writer.name(name)`
    pub fn writer_name(&mut self, name: &str) -> JResult<()> {
        self.w().name(name).map_err(io_err)
    }

    fn field_trace(field: &Field, type_: ClassRef) -> String {
        format!("{field} ({})", type_.name)
    }

    /// Writes all fields of the specified object to the current JSON object.
    pub fn write_fields(&mut self, object: &Value) -> JResult<()> {
        let type_ = object.get_class().unwrap_or_else(|| panic!("NullPointerException"));
        let default_values = self.get_default_values(type_)?;
        let fields = self.get_fields(type_);
        let metas: Vec<FieldMetadata> = fields.borrow().values().cloned().collect();
        let mut i = 0;
        for metadata in metas {
            let field = metadata.field;
            if self.read_deprecated && self.ignore_deprecated && field.deprecated {
                continue;
            }
            let r = catch_runtime(|| {
                let value = field.get(object);
                if let Some(defaults) = &default_values {
                    let default_value = &defaults[i];
                    i += 1;
                    if value.is_null() && default_value.is_null() {
                        return Ok(());
                    }
                    if !value.is_null() && !default_value.is_null() {
                        if value.java_equals(default_value) {
                            return Ok(());
                        }
                        let is_array = |v: &Value| v.get_class().is_some_and(|c| c.is_array());
                        if is_array(&value) && is_array(default_value) && value.deep_equals(default_value) {
                            return Ok(());
                        }
                    }
                }
                self.writer_name(field.name)?;
                self.write_value_typed(&value, Some(field.type_), metadata.element_type)
            });
            match r {
                Ok(Ok(())) => {}
                Ok(Err(mut ex)) => {
                    ex.add_trace(&Self::field_trace(field, type_));
                    return Err(ex);
                }
                Err(runtime_ex) => {
                    let mut ex = SerializationException::from_cause(runtime_ex);
                    ex.add_trace(&Self::field_trace(field, type_));
                    return Err(ex);
                }
            }
        }
        Ok(())
    }

    fn get_default_values(&mut self, mut type_: ClassRef) -> JResult<Option<Rc<Vec<Value>>>> {
        if !self.use_prototypes {
            return Ok(None);
        }
        if type_.is_anonymous_class() {
            type_ = type_.superclass.unwrap_or(&r::OBJECT);
        }
        if let Some(v) = self.class_to_default_values.get(&key(type_)) {
            return Ok(v.clone());
        }
        let object = match catch_runtime(|| self.new_instance(type_)) {
            Ok(Ok(o)) => o,
            _ => {
                self.class_to_default_values.insert(key(type_), None);
                return Ok(None);
            }
        };

        let fields = self.get_fields(type_);
        let metas: Vec<FieldMetadata> = fields.borrow().values().cloned().collect();
        let mut values = vec![Value::Null; metas.len()];
        let mut i = 0;
        for metadata in &metas {
            let field = metadata.field;
            if self.read_deprecated && self.ignore_deprecated && field.deprecated {
                continue;
            }
            match catch_unwind(AssertUnwindSafe(|| field.get(&object))) {
                Ok(v) => values[i] = v,
                Err(p) => {
                    let mut ex = SerializationException::from_cause(Throwable::from_panic(&*p));
                    ex.add_trace(&Self::field_trace(field, type_));
                    return Err(ex);
                }
            }
            i += 1;
        }
        let values = Rc::new(values);
        self.class_to_default_values.insert(key(type_), Some(values.clone()));
        Ok(Some(values))
    }

    /// `writeField(Object object, String fieldName, String jsonName, Class elementType)`
    /// @see #writeField(Object, String, String, Class)
    pub fn write_field(&mut self, object: &Value, field_name: &str, json_name: &str, element_type: Option<ClassRef>) -> JResult<()> {
        let type_ = object.get_class().unwrap_or_else(|| panic!("NullPointerException"));
        let fields = self.get_fields(type_);
        let Some(metadata) = fields.borrow().get(field_name).cloned() else {
            return Err(SerializationException::new(format!("Field not found: {field_name} ({})", type_.name)));
        };
        let field = metadata.field;
        let element_type = element_type.or(metadata.element_type);
        let r = catch_runtime(|| {
            self.writer_name(json_name)?;
            let v = field.get(object);
            self.write_value_typed(&v, Some(field.type_), element_type)
        });
        match r {
            Ok(Ok(())) => Ok(()),
            Ok(Err(mut ex)) => {
                ex.add_trace(&Self::field_trace(field, type_));
                Err(ex)
            }
            Err(runtime_ex) => {
                let mut ex = SerializationException::from_cause(runtime_ex);
                ex.add_trace(&Self::field_trace(field, type_));
                Err(ex)
            }
        }
    }

    /// `writeField(Object object, String name)`
    pub fn write_field_named(&mut self, object: &Value, name: &str) -> JResult<()> {
        self.write_field(object, name, name, None)
    }

    /// `writeValue(String name, Object value)`: writes the value as a field on the current JSON object, writing the class of
    /// the object if it differs from the actual type.
    pub fn write_value_named(&mut self, name: &str, value: &Value) -> JResult<()> {
        self.writer_name(name)?;
        let c = value.get_class();
        self.write_value_typed(value, c, None)
    }

    /// `writeValue(String name, Object value, Class knownType, Class elementType)`
    pub fn write_value_named_typed(&mut self, name: &str, value: &Value, known_type: Option<ClassRef>, element_type: Option<ClassRef>) -> JResult<()> {
        self.writer_name(name)?;
        self.write_value_typed(value, known_type, element_type)
    }

    /// `writeValue(Object value)`
    pub fn write_value(&mut self, value: &Value) -> JResult<()> {
        let c = value.get_class();
        self.write_value_typed(value, c, None)
    }

    /// `writeValue(Object value, Class knownType, Class elementType)` (virtual: goes through [`JsonHooks`]).
    pub fn write_value_typed(&mut self, value: &Value, known_type: Option<ClassRef>, element_type: Option<ClassRef>) -> JResult<()> {
        match self.hooks.clone() {
            Some(h) => h.write_value(self, value, known_type, element_type),
            None => self.write_value_base(value, known_type, element_type),
        }
    }

    fn to_primitive(&self, value: &Value) -> JsonPrimitive {
        match value {
            Value::Null => JsonPrimitive::Null,
            Value::Bool(b) => JsonPrimitive::Bool(*b),
            Value::Byte(v) => JsonPrimitive::Byte(*v),
            Value::Short(v) => JsonPrimitive::Short(*v),
            Value::Int(v) => JsonPrimitive::Int(*v),
            Value::Long(v) => JsonPrimitive::Long(*v),
            Value::Float(v) => JsonPrimitive::Float(*v),
            Value::Double(v) => JsonPrimitive::Double(*v),
            Value::Char(c) => JsonPrimitive::Char(*c),
            Value::Str(s) => JsonPrimitive::Str(s.to_string()),
            // JsonWriter.value(Object) writes toString() of other objects
            other => JsonPrimitive::Str(other.to_java_string()),
        }
    }

    fn list_items(value: &Value) -> Vec<Value> {
        let o = value.as_obj().unwrap();
        let b = o.borrow();
        b.downcast_ref::<DynList>().map(|l| l.items.clone()).unwrap_or_default()
    }

    fn map_entries(value: &Value) -> Vec<(Value, Value)> {
        let o = value.as_obj().unwrap();
        let b = o.borrow();
        b.downcast_ref::<DynMap>().map(|m| m.entries.clone()).unwrap_or_default()
    }

    /// The `super.writeValue(Object, Class, Class)` implementation.
    pub fn write_value_base(&mut self, value: &Value, mut known_type: Option<ClassRef>, mut element_type: Option<ClassRef>) -> JResult<()> {
        if let Some(k) = known_type {
            if k.is_anonymous_class() {
                known_type = k.superclass;
            }
        }

        if value.is_null() {
            return self.writer_value(JsonPrimitive::Null);
        }

        if known_type.is_some_and(|k| k.is_primitive() || k == &r::STRING) || is_wrapper(known_type) {
            let p = self.to_primitive(value);
            return self.writer_value(p);
        }

        let vc = value.get_class().unwrap();
        let mut actual_type = if vc.is_anonymous_class() { vc.superclass.unwrap_or(vc) } else { vc };

        if actual_type.is_primitive() || actual_type == &r::STRING || is_wrapper(Some(actual_type)) {
            self.write_object_start_typed(actual_type, None)?;
            self.write_value_named("value", value)?;
            return self.write_object_end();
        }

        if let Value::Obj(o) = value {
            if o.borrow_mut().as_json_serializable().is_some() {
                self.write_object_start_typed(actual_type, known_type)?;
                {
                    let mut b = o.borrow_mut();
                    let s = b.as_json_serializable().unwrap();
                    s.write(self)?;
                }
                return self.write_object_end();
            }
        }

        if let Some(serializer) = self.class_to_serializer.get(&key(actual_type)).cloned() {
            return serializer.write(self, value, known_type);
        }

        // JSON array special cases.
        if value.instance_of(&r::SEQ) {
            if let Some(k) = known_type {
                if actual_type != k && actual_type != &r::SEQ {
                    return Err(SerializationException::new(format!(
                        "Serialization of an Array other than the known type is not supported.\nKnown type: {k}\nActual type: {actual_type}"
                    )));
                }
            }
            self.write_array_start()?;
            for item in Self::list_items(value) {
                self.write_value_typed(&item, element_type, None)?;
            }
            return self.write_array_end();
        }

        if value.instance_of(&r::OBJECT_SET) {
            if known_type.is_none() {
                known_type = Some(&r::OBJECT_SET);
            }
            self.write_object_start_typed(actual_type, known_type)?;
            self.writer_name("values")?;
            self.write_array_start()?;
            for entry in Self::list_items(value) {
                self.write_value_typed(&entry, element_type, None)?;
            }
            self.write_array_end()?;
            return self.write_object_end();
        }

        if value.instance_of(&r::INT_SET) {
            if known_type.is_none() {
                known_type = Some(&r::INT_SET);
            }
            self.write_object_start_typed(actual_type, known_type)?;
            self.writer_name("values")?;
            self.write_array_start()?;
            for entry in Self::list_items(value) {
                self.write_value_typed(&entry, Some(&r::INTEGER), None)?;
            }
            self.write_array_end()?;
            return self.write_object_end();
        }

        if value.instance_of(&r::INT_SEQ) {
            self.write_array_start()?;
            for entry in Self::list_items(value) {
                self.write_value_typed(&entry, Some(&r::INTEGER), None)?;
            }
            return self.write_array_end();
        }

        if value.instance_of(&r::QUEUE) {
            if let Some(k) = known_type {
                if actual_type != k && actual_type != &r::QUEUE {
                    return Err(SerializationException::new(format!(
                        "Serialization of a Queue other than the known type is not supported.\nKnown type: {k}\nActual type: {actual_type}"
                    )));
                }
            }
            self.write_array_start()?;
            for item in Self::list_items(value) {
                self.write_value_typed(&item, element_type, None)?;
            }
            return self.write_array_end();
        }

        if value.instance_of(&r::COLLECTION) {
            if self.type_name.is_some() && actual_type != &r::ARRAY_LIST && known_type.is_none_or(|k| k != actual_type) {
                self.write_object_start_typed(actual_type, known_type)?;
                self.write_array_start_named("items")?;
                for item in Self::list_items(value) {
                    self.write_value_typed(&item, element_type, None)?;
                }
                self.write_array_end()?;
                self.write_object_end()?;
            } else {
                self.write_array_start()?;
                for item in Self::list_items(value) {
                    self.write_value_typed(&item, element_type, None)?;
                }
                self.write_array_end()?;
            }
            return Ok(());
        }

        if actual_type.is_array() {
            if element_type.is_none() {
                element_type = actual_type.component;
            }
            self.write_array_start()?;
            for item in Self::list_items(value) {
                self.write_value_typed(&item, element_type, None)?;
            }
            return self.write_array_end();
        }

        // JSON object special cases.
        if value.instance_of(&r::OBJECT_MAP) {
            if known_type.is_none() {
                known_type = Some(&r::OBJECT_MAP);
            }
            self.write_object_start_typed(actual_type, known_type)?;
            for (k, v) in Self::map_entries(value) {
                let name = self.convert_to_string(&k);
                self.writer_name(&name)?;
                self.write_value_typed(&v, element_type, None)?;
            }
            return self.write_object_end();
        }

        if value.instance_of(&r::OBJECT_INT_MAP) || value.instance_of(&r::OBJECT_FLOAT_MAP) {
            if known_type.is_none() {
                known_type = Some(if value.instance_of(&r::OBJECT_INT_MAP) { &r::OBJECT_INT_MAP } else { &r::OBJECT_FLOAT_MAP });
            }
            self.write_object_start_typed(actual_type, known_type)?;
            for (k, v) in Self::map_entries(value) {
                let name = self.convert_to_string(&k);
                self.writer_name(&name)?;
                let p = self.to_primitive(&v);
                self.writer_value(p)?;
            }
            return self.write_object_end();
        }

        if value.instance_of(&r::INT_MAP) {
            if known_type.is_none() {
                known_type = Some(&r::INT_MAP);
            }
            self.write_object_start_typed(actual_type, known_type)?;
            for (k, v) in Self::map_entries(value) {
                self.writer_name(&k.to_java_string())?;
                self.write_value_typed(&v, element_type, None)?;
            }
            return self.write_object_end();
        }

        if value.instance_of(&r::ARRAY_MAP) {
            if known_type.is_none() {
                known_type = Some(&r::ARRAY_MAP);
            }
            self.write_object_start_typed(actual_type, known_type)?;
            for (k, v) in Self::map_entries(value) {
                let name = self.convert_to_string(&k);
                self.writer_name(&name)?;
                self.write_value_typed(&v, element_type, None)?;
            }
            return self.write_object_end();
        }

        if value.instance_of(&r::MAP) {
            if known_type.is_none() {
                known_type = Some(&r::HASH_MAP);
            }
            self.write_object_start_typed(actual_type, known_type)?;
            for (k, v) in Self::map_entries(value) {
                let name = self.convert_to_string(&k);
                self.writer_name(&name)?;
                self.write_value_typed(&v, element_type, None)?;
            }
            return self.write_object_end();
        }

        // Enum special case.
        if r::ENUM.is_assignable_from(actual_type) {
            let s = self.convert_to_string(value);
            if self.type_name.is_some() && known_type.is_none_or(|k| k != actual_type) {
                // Ensures that enums with specific implementations (abstract logic) serialize correctly.
                if actual_type.enum_names.is_empty() && !actual_type.is_enum() {
                    actual_type = actual_type.superclass.unwrap_or(actual_type);
                }
                self.write_object_start_typed(actual_type, None)?;
                self.writer_name("value")?;
                self.writer_value(JsonPrimitive::Str(s))?;
                self.write_object_end()?;
            } else {
                self.writer_value(JsonPrimitive::Str(s))?;
            }
            return Ok(());
        }

        self.write_object_start_typed(actual_type, known_type)?;
        self.write_fields(value)?;
        self.write_object_end()
    }

    /// `writeObjectStart(String name)`
    pub fn write_object_start_named(&mut self, name: &str) -> JResult<()> {
        self.writer_name(name)?;
        self.write_object_start()
    }

    /// `writeObjectStart(String name, Class actualType, Class knownType)`
    pub fn write_object_start_named_typed(&mut self, name: &str, actual_type: ClassRef, known_type: Option<ClassRef>) -> JResult<()> {
        self.writer_name(name)?;
        self.write_object_start_typed(actual_type, known_type)
    }

    pub fn write_object_start(&mut self) -> JResult<()> {
        self.w().object().map_err(io_err)
    }

    /// Starts writing a JSON object and writes the class name if it differs from the known type.
    pub fn write_object_start_typed(&mut self, actual_type: ClassRef, known_type: Option<ClassRef>) -> JResult<()> {
        self.w().object().map_err(io_err)?;
        if known_type.is_none_or(|k| k != actual_type) {
            self.write_type(actual_type)?;
        }
        Ok(())
    }

    pub fn write_object_end(&mut self) -> JResult<()> {
        self.w().pop().map_err(io_err)
    }

    /// `writeArrayStart(String name)`
    pub fn write_array_start_named(&mut self, name: &str) -> JResult<()> {
        self.w().name(name).map_err(io_err)?;
        self.w().array().map_err(io_err)
    }

    pub fn write_array_start(&mut self) -> JResult<()> {
        self.w().array().map_err(io_err)
    }

    pub fn write_array_end(&mut self) -> JResult<()> {
        self.w().pop().map_err(io_err)
    }

    pub fn write_type(&mut self, type_: ClassRef) -> JResult<()> {
        let Some(type_name) = self.type_name.clone() else { return Ok(()) };
        let class_name = self.get_tag(type_).map(str::to_string).unwrap_or_else(|| type_.name.to_string());
        self.w().set(&type_name, JsonPrimitive::Str(class_name)).map_err(io_err)
    }

    /// `fromJson(Class<T> type, String json)`
    pub fn from_json(&mut self, type_: Option<ClassRef>, json: &str) -> JResult<Value> {
        let data = JsonReader::new().try_parse(json)?;
        self.read_value_typed(type_, None, Some(&data))
    }

    /// `fromJson(Class<T> type, Class elementType, String json)`
    pub fn from_json_elem(&mut self, type_: Option<ClassRef>, element_type: Option<ClassRef>, json: &str) -> JResult<Value> {
        let data = JsonReader::new().try_parse(json)?;
        self.read_value_typed(type_, element_type, Some(&data))
    }

    /// `fromJson(Class<T> type, Fi file)`
    pub fn from_json_file(&mut self, type_: Option<ClassRef>, file: &Fi) -> JResult<Value> {
        self.from_json_file_elem(type_, None, file)
    }

    /// `fromJson(Class<T> type, Class elementType, Fi file)`
    pub fn from_json_file_elem(&mut self, type_: Option<ClassRef>, element_type: Option<ClassRef>, file: &Fi) -> JResult<Value> {
        let r = catch_unwind(AssertUnwindSafe(|| {
            let data = JsonReader::new().try_parse_file(file)?;
            self.read_value_typed(type_, element_type, Some(&data))
        }));
        let cause = match r {
            Ok(Ok(v)) => return Ok(v),
            Ok(Err(e)) => e.to_throwable(),
            Err(p) => Throwable::from_panic(p.as_ref()),
        };
        Err(SerializationException::with_cause(format!("Error reading file: {file}"), cause))
    }

    /// `fromJson(Class<T> type, Class elementType, InputStream input)` / `Reader`
    pub fn from_json_reader(&mut self, type_: Option<ClassRef>, element_type: Option<ClassRef>, reader: &mut dyn io::Read) -> JResult<Value> {
        let data = JsonReader::new().try_parse_reader(reader)?;
        self.read_value_typed(type_, element_type, Some(&data))
    }

    /// `fromJson(Class<T> type, Class elementType, char[] data, int offset, int length)`
    pub fn from_json_chars(
        &mut self,
        type_: Option<ClassRef>,
        element_type: Option<ClassRef>,
        data: &[u16],
        offset: i32,
        length: i32,
    ) -> JResult<Value> {
        let data = JsonReader::new().try_parse_chars(data, offset, length)?;
        self.read_value_typed(type_, element_type, Some(&data))
    }

    /// `readField(Object object, String fieldName, String jsonName, Class elementType, JsonValue jsonMap)`
    pub fn read_field(
        &mut self,
        object: &Value,
        field_name: &str,
        json_name: &str,
        element_type: Option<ClassRef>,
        json_map: &JsonValue,
    ) -> JResult<()> {
        let type_ = object.get_class().unwrap_or_else(|| panic!("NullPointerException"));
        let fields = self.get_fields(type_);
        let Some(metadata) = fields.borrow().get(field_name).cloned() else {
            return Err(SerializationException::new(format!("Field not found: {field_name} ({})", type_.name)));
        };
        let element_type = element_type.or(metadata.element_type);
        self.read_field_impl(object, metadata.field, json_name, element_type, json_map)
    }

    /// `readField(Object object, String name, JsonValue jsonData)`
    pub fn read_field_named(&mut self, object: &Value, name: &str, json_data: &JsonValue) -> JResult<()> {
        self.read_field(object, name, name, None, json_data)
    }

    /// `readField(Object object, Field field, String jsonName, Class elementType, JsonValue jsonMap)`
    pub fn read_field_impl(
        &mut self,
        object: &Value,
        field: &'static Field,
        json_name: &str,
        element_type: Option<ClassRef>,
        json_map: &JsonValue,
    ) -> JResult<()> {
        let Some(json_value) = json_map.get(json_name) else { return Ok(()) };
        let r = catch_runtime(|| {
            let v = self.read_value_typed(Some(field.type_), element_type, Some(&json_value))?;
            field.set(object, v);
            Ok(())
        });
        let declaring = field.declaring_class.name;
        match r {
            Ok(Ok(())) => Ok(()),
            Ok(Err(mut ex)) => {
                ex.add_trace(&format!("{} ({declaring})", field.name));
                Err(ex)
            }
            Err(runtime_ex) => {
                let mut ex = SerializationException::from_cause(runtime_ex);
                ex.add_trace(&json_value.trace());
                ex.add_trace(&format!("{} ({declaring})", field.name));
                Err(ex)
            }
        }
    }

    pub fn read_fields(&mut self, object: &Value, json_map: &JsonValue) -> JResult<()> {
        let type_ = object.get_class().unwrap_or_else(|| panic!("NullPointerException"));
        let fields = self.get_fields(type_);
        let mut child = json_map.child();
        while let Some(c) = child {
            let name = c.name().unwrap_or_else(|| panic!("NullPointerException"));
            let metadata = fields.borrow().get(&name.replace(' ', "_")).cloned();
            let Some(metadata) = metadata else {
                if self.type_name.as_deref() == Some(name.as_str()) {
                    child = c.next();
                    continue;
                }
                let ignore = self.ignore_unknown_fields || self.hooks.clone().is_some_and(|h| h.ignore_unknown_field(self, type_, &name));
                if ignore {
                    child = c.next();
                    continue;
                } else {
                    let mut ex = SerializationException::new(format!("Field not found: {name} ({})", type_.name));
                    ex.add_trace(&c.trace());
                    return Err(ex);
                }
            };
            let field = metadata.field;
            let r = catch_runtime(|| {
                let v = self.read_value_full(Some(field.type_), metadata.element_type, Some(&c), metadata.key_type)?;
                field.set(object, v);
                Ok(())
            });
            match r {
                Ok(Ok(())) => {}
                Ok(Err(mut ex)) => {
                    ex.add_trace(&format!("{} ({})", field.name, type_.name));
                    return Err(ex);
                }
                Err(runtime_ex) => {
                    let mut ex = SerializationException::from_cause(runtime_ex);
                    ex.add_trace(&c.trace());
                    ex.add_trace(&format!("{} ({})", field.name, type_.name));
                    return Err(ex);
                }
            }
            child = c.next();
        }
        Ok(())
    }

    /// `readValue(String name, Class<T> type, JsonValue jsonMap)`
    pub fn read_value_named(&mut self, name: &str, type_: Option<ClassRef>, json_map: &JsonValue) -> JResult<Value> {
        let v = json_map.get(name);
        self.read_value_typed(type_, None, v.as_ref())
    }

    /// `readValue(String name, Class<T> type, T defaultValue, JsonValue jsonMap)`
    pub fn read_value_named_or(&mut self, name: &str, type_: Option<ClassRef>, default_value: Value, json_map: &JsonValue) -> JResult<Value> {
        match json_map.get(name) {
            None => Ok(default_value),
            Some(v) => self.read_value_typed(type_, None, Some(&v)),
        }
    }

    /// `readValue(String name, Class<T> type, Class elementType, JsonValue jsonMap)`
    pub fn read_value_named_elem(&mut self, name: &str, type_: Option<ClassRef>, element_type: Option<ClassRef>, json_map: &JsonValue) -> JResult<Value> {
        let v = json_map.get(name);
        self.read_value_typed(type_, element_type, v.as_ref())
    }

    /// `readValue(Class<T> type, Class elementType, T defaultValue, JsonValue jsonData)`
    pub fn read_value_or(&mut self, type_: Option<ClassRef>, element_type: Option<ClassRef>, default_value: Value, json_data: Option<&JsonValue>) -> JResult<Value> {
        match json_data {
            None => Ok(default_value),
            Some(d) => self.read_value_typed(type_, element_type, Some(d)),
        }
    }

    /// `readValue(Class<T> type, JsonValue jsonData)`
    pub fn read_value(&mut self, type_: Option<ClassRef>, json_data: Option<&JsonValue>) -> JResult<Value> {
        self.read_value_typed(type_, None, json_data)
    }

    /// `readValue(Class<T> type, Class elementType, JsonValue jsonData)`
    pub fn read_value_typed(&mut self, type_: Option<ClassRef>, element_type: Option<ClassRef>, json_data: Option<&JsonValue>) -> JResult<Value> {
        self.read_value_full(type_, element_type, json_data, None)
    }

    /// `readValue(Class<T> type, Class elementType, JsonValue jsonData, Class keytype)` (virtual: goes through [`JsonHooks`]).
    pub fn read_value_full(
        &mut self,
        type_: Option<ClassRef>,
        element_type: Option<ClassRef>,
        json_data: Option<&JsonValue>,
        key_type: Option<ClassRef>,
    ) -> JResult<Value> {
        match self.hooks.clone() {
            Some(h) => h.read_value(self, type_, element_type, json_data, key_type),
            None => self.read_value_base(type_, element_type, json_data, key_type),
        }
    }

    fn new_instance(&mut self, type_: ClassRef) -> JResult<Value> {
        match self.hooks.clone() {
            Some(h) => h.new_instance(self, type_),
            None => self.new_instance_base(type_),
        }
    }

    fn resolve_class(&mut self, class_name: &str) -> JResult<Option<ClassRef>> {
        match self.hooks.clone() {
            Some(h) => h.resolve_class(self, class_name),
            None => self.resolve_class_base(class_name),
        }
    }

    /// `convertToString(Object)` (virtual: goes through [`JsonHooks`]).
    pub fn convert_to_string(&self, object: &Value) -> String {
        match &self.hooks {
            Some(h) => h.convert_to_string(self, object),
            None => self.convert_to_string_base(object),
        }
    }

    fn with_list(v: &Value, f: impl FnOnce(&mut DynList)) {
        if let Value::Obj(o) = v {
            let mut b = o.borrow_mut();
            if let Some(l) = b.downcast_mut::<DynList>() {
                f(l);
            }
        }
    }

    fn with_map(v: &Value, f: impl FnOnce(&mut DynMap)) {
        if let Value::Obj(o) = v {
            let mut b = o.borrow_mut();
            if let Some(m) = b.downcast_mut::<DynMap>() {
                f(m);
            }
        }
    }

    fn children(data: &JsonValue) -> Vec<JsonValue> {
        data.iter().collect()
    }

    /// The `super.readValue(Class, Class, JsonValue, Class)` implementation.
    pub fn read_value_base(
        &mut self,
        mut type_: Option<ClassRef>,
        mut element_type: Option<ClassRef>,
        json_data: Option<&JsonValue>,
        keytype: Option<ClassRef>,
    ) -> JResult<Value> {
        let Some(json_data) = json_data else { return Ok(Value::Null) };
        let mut json_data = json_data.clone();

        if json_data.is_object() {
            let class_name = match &self.type_name {
                None => None,
                Some(tn) => json_data.get_string_or(tn, None),
            };
            if let Some(cn) = class_name {
                type_ = self.resolve_class(&cn)?;
            }

            let Some(t) = type_ else {
                if let Some(ds) = self.default_serializer.clone() {
                    return ds.read(self, &json_data, type_);
                }
                return Ok(Value::obj(JsonValueObj(json_data)));
            };

            if self.type_name.is_some() && r::COLLECTION.is_assignable_from(t) {
                // JSON object wrapper to specify type.
                match json_data.get("items") {
                    Some(items) => json_data = items,
                    None => {
                        return Err(SerializationException::new(format!("Unable to convert object to struct: null ({})", t.name)));
                    }
                }
            } else {
                if let Some(serializer) = self.class_to_serializer.get(&key(t)).cloned() {
                    return serializer.read(self, &json_data, type_);
                }

                if t == &r::STRING || is_wrapper(type_) || r::ENUM.is_assignable_from(t) {
                    return self.read_value_named("value", type_, &json_data);
                }

                let object = self.new_instance(t)?;

                if let Value::Obj(o) = &object {
                    let is_serializable = o.borrow_mut().as_json_serializable().is_some();
                    if is_serializable {
                        let mut b = o.borrow_mut();
                        b.as_json_serializable().unwrap().read(self, &json_data)?;
                        drop(b);
                        return Ok(object);
                    }
                }

                // JSON object special cases.
                if object.instance_of(&r::OBJECT_MAP) {
                    for child in Self::children(&json_data) {
                        let name = child.name();
                        let k = match keytype {
                            Some(kt) => self.read_value_typed(Some(kt), None, Some(&JsonValue::from_string(name.as_deref())))?,
                            None => name.as_deref().map_or(Value::Null, Value::str),
                        };
                        let v = self.read_value_typed(element_type, None, Some(&child))?;
                        Self::with_map(&object, |m| m.put(k, v));
                    }
                    return Ok(object);
                }
                if object.instance_of(&r::OBJECT_INT_MAP) || object.instance_of(&r::OBJECT_FLOAT_MAP) {
                    let is_int = object.instance_of(&r::OBJECT_INT_MAP);
                    for child in Self::children(&json_data) {
                        let name = child.name();
                        let k = match element_type {
                            Some(et) => self.read_value_typed(Some(et), None, Some(&JsonValue::from_string(name.as_deref())))?,
                            None => name.as_deref().map_or(Value::Null, Value::str),
                        };
                        let v = if is_int { Value::Int(child.as_int()) } else { Value::Float(child.as_float()) };
                        Self::with_map(&object, |m| m.put(k, v));
                    }
                    return Ok(object);
                }
                if object.instance_of(&r::INT_MAP) {
                    for child in Self::children(&json_data) {
                        let name = child.name().unwrap_or_default();
                        let k = Value::Int(parse_int(&name, 10).unwrap_or_else(|e| panic!("{e}")));
                        let v = self.read_value_typed(element_type, None, Some(&child))?;
                        Self::with_map(&object, |m| m.put(k, v));
                    }
                    return Ok(object);
                }
                if object.instance_of(&r::OBJECT_SET) {
                    let mut child = json_data.get_child("values");
                    while let Some(c) = child {
                        let v = self.read_value_typed(element_type, None, Some(&c))?;
                        Self::with_list(&object, |l| l.add(v));
                        child = c.next();
                    }
                    return Ok(object);
                }
                if object.instance_of(&r::INT_SET) {
                    let mut child = json_data.get_child("values");
                    while let Some(c) = child {
                        let v = Value::Int(c.as_int());
                        Self::with_list(&object, |l| l.add(v));
                        child = c.next();
                    }
                    return Ok(object);
                }
                if object.instance_of(&r::INT_SEQ) {
                    for child in Self::children(&json_data) {
                        let v = Value::Int(child.as_int());
                        Self::with_list(&object, |l| l.add(v));
                    }
                    return Ok(object);
                }
                if object.instance_of(&r::ARRAY_MAP) {
                    for child in Self::children(&json_data) {
                        let k = child.name().as_deref().map_or(Value::Null, Value::str);
                        let v = self.read_value_typed(element_type, None, Some(&child))?;
                        Self::with_map(&object, |m| m.put(k, v));
                    }
                    return Ok(object);
                }
                if object.instance_of(&r::MAP) {
                    for child in Self::children(&json_data) {
                        let name = child.name();
                        if name.as_deref().is_some() && name == self.type_name {
                            continue;
                        }
                        let k = name.as_deref().map_or(Value::Null, Value::str);
                        let v = self.read_value_typed(element_type, None, Some(&child))?;
                        Self::with_map(&object, |m| m.put(k, v));
                    }
                    return Ok(object);
                }

                self.read_fields(&object, &json_data)?;
                return Ok(object);
            }
        }

        if let Some(t) = type_ {
            if let Some(serializer) = self.class_to_serializer.get(&key(t)).cloned() {
                return serializer.read(self, &json_data, type_);
            }
            if JSON_SERIALIZABLE.is_assignable_from(t) {
                // A Serializable may be read as an array, string, etc, even though it will be written as an object.
                let object = self.new_instance(t)?;
                if let Value::Obj(o) = &object {
                    let mut b = o.borrow_mut();
                    if let Some(s) = b.as_json_serializable() {
                        s.read(self, &json_data)?;
                    }
                }
                return Ok(object);
            }
        }

        if json_data.is_array() {
            // JSON array special cases.
            let t = match type_ {
                None => &r::SEQ,
                Some(t) if t == &r::OBJECT => &r::SEQ,
                Some(t) => t,
            };
            let list_kind = |class: ClassRef| -> Option<ClassRef> {
                [&r::SEQ, &r::INT_SEQ, &r::OBJECT_SET, &r::QUEUE].into_iter().find(|&base| base.is_assignable_from(class))
            };
            if let Some(base) = list_kind(t) {
                let result = if t == base { DynList::new_value(base) } else { self.new_instance(t)? };
                for child in Self::children(&json_data) {
                    let v = if base == &r::INT_SEQ { Value::Int(child.as_int()) } else { self.read_value_typed(element_type, None, Some(&child))? };
                    Self::with_list(&result, |l| l.add(v));
                }
                return Ok(result);
            }
            if r::COLLECTION.is_assignable_from(t) {
                let result = if t.is_interface() { DynList::new_value(&r::ARRAY_LIST) } else { self.new_instance(t)? };
                for child in Self::children(&json_data) {
                    let v = self.read_value_typed(element_type, None, Some(&child))?;
                    Self::with_list(&result, |l| l.add(v));
                }
                return Ok(result);
            }
            if t.is_array() {
                let component_type = t.component.unwrap();
                if element_type.is_none() {
                    element_type = Some(component_type);
                }
                let mut items = Vec::with_capacity(json_data.size().max(0) as usize);
                for child in Self::children(&json_data) {
                    items.push(self.read_value_typed(element_type, None, Some(&child))?);
                }
                // Array.set on a primitive array unboxes (a null element there throws IllegalArgumentException)
                return Ok(DynList::with_items(t, items));
            }
            return Err(SerializationException::new(format!("Unable to convert value to required type: {json_data} ({})", t.name)));
        }

        let is = |t: Option<ClassRef>, p: &'static Class, w: &'static Class| t.is_some_and(|t| t == p || t == w);

        if json_data.is_number() {
            // (NumberFormatException cannot happen for number values)
            if type_.is_none() || is(type_, &r::FLOAT_P, &r::FLOAT) {
                return Ok(Value::Float(json_data.as_float()));
            }
            if is(type_, &r::INT_P, &r::INTEGER) {
                return Ok(Value::Int(json_data.as_int()));
            }
            if is(type_, &r::LONG_P, &r::LONG) {
                return Ok(Value::Long(json_data.as_long()));
            }
            if is(type_, &r::DOUBLE_P, &r::DOUBLE) {
                return Ok(Value::Double(json_data.as_double()));
            }
            if type_ == Some(&r::STRING) {
                return Ok(json_data.as_string().as_deref().map_or(Value::Null, Value::str));
            }
            if is(type_, &r::SHORT_P, &r::SHORT) {
                return Ok(Value::Short(json_data.as_short()));
            }
            if is(type_, &r::BYTE_P, &r::BYTE) {
                return Ok(Value::Byte(json_data.as_byte()));
            }
            json_data = JsonValue::from_string(json_data.as_string().as_deref());
        }

        if json_data.is_boolean() {
            if type_.is_none() || is(type_, &r::BOOLEAN_P, &r::BOOLEAN) {
                return Ok(Value::Bool(json_data.as_boolean()));
            }
            json_data = JsonValue::from_string(json_data.as_string().as_deref());
        }

        if json_data.is_string() {
            let string = json_data.as_string().unwrap_or_default();
            if type_.is_none() || type_ == Some(&r::STRING) {
                return Ok(Value::str(&string));
            }
            let t = type_.unwrap();
            let parsed: Option<Value> = if is(type_, &r::INT_P, &r::INTEGER) {
                parse_int(&string, 10).ok().map(Value::Int)
            } else if is(type_, &r::FLOAT_P, &r::FLOAT) {
                let s = if let Some(x) = string.strip_suffix('f') {
                    x
                } else if let Some(x) = string.strip_suffix("f,") {
                    x
                } else {
                    &string
                };
                parse_float(s).ok().map(Value::Float)
            } else if is(type_, &r::LONG_P, &r::LONG) {
                parse_long(&string, 10).ok().map(Value::Long)
            } else if is(type_, &r::DOUBLE_P, &r::DOUBLE) {
                parse_double(&string).ok().map(Value::Double)
            } else if is(type_, &r::SHORT_P, &r::SHORT) {
                parse_short(&string).ok().map(Value::Short)
            } else if is(type_, &r::BYTE_P, &r::BYTE) {
                parse_byte(&string).ok().map(Value::Byte)
            } else {
                None
            };
            if let Some(v) = parsed {
                return Ok(v);
            }
            if is(type_, &r::BOOLEAN_P, &r::BOOLEAN) {
                return Ok(Value::Bool(crate::rt::java::equals_ignore_case(&string, "true")));
            }
            if is(type_, &r::CHAR_P, &r::CHARACTER) {
                let c = string.encode_utf16().next().unwrap_or_else(|| panic!("StringIndexOutOfBoundsException: index 0, length 0"));
                return Ok(Value::Char(c));
            }
            if r::ENUM.is_assignable_from(t) {
                if let Some(constants) = t.get_enum_constants() {
                    for e in constants {
                        if string == self.convert_to_string(&e) {
                            return Ok(e);
                        }
                    }
                }
            }
            if t == &r::CHAR_SEQUENCE {
                return Ok(Value::str(&string));
            }
            let target = if t.is_array() { format!("{}[]", class_name(t.component)) } else { t.name.to_string() };
            return Err(SerializationException::new(format!("Unable to convert '{json_data}' to {target}")));
        }

        Ok(Value::Null)
    }

    /// `copyFields(Object from, Object to)`
    pub fn copy_fields(&mut self, from: &Value, to: &Value) -> JResult<()> {
        self.copy_fields_finals(from, to, false)
    }

    /// Each field on the `to` object is set to the value for the field with the same name on the `from` object. The `to`
    /// object must have at least all the fields of the `from` object with the same name and type.
    /// (Like Java, both field lists come from `from`'s class.)
    pub fn copy_fields_finals(&mut self, from: &Value, to: &Value, set_finals: bool) -> JResult<()> {
        let from_class = from.get_class().unwrap_or_else(|| panic!("NullPointerException"));
        let to_fields = self.get_fields(from_class);
        let entries: Vec<(&'static str, FieldMetadata)> = self.get_fields(from_class).borrow().entries.clone();
        for (k, m) in entries {
            let to_field = to_fields.borrow().get(k).cloned();
            let from_field = m.field;
            if from_field.is_final() && !set_finals {
                continue;
            }
            let Some(to_field) = to_field else {
                return Err(SerializationException::new(format!("To object is missing field{k}")));
            };
            let v = from_field.get(from);
            to_field.field.set(to, v);
        }
        Ok(())
    }

    /// The `super.resolveClass(String)` implementation.
    pub fn resolve_class_base(&mut self, class_name: &str) -> JResult<Option<ClassRef>> {
        if let Some(t) = self.get_class(class_name) {
            return Ok(Some(t));
        }
        match Class::for_name(class_name) {
            None => Err(SerializationException::from_cause(Throwable::new("java.lang.ClassNotFoundException", Some(class_name)))),
            Some(t) => {
                let allowed = [&r::STRING, &r::LONG, &r::INTEGER, &r::SHORT, &r::BYTE, &r::BOOLEAN, &r::CHARACTER];
                if JSON_SERIALIZABLE.is_assignable_from(t) || ALLOW_SERIALIZATION.is_assignable_from(t) || allowed.contains(&t) {
                    return Ok(Some(t));
                }
                let inner = SerializationException::new(format!("Class must implement JsonSerializable or AllowSerialization: {class_name}"));
                Err(SerializationException::from_cause(inner.to_throwable()))
            }
        }
    }

    /// The `super.convertToString(Object)` implementation.
    pub fn convert_to_string_base(&self, object: &Value) -> String {
        match object {
            // (enum toString() is name() unless overridden)
            Value::Enum(..) => object.enum_name().unwrap_or_default().to_string(),
            Value::Class(c) => c.name.to_string(),
            other => other.to_java_string(),
        }
    }

    /// The `super.newInstance(Class)` implementation.
    pub fn new_instance_base(&mut self, type_: ClassRef) -> JResult<Value> {
        match type_.new_instance {
            Some(f) => Ok(f()),
            None => {
                let cause = Throwable::new("java.lang.NoSuchMethodException", Some(&format!("{}.<init>()", type_.name)));
                Err(SerializationException::with_cause(format!("Error constructing instance of class: {}", type_.name), cause))
            }
        }
    }

    /// `prettyPrint(Object object)`
    pub fn pretty_print_object(&mut self, object: &Value) -> JResult<String> {
        self.pretty_print_object_columns(object, 0)
    }

    /// `prettyPrint(String json)`
    pub fn pretty_print(&self, json: &str) -> JResult<String> {
        self.pretty_print_columns(json, 0)
    }

    /// `prettyPrint(Object object, int singleLineColumns)`
    pub fn pretty_print_object_columns(&mut self, object: &Value, single_line_columns: i32) -> JResult<String> {
        let json = self.to_json(object)?;
        self.pretty_print_columns(&json, single_line_columns)
    }

    /// `prettyPrint(String json, int singleLineColumns)`
    pub fn pretty_print_columns(&self, json: &str, single_line_columns: i32) -> JResult<String> {
        Ok(JsonReader::new().try_parse(json)?.pretty_print(self.output_type, single_line_columns))
    }

    /// `prettyPrint(Object object, PrettyPrintSettings settings)`
    pub fn pretty_print_object_settings(&mut self, object: &Value, settings: &PrettyPrintSettings) -> JResult<String> {
        let json = self.to_json(object)?;
        self.pretty_print_settings(&json, settings)
    }

    /// `prettyPrint(String json, PrettyPrintSettings settings)`
    pub fn pretty_print_settings(&self, json: &str, settings: &PrettyPrintSettings) -> JResult<String> {
        Ok(JsonReader::new().try_parse(json)?.pretty_print_settings(settings))
    }
}
