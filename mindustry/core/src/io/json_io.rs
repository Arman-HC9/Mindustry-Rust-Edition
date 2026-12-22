// port of: Mindustry-160.8/core/src/mindustry/io/JsonIO.java


use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::rt::global::Global;
use arc_core::rt::reflect::{Class, ClassOf, FromValue, HasClass, ToValue, Value};
use arc_core::util::serialization::base_json_writer::JsonPrimitive;
use arc_core::util::serialization::json::{JResult, Json, JsonHooks, Serializer};
use arc_core::util::serialization::json_reader::JsonReader;
use arc_core::util::serialization::json_value::JsonValue;

use crate::audio::music_container::MusicContainer;
use crate::content::items::Items;
use crate::ctype::content::{ContentRef, MAPPABLE_CONTENT_CLASS};
use crate::ctype::content_type::ContentType;
use crate::ctype::mappable_content::mappable;
use crate::game::rules::Rules;
use crate::game::team::Team;
use crate::type_::item::Item;
use crate::type_::item_stack::ItemStack;
use crate::vars::Vars;

type ClassRef = &'static Class;

/// The name of a `MappableContent` value (`value instanceof MappableContent c`).
fn mappable_name(value: &Value) -> Option<String> {
    let class = value.get_class()?;
    if !MAPPABLE_CONTENT_CLASS.is_assignable_from(class) {
        return None;
    }
    Some(mappable(ContentRef::get(value)).name.clone())
}

/// The overridden methods of `JsonIO.json` (`new Json(){ ... }`).
struct JsonIoHooks;

impl JsonHooks for JsonIoHooks {
    fn write_value(&self, json: &mut Json, value: &Value, known_type: Option<ClassRef>, element_type: Option<ClassRef>) -> JResult<()> {
        match mappable_name(value) {
            Some(name) => json.writer_value(JsonPrimitive::Str(name)),
            None => json.write_value_base(value, known_type, element_type),
        }
    }

    fn convert_to_string(&self, json: &Json, object: &Value) -> String {
        match mappable_name(object) {
            Some(name) => name,
            None => json.convert_to_string_base(object),
        }
    }
}

/// A serializer from two functions (the anonymous `Serializer` classes).
struct FnSerializer {
    write: fn(&mut Json, &Value) -> JResult<()>,
    read: fn(&mut Json, &JsonValue) -> JResult<Value>,
}

impl Serializer for FnSerializer {
    fn write(&self, json: &mut Json, object: &Value, _known_type: Option<ClassRef>) -> JResult<()> {
        (self.write)(json, object)
    }

    fn read(&self, json: &mut Json, json_data: &JsonValue, _type: Option<ClassRef>) -> JResult<Value> {
        (self.read)(json, json_data)
    }
}

fn item_read(_json: &mut Json, json_data: &JsonValue) -> JResult<Value> {
    let Some(name) = json_data.as_string() else { return Ok(Items::copper().to_value()) };
    let i = Vars::content().get_by_name(ContentType::item, Some(&name)).and_then(|c| c.find_class::<Item>());
    Ok(i.unwrap_or(Items::copper()).to_value())
}

static JSON: Global<Json> = Global::lazy(build_json);

/// A `Json` configured like `JsonIO.json` (the static is `JsonIO::json()`; `Settings.setJson(JsonIO.json)` gets its own copy,
/// as a `Json` is not shared in the port).
fn build_json() -> Json {
    let mut json = Json::new();
    json.set_hooks(Rc::new(JsonIoHooks));

    json.set_element_type(Rules::class(), "loadout", Some(ItemStack::class())).expect("Rules.loadout");
    json.set_element_type(Rules::class(), "spawns", Some(<crate::game::spawn_group::SpawnGroup as ClassOf>::CLASS)).expect("Rules.spawns");

    json.set_serializer(
        MusicContainer::class(),
        Rc::new(FnSerializer {
            write: |json, object| json.write_value(&Value::str(&MusicContainer::from_value(object).name)),
            read: |_json, json_data| {
                let name = if json_data.is_string() { json_data.as_string().unwrap_or_default() } else { String::new() };
                Ok(MusicContainer::new(&name).to_value())
            },
        }),
    );

    json.set_serializer(
        <Color as ClassOf>::CLASS,
        Rc::new(FnSerializer {
            write: |json, object| json.write_value(&Value::str(&Color::from_value(object).to_string())),
            read: |json, json_data| {
                if json_data.is_string() {
                    return Ok(Color::value_of(&json_data.as_string().unwrap_or_default()).to_value());
                }
                let out = Color::new().to_value();
                json.read_fields(&out, json_data)?;
                Ok(out)
            },
        }),
    );

    json.set_serializer(
        <&'static Item as ClassOf>::CLASS,
        Rc::new(FnSerializer {
            write: |json, object| json.write_value(&Value::str(&mappable(ContentRef::get(object)).name)),
            read: item_read,
        }),
    );

    json.set_serializer(
        <&'static Team as ClassOf>::CLASS,
        Rc::new(FnSerializer {
            write: |json, object| json.write_value(&Value::Int(<&'static Team>::from_value(object).id)),
            read: |_json, json_data| Ok(Team::get(json_data.as_int()).to_value()),
        }),
    );

    json.set_serializer(
        ItemStack::class(),
        Rc::new(FnSerializer {
            write: |json, object| {
                let stack = ItemStack::from_value(object);
                json.write_object_start()?;
                json.write_value_named("item", &stack.item.to_value())?;
                json.write_value_named("amount", &Value::Int(stack.amount))?;
                json.write_object_end()
            },
            read: |json, json_data| {
                let item = item_read(json, &json_data.get("item").expect("NullPointerException: item"))?;
                let amount = json_data.get("amount").map(|v| v.as_int()).unwrap_or_else(|| panic!("IllegalArgumentException: Named value not found: amount"));
                Ok(ItemStack::new(<&'static Item>::from_value(&item), amount).to_value())
            },
        }),
    );

    // the content serializers: written by name, read by name with the Java fallbacks
    fn name_of(object: &Value) -> String {
        mappable(ContentRef::get(object)).name.clone()
    }
    json.set_serializer(
        <&'static crate::world::block::Block as ClassOf>::CLASS,
        Rc::new(FnSerializer {
            write: |json, object| json.write_value(&Value::str(&name_of(object))),
            read: |_json, json_data| {
                let name = json_data.as_string().unwrap_or_default();
                let mut b = Vars::content().get_by_name(ContentType::block, Some(&name));
                if b.is_none() {
                    // `SaveVersion.fallback` (legacy block names)
                    b = Vars::content().get_by_name(ContentType::block, Some(crate::io::save_file_reader::SaveFileReader::fallback(&name)));
                }
                let b = b.unwrap_or_else(|| crate::content::blocks::Blocks::air() as &'static dyn crate::ctype::content::ContentT);
                Ok(Value::obj(ContentRef { class: <&'static crate::world::block::Block as ClassOf>::CLASS, content: b }))
            },
        }),
    );
    json.set_serializer(
        &crate::type_::sector::SECTOR_CLASS,
        Rc::new(FnSerializer {
            write: |json, object| match object {
                Value::Null => json.write_value(&Value::Null),
                _ => {
                    let s = crate::type_::sector::RulesSector::from_value(object);
                    let s = s.0.expect("sector");
                    json.write_value(&Value::str(&format!("{}-{}", s.planet.name, s.id)))
                }
            },
            read: |_json, json_data| {
                let name = json_data.as_string().unwrap_or_default();
                let idx = name.rfind('-').expect("StringIndexOutOfBoundsException");
                let planet = Vars::content().get_by_name(ContentType::planet, Some(&name[..idx])).and_then(|c| c.find_class::<crate::type_::planet::Planet>()).expect("NullPointerException: planet");
                let sector = planet.sectors.borrow()[name[idx + 1..].parse::<usize>().expect("NumberFormatException")].clone();
                Ok(Value::obj(crate::type_::sector::SectorValue(sector)))
            },
        }),
    );
    json.set_serializer(
        <&'static crate::type_::planet::Planet as ClassOf>::CLASS,
        Rc::new(FnSerializer {
            write: |json, object| json.write_value(&Value::str(&name_of(object))),
            read: |_json, json_data| {
                let Some(name) = json_data.as_string() else { return Ok(Value::Null) };
                let p = Vars::content().get_by_name(ContentType::planet, Some(&name)).unwrap_or(crate::content::planets::Planets::serpulo());
                Ok(Value::obj(ContentRef { class: <&'static crate::type_::planet::Planet as ClassOf>::CLASS, content: p }))
            },
        }),
    );
    json.set_serializer(
        <&'static crate::type_::unit_type::UnitType as ClassOf>::CLASS,
        Rc::new(FnSerializer {
            write: |json, object| json.write_value(&Value::str(&name_of(object))),
            read: |_json, json_data| {
                let ty = json_data.as_string().and_then(|n| Vars::content().get_by_name(ContentType::unit, Some(&n)));
                let ty = ty.unwrap_or(crate::content::unit_types::UnitTypes::dagger() as &'static dyn crate::ctype::content::ContentT);
                Ok(Value::obj(ContentRef { class: <&'static crate::type_::unit_type::UnitType as ClassOf>::CLASS, content: ty }))
            },
        }),
    );
    json.set_serializer(
        <&'static dyn crate::type_::weather_class::WeatherT as ClassOf>::CLASS,
        Rc::new(FnSerializer {
            write: |json, object| json.write_value(&Value::str(&name_of(object))),
            read: |_json, json_data| match json_data.as_string().and_then(|n| Vars::content().get_by_name(ContentType::weather, Some(&n))) {
                Some(w) => Ok(Value::obj(ContentRef { class: <&'static dyn crate::type_::weather_class::WeatherT as ClassOf>::CLASS, content: w })),
                None => Ok(Value::Null),
            },
        }),
    );
    json.set_serializer(
        <&'static crate::type_::sector_preset::SectorPreset as ClassOf>::CLASS,
        Rc::new(FnSerializer {
            write: |json, object| json.write_value(&Value::str(&name_of(object))),
            read: |_json, json_data| match json_data.as_string().and_then(|n| Vars::content().get_by_name(ContentType::sector, Some(&n))) {
                Some(s) => Ok(Value::obj(ContentRef { class: <&'static crate::type_::sector_preset::SectorPreset as ClassOf>::CLASS, content: s })),
                None => Ok(Value::Null),
            },
        }),
    );
    json.set_serializer(
        &crate::ctype::content::UNLOCKABLE_CONTENT_CLASS,
        Rc::new(FnSerializer {
            write: |json, object| {
                if object.is_null() {
                    return json.write_value(&Value::Null);
                }
                json.write_value(&Value::str(&name_of(object)))
            },
            read: |_json, json_data| {
                if json_data.is_null() {
                    return Ok(Value::Null);
                }
                let c = json_data.as_string().and_then(|n| Vars::content().by_name(&n));
                match c {
                    Some(c) if c.as_unlockable().is_some() => Ok(Value::obj(ContentRef { class: &crate::ctype::content::UNLOCKABLE_CONTENT_CLASS, content: c })),
                    _ => Ok(Value::Null),
                }
            },
        }),
    );

    json.set_serializer(
        &crate::game::map_objectives::MAP_OBJECTIVES_CLASS,
        Rc::new(FnSerializer {
            write: |json, object| {
                let exec = <crate::game::map_objectives::MapObjectives as FromValue>::from_value(object);
                crate::game::map_objectives::objectives_serializer_write(json, &exec)
            },
            read: |json, json_data| crate::game::map_objectives::objectives_serializer_read(json, json_data).map(|e| e.to_value()),
        }),
    );
    // `MapObjectives`' static initializer: the class tags of the objectives and markers
    crate::game::map_objectives::MapObjectives::register_types(&mut json);

    json
}

/// `JsonIO`
pub struct JsonIO;

impl JsonIO {
    /// A new `Json` configured like `JsonIO.json`.
    pub fn new_json() -> Json {
        build_json()
    }

    /// `json`
    pub fn json() -> &'static mut Json {
        JSON.get()
    }


    /// The class tag of a filter in JSON: `Strings.camelize(simpleName.replace("Filter", ""))`.
    fn filter_tag(class_name: &str) -> String {
        arc_core::util::strings::Strings::camelize(&class_name.replace("Filter", ""))
    }

    /// `JsonIO.read(Seq.class, str)` for a list of `GenerateFilter`: panics like `Json.fromJson` on invalid input.
    pub fn read_filters(string: &str) -> Vec<std::rc::Rc<dyn crate::maps::filters::generate_filter::GenerateFilterT>> {
        let string = string.replace("io.anuke.", "");
        let root = JsonReader::new().parse(&string);
        let mut out = Vec::new();
        if root.is_object() {
            // (`{}`: a Seq read from an object has no entries)
            return out;
        }
        if !root.is_array() {
            panic!("SerializationException: Unable to read a list of filters");
        }
        let providers = crate::maps::maps::Maps::all_filter_types();
        for element in root.iter() {
            let Some(tag) = element.get_string("class") else { panic!("SerializationException: Unable to find a class tag for a filter") };
            // (a class tag, or a full class name of the old maps: `mindustry.maps.filters.ScatterFilter`)
            let simple = tag.rsplit(['.', '$']).next().unwrap_or(&tag).to_string();
            let Some(filter) = providers.iter().map(|p| p()).find(|f| Self::filter_tag(f.class_name()) == tag || (tag.contains('.') && f.class_name() == simple)) else {
                panic!("SerializationException: Class not found: {tag}")
            };
            for field in element.iter() {
                let Some(name) = field.name() else { continue };
                match name.as_str() {
                    "class" => {}
                    "seed" => filter.filter().seed.set(field.as_int()),
                    // (`setIgnoreUnknownFields`)
                    _ => {
                        filter.set_json_field(&name, &field);
                    }
                }
            }
            out.push(filter);
        }
        out
    }

    /// `write(Object object)` for a list of `GenerateFilter` (`class` tag, then the fields that differ from a default instance).
    pub fn write_filters(filters: &[std::rc::Rc<dyn crate::maps::filters::generate_filter::GenerateFilterT>]) -> String {
        use crate::maps::filters::generate_filter::FilterField;
        use arc_core::util::serialization::base_json_writer::{BaseJsonWriter, JsonPrimitive};
        use arc_core::util::serialization::json_writer::{JsonWriter, OutputType};
        let providers = crate::maps::maps::Maps::all_filter_types();
        let mut w = JsonWriter::new(Vec::<u8>::new());
        w.set_output_type(OutputType::minimal);
        let run = |w: &mut JsonWriter<Vec<u8>>| -> std::io::Result<()> {
            w.array()?;
            for filter in filters {
                let tag = Self::filter_tag(filter.class_name());
                let default = providers.iter().map(|p| p()).find(|f| f.class_name() == filter.class_name());
                w.object()?;
                w.set("class", JsonPrimitive::Str(tag))?;
                let seed = filter.filter().seed.get();
                if seed != 0 {
                    w.set("seed", JsonPrimitive::Int(seed))?;
                }
                let defaults = default.map(|d| d.json_fields()).unwrap_or_default();
                for (i, (name, value)) in filter.json_fields().into_iter().enumerate() {
                    if defaults.get(i).is_some_and(|(_, d)| d.same_value(&value)) {
                        continue;
                    }
                    let v = match value {
                        FilterField::Float(f) => JsonPrimitive::Float(f),
                        FilterField::Int(i) => JsonPrimitive::Int(i),
                        FilterField::Bool(b) => JsonPrimitive::Bool(b),
                        FilterField::Str(Some(s)) => JsonPrimitive::Str(s),
                        FilterField::Str(None) => JsonPrimitive::Null,
                        FilterField::Block(b) => JsonPrimitive::Str(mappable(b as &dyn crate::ctype::content::ContentT).name.clone()),
                    };
                    w.set(name, v)?;
                }
                w.pop()?;
            }
            w.pop()
        };
        run(&mut w).unwrap_or_else(|e| panic!("SerializationException: {e}"));
        String::from_utf8(w.into_inner()).unwrap_or_default()
    }

    /// `write(Object object)`
    pub fn write(object: &Value) -> String {
        let class = object.get_class();
        Self::json().to_json_known(object, class).unwrap_or_else(|e| panic!("{e}"))
    }

    /// `writeBytes(Object value, Class<?> elementType, DataOutputStream output)`
    pub fn write_bytes(value: &Value, element_type: ClassRef, output: &mut dyn arc_core::rt::jio::DataOutput) -> std::io::Result<()> {
        use std::cell::RefCell;
        use std::io::Write;
        use std::rc::Rc;
        struct Shared(Rc<RefCell<Vec<u8>>>);
        impl Write for Shared {
            fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
                self.0.borrow_mut().extend_from_slice(b);
                Ok(b.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let buf = Rc::new(RefCell::new(Vec::new()));
        let json = Self::json();
        json.set_writer(Box::new(arc_core::util::serialization::ub_json_writer::UBJsonWriter::new(Shared(buf.clone()))));
        let actual = value.get_class();
        let result = json.write_value_typed(value, actual, Some(element_type));
        json.take_writer();
        result.map_err(|e| std::io::Error::other(e.to_string()))?;
        let bytes = buf.borrow().clone();
        output.write_bytes(&bytes)
    }

    /// `readBytes(Class<T> type, Class<?> elementType, DataInputStream input)`
    pub fn read_bytes(type_: ClassRef, element_type: ClassRef, input: &mut dyn arc_core::rt::jio::DataInput) -> std::io::Result<Value> {
        let mut src = crate::game::map_markers::OneByte { input, byte: [0], has: false };
        let value = arc_core::util::serialization::ub_json_reader::UBJsonReader::new().parse_without_closing(&mut src)?;
        Self::json().read_value_typed(Some(type_), Some(element_type), Some(&value)).map_err(|e| std::io::Error::other(e.to_string()))
    }

    /// `copy(T object, T dest)`
    pub fn copy_into(object: &Value, dest: &Value) {
        Self::json().copy_fields(object, dest).unwrap_or_else(|e| panic!("{e}"));
    }

    /// `copy(T object)`
    pub fn copy(object: &Value) -> Value {
        let s = Self::write(object);
        Self::read(object.get_class().expect("NullPointerException"), &s)
    }

    /// `read(Class<T> type, String string)`
    pub fn read(type_: ClassRef, string: &str) -> Value {
        Self::json().from_json(Some(type_), &string.replace("io.anuke.", "")).unwrap_or_else(|e| panic!("{e}"))
    }

    /// `read(T base, String string)`
    pub fn read_into(base: &Value, string: &str) {
        let data = JsonReader::new().parse(&string.replace("io.anuke.", ""));
        Self::json().read_fields(base, &data).unwrap_or_else(|e| panic!("{e}"));
    }

    /// `print(String in)`
    pub fn print(in_: &str) -> String {
        Self::json().pretty_print(in_).unwrap_or_else(|e| panic!("{e}"))
    }

    /// `classTag(String tag, Class<?> type)`
    pub fn class_tag(tag: &str, type_: ClassRef) {
        Self::json().add_class_tag(tag, type_);
    }
}
