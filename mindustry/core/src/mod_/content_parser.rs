// port of: Mindustry-160.8/core/src/mindustry/mod/ContentParser.java

// PORT-INCOMPLETE: the field types that have no `FromJson` yet (effects, consumers, drawers, bullets as nested objects, regions…), planets/sector
// presets/teams, unit templates and controllers, `research` (tech tree nodes), `checkNullFields`, the `add` merge syntax of collections,
// `readBlockConsumers`, listeners (`ParseListener`) are only stored.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::files::fi::Fi;
use arc_core::graphics::color::Color;
use arc_core::util::log::Log;
use arc_core::util::serialization::jval::{Jformat, Jval};
use arc_core::util::serialization::json_reader::JsonReader;
use arc_core::util::serialization::json_value::JsonValue;
use arc_core::util::strings::Strings;
use arc_ext_g3d::math::geom::mat3_d::Mat3D;

use crate::ctype::content::{same, ContentExt, ContentT};
use crate::ctype::content_type::ContentType;
use crate::graphics::g3d::generic_mesh::GenericMesh;
use crate::graphics::g3d::hex_sky_mesh::HexSkyMesh;
use crate::graphics::g3d::mat_mesh::MatMesh;
use crate::graphics::g3d::multi_mesh::MultiMesh;
use crate::graphics::g3d::noise_mesh::NoiseMesh;
use crate::graphics::g3d::shader_sphere_mesh::ShaderSphereMesh;
use crate::graphics::g3d::sun_mesh::SunMesh;
use crate::graphics::shaders::Shaders;
use crate::mod_::class_map;
use crate::mod_::mods::LoadedMod;
use crate::mod_::parse_fields::{read_fields, FieldTable, FromJson, Made, ParseCx};
use crate::type_::planet::Planet;
use crate::vars::Vars;

/// `ContentParser.ParseListener`: called with the class name of each parsed JSON object.
pub type ParseListener = Rc<dyn Fn(&str)>;

/// What happens while a value is parsed for a data patch: Java overrides `warnContext` and adds a `ParseListener`; the port collects the
/// events and `DataPatcher` handles them right after the read, in order.
pub enum ParseEvent {
    /// A warning, with the content that was being parsed.
    Warning(Option<&'static dyn ContentT>, String),
    Created(crate::mod_::patch_fields::Created),
}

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
    /// The collected events, when `DataPatcher` listens.
    pub events: RefCell<Option<Vec<ParseEvent>>>,
    reads: RefCell<Vec<(Option<Rc<LoadedMod>>, Option<&'static dyn ContentT>, Option<Fi>, Read)>>,
    postreads: RefCell<Vec<(Option<Rc<LoadedMod>>, Option<&'static dyn ContentT>, Option<Fi>, Read)>>,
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
            events: RefCell::new(None),
            reads: RefCell::new(Vec::new()),
            postreads: RefCell::new(Vec::new()),
        }
    }

    /// `warn(String string, Object... format)`
    pub fn warn(&self, message: &str) {
        if let Some(events) = self.events.borrow_mut().as_mut() {
            events.push(ParseEvent::Warning(self.current_content.get(), message.to_string()));
            return;
        }
        Log::warn(&message.replace('@', "@@"), &[]);
    }

    /// The `Unknown field '@' for class '@'` warning of `readFields`.
    pub fn warn_unknown_field(&self, field: &str, class: &str) {
        self.warn_in_file(&format!("Unknown field '{field}' for class '{class}'"));
    }

    /// `warn("@...", currentContent == null ? "" : "[" + currentContent.minfo.sourceFile.name() + "]: ", ...)`
    pub fn warn_in_file(&self, message: &str) {
        if self.events.borrow().is_some() {
            self.warn(message);
            return;
        }
        let prefix = self.current_content.get().and_then(|c| c.content().minfo.borrow().source_file.as_ref().map(|f| format!("[{}]: ", f.name()))).unwrap_or_default();
        Log::warn("@@", &[&prefix, &message]);
    }

    /// `listeners.each(hook -> hook.parsed(type, jsonData, t))` for the objects that patches have to initialize.
    pub fn created(&self, object: crate::mod_::patch_fields::Created) {
        if let Some(events) = self.events.borrow_mut().as_mut() {
            events.push(ParseEvent::Created(object));
        }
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
        // `reads.each(this::attempt); postreads.each(this::attempt);` (the reads queue the postreads)
        for round in 0..2 {
            let batch: Vec<_> = if round == 0 { self.reads.borrow_mut().drain(..).collect() } else { self.postreads.borrow_mut().drain(..).collect() };
            for (mod_, content, file, run) in batch {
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
                    // `resolve(type, allowPatching ? Block.class : null)`: without a default, an unknown type is an error
                    let type_ = value.get_string_or("type", "Block").unwrap_or_default();
                    if !self.allow_patching.get() && !class_map::BLOCK.iter().any(|(n, _)| *n == (if type_.chars().next().is_some_and(|c| c.is_lowercase()) { Strings::capitalize(&type_) } else { type_.clone() })) {
                        return Err(format!("IllegalArgumentException: Type not found: {type_}"));
                    }
                    block = self.make_block(&type_, &format!("{mod_}-{name}"))?;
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
                    p.read_content_fields(obj, fields, &value, &cx)?;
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
                let (obj, fields, value) = (liquid.obj, liquid.fields, value.clone());
                self.read(move |p| p.read_content_fields(obj, fields, &value, &ParseCx { parser: p }));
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
                let (obj, fields, value) = (item.obj, item.fields, value.clone());
                self.read(move |p| p.read_content_fields(obj, fields, &value, &ParseCx { parser: p }));
                Ok(item.obj)
            }
            ContentType::unit => self.parse_unit(mod_, name, value),
            ContentType::sector => self.parse_sector(mod_, name, value),
            ContentType::planet => self.parse_planet(mod_, name, value),
            ContentType::team => self.parse_team(mod_, name, value),
            ContentType::status => {
                use crate::type_::status_effect::StatusEffect;
                let content = self.simple(type_, mod_, name, value, |n| {
                    let o = StatusEffect::new(n);
                    Made { obj: o as &'static dyn ContentT, fields: o }
                })?;
                // the opposites and affinities that the JSON only listed
                let status = content.find_class::<StatusEffect>().expect("ClassCastException: not a StatusEffect");
                status.init_run(move || {
                    let old_opposite = std::mem::take(&mut *status.opposites.borrow_mut());
                    status.opposite(&old_opposite);

                    let old_affinities = std::mem::take(&mut *status.affinities.borrow_mut());
                    for affinity in old_affinities {
                        status.affinity(affinity, Rc::new(move |unit, _result, _time| unit.damage_pierce(status.transition_damage.get())));
                    }
                });
                Ok(content)
            }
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
        let (obj, fields, value) = (item.obj, item.fields, value.clone());
        self.read(move |p| p.read_content_fields(obj, fields, &value, &ParseCx { parser: p }));
        Ok(item.obj)
    }

    /// `markError(Content content, LoadedMod mod, Fi file, Throwable error)`
    pub fn mark_error_file(&self, content: &'static dyn ContentT, mod_: &Rc<LoadedMod>, file: &Fi, error: &str) {
        Log::err("Error loading content: @: @", &[&file.path(), &error]);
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
    /// `parser.readValue(Consume<Kind>.class, child)`: the default object, then its fields (`Json.readFields`: unknown ones are ignored).
    fn read_consumer(&self, kind: &str, child: &JsonValue, cx: &ParseCx) -> Result<&'static dyn crate::world::consumers::consume::ConsumeT, String> {
        let class = format!("Consume{}", Strings::capitalize(kind));
        // the "liquid/amount" syntax
        let text = if kind == "liquid" && child.is_string() { child.as_string().unwrap_or_default() } else { String::new() };
        let parsed;
        let child = if let Some((liquid, amount)) = text.split_once('/') {
            parsed = JsonReader::new().parse(&format!("{{liquid: {liquid}, amount: {amount}}}"));
            &parsed
        } else {
            child
        };
        if !child.is_object() {
            return Err(format!("SerializationException: Unable to convert value to required type: {child} (mindustry.world.consumers.{class})"));
        }
        if kind == "liquid" && !child.has("liquid") {
            return Err("RuntimeException: 'liquid' in ConsumeLiquid is missing!".to_string());
        }
        let (consumer, fields) = crate::mod_::class_tables::make_consume(&class).ok_or_else(|| format!("IllegalArgumentException: Type not found: {class}"))?;
        crate::mod_::parse_fields::read_fields_json(fields, child, cx)?;
        Ok(consumer)
    }

    /// `readBlockConsumers(Block block, JsonValue value)`
    pub fn read_block_consumers(&self, block: &crate::world::block::Block, value: &JsonValue) -> Result<(), String> {
        use crate::type_::item_stack::ItemStack;
        use crate::type_::liquid_stack::LiquidStack;
        use crate::mod_::parse_fields::FromJson;
        use crate::world::consumers::consume;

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
                            let class = format!("Consume{}", Strings::capitalize(&type_));
                            if class_map::CONSUME.contains(&class.as_str()) {
                                block.remove_consumers(|c| crate::mod_::class_tables::consume_fields(c).is_some_and(|t| crate::mod_::parse_fields::instance_of(t, &class)));
                            } else {
                                self.warn(&format!("Unknown consumer type '{type_}' (Class: {class}) in consume: remove."));
                            }
                        }
                    }
                }
                "item" => {
                    let item = self.find(ContentType::item, &child.as_string().unwrap_or_default())?;
                    block.consume_item(item.find_class::<crate::type_::item::Item>().expect("ClassCastException"));
                }
                "itemCharged" | "itemFlammable" | "itemRadioactive" | "itemExplosive" | "itemExplode" | "itemList" | "liquidFlammable" | "coolant" | "liquid" => {
                    block.consume_dyn(self.read_consumer(&name, &child, &cx)?);
                }
                "items" | "itemsBoost" | "liquids" | "liquidsBoost" => {
                    let boost = name.strip_suffix("Boost");
                    let kind = boost.unwrap_or(&name);
                    let c: &'static dyn consume::ConsumeT = if child.is_array() {
                        if kind == "items" { block.consume_items(Vec::<ItemStack>::from_json(&child, &cx)?) } else { block.consume_liquids(Vec::<LiquidStack>::from_json(&child, &cx)?) }
                    } else if name == "items" && child.is_string() {
                        block.consume_items(vec![ItemStack::from_json(&child, &cx)?])
                    } else {
                        block.consume_dyn(self.read_consumer(kind, &child, &cx)?)
                    };
                    if boost.is_some() {
                        c.boost();
                    }
                }
                "power" => {
                    if child.is_number() {
                        block.consume_power(child.as_float());
                    } else {
                        block.consume_dyn(self.read_consumer("power", &child, &cx)?);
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
    pub(crate) fn unit_type_constructor(&self, value: Option<&JsonValue>) -> Result<crate::gen_::entity_mapping::EntityProv, String> {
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
    pub(crate) fn resolve_controller(&self, type_: &str) -> Result<fn() -> std::rc::Rc<dyn crate::entities::units::unit_controller::UnitController>, String> {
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
            p.read_content_fields(obj, fields, &value, &cx)
        });

        Ok(unit.obj)
    }
}

impl ContentParser {
    /// `readFields(Object object, JsonValue jsonMap)` for a content: the fields, then the `research` entry (a tech tree node).
    pub fn read_content_fields(&self, obj: &'static dyn ContentT, fields: &dyn FieldTable, json_map: &JsonValue, cx: &ParseCx) -> Result<(), String> {
        use crate::content::tech_tree::{TechNode, TechTree};
        use crate::game::objectives::Produce;

        if !json_map.is_object() {
            return Err(format!("SerializationException: Expecting an object, but found: '{}'", json_map.to_json(arc_core::util::serialization::json_writer::OutputType::json).unwrap_or_default()));
        }
        let research = json_map.remove("research");
        read_fields(fields, json_map, cx)?;

        let (Some(research), Some(unlock)) = (research, obj.as_unlockable()) else { return Ok(()) };
        if !self.allow_patching.get() {
            self.warn(&format!("Modifying the tech tree is not allowed ({})", self.current_file.borrow().as_ref().map(|f| f.path()).unwrap_or_default()));
            return Ok(());
        }

        //add research tech node
        let (research_name, custom_requirements): (Option<String>, Option<Vec<crate::type_::item_stack::ItemStack>>);
        //research can be a single string or an object with parent and requirements
        if research.is_string() {
            research_name = research.as_string();
            custom_requirements = None;
        } else {
            research_name = research.get_string_or("parent", None);
            custom_requirements = match research.get("requirements") {
                Some(r) => Some(<Vec<crate::type_::item_stack::ItemStack> as crate::mod_::parse_fields::FromJson>::from_json(&r, cx)?),
                None => None,
            };
        }

        //remove old node
        if let Some(last) = TechTree::all().into_iter().find(|t| crate::ctype::content::same(t.content, unlock)) {
            last.remove();
        }

        let had_requirements = custom_requirements.is_some();
        let node: &'static TechNode = TechNode::new(None, unlock, custom_requirements.unwrap_or_default());
        let cur = self.current_mod.borrow().clone();
        let file = self.current_file.borrow().clone();

        self.postreads.borrow_mut().push((
            cur.clone(),
            Some(obj),
            file.clone(),
            Box::new(move |p| {
                let cx = ParseCx { parser: p };
                //add custom objectives
                if let Some(objs) = research.get("objectives") {
                    let list = p.read_objectives(&objs, &cx)?;
                    for o in list {
                        node.objectives.borrow_mut().add(o);
                    }
                }

                //all items have a produce requirement unless already specified
                let is_item_or_liquid = obj.get_content_type() == ContentType::item || obj.get_content_type() == ContentType::liquid;
                if is_item_or_liquid && !node.objectives.borrow().iter().any(|o| o.as_produce().is_some_and(|pr| crate::ctype::content::same(pr.content, unlock))) {
                    node.objectives.borrow_mut().add(Rc::new(Produce::new(unlock)));
                }

                //remove old node from parent
                if let Some(par) = node.parent.get() {
                    par.children.borrow_mut().retain(|n| !std::ptr::eq(*n, node));
                }

                if !had_requirements {
                    node.setup_requirements(crate::ctype::unlockable_content::UnlockableExt::research_requirements(unlock));
                }

                if let Some(pl) = research.get("planet") {
                    let planet = p.find(ContentType::planet, &pl.as_string().unwrap_or_default())?;
                    node.planet.set(Some(planet.find_class::<crate::type_::planet::Planet>().expect("ClassCastException: not a Planet")));
                }

                if research.get("root").is_some_and(|r| r.as_boolean()) {
                    *node.name.borrow_mut() = Some(research.get_string_or("name", cname(unlock).as_str()).unwrap_or_default());
                    node.requires_unlock.set(research.get("requiresUnlock").is_some_and(|r| r.as_boolean()));
                    TechTree::add_root(node);
                } else if let Some(rn) = &research_name {
                    //find parent node.
                    let mod_prefix = p.mod_name().map(|m| format!("{m}-{rn}"));
                    let fallback = crate::io::save_file_reader::SaveFileReader::map_fallback(rn);
                    let parent = TechTree::all().into_iter().find(|t| {
                        let n = cname(t.content);
                        n == *rn || Some(&n) == mod_prefix.as_ref() || n == fallback
                    });
                    match parent {
                        None => p.warn(&format!("Content '{}' isn't in the tech tree, but '{}' requires it to be researched.", rn, cname(unlock))),
                        Some(par) => {
                            //add this node to the parent
                            if !par.children.borrow().iter().any(|n| std::ptr::eq(*n, node)) {
                                par.children.borrow_mut().push(node);
                            }
                            //reparent the node
                            node.parent.set(Some(par));
                            node.planet.set(par.planet.get());
                        }
                    }
                } else {
                    p.warn(&format!("{} is not a root node, and does not have a `parent: ` property. Ignoring.", cname(unlock)));
                }
                Ok(())
            }),
        ));
        Ok(())
    }

    /// `parser.readValue(Objective[].class, ...)`
    fn read_objectives(&self, v: &JsonValue, cx: &ParseCx) -> Result<Vec<Rc<dyn crate::game::objectives::Objective>>, String> {
        use crate::game::objectives::*;
        let mut out: Vec<Rc<dyn Objective>> = Vec::new();
        let mut c = v.child();
        while let Some(e) = c {
            if e.is_string() {
                //`classParsers.put(Objective.class, ...)`: a string is a Research of that content
                let name = e.as_string().unwrap_or_default();
                let found = ContentType::all.iter().find_map(|t| self.locate(*t, &name));
                let Some(cont) = found.and_then(|f| f.as_unlockable()) else { return Err(format!("IllegalArgumentException: Unknown objective content: {name}")) };
                out.push(Rc::new(Research::new(cont)));
            } else {
                let t = e.get_string_or("type", "").unwrap_or_default();
                let wanted = crate::mod_::parse_types::class_name(&t);
                fn field<T: crate::mod_::parse_fields::FromJson>(e: &JsonValue, class: &str, key: &str, cx: &ParseCx) -> Result<T, String> {
                    // (`checkNullFields`)
                    T::from_json(&e.get(key).ok_or(format!("RuntimeException: '{key}' in {class} is missing!"))?, cx)
                }
                out.push(match wanted.as_str() {
                    "Research" => Rc::new(Research::new(field(&e, "Research", "content", cx)?)) as Rc<dyn Objective>,
                    "Produce" => Rc::new(Produce::new(field(&e, "Produce", "content", cx)?)),
                    "OnSector" => Rc::new(OnSector::new(field(&e, "OnSector", "preset", cx)?)),
                    "OnPlanet" => Rc::new(OnPlanet::new(field(&e, "OnPlanet", "planet", cx)?)),
                    _ => {
                        if wanted != "SectorComplete" && !wanted.is_empty() {
                            self.warn(&format!("No type '{t}' found, defaulting to type 'SectorComplete'"));
                        }
                        Rc::new(SectorComplete::new(field(&e, "SectorComplete", "preset", cx)?))
                    }
                });
            }
            c = e.next();
        }
        Ok(out)
    }
}

/// `content.name`
fn cname(c: &dyn ContentT) -> String {
    c.as_mappable().map(|m| m.name.clone()).unwrap_or_default()
}

/// `JsonIO.json.readFields(rules, r)`
fn read_rules_into(rules: &mut crate::game::rules::Rules, data: &JsonValue) -> Result<(), String> {
    use arc_core::rt::reflect::{AsAny, Value};
    let owned = std::mem::take(rules);
    let v = Value::obj(owned);
    let r = crate::io::json_io::JsonIO::json().read_fields(&v, data);
    if let Value::Obj(o) = v {
        let mut guard = o.borrow_mut();
        let any: &mut dyn std::any::Any = AsAny::as_any_mut(&mut *guard);
        if let Some(back) = any.downcast_mut::<crate::game::rules::Rules>() {
            std::mem::swap(rules, back);
        }
    }
    r.map_err(|e| format!("{e}"))
}

impl ContentParser {
    /// `parsers.get(ContentType.sector)`
    fn parse_sector(&self, mod_: &str, name: &str, value: &JsonValue) -> Result<&'static dyn ContentT, String> {
        use crate::type_::planet::Planet;
        use crate::type_::sector_preset::SectorPreset;

        self.read_bundle(ContentType::sector, name, value);
        if value.is_string() {
            return self.locate(ContentType::sector, name).ok_or_else(|| format!("NullPointerException: no sector '{name}'"));
        }

        let found = if self.allow_patching.get() { self.locate(ContentType::sector, name) } else { None };
        let preset: &'static SectorPreset = match found {
            Some(f) => f.find_class::<SectorPreset>().expect("ClassCastException: not a SectorPreset"),
            None => {
                if !value.get("sector").is_some_and(|s| s.is_number()) {
                    return Err("RuntimeException: SectorPresets must have a sector number.".to_string());
                }
                let p = SectorPreset::new_file(&format!("{mod_}-{name}"), None);
                p.minfo.borrow_mut().mod_ = self.current_mod.borrow().clone();
                p
            }
        };

        self.current_content.set(Some(preset));
        let value = value.clone();
        self.read(move |p| {
            let cx = ParseCx { parser: p };
            let mut planet: &'static Planet = preset.planet.get().unwrap_or_else(crate::content::planets::Planets::serpulo);
            if value.has("planet") {
                let pn = value.get_string_or("planet", "serpulo").unwrap_or_default();
                planet = p.locate(ContentType::planet, &pn).ok_or_else(|| format!("RuntimeException: Planet '{pn}' not found."))?.find_class::<Planet>().expect("ClassCastException: not a Planet");
            }

            if value.has("sector") {
                //clear old value
                let prev = preset.sector.borrow().clone();
                if let Some(prev) = prev {
                    if prev.preset.get().is_some_and(|pp| std::ptr::eq(pp, preset)) {
                        prev.preset.set(None);
                    }
                }
                let size = planet.sectors.borrow().len() as i32;
                let sector = value.get("sector").map_or(0, |s| s.as_int()) % size;
                if !p.allow_patching.get() && sector > 0 && planet.sectors.borrow()[sector as usize].preset.get().is_some() {
                    return Err("RuntimeException: Overwriting existing sectors is not allowed.".to_string());
                }
                preset.initialize_override(planet, sector, true);
            }

            value.remove("sector");
            value.remove("planet");

            if let Some(r) = value.remove("rules") {
                if !r.is_object() {
                    return Err("RuntimeException: Rules must be an object!".to_string());
                }
                *preset.rules.borrow_mut() = Rc::new(move |rules| {
                    //Try not to crash here, as that would be catastrophic and confusing
                    if let Err(e) = read_rules_into(rules, &r) {
                        Log::err("@", &[&e]);
                    }
                });
            }

            p.read_content_fields(preset, preset, &value, &cx)
        });
        Ok(preset)
    }

    /// `parsers.get(ContentType.planet)`
    fn parse_planet(&self, mod_: &str, name: &str, value: &JsonValue) -> Result<&'static dyn ContentT, String> {
        self.read_bundle(ContentType::planet, name, value);
        if value.is_string() {
            return self.locate(ContentType::planet, name).ok_or_else(|| format!("NullPointerException: no planet '{name}'"));
        }

        let parent = self.locate(ContentType::planet, &value.get_string_or("parent", "").unwrap_or_default()).map(|c| c.find_class::<Planet>().expect("ClassCastException: not a Planet"));
        //TODO: even if allowPatching is off, this modifies the parent.
        let planet = Planet::new_grid(&format!("{mod_}-{name}"), parent, value.get_float_or("radius", 1.0), value.get_int_or("sectorSize", 0));
        planet.minfo.borrow_mut().mod_ = self.current_mod.borrow().clone();

        value.remove("sectorSize");

        for key in ["mesh", "cloudMesh"] {
            let Some(mesh) = value.get(key) else { continue };
            if !mesh.is_object() && !mesh.is_array() {
                return Err("RuntimeException: Meshes must be objects.".to_string());
            }
            value.remove(key);
            //don't crash, just log an error
            let parse = move |planet: &'static Planet| match arc_core::rt::throwable::try_catch(|| parse_mesh(planet, &mesh)) {
                Ok(Ok(mesh)) => Some(mesh),
                Ok(Err(e)) => {
                    Log::err("@", &[&e]);
                    None
                }
                Err(e) => {
                    Log::err_throwable(&e);
                    None
                }
            };
            if key == "mesh" {
                *planet.mesh_loader.borrow_mut() =
                    Some(Rc::new(move |planet| parse(planet).unwrap_or_else(|| Rc::new(ShaderSphereMesh::new(planet, Shaders::unlit(), 2)))));
            } else {
                *planet.cloud_mesh_loader.borrow_mut() = Some(Rc::new(parse));
            }
        }

        if let Some(r) = value.remove("rules") {
            if !r.is_object() {
                return Err("RuntimeException: Rules must be an object!".to_string());
            }
            *planet.rule_setter.borrow_mut() = Rc::new(move |rules| {
                //Try not to crash here, as that would be catastrophic and confusing
                if let Err(e) = read_rules_into(rules, &r) {
                    Log::err("@", &[&e]);
                }
            });
        }

        //always one sector right now...
        planet.sectors.borrow_mut().push(crate::type_::sector::Sector::new(planet, crate::graphics::g3d::planet_grid::Ptile::empty(), None));

        self.current_content.set(Some(planet));
        let value = value.clone();
        self.read(move |p| p.read_content_fields(planet, planet, &value, &ParseCx { parser: p }));
        Ok(planet)
    }

    /// `parsers.get(ContentType.team)`
    fn parse_team(&self, mod_: &str, name: &str, value: &JsonValue) -> Result<&'static dyn ContentT, String> {
        use crate::type_::team_entry::TeamEntry;

        let Some(team_v) = value.get("team") else { return Err("RuntimeException: Team field missing.".to_string()) };
        let team: &'static crate::game::team::Team = if team_v.is_string() {
            let s = team_v.as_string().unwrap_or_default();
            crate::game::team::Team::base_teams().iter().flatten().find(|t| *t.name.borrow() == s).copied().ok_or_else(|| format!("IllegalArgumentException: Unknown team: {s}"))?
        } else if team_v.is_number() {
            let n = team_v.as_int();
            if n < 0 || n as usize >= crate::game::team::Team::all().len() {
                return Err(format!("IllegalArgumentException: Unknown team: {n}"));
            }
            crate::game::team::Team::get(n)
        } else {
            return Err(format!("IllegalArgumentException: Unknown team: {}. Team must either be a string or a number.", team_v.as_string().unwrap_or_default()));
        };
        value.remove("team");

        let entry: &'static TeamEntry;
        if self.allow_patching.get() && self.locate(ContentType::team, name).is_some() {
            entry = self.locate(ContentType::team, name).unwrap().find_class::<TeamEntry>().expect("ClassCastException: not a TeamEntry");
            self.read_bundle(ContentType::team, name, value);
        } else {
            self.read_bundle(ContentType::team, name, value);
            entry = TeamEntry::new_name(&format!("{mod_}-{name}"), team);
        }
        self.current_content.set(Some(entry));
        let value = value.clone();
        self.read(move |p| p.read_content_fields(entry, entry, &value, &ParseCx { parser: p }));
        Ok(entry)
    }
}

/// `parseMeshes(Planet planet, JsonValue array)`
fn parse_meshes(planet: &'static Planet, array: &JsonValue) -> Result<Vec<Rc<dyn GenericMesh>>, String> {
    array.iter().map(|m| parse_mesh(planet, &m)).collect()
}

/// `parseMesh(Planet planet, JsonValue data)`
fn parse_mesh(planet: &'static Planet, data: &JsonValue) -> Result<Rc<dyn GenericMesh>, String> {
    if data.is_array() {
        return Ok(Rc::new(MultiMesh::new(parse_meshes(planet, data)?)));
    }

    let string = |key: &str, def: &str| data.get_string_or(key, def).unwrap_or_default();
    let child = |key: &str| data.get(key).ok_or_else(|| format!("NullPointerException: '{key}' is missing"));
    let int = |key: &str, def: i32| data.get_int_or(key, def);
    let float = |key: &str, def: f32| data.get_float_or(key, def);
    let tname = Strings::capitalize(&string("type", "NoiseMesh"));

    Ok(match tname.as_str() {
        "NoiseMesh" => {
            let color = string("color", "ffffff");
            Rc::new(NoiseMesh::new_two_color(
                planet,
                int("seed", 0),
                int("divisions", 1),
                float("radius", 1.0),
                int("octaves", 1),
                float("persistence", 0.5),
                float("scale", 1.0),
                float("mag", 0.5),
                Color::value_of(&string("color1", &color)),
                Color::value_of(&string("color2", &color)),
                int("colorOct", 1),
                float("colorPersistence", 0.5),
                float("colorScale", 1.0),
                float("colorThreshold", 0.5),
            ))
        }
        "SunMesh" => {
            let colors = child("colors")?.as_string_array().iter().map(|c| Color::value_of(c.as_deref().unwrap_or_default())).collect();

            Rc::new(SunMesh::new(
                planet,
                int("divisions", 1),
                int("octaves", 1) as f64,
                float("persistence", 0.5) as f64,
                float("scl", 1.0) as f64,
                float("pow", 1.0) as f64,
                float("mag", 0.5) as f64,
                float("colorScale", 1.0),
                colors,
            ))
        }
        "HexSkyMesh" => Rc::new(HexSkyMesh::new(
            planet,
            int("seed", 0),
            float("speed", 0.0),
            float("radius", 1.0),
            int("divisions", 3),
            Color::value_of(&string("color", "ffffff")),
            int("octaves", 1),
            float("persistence", 0.5),
            float("scale", 1.0),
            float("thresh", 0.5),
        )),
        "MultiMesh" => Rc::new(MultiMesh::new(parse_meshes(planet, &child("meshes")?)?)),
        "MatMesh" => {
            let mesh = parse_mesh(planet, &child("mesh")?)?;
            let mat = match data.get("mat") {
                Some(m) => {
                    let parser = ContentParser::new();
                    Mat3D::from_json(&m, &ParseCx { parser: &parser })?
                }
                None => Mat3D::new(),
            };
            Rc::new(MatMesh::new(mesh, mat))
        }
        _ => return Err(format!("RuntimeException: Unknown mesh type: {tname}")),
    })
}
