// port of: Mindustry-160.8/core/src/mindustry/mod/Scripts.java

// PORT-INCOMPLETE: the script API. Java scripts run on Rhino and reach the whole JVM (`Packages.*`, `importPackage`, `extend` of any class);
// QuickJS only sees what is bound here: logging, `Time`, `Mathf`-style helpers, `Vars.content`, the content statics (`Items`, `Blocks`,
// `Liquids`, `UnitTypes`, `StatusEffects`, `Planets`, `Weathers`, `SectorPresets`) with live read/write of their primitive fields, `Events.on/run`
// for the common events, `Call.sendMessage/infoMessage` and `Vars.ui` pop-ups, plus a CommonJS `require` over the mod's `scripts/` folder.

//! Port notes: `Scripts` owns a QuickJS runtime. `scripts/global.js` of the assets targets Rhino and is not loaded; `PRELUDE` below plays
//! its role for QuickJS. Content handles are `Proxy` objects over the generated field tables of the content parser
//! (`mod_::parse_fields`): reading a field returns its JSON text, writing one goes through the same conversions as the JSON mods.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::files::fi::Fi;
use arc_core::util::log::Log;
use arc_core::util::serialization::json_reader::JsonReader;
use rquickjs::{Context, Ctx, Function, Object, Persistent, Runtime, Value};

use crate::ctype::content::ContentT;
use crate::ctype::content_type::ContentType;
use crate::mod_::mods::LoadedMod;
use crate::mod_::parse_fields::{get_field, set_field, ParseCx};
use crate::vars::Vars;

/// The JS side of the bindings: the equivalent of `scripts/global.js` for QuickJS.
const PRELUDE: &str = r#"
"use strict";
var modName = "none", scriptName = "base.js";
const __kebab = s => s.replace(/([a-z0-9])([A-Z])/g, "$1-$2").toLowerCase();
const log = (context, obj) => __native.log(1, String(context), String(obj));
const print = text => log(modName + "/" + scriptName, text);
const Log = {
  debug: t => __native.log(0, "", String(t)), info: t => __native.log(1, "", String(t)),
  warn: t => __native.log(2, "", String(t)), err: t => __native.log(3, "", String(t)),
};
const run = method => method;
const prov = method => method, cons = method => method, func = method => method, boolf = method => method, boolp = method => method;
const Time = { millis: () => __native.millis(), nanos: () => __native.nanos() };
const Mathf = {
  PI: Math.PI, pi: Math.PI, degRad: Math.PI / 180, radDeg: 180 / Math.PI,
  random: (a, b) => a === undefined ? Math.random() : b === undefined ? Math.random() * a : a + Math.random() * (b - a),
  randomInt: (a, b) => b === undefined ? Math.floor(Math.random() * (a + 1)) : a + Math.floor(Math.random() * (b - a + 1)),
  clamp: (v, lo, hi) => lo === undefined ? Math.min(1, Math.max(0, v)) : Math.min(hi, Math.max(lo, v)),
  lerp: (a, b, t) => a + (b - a) * t, sin: Math.sin, cos: Math.cos, atan2: Math.atan2, sqrt: Math.sqrt, abs: Math.abs, pow: Math.pow,
  floor: Math.floor, ceil: Math.ceil, round: Math.round, floorPositive: Math.floor, dst: (x, y, x2, y2) => Math.hypot(x2 - x, y2 - y),
  mod: (a, n) => ((a % n) + n) % n, sign: Math.sign, max: Math.max, min: Math.min,
};
const __contentTypes = {
  Items: "item", Blocks: "block", Liquids: "liquid", UnitTypes: "unit", StatusEffects: "status", Planets: "planet",
  Weathers: "weather", SectorPresets: "sector",
};
function __handle(type, name) {
  const meta = JSON.parse(__native.meta(type, name));
  return new Proxy({}, {
    get(_, prop) {
      if (typeof prop !== "string") return undefined;
      if (prop in meta) return meta[prop];
      if (prop === "toString") return () => name;
      const v = __native.get(type, name, prop);
      return v === undefined || v === null ? undefined : JSON.parse(v);
    },
    set(_, prop, value) { __native.set(type, name, prop, JSON.stringify(value)); return true; },
    has(_, prop) { return prop in meta || __native.get(type, name, prop) != null; },
  });
}
for (const holder in __contentTypes) {
  const type = __contentTypes[holder];
  globalThis[holder] = new Proxy({}, { get(_, prop) {
    if (typeof prop !== "string") return undefined;
    const exact = __native.exists(type, prop) ? prop : __kebab(prop);
    return __native.exists(type, exact) ? __handle(type, exact) : undefined;
  } });
}
const Vars = {
  content: {
    getByName: (type, name) => { const t = type && type.__type ? type.__type : String(type); return __native.exists(t, name) ? __handle(t, name) : null; },
    items: () => __native.names("item").map(n => __handle("item", n)), blocks: () => __native.names("block").map(n => __handle("block", n)),
    liquids: () => __native.names("liquid").map(n => __handle("liquid", n)), units: () => __native.names("unit").map(n => __handle("unit", n)),
    item: n => __native.exists("item", n) ? __handle("item", n) : null, block: n => __native.exists("block", n) ? __handle("block", n) : null,
    liquid: n => __native.exists("liquid", n) ? __handle("liquid", n) : null, unit: n => __native.exists("unit", n) ? __handle("unit", n) : null,
  },
  ui: { showInfo: t => __native.ui("info", String(t)), showInfoToast: (t, d) => __native.ui("toast", String(t), d === undefined ? 3 : d),
        showInfoFade: t => __native.ui("fade", String(t)), showErrorMessage: t => __native.ui("error", String(t)) },
  headless: __native.headless(), mods: { getScripts: () => ({ log: (s, m) => log(s, m) }) },
};
const ContentType = { item: "item", block: "block", liquid: "liquid", unit: "unit", status: "status", planet: "planet", weather: "weather", sector: "sector" };
for (const k in ContentType) ContentType[k] = { __type: k };
const Call = { sendMessage: t => __native.call("sendMessage", String(t)), infoMessage: t => __native.call("infoMessage", String(t)) };
const EventType = new Proxy({}, { get: (_, prop) => typeof prop === "string" ? { __event: prop } : undefined });
const Trigger = new Proxy({}, { get: (_, prop) => typeof prop === "string" ? { __trigger: prop } : undefined });
const Events = {
  on: (type, fn) => __native.on(type && type.__event ? type.__event : String(type), fn),
  run: (trigger, fn) => __native.run(trigger && trigger.__trigger ? trigger.__trigger : String(trigger), fn),
};
const __modules = {};
function require(id) {
  if (__modules[id]) return __modules[id].exports;
  const src = __native.module(id);
  if (src === undefined || src === null) throw new Error("Cannot find module '" + id + "'");
  const module = { exports: {} };
  __modules[id] = module;
  new Function("module", "exports", "require", src)(module, module.exports, require);
  return module.exports;
}
const extend = () => { throw new Error("extend(): subclassing game classes is not available in this scripting engine"); };
"#;


/// Installs the native functions (`__native`) and runs the prelude.
fn install<'js>(ctx: &Ctx<'js>, context: &Context, current_mod: &Rc<RefCell<Option<Rc<LoadedMod>>>>) -> rquickjs::Result<()> {
        let native = Object::new(ctx.clone())?;
        native.set("log", Function::new(ctx.clone(), |level: i32, source: String, message: String| {
            let level = match level {
                0 => arc_core::util::log::LogLevel::debug,
                2 => arc_core::util::log::LogLevel::warn,
                3 => arc_core::util::log::LogLevel::err,
                _ => arc_core::util::log::LogLevel::info,
            };
            Log::log(level, "[@]: @", &[&source, &message]);
        })?)?;
        native.set("millis", Function::new(ctx.clone(), || arc_core::util::time::Time::millis() as f64)?)?;
        native.set("nanos", Function::new(ctx.clone(), || arc_core::util::time::Time::nanos() as f64)?)?;
        native.set("headless", Function::new(ctx.clone(), Vars::headless)?)?;
        native.set("exists", Function::new(ctx.clone(), |type_: String, name: String| find_content(&type_, &name).is_some())?)?;
        native.set("names", Function::new(ctx.clone(), |type_: String| -> Vec<String> {
            let Some(t) = content_type_of(&type_) else { return Vec::new() };
            Vars::content().get_by(t).iter().filter_map(|c| c.as_mappable().map(|m| m.name.clone())).collect()
        })?)?;
        native.set("meta", Function::new(ctx.clone(), |type_: String, name: String| -> String {
            let c = find_content(&type_, &name);
            let id = c.map_or(-1, |c| c.content().id.get() as i32);
            let localized = c.and_then(|c| c.as_unlockable().map(|u| u.localized_name.borrow().clone())).unwrap_or_default();
            format!("{{\"name\":{},\"id\":{},\"localizedName\":{},\"__type\":{}}}", crate::mod_::parse_fields::json_quote(&name), id, crate::mod_::parse_fields::json_quote(&localized), crate::mod_::parse_fields::json_quote(&type_))
        })?)?;
        native.set("get", Function::new(ctx.clone(), |type_: String, name: String, field: String| -> Option<String> {
            let c = find_content(&type_, &name)?;
            get_field(crate::mod_::class_tables::fields_of(c)?, &field)
        })?)?;
        native.set("set", Function::new(ctx.clone(), |ctx: Ctx<'js>, type_: String, name: String, field: String, json: String| -> rquickjs::Result<()> {
            let throw = |m: String| rquickjs::Exception::throw_message(&ctx, &m);
            let Some(c) = find_content(&type_, &name) else { return Err(throw(format!("No {type_} named '{name}'"))) };
            let Some(fields) = crate::mod_::class_tables::fields_of(c) else { return Err(throw(format!("'{name}' cannot be edited"))) };
            let value = arc_core::rt::throwable::try_catch(|| JsonReader::new().parse(&json)).map_err(|e| throw(e.get_message().unwrap_or("bad value").to_string()))?;
            let mods = Vars::mods();
            match set_field(fields, &field, &value, &ParseCx { parser: mods.content_parser() }) {
                None => Err(throw(format!("Unknown field '{field}' for class '{}'", fields.class_name()))),
                Some(Err(e)) => Err(throw(e.to_string())),
                Some(Ok(())) => Ok(()),
            }
        })?)?;
        native.set("ui", Function::new(ctx.clone(), |kind: String, text: String, extra: Option<f64>| {
            if Vars::headless() {
                return;
            }
            let ui = Vars::ui();
            match kind.as_str() {
                "toast" => ui.show_info_toast(&text, extra.unwrap_or(3.0) as f32),
                "fade" => ui.show_info_fade(&text),
                "error" => ui.show_error_message(&text),
                _ => ui.show_info(&text),
            }
        })?)?;
        native.set("call", Function::new(ctx.clone(), |kind: String, text: String| {
            match kind.as_str() {
                "sendMessage" => crate::gen_::call::Call::send_message(Some(text)),
                _ => crate::gen_::call::Call::info_message(Some(text)),
            }
        })?)?;
        let ctx_events = context.clone();
        native.set("on", Function::new(ctx.clone(), move |ctx: Ctx<'js>, event: String, f: Function<'js>| -> rquickjs::Result<()> {
            let saved = Persistent::save(&ctx, f);
            register_event(&ctx_events, &event, saved)
                .map_err(|m| rquickjs::Exception::throw_message(&ctx, &m))
        })?)?;
        let ctx_run = context.clone();
        native.set("run", Function::new(ctx.clone(), move |ctx: Ctx<'js>, trigger: String, f: Function<'js>| -> rquickjs::Result<()> {
            let saved = Persistent::save(&ctx, f);
            let Some(t) = crate::game::event_type::Trigger::value_of(&trigger) else { return Err(rquickjs::Exception::throw_message(&ctx, &format!("Unknown trigger '{trigger}'"))) };
            let context = ctx_run.clone();
            std::mem::forget(arc_core::events::Events::run(t, move || call_saved(&context, &saved, "Events.run")));
            Ok(())
        })?)?;
        let module_mod = current_mod.clone();
        native.set("module", Function::new(ctx.clone(), move |id: String| -> Option<String> {
            let m = module_mod.borrow().clone()?;
            // `Mods$ScriptModuleProvider.loadSource`: `mod/path` addresses another mod, otherwise the folder of this mod
            let (root, path) = match id.split_once('/') {
                Some((first, rest)) => match Vars::mods().locate_mod(first) {
                    Some(other) => (other.root.child("scripts"), rest.to_string()),
                    None => (m.root.child("scripts"), id.clone()),
                },
                None => (m.root.child("scripts"), id.clone()),
            };
            let f = root.child(&format!("{path}.js"));
            if !f.exists() || f.is_directory() {
                return None;
            }
            Some(f.read_string())
        })?)?;
    ctx.globals().set("__native", native)?;
    ctx.eval::<(), _>(PRELUDE)?;
    Ok(())
}

/// `Scripts`
pub struct Scripts {
    _runtime: Runtime,
    context: Context,
    errored: Cell<bool>,
    current_mod: Rc<RefCell<Option<Rc<LoadedMod>>>>,
}

fn content_type_of(name: &str) -> Option<ContentType> {
    Some(match name {
        "item" => ContentType::item,
        "block" => ContentType::block,
        "liquid" => ContentType::liquid,
        "unit" => ContentType::unit,
        "status" => ContentType::status,
        "planet" => ContentType::planet,
        "weather" => ContentType::weather,
        "sector" => ContentType::sector,
        _ => return None,
    })
}

fn find_content(type_: &str, name: &str) -> Option<&'static dyn ContentT> {
    Vars::content().get_by_name(content_type_of(type_)?, Some(name))
}

/// Calls a saved JS function from the main thread, logging its errors like Java scripts' uncaught exceptions.
fn call_saved(context: &Context, f: &Persistent<Function<'static>>, source: &str) {
    context.with(|ctx| {
        let r = f.clone().restore(&ctx).and_then(|f| f.call::<_, ()>(()));
        if let Err(e) = r {
            Log::err("[@]: @", &[&source, &describe(&ctx, e)]);
        }
    });
}

fn describe(ctx: &Ctx<'_>, e: rquickjs::Error) -> String {
    match rquickjs::CaughtError::from_error(ctx, e) {
        rquickjs::CaughtError::Exception(ex) => format!("{}{}", ex.message().unwrap_or_default(), ex.stack().map(|s| format!("\n{s}")).unwrap_or_default()),
        other => other.to_string(),
    }
}

impl Scripts {
    /// `Scripts()`
    pub fn new() -> Scripts {
        let runtime = Runtime::new().expect("cannot create the script runtime");
        let context = Context::full(&runtime).expect("cannot create the script context");
        let current_mod: Rc<RefCell<Option<Rc<LoadedMod>>>> = Rc::new(RefCell::new(None));
        let scripts = Scripts { _runtime: runtime, context, errored: Cell::new(false), current_mod };
        let ok = scripts.setup();
        if !ok {
            scripts.errored.set(true);
        }
        scripts
    }

    /// Installs the native functions and runs the prelude.
    fn setup(&self) -> bool {
        let context = self.context.clone();
        let current_mod = self.current_mod.clone();
        self.context.with(|ctx| match install(&ctx, &context, &current_mod) {
            Ok(()) => true,
            Err(e) => {
                Log::err("[global.js]: @", &[&describe(&ctx, e)]);
                false
            }
        })
    }

    /// `hasErrored()`
    pub fn has_errored(&self) -> bool {
        self.errored.get()
    }

    /// `runConsole(String text)`
    pub fn run_console(&self, text: &str) -> String {
        self.context.with(|ctx| {
            let opts = eval_options("console.js");
            match ctx.eval_with_options::<Value, _>(text, opts) {
                Ok(v) => stringify(&ctx, v),
                Err(e) => describe_short(&ctx, e),
            }
        })
    }

    /// `log(String source, String message)`
    pub fn log(&self, source: &str, message: &str) {
        Log::info("[@]: @", &[&source, &message]);
    }

    /// `run(LoadedMod mod, Fi file)`
    pub fn run(&self, mod_: &Rc<LoadedMod>, file: &Fi) {
        *self.current_mod.borrow_mut() = Some(mod_.clone());
        let name = format!("{}/{}", mod_.name, file.name());
        self.run_source(&file.read_string(), &name, true, Some(&mod_.name));
        *self.current_mod.borrow_mut() = None;
    }

    /// `run(String script, String file, boolean wrap)`
    fn run_source(&self, script: &str, file: &str, wrap: bool, mod_name: Option<&str>) -> bool {
        self.context.with(|ctx| {
            let r = (|| -> rquickjs::Result<()> {
                if let (Some(m), true) = (mod_name, wrap) {
                    //inject script info into file
                    let init = format!("modName = {}\nscriptName = {}", crate::mod_::parse_fields::json_quote(m), crate::mod_::parse_fields::json_quote(file));
                    ctx.eval::<(), _>(init)?;
                }
                let source = if wrap { format!("(function(){{'use strict';\n{script}\n}})();") } else { script.to_string() };
                let opts = eval_options(file);
                ctx.eval_with_options::<(), _>(source, opts)
            })();
            match r {
                Ok(()) => true,
                Err(e) => {
                    Log::err("[@]: @", &[&file, &describe(&ctx, e)]);
                    self.errored.set(true);
                    false
                }
            }
        })
    }
}

impl Default for Scripts {
    fn default() -> Self {
        Self::new()
    }
}

/// `String(value)` for the console.
fn stringify<'js>(ctx: &Ctx<'js>, v: Value<'js>) -> String {
    if v.is_undefined() {
        return "undefined".to_string();
    }
    if v.is_null() {
        return "null".to_string();
    }
    let f: rquickjs::Result<Function> = ctx.globals().get("String");
    match f.and_then(|f| f.call::<_, String>((v,))) {
        Ok(s) => s,
        Err(e) => describe_short(ctx, e),
    }
}

/// `getError(t, false)`: the class name and the message.
fn describe_short(ctx: &Ctx<'_>, e: rquickjs::Error) -> String {
    match rquickjs::CaughtError::from_error(ctx, e) {
        rquickjs::CaughtError::Exception(ex) => format!("{}: {}", ex.stack().map(|_| "Error").unwrap_or("Error"), ex.message().unwrap_or_default()),
        other => other.to_string(),
    }
}

/// `Events.on(EventType.X, fn)` for the events that scripts commonly use.
fn register_event(context: &Context, event: &str, f: Persistent<Function<'static>>) -> Result<(), String> {
    use crate::game::event_type::*;
    use arc_core::events::Events;
    let context = context.clone();
    let source = format!("Events.on({event})");
    macro_rules! plain {
        ($t:ty) => {{
            std::mem::forget(Events::on(move |_: &$t| call_saved(&context, &f, &source)));
            Ok(())
        }};
    }
    match event {
        "ClientLoadEvent" => plain!(ClientLoadEvent),
        "ServerLoadEvent" => plain!(ServerLoadEvent),
        "WorldLoadEvent" => plain!(WorldLoadEvent),
        "WorldLoadBeginEvent" => plain!(WorldLoadBeginEvent),
        "WaveEvent" => plain!(WaveEvent),
        "TurnEvent" => plain!(TurnEvent),
        "ContentInitEvent" => plain!(ContentInitEvent),
        "DisposeEvent" => plain!(DisposeEvent),
        "SaveLoadEvent" => plain!(SaveLoadEvent),
        "GameOverEvent" => {
            std::mem::forget(Events::on(move |_: &GameOverEvent| call_saved(&context, &f, &source)));
            Ok(())
        }
        _ => Err(format!("EventType.{event} cannot be listened to from scripts yet")),
    }
}

fn eval_options(file: &str) -> rquickjs::context::EvalOptions {
    let mut opts = rquickjs::context::EvalOptions::default();
    opts.global = true;
    opts.strict = false;
    opts.backtrace_barrier = false;
    opts.promise = false;
    opts.filename = Some(file.to_string());
    opts
}
