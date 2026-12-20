// port of: Mindustry-160.8/core/src/mindustry/mod/ContentParser.java

// PORT-INCOMPLETE: the field types that have no `FromJson` yet (effects, consumers, drawers, bullets as nested objects, regions…), planets/sector
// presets/teams, unit templates and controllers, `research` (tech tree nodes), `checkNullFields`, the `add` merge syntax of collections,
// `readBlockConsumers`, listeners (`ParseListener`) are only stored.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::files::fi::Fi;
use arc_core::util::log::Log;
use arc_core::util::serialization::jval::{Jformat, Jval};
use arc_core::util::serialization::json_reader::JsonReader;
use arc_core::util::serialization::json_value::JsonValue;
use arc_core::util::strings::Strings;

use crate::ctype::content::{same, ContentT};
use crate::ctype::content_type::ContentType;
use crate::mod_::class_map;
use crate::mod_::mods::LoadedMod;
use crate::mod_::parse_fields::{read_fields, FieldTable, Made, ParseCx};
use crate::vars::Vars;

/// `ContentParser.ParseListener`: called with the class name of each parsed JSON object.
pub type ParseListener = Rc<dyn Fn(&str)>;

/// A deferred read (`reads`/`postreads`): runs with the mod, file and content that were current when it was queued.
type Read = Box<dyn FnOnce(&ContentParser) -> Result<(), String>>;

/// `ContentParser`
pub struct ContentParser {
    /// `listeners`
    pub listeners: RefCell<Vec<ParseListener>>,
    /// `allowPatching`: if false, vanilla content cannot be edited.
    pub allow_patching: Cell<bool>,
    /// `allowClassResolution`
    pub allow_class_resolution: Cell<bool>,
    /// `allowAssetLoading`
    pub allow_asset_loading: Cell<bool>,
    pub current_mod: RefCell<Option<Rc<LoadedMod>>>,
    pub current_content: Cell<Option<&'static dyn ContentT>>,
    pub current_file: RefCell<Option<Fi>>,
    reads: RefCell<Vec<(Option<Rc<LoadedMod>>, Option<&'static dyn ContentT>, Option<Fi>, Read)>>,
}

impl ContentParser {
    /// `ContentParser()`
    pub fn new() -> ContentParser {
        ContentParser {
            listeners: RefCell::new(Vec::new()),
            allow_patching: Cell::new(true),
            allow_class_resolution: Cell::new(true),
            allow_asset_loading: Cell::new(true),
            current_mod: RefCell::new(None),
            current_content: Cell::new(None),
            current_file: RefCell::new(None),
            reads: RefCell::new(Vec::new()),
        }
    }

    /// `warn(String string, Object... format)`
    pub fn warn(&self, message: &str) {
        Log::warn(&message.replace('@', "@@"), &[]);
    }

    /// The `Unknown field '@' for class '@'` warning of `readFields`.
    pub fn warn_unknown_field(&self, field: &str, class: &str) {
        let prefix = self.current_content.get().and_then(|c| c.content().minfo.borrow().source_file.as_ref().map(|f| format!("[{}]: ", f.name()))).unwrap_or_default();
        Log::warn("@Unknown field '@' for class '@'", &[&prefix, &field, &class]);
    }

    /// `Reflect.get(Env.class, field)`: the bit of an `Env` constant.
    pub fn env_bit(&self, name: &str) -> Result<i32, String> {
        use crate::world::meta::env::Env;
        Ok(match name {
            "terrestrial" => Env::terrestrial,
            "space" => Env::space,
            "underwater" => Env::underwater,
            "spores" => Env::spores,
            "scorching" => Env::scorching,
            "groundOil" => Env::groundOil,
            "groundWater" => Env::groundWater,
            "oxygen" => Env::oxygen,
            "any" => Env::any,
            "none" => Env::none,
            _ => return Err(format!("ArcRuntimeException: Field not found: {name}")),
        })
    }

    fn mod_name(&self) -> Option<String> {
        self.current_mod.borrow().as_ref().map(|m| m.name.clone())
    }

    /// `locate(ContentType type, String name)`: tries the vanilla name, then the mod-prefixed one.
    pub fn locate(&self, type_: ContentType, name: &str) -> Option<&'static dyn ContentT> {
        let first = Vars::content().get_by_name(type_, Some(name));
        if first.is_some() {
            return first;
        }
        let prefixed = match self.mod_name() {
            None => name.to_string(),
            Some(m) => format!("{m}-{name}"),
        };
        Vars::content().get_by_name(type_, Some(&prefixed))
    }

    /// `find(ContentType type, String name)`
    pub fn find(&self, type_: ContentType, name: &str) -> Result<&'static dyn ContentT, String> {
        let mut c = Vars::content().get_by_name(type_, Some(name));
        if c.is_none() {
            if let Some(m) = self.mod_name() {
                c = Vars::content().get_by_name(type_, Some(&format!("{m}-{name}")));
            }
        }
        c.ok_or_else(|| format!("IllegalArgumentException: No {} found with name '{}'", type_.name(), name))
    }

    /// `read(Runnable run)`: reads the extra info of a content later, once every content name is bound.
    fn read(&self, run: impl FnOnce(&ContentParser) -> Result<(), String> + 'static) {
        self.reads.borrow_mut().push((self.current_mod.borrow().clone(), self.current_content.get(), self.current_file.borrow().clone(), Box::new(run)));
    }

    /// `finishParsing()`
    pub fn finish_parsing(&self) {
        let reads: Vec<_> = self.reads.borrow_mut().drain(..).collect();
        for (mod_, content, file, run) in reads {
            *self.current_mod.borrow_mut() = mod_;
            self.current_content.set(content);
            *self.current_file.borrow_mut() = file;
            let r = arc_core::rt::throwable::try_catch(|| run(self));
            let r = r.map_err(|t| t.get_message().unwrap_or("null").to_string());
            let err = match r {
                Ok(Ok(())) => None,
                Ok(Err(e)) => Some(e),
                Err(t) => Some(t),
            };
            if let (Some(e), Some(c)) = (err, content) {
                // don't overwrite double errors
                self.mark_error(c, &e);
            }
        }
        *self.current_mod.borrow_mut() = None;
        *self.current_file.borrow_mut() = None;
    }

    /// `readBundle(ContentType type, String name, JsonValue value)`
    fn read_bundle(&self, type_: ContentType, name: &str, value: &JsonValue) {
        let cont = if self.allow_patching.get() { self.locate(type_, name) } else { None };
        let entry_name = match cont {
            None => format!("{}.{}-{}.", type_.name(), self.mod_name().unwrap_or_default(), name),
            Some(c) => format!("{}.{}.", type_.name(), c.as_mappable().map(|m| m.name.clone()).unwrap_or_default()),
        };
        let mut bundle = arc_core::core::Core::bundle();
        while let Some(p) = bundle.get_parent() {
            bundle = p;
        }
        for (key, set) in [("name", 0), ("description", 1)] {
            if value.has(key) {
                if !arc_core::core::Core::bundle().has(&format!("{entry_name}{key}")) {
                    let text = value.get_string(key).unwrap_or_default();
                    bundle.with_properties(|p| p.put(format!("{entry_name}{key}"), text.clone()));
                    if let Some(c) = cont {
                        if let Some(u) = c.as_unlockable() {
                            if set == 0 {
                                *u.localized_name.borrow_mut() = text.clone();
                            } else {
                                *u.description.borrow_mut() = Some(text.clone());
                            }
                        }
                    }
                }
                value.remove(key);
            }
        }
    }

    /// `resolve(String base, Class<T> def, ...)` for the `Block` family.
    fn make_block(&self, type_: &str, name: &str) -> Result<Made<&'static dyn ContentT>, String> {
        self.make_named(class_map::BLOCK, type_, "Block", name)
    }

    fn make_named<T>(&self, table: &[(&str, fn(&str) -> Made<T>)], base: &str, default: &str, name: &str) -> Result<Made<T>, String> {
        let wanted = if base.is_empty() { default.to_string() } else if base.chars().next().is_some_and(|c| c.is_lowercase()) { Strings::capitalize(base) } else { base.to_string() };
        if let Some((_, f)) = table.iter().find(|(n, _)| *n == wanted) {
            return Ok(f(name));
        }
        if let Some((_, f)) = table.iter().find(|(n, _)| *n == default) {
            let file = self.current_file.borrow().as_ref().map(|f| f.path()).unwrap_or_else(|| self.mod_name().unwrap_or_default());
            self.warn(&format!("[{file}] No type '{base}' found, defaulting to type '{default}'"));
            return Ok(f(name));
        }
        Err(format!("IllegalArgumentException: Type not found: {base}"))
    }

    /// `ContentParser.parse`: parses content from a JSON file. `name` is the file name without its extension.
    pub fn parse(&self, mod_: &Rc<LoadedMod>, name: &str, json: &str, file: &Fi, type_: ContentType) -> Result<&'static dyn ContentT, String> {
        // remove extra # characters to make it valid json... apparently some people have *unquoted* # characters in their json
        let json = if file.extension() == "json" { json.replace('#', "\\#") } else { json.to_string() };

        *self.current_file.borrow_mut() = Some(file.clone());
        *self.current_mod.borrow_mut() = Some(mod_.clone());

        let text = arc_core::rt::throwable::try_catch(|| Jval::read(&json).to_string_format(Jformat::plain)).map_err(|e| format!("JsonParseException: {}", e.get_message().unwrap_or("null")))?;
        let value = arc_core::rt::throwable::try_catch(|| JsonReader::new().parse(&text)).map_err(|e| format!("SerializationException: {}", e.get_message().unwrap_or("null")))?;
        if !value.is_object() {
            return Err("SerializationException: Content JSON must be an object, not a single value.".to_string());
        }

        let located = self.allow_patching.get() && self.locate(type_, name).is_some();
        let c = self.parse_type(type_, &mod_.name, name, &value)?;
        c.content().minfo.borrow_mut().source_file = Some(file.clone());

        if !located {
            c.content().minfo.borrow_mut().mod_ = Some(mod_.clone());
        }

        *self.current_mod.borrow_mut() = None;
        *self.current_file.borrow_mut() = None;
        Ok(c)
    }

    /// `parsers.get(type).parse(mod, name, value)`
    fn parse_type(&self, type_: ContentType, mod_: &str, name: &str, value: &JsonValue) -> Result<&'static dyn ContentT, String> {
        match type_ {
            ContentType::block => {
                self.read_bundle(ContentType::block, name, value);
                let block: Made<&'static dyn ContentT>;
                if self.allow_patching.get() && self.locate(ContentType::block, name).is_some() {
                    if value.has("type") {
                        self.warn(&format!("Warning: '{}-{}' re-declares a type. This will be interpreted as a new block. If you wish to override a vanilla block, omit the 'type' section, as vanilla block `type`s cannot be changed.", mod_, name));
                        block = self.make_block(&value.get_string("type").unwrap_or_default(), &format!("{mod_}-{name}"))?;
                    } else {
                        let c = self.locate(ContentType::block, name).unwrap();
                        block = Made { obj: c, fields: crate::mod_::class_tables::fields_of(c).ok_or("ClassCastException: cannot reflect this block")? };
                    }
                } else {
                    block = self.make_block(&value.get_string_or("type", "Block").unwrap_or_default(), &format!("{mod_}-{name}"))?;
                }
                self.current_content.set(Some(block.obj));
                let (obj, fields) = (block.obj, block.fields);
                let value = value.clone();
                self.read(move |p| {
                    let cx = ParseCx { parser: p };
                    let b = crate::world::block::Block::of(obj);
                    if value.has("consumes") && value.get("consumes").is_some_and(|c| c.is_object()) {
                        p.read_block_consumers(b, &value.get("consumes").unwrap())?;
                        value.remove("consumes");
                    }
                    value.remove("type");
                    read_fields(fields, &value, &cx)?;
                    if b.size.get() > Vars::maxBlockSize {
                        return Err(format!("IllegalArgumentException: Blocks cannot be larger than {}", Vars::maxBlockSize));
                    }
                    //make block visible by default if there are requirements and no visibility set
                    if value.has("requirements") && std::ptr::eq(b.build_visibility.get(), crate::world::meta::build_visibility::BuildVisibility::hidden()) {
                        b.build_visibility.set(crate::world::meta::build_visibility::BuildVisibility::shown());
                    }
                    Ok(())
                });
                Ok(block.obj)
            }
            ContentType::item => self.simple(type_, mod_, name, value, |n| {
                let o = crate::type_::item::Item::new(n);
                Made { obj: o as &'static dyn ContentT, fields: o }
            }),
            ContentType::liquid => {
                let located = if self.allow_patching.get() { self.locate(ContentType::liquid, name) } else { None };
                let liquid: Made<&'static dyn ContentT>;
                if let Some(c) = located {
                    liquid = Made { obj: c, fields: crate::mod_::class_tables::fields_of(c).ok_or("ClassCastException: cannot reflect this liquid")? };
                    self.read_bundle(ContentType::liquid, name, value);
                } else {
                    self.read_bundle(ContentType::liquid, name, value);
                    liquid = self.make_named(class_map::LIQUID, &value.get_string_or("type", "").unwrap_or_default(), "Liquid", &format!("{mod_}-{name}"))?;
                    value.remove("type");
                }
                self.current_content.set(Some(liquid.obj));
                let (fields, value) = (liquid.fields, value.clone());
                self.read(move |p| read_fields(fields, &value, &ParseCx { parser: p }));
                Ok(liquid.obj)
            }
            ContentType::weather => {
                let located = if self.allow_patching.get() { self.locate(ContentType::weather, name) } else { None };
                let item: Made<&'static dyn ContentT>;
                if let Some(c) = located {
                    item = Made { obj: c, fields: crate::mod_::class_tables::fields_of(c).ok_or("ClassCastException: cannot reflect this weather")? };
                    self.read_bundle(ContentType::weather, name, value);
                } else {
                    self.read_bundle(ContentType::weather, name, value);
                    let type_ = value.get_string("type").ok_or("IllegalArgumentException: You are missing a \"type\". It must be added before the file can be parsed.")?;
                    item = self.make_named(class_map::WEATHER, &type_, "ParticleWeather", &format!("{mod_}-{name}"))?;
                    value.remove("type");
                }
                self.current_content.set(Some(item.obj));
                let (fields, value) = (item.fields, value.clone());
                self.read(move |p| read_fields(fields, &value, &ParseCx { parser: p }));
                Ok(item.obj)
            }
            ContentType::unit => self.parse_unit(mod_, name, value),
            ContentType::status => self.simple(type_, mod_, name, value, |n| {
                let o = crate::type_::status_effect::StatusEffect::new(n);
                Made { obj: o as &'static dyn ContentT, fields: o }
            }),
            _ => Err(format!("SerializationException: No parsers for content type '{}'", type_.name())),
        }
    }

    /// `parser(ContentType type, Func<String, T> constructor)`
    fn simple(&self, type_: ContentType, mod_: &str, name: &str, value: &JsonValue, ctor: impl FnOnce(&str) -> Made<&'static dyn ContentT>) -> Result<&'static dyn ContentT, String> {
        let item: Made<&'static dyn ContentT>;
        if self.allow_patching.get() && self.locate(type_, name).is_some() {
            let c = self.locate(type_, name).unwrap();
            item = Made { obj: c, fields: crate::mod_::class_tables::fields_of(c).ok_or("ClassCastException: cannot reflect this content")? };
            self.read_bundle(type_, name, value);
        } else {
            self.read_bundle(type_, name, value);
            item = ctor(&format!("{mod_}-{name}"));
        }
        self.current_content.set(Some(item.obj));
        let (fields, value) = (item.fields, value.clone());
        self.read(move |p| read_fields(fields, &value, &ParseCx { parser: p }));
        Ok(item.obj)
    }

    /// `markError(Content content, LoadedMod mod, Fi file, Throwable error)`
    pub fn mark_error_file(&self, content: &'static dyn ContentT, mod_: &Rc<LoadedMod>, file: &Fi, error: &str) {
        Log::err("Error loading content: @", &[&file.path()]);
        {
            let c = content.content();
            let mut minfo = c.minfo.borrow_mut();
            minfo.mod_ = Some(mod_.clone());
            minfo.source_file = Some(file.clone());
            minfo.error = Some(Self::make_error(error, file));
            minfo.base_error = Some(arc_core::rt::throwable::Throwable::new("java.lang.RuntimeException", Some(error)));
        }
        if !mod_.errored_content.borrow().iter().any(|e| same(*e, content)) {
            mod_.errored_content.borrow_mut().push(content);
        }
    }

    /// `markError(Content content, Throwable error)`
    pub fn mark_error(&self, content: &'static dyn ContentT, error: &str) {
        let (errored, mod_, file) = {
            let c = content.content();
            let minfo = c.minfo.borrow();
            (minfo.error.is_some(), minfo.mod_.clone(), minfo.source_file.clone())
        };
        if errored {
            return;
        }
        match (mod_, file) {
            (Some(m), Some(f)) => self.mark_error_file(content, &m, &f, error),
            _ => {
                Log::err("Error loading content: @", &[&error]);
                let c = content.content();
                let mut minfo = c.minfo.borrow_mut();
                minfo.error = Some(error.to_string());
                minfo.base_error = Some(arc_core::rt::throwable::Throwable::new("java.lang.RuntimeException", Some(error)));
            }
        }
    }

    /// `makeError(Throwable t, Fi file)`
    fn make_error(error: &str, file: &Fi) -> String {
        let mut out = format!("[lightgray]File: {}[]\n\n", file.name());
        for line in error.lines() {
            let line = line.replace("mindustry.", "").replace("arc.", "");
            match line.split_once(": ") {
                Some((kind, msg)) if !kind.contains(' ') && kind.ends_with("Exception") => out.push_str(&format!("[accent][[{}][] {}\n", kind.replace("Exception", ""), msg)),
                _ => out.push_str(&format!("{line}\n")),
            }
        }
        out
    }

    /// Typed lookup of a content by name for the `Content` field types (`Vars.content.getByName(ctype, prefix + name)`).
    pub fn content_by_name(&self, type_: ContentType, name: &str) -> Result<&'static dyn ContentT, String> {
        let prefix = self.mod_name().map(|m| format!("{m}-")).unwrap_or_default();
        if let Some(one) = Vars::content().get_by_name(type_, Some(&format!("{prefix}{name}"))) {
            return Ok(one);
        }
        if let Some(two) = Vars::content().get_by_name(type_, Some(name)) {
            return Ok(two);
        }
        Err(format!("IllegalArgumentException: No {} found with name '{}'.\nMake sure '{}' is spelled correctly, and that it really exists!\nThis may also occur because its file failed to parse.", type_.name(), name, name))
    }
}

impl Default for ContentParser {
    fn default() -> Self {
        Self::new()
    }
}

#[allow(dead_code)]
fn _unused(_: &dyn FieldTable) {}

impl ContentParser {
    /// `readBlockConsumers(Block block, JsonValue value)`
    pub fn read_block_consumers(&self, block: &crate::world::block::Block, value: &JsonValue) -> Result<(), String> {
        use crate::type_::item_stack::ItemStack;
        use crate::type_::liquid_stack::LiquidStack;
        use crate::world::consumers::*;
        use crate::mod_::parse_fields::FromJson;
        use std::any::TypeId;

        let cx = ParseCx { parser: self };
        let mut child_opt = value.child();
        while let Some(child) = child_opt {
            let name = child.name().unwrap_or_default();
            match name.as_str() {
                "remove" => {
                    let values: Vec<String> = if child.is_string() { vec![child.as_string().unwrap_or_default()] } else { child.as_string_array().into_iter().flatten().collect() };
                    for type_ in values {
                        if type_ == "all" {
                            block.remove_consumers(|_| true);
                        } else {
                            let wanted: Option<TypeId> = match Strings::capitalize(&type_).as_str() {
                                "Items" => Some(TypeId::of::<consume_items::ConsumeItems>()),
                                "Liquid" => Some(TypeId::of::<consume_liquid::ConsumeLiquid>()),
                                "Liquids" => Some(TypeId::of::<consume_liquids::ConsumeLiquids>()),
                                "Power" => Some(TypeId::of::<consume_power::ConsumePower>()),
                                "Coolant" => Some(TypeId::of::<consume_coolant::ConsumeCoolant>()),
                                "ItemCharged" => Some(TypeId::of::<consume_item_charged::ConsumeItemCharged>()),
                                "ItemFlammable" => Some(TypeId::of::<consume_item_flammable::ConsumeItemFlammable>()),
                                "ItemRadioactive" => Some(TypeId::of::<consume_item_radioactive::ConsumeItemRadioactive>()),
                                "ItemExplosive" => Some(TypeId::of::<consume_item_explosive::ConsumeItemExplosive>()),
                                "ItemList" => Some(TypeId::of::<consume_item_list::ConsumeItemList>()),
                                "ItemExplode" => Some(TypeId::of::<consume_item_explode::ConsumeItemExplode>()),
                                "LiquidFlammable" => Some(TypeId::of::<consume_liquid_flammable::ConsumeLiquidFlammable>()),
                                _ => None,
                            };
                            match wanted {
                                Some(t) => block.remove_consumers(|c| c.as_any().type_id() == t),
                                None => self.warn(&format!("Unknown consumer type '{}' (Class: Consume{}) in consume: remove.", type_, Strings::capitalize(&type_))),
                            }
                        }
                    }
                }
                "item" => {
                    let item = self.find(ContentType::item, &child.as_string().unwrap_or_default())?;
                    block.consume_item(item.find_class::<crate::type_::item::Item>().expect("ClassCastException"));
                }
                "itemCharged" | "itemFlammable" | "itemRadioactive" | "itemExplosive" | "itemExplode" | "itemList" | "liquidFlammable" | "coolant" => {
                    let (c, fields): (&'static dyn consume::ConsumeT, &'static dyn FieldTable) = match name.as_str() {
                        "itemCharged" => {
                            let c = consume_item_charged::ConsumeItemCharged::new_default();
                            (c, c)
                        }
                        "itemFlammable" => {
                            let c = consume_item_flammable::ConsumeItemFlammable::new_default();
                            (c, c)
                        }
                        "itemRadioactive" => {
                            let c = consume_item_radioactive::ConsumeItemRadioactive::new_default();
                            (c, c)
                        }
                        "itemExplosive" => {
                            let c = consume_item_explosive::ConsumeItemExplosive::new_default();
                            (c, c)
                        }
                        "itemExplode" => {
                            let c = consume_item_explode::ConsumeItemExplode::new_default();
                            (c, c)
                        }
                        "itemList" => {
                            let c = consume_item_list::ConsumeItemList::new_default();
                            (c, c)
                        }
                        "liquidFlammable" => {
                            let c = consume_liquid_flammable::ConsumeLiquidFlammable::new_default();
                            (c, c)
                        }
                        _ => {
                            let c = consume_coolant::ConsumeCoolant::new_default();
                            (c, c)
                        }
                    };
                    if child.is_object() {
                        read_fields(fields, &child, &cx)?;
                    } else if child.is_number() {
                        // `ConsumeCoolant: 0.2`-style shorthand is not Java; keep the default instance
                    }
                    block.consume_dyn(c);
                }
                "items" | "itemsBoost" => {
                    let items = if child.is_array() {
                        Vec::<ItemStack>::from_json(&child, &cx)?
                    } else if child.is_string() {
                        vec![ItemStack::from_json(&child, &cx)?]
                    } else {
                        let items_v = child.get("items").ok_or("SerializationException: ConsumeItems needs 'items'")?;
                        Vec::<ItemStack>::from_json(&items_v, &cx)?
                    };
                    let c = block.consume_items(items);
                    if name == "itemsBoost" {
                        (c as &'static dyn consume::ConsumeT).boost();
                    }
                }
                "liquid" => {
                    let ls = LiquidStack::from_json(&child, &cx)?;
                    block.consume_liquid(ls.liquid, ls.amount);
                }
                "liquids" | "liquidsBoost" => {
                    let list = if child.is_array() {
                        Vec::<LiquidStack>::from_json(&child, &cx)?
                    } else {
                        let v = child.get("liquids").ok_or("SerializationException: ConsumeLiquids needs 'liquids'")?;
                        Vec::<LiquidStack>::from_json(&v, &cx)?
                    };
                    let c = block.consume_liquids(list);
                    if name == "liquidsBoost" {
                        (c as &'static dyn consume::ConsumeT).boost();
                    }
                }
                "power" => {
                    if child.is_number() {
                        block.consume_power(child.as_float());
                    } else {
                        let usage = child.get_float_or("usage", 0.0);
                        let capacity = child.get_float_or("capacity", 0.0);
                        let buffered = child.get_boolean_or("buffered", false);
                        block.consume(consume::leak(consume_power::ConsumePower::new(usage, capacity, buffered)));
                    }
                }
                "powerBuffered" => {
                    block.consume_power_buffered(child.as_float());
                }
                _ => return Err(format!("IllegalArgumentException: Unknown consumption type: '{}' for block '{}'.", name, block.name)),
            }
            child_opt = child.next();
        }
        value.remove("consumes");
        Ok(())
    }
}

/// `ContentParser.UnitReq`: the `requirements` of a unit (`{block, requirements, previous, time}`).
struct UnitReq {
    block: &'static dyn crate::world::block::BlockT,
    requirements: Vec<crate::type_::item_stack::ItemStack>,
    previous: Option<&'static dyn crate::type_::unit_type::UnitTypeT>,
    time: f32,
}

impl crate::mod_::parse_fields::FromJson for UnitReq {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<UnitReq, String> {
        let block = <&'static dyn crate::world::block::BlockT>::from_json(&v.get("block").ok_or("SerializationException: requirements need a 'block'")?, cx)?;
        let requirements = match v.get("requirements") {
            Some(r) => Vec::<crate::type_::item_stack::ItemStack>::from_json(&r, cx)?,
            None => Vec::new(),
        };
        let previous = match v.get("previous") {
            Some(p) if !p.is_null() => Some(<&'static dyn crate::type_::unit_type::UnitTypeT>::from_json(&p, cx)?),
            _ => None,
        };
        let time = v.get("time").map_or(60.0 * 10.0, |t| t.as_float());
        Ok(UnitReq { block, requirements, previous, time })
    }
}

impl ContentParser {
    /// `unitType(JsonValue value)`
    fn unit_type_constructor(&self, value: Option<&JsonValue>) -> Result<crate::gen_::entity_mapping::EntityProv, String> {
        use crate::gen_::*;
        let Some(value) = value else { return Ok(|| unit_entity::UnitEntity::create() as std::rc::Rc<dyn Entityc>) };
        let s = value.as_string().unwrap_or_default();
        Ok(match s.as_str() {
            "flying" => || unit_entity::UnitEntity::create() as std::rc::Rc<dyn Entityc>,
            "mech" => || mech_unit::MechUnit::create() as std::rc::Rc<dyn Entityc>,
            "legs" => || legs_unit::LegsUnit::create() as std::rc::Rc<dyn Entityc>,
            "naval" => || unit_water_move::UnitWaterMove::create() as std::rc::Rc<dyn Entityc>,
            "payload" => || payload_unit::PayloadUnit::create() as std::rc::Rc<dyn Entityc>,
            "missile" => || timed_kill_unit::TimedKillUnit::create() as std::rc::Rc<dyn Entityc>,
            "tank" => || tank_unit::TankUnit::create() as std::rc::Rc<dyn Entityc>,
            "hover" => || elevation_move_unit::ElevationMoveUnit::create() as std::rc::Rc<dyn Entityc>,
            "tether" => || building_tether_payload_unit::BuildingTetherPayloadUnit::create() as std::rc::Rc<dyn Entityc>,
            "crawl" => || crawl_unit::CrawlUnit::create() as std::rc::Rc<dyn Entityc>,
            _ => return Err(format!("IllegalArgumentException: Invalid unit type: '{s}'. Must be 'flying/mech/legs/naval/payload/missile/tether/crawl'.")),
        })
    }

    /// `resolveController(String type)`
    fn resolve_controller(&self, type_: &str) -> Result<fn() -> std::rc::Rc<dyn crate::entities::units::unit_controller::UnitController>, String> {
        let wanted = if type_.chars().next().is_some_and(|c| c.is_lowercase()) { Strings::capitalize(type_) } else { type_.to_string() };
        if let Some((_, f)) = class_map::AI.iter().find(|(n, _)| *n == wanted) {
            return Ok(*f);
        }
        if !type_.is_empty() {
            self.warn(&format!("No type '{type_}' found, defaulting to type 'FlyingAI'"));
        }
        Ok(class_map::AI.iter().find(|(n, _)| *n == "FlyingAI").ok_or("FlyingAI missing")?.1)
    }

    /// `parsers.get(ContentType.unit)`
    fn parse_unit(&self, mod_: &str, name: &str, value: &JsonValue) -> Result<&'static dyn ContentT, String> {
        use crate::mod_::parse_fields::FromJson;
        use crate::type_::unit_type::UnitType;

        self.read_bundle(ContentType::unit, name, value);

        let unit: Made<&'static dyn ContentT>;
        if !self.allow_patching.get() || self.locate(ContentType::unit, name).is_none() {
            unit = self.make_named(class_map::UNIT, &value.get_string_or("template", "").unwrap_or_default(), "UnitType", &format!("{mod_}-{name}"))?;

            if value.has("template") {
                value.remove("template");
            }

            let type_val = value.get("type");
            let ut = UnitType::of(unit.obj);
            if ut.constructor.get().is_none() || type_val.is_some() {
                if let Some(t) = &type_val {
                    if !t.is_string() {
                        return Err(format!("RuntimeException: Unit '{name}' has an incorrect type. Types must be strings."));
                    }
                }
                ut.constructor.set(Some(self.unit_type_constructor(type_val.as_ref())?));
            }
        } else {
            let c = self.locate(ContentType::unit, name).unwrap();
            unit = Made { obj: c, fields: crate::mod_::class_tables::fields_of(c).ok_or("ClassCastException: cannot reflect this unit")? };
        }

        self.current_content.set(Some(unit.obj));
        let (obj, fields, value) = (unit.obj, unit.fields, value.clone());
        self.read(move |p| {
            let cx = ParseCx { parser: p };
            let ut = UnitType::of(obj);
            // `unit.beforeParse()`
            *ut.total_requirements.borrow_mut() = None;
            *ut.cached_requirements.borrow_mut() = None;
            *ut.first_requirements.borrow_mut() = None;

            //add reconstructor type
            if value.has("requirements") {
                let rec = value.get("requirements").unwrap();
                value.remove("requirements");

                let req = UnitReq::from_json(&rec, &cx)?;

                if let Some(r) = req.block.as_any().downcast_ref::<crate::world::blocks::units::reconstructor::Reconstructor>() {
                    if let Some(prev) = req.previous {
                        r.upgrades.borrow_mut().push(vec![prev, ut.this()]);
                    }
                } else if let Some(f) = req.block.as_any().downcast_ref::<crate::world::blocks::units::unit_factory::UnitFactory>() {
                    f.plans.borrow_mut().push(crate::world::blocks::units::unit_factory::UnitPlan::new(ut.this(), req.time, req.requirements));
                } else {
                    return Err("IllegalArgumentException: Missing a valid 'block' in 'requirements'".to_string());
                }
            }

            if value.has("controller") || value.has("aiController") {
                let t = value.get_string_or("controller", value.get_string_or("aiController", "").as_deref()).unwrap_or_default();
                let make = p.resolve_controller(&t)?;
                *ut.ai_controller.borrow_mut() = std::rc::Rc::new(move |_| make());
                value.remove("controller");
            }

            if value.has("defaultController") {
                let make = p.resolve_controller(&value.get_string("defaultController").unwrap_or_default())?;
                *ut.controller.borrow_mut() = std::rc::Rc::new(move |_, _| make());
                value.remove("defaultController");
            }

            //read extra default waves
            if value.has("waves") {
                let waves = value.get("waves").unwrap();
                value.remove("waves");
                let mut groups = Vec::new();
                let mut c = waves.child();
                while let Some(e) = c {
                    let mut g = crate::game::spawn_group::SpawnGroup::new_default();
                    arc_core::util::serialization::json::JsonSerializable::read(&mut g, crate::io::json_io::JsonIO::json(), &e).map_err(|e| format!("SerializationException: {e:?}"))?;
                    g.type_ = Some(ut.this());
                    groups.push(g);
                    c = e.next();
                }
                for g in groups {
                    Vars::waves().get().add(g);
                }
            }

            value.remove("type");
            read_fields(fields, &value, &cx)
        });

        Ok(unit.obj)
    }
}
