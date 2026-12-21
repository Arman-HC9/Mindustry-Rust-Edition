// port of: Mindustry-160.8/core/src/mindustry/mod/DataPatcher.java (`assign`, `resolve`, `assignValue`: the nested part of the patches)

//! How a data patch reaches a field of a content or of an object nested in it: `weapons.0.bullet.damage: 100`, `upgrades.+: [...]`,
//! `ammoTypes: {titanium: "-"}`...
//!
//! Port notes: Java walks the objects by reflection and records the old value of every field it touches. Here every field type knows how
//! to apply a patch to itself ([`PatchValue`]), every field cell how to be restored ([`PatchSlot`]), and the generated [`FieldTable`]s give
//! the fields of a class by name. Shared objects (weapons, bullets, abilities, drawers...: `&'static dyn ...T`) are edited in place like
//! in Java; values (item stacks, plans, lists) are edited on a copy that replaces the field, and undone by restoring the whole field.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use arc_core::rt::throwable::try_catch;
use arc_core::struct_::object_float_map::ObjectFloatMap;
use arc_core::struct_::object_set::ObjectSet;
use arc_core::util::serialization::json_value::JsonValue;
use arc_core::util::strings::Strings;

use crate::ctype::content::ContentT;
use crate::ctype::unlockable_content::UnlockableT;
use crate::entities::abilities::ability::AbilityT;
use crate::entities::bullet::bullet_type::BulletTypeT;
use crate::entities::effect_class::EffectT;
use crate::entities::part::draw_part::DrawPartT;
use crate::entities::pattern::shoot_pattern::ShootPatternT;
use crate::mod_::class_tables as tables;
use crate::mod_::data_patcher::DataPatcher;
use crate::mod_::parse_fields::{map_from_json, FieldTable, FromJson, ParseCx};
use crate::type_::item::Item;
use crate::type_::liquid::LiquidT;
use crate::type_::status_effect::StatusEffect;
use crate::type_::unit_type::UnitTypeT;
use crate::type_::weapon::WeaponT;
use crate::world::block::BlockT;
use crate::world::consumers::consume::ConsumeT;
use crate::world::draw::draw_block::DrawBlockT;
use crate::world::meta::attribute::Attribute;

/// What the assignment of a patch needs: the parser of the values, and the patcher (warnings, undo, visited objects).
pub struct PatchCx<'a> {
    pub parse: ParseCx<'a>,
    pub patcher: &'a DataPatcher,
}

/// An object of the `visitStack`.
#[derive(Clone, Copy)]
pub enum Visited {
    Content(&'static dyn ContentT),
    Weapon(&'static dyn WeaponT),
    Other,
}

/// An object that was parsed from a JSON object (`ParseListener.parsed`).
#[derive(Clone, Copy)]
pub enum Created {
    Content(&'static dyn ContentT),
    Weapon(&'static dyn WeaponT),
    Part(&'static dyn DrawPartT),
    Drawer(&'static dyn DrawBlockT),
}

/// `field.split("\\.")`
pub(crate) fn split_path(name: &str) -> Vec<&str> {
    let mut path: Vec<&str> = name.split('.').collect();
    while path.last().is_some_and(|p| p.is_empty()) {
        path.pop();
    }
    path
}

/// `jsv.isObject() && !jsv.has("type")`: the fields of the current value are assigned one by one, instead of replacing the value.
fn edits_in_place(value: &JsonValue) -> bool {
    value.is_object() && !value.has("type")
}

impl PatchCx<'_> {
    /// `parser.getJson().readValue(...)`: a failure is a warning of the patch and leaves the field alone.
    pub fn read<T: FromJson>(&self, at: &str, value: &JsonValue) -> Option<T> {
        let shown = value.to_string();
        let result = self.patcher.collect_parse_events(|| match try_catch(|| T::from_json(value, &self.parse)) {
            Ok(r) => r,
            Err(e) => Err(e.get_message().unwrap_or("null").to_string()),
        });
        match result {
            Ok(v) => Some(v),
            Err(e) => {
                self.patcher.warn(&format!("Failed to read value {at} = {shown}\n{e}"));
                None
            }
        }
    }

    /// Calls `run` for every entry of a JSON object, with its name split into a path.
    fn each_child(&self, value: &JsonValue, mut run: impl FnMut(&[&str], &JsonValue)) {
        let mut child = value.child();
        while let Some(c) = child {
            let name = c.name().unwrap_or_default();
            child = c.next();
            if !name.is_empty() {
                run(&split_path(&name), &c);
            }
        }
    }
}

/// A field type that a patch can assign or reach into.
pub trait PatchValue: FromJson + Clone + 'static {
    /// `assignValue(...)` for an empty `path`, else the assignment of what `path` designates inside this value. `at` names the field in the
    /// warnings. Returns whether this value changed (an edit of a shared object is not a change of the reference to it).
    fn patch(&mut self, at: &str, path: &[&str], value: &JsonValue, cx: &PatchCx) -> bool {
        replace(self, at, path, value, cx)
    }
}

/// Reads the whole value; a value without fields rejects a nested path.
fn replace<T: FromJson>(slot: &mut T, at: &str, path: &[&str], value: &JsonValue, cx: &PatchCx) -> bool {
    if let Some(field) = path.first() {
        cx.patcher.warn(&format!("Unknown field: '{field}' for '{at}'"));
        return false;
    }
    match cx.read::<T>(at, value) {
        Some(v) => {
            *slot = v;
            true
        }
        None => false,
    }
}

/// A field cell of an object that lives as long as the game: assigned by a patch, restored when the patches are removed.
pub trait PatchSlot {
    fn patch_slot(&'static self, at: &str, path: &[&str], value: &JsonValue, cx: &PatchCx);
}

impl<T: PatchValue + Copy> PatchSlot for Cell<T> {
    fn patch_slot(&'static self, at: &str, path: &[&str], value: &JsonValue, cx: &PatchCx) {
        let previous = self.get();
        let mut next = previous;
        if next.patch(at, path, value, cx) {
            cx.patcher.reset(Box::new(move || self.set(previous)));
            self.set(next);
        }
    }
}

impl<T: PatchValue> PatchSlot for RefCell<T> {
    fn patch_slot(&'static self, at: &str, path: &[&str], value: &JsonValue, cx: &PatchCx) {
        let previous = self.borrow().clone();
        let mut next = previous.clone();
        if next.patch(at, path, value, cx) {
            cx.patcher.reset(Box::new(move || *self.borrow_mut() = previous));
            *self.borrow_mut() = next;
        }
    }
}

// ---- plain values

macro_rules! plain_values {
    ($($t:ty),* $(,)?) => {$( impl PatchValue for $t {} )*};
}
plain_values!(
    f32,
    f64,
    i32,
    i16,
    i64,
    i8,
    bool,
    String,
    arc_core::graphics::g2d::texture_region::TextureRegion,
    arc_core::graphics::blending::Blending,
    Arc<arc_core::audio::sound::Sound>,
    Arc<arc_core::audio::music::Music>,
    &'static dyn crate::maps::generators::planet_generator::PlanetGeneratorT,
    crate::game::campaign_rules::CampaignRules,
    crate::entities::part::draw_part::PartParams,
    &'static dyn arc_core::math::interp::Interp,
    &'static Attribute,
    &'static crate::world::meta::build_visibility::BuildVisibility,
    &'static crate::game::team::Team,
    &'static crate::ai::unit_command::UnitCommand,
    &'static crate::ai::unit_stance::UnitStance,
    &'static dyn crate::graphics::cache_layer::CacheLayerT,
    crate::entities::part::draw_part::PartProgress,
    crate::entities::units_class::Sortf,
);

impl<T: FromJson + arc_core::rt::java::JavaEnum + Clone + 'static> PatchValue for arc_core::struct_::enum_set::EnumSet<T> where Self: Clone {}

// ---- structs edited by value

/// `assign` on an object that the port keeps by value: its fields by their Java names.
macro_rules! patch_struct {
    ($t:ty { $($java:literal => $field:ident),* $(,)? }) => {
        impl PatchValue for $t {
            fn patch(&mut self, at: &str, path: &[&str], value: &JsonValue, cx: &PatchCx) -> bool {
                match path {
                    [] if edits_in_place(value) => {
                        let mut changed = false;
                        cx.each_child(value, |path, child| changed |= self.patch(at, path, child, cx));
                        changed
                    }
                    [] => replace(self, at, path, value, cx),
                    $([$java, rest @ ..] => self.$field.patch(&format!("{at}.{}", $java), rest, value, cx),)*
                    [field, ..] => {
                        cx.patcher.warn(&format!("Unknown field '{field}' for '{at}'"));
                        false
                    }
                }
            }
        }
    };
}
patch_struct!(arc_core::graphics::color::Color { "r" => r, "g" => g, "b" => b, "a" => a });
patch_struct!(arc_core::math::geom::vec2::Vec2 { "x" => x, "y" => y });
patch_struct!(arc_core::math::geom::vec3::Vec3 { "x" => x, "y" => y, "z" => z });
patch_struct!(arc_core::math::geom::rect::Rect { "x" => x, "y" => y, "width" => width, "height" => height });
patch_struct!(crate::type_::item_stack::ItemStack { "item" => item, "amount" => amount });
patch_struct!(crate::type_::liquid_stack::LiquidStack { "liquid" => liquid, "amount" => amount });
patch_struct!(crate::type_::payload_stack::PayloadStack { "item" => item, "amount" => amount });
patch_struct!(crate::world::blocks::units::unit_factory::UnitPlan { "unit" => unit, "requirements" => requirements, "time" => time });
patch_struct!(crate::world::blocks::units::unit_assembler::AssemblerUnitPlan {
    "unit" => unit, "requirements" => requirements, "itemReq" => item_req, "liquidReq" => liquid_req, "time" => time
});
patch_struct!(crate::type_::unit_type::UnitEngine { "x" => x, "y" => y, "radius" => radius, "rotation" => rotation, "color" => color });
patch_struct!(crate::entities::part::draw_part::PartMove { "progress" => progress, "x" => x, "y" => y, "gx" => gx, "gy" => gy, "rot" => rot });

// ---- collections

impl<T: PatchValue> PatchValue for Option<T> {
    fn patch(&mut self, at: &str, path: &[&str], value: &JsonValue, cx: &PatchCx) -> bool {
        match self {
            Some(v) if !(path.is_empty() && value.is_null()) => v.patch(at, path, value, cx),
            None if !path.is_empty() => {
                cx.patcher.warn(&format!("Failed to resolve {at}"));
                false
            }
            _ => replace(self, at, path, value, cx),
        }
    }
}

/// A `Seq` or an array.
impl<T: PatchValue> PatchValue for Vec<T> {
    fn patch(&mut self, at: &str, path: &[&str], value: &JsonValue, cx: &PatchCx) -> bool {
        match path {
            [] if edits_in_place(value) => {
                let mut changed = false;
                cx.each_child(value, |path, child| changed |= self.patch(at, path, child, cx));
                changed
            }
            [] => replace(self, at, path, value, cx),
            // addition syntax: one element, or several with an array
            ["+"] => {
                let more = if value.is_array() { cx.read::<Vec<T>>(at, value) } else { cx.read::<T>(at, value).map(|v| vec![v]) };
                match more {
                    Some(more) => {
                        self.extend(more);
                        true
                    }
                    None => false,
                }
            }
            [index, rest @ ..] => {
                let i = Strings::parse_int(index);
                if i == i32::MIN {
                    cx.patcher.warn(&format!("Invalid number for array access: '{index}'"));
                    false
                } else if i < 0 || i as usize >= self.len() {
                    cx.patcher.warn(&format!("Number outside of array bounds: '{index}' (length is {})", self.len()));
                    false
                } else {
                    self[i as usize].patch(&format!("{at}.{index}"), rest, value, cx)
                }
            }
        }
    }
}

impl FromJson for ObjectSet<&'static StatusEffect> {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String> {
        Ok(ObjectSet::with(&Vec::<&'static StatusEffect>::from_json(v, cx)?))
    }
}

impl PatchValue for ObjectSet<&'static StatusEffect> {
    fn patch(&mut self, at: &str, path: &[&str], value: &JsonValue, cx: &PatchCx) -> bool {
        match path {
            [] if edits_in_place(value) => {
                let mut changed = false;
                cx.each_child(value, |path, child| changed |= self.patch(at, path, child, cx));
                changed
            }
            ["+"] => {
                let more = if value.is_array() { cx.read::<Self>(at, value) } else { cx.read::<&'static StatusEffect>(at, value).map(|s| ObjectSet::with(&[s])) };
                match more {
                    Some(more) => {
                        self.add_all(&more);
                        true
                    }
                    None => false,
                }
            }
            _ => replace(self, at, path, value, cx),
        }
    }
}

impl FromJson for ObjectFloatMap<&'static Item> {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String> {
        let mut out = ObjectFloatMap::new();
        for (item, value) in map_from_json::<&'static Item, f32>(v, cx)? {
            out.put(item, value);
        }
        Ok(out)
    }
}

/// `"value": "-"`: the removal syntax of the maps.
fn is_removal(value: &JsonValue) -> bool {
    value.is_string() && value.as_string().as_deref() == Some("-")
}

/// `convertKeyType(field, keyType)`
fn read_key<K: FromJson>(at: &str, key: &str, cx: &PatchCx) -> Option<K> {
    cx.read::<K>(&format!("{at} (key)"), &JsonValue::from_string(Some(key)))
}

impl PatchValue for ObjectFloatMap<&'static Item> {
    fn patch(&mut self, at: &str, path: &[&str], value: &JsonValue, cx: &PatchCx) -> bool {
        match path {
            [] if edits_in_place(value) => {
                let mut changed = false;
                cx.each_child(value, |path, child| changed |= self.patch(at, path, child, cx));
                changed
            }
            [key] => {
                let Some(item) = read_key::<&'static Item>(at, key, cx) else { return false };
                if is_removal(value) {
                    self.remove(&item, 0.0);
                    return true;
                }
                match cx.read::<f32>(&format!("{at}.{key}"), value) {
                    Some(v) => {
                        self.put(item, v);
                        true
                    }
                    None => false,
                }
            }
            _ => replace(self, at, path, value, cx),
        }
    }
}

/// The identity of a map key (`ObjectMap<K, V>` with content keys).
pub trait MapKey: FromJson + Copy + 'static {
    fn same_key(&self, other: &Self) -> bool;
}

macro_rules! content_keys {
    ($($t:ty),* $(,)?) => {$(
        impl MapKey for &'static $t {
            fn same_key(&self, other: &Self) -> bool {
                std::ptr::addr_eq(*self as *const $t, *other as *const $t)
            }
        }
    )*};
}
content_keys!(Item, dyn LiquidT, dyn UnlockableT, dyn BlockT);

/// `assign` for an `ObjectMap` field, kept as a list of entries.
pub fn patch_map_entries<K: MapKey, V: PatchValue>(slot: &'static RefCell<Vec<(K, V)>>, at: &str, path: &[&str], value: &JsonValue, cx: &PatchCx) {
    let previous = slot.borrow().clone();
    let mut next = previous.clone();
    let mut changed = false;

    let mut patch_one = |path: &[&str], value: &JsonValue| {
        let (key_name, rest) = (path[0], &path[1..]);
        let Some(key) = read_key::<K>(at, key_name, cx) else { return };
        let index = next.iter().position(|(k, _)| k.same_key(&key));
        let at = format!("{at}.{key_name}");
        match (index, rest) {
            (Some(i), []) if is_removal(value) => {
                next.remove(i);
                changed = true;
            }
            (None, []) if is_removal(value) => {}
            (Some(i), _) => changed |= next[i].1.patch(&at, rest, value, cx),
            (None, []) => {
                if let Some(v) = cx.read::<V>(&at, value) {
                    next.push((key, v));
                    changed = true;
                }
            }
            (None, _) => cx.patcher.warn(&format!("No key found: '{key_name}'")),
        }
    };

    match path {
        [] if edits_in_place(value) => cx.each_child(value, |path, child| patch_one(path, child)),
        [] => cx.patcher.warn(&format!("Failed to read value {at} = {value}\nSerializationException: Expected an object")),
        _ => patch_one(path, value),
    }

    if changed {
        cx.patcher.reset(Box::new(move || *slot.borrow_mut() = previous));
        *slot.borrow_mut() = next;
    }
}

impl PatchValue for crate::world::blocks::attributes::Attributes {
    /// `attributes: {...}` replaces the attributes, `attributes.heat: 10` changes one.
    fn patch(&mut self, at: &str, path: &[&str], value: &JsonValue, cx: &PatchCx) -> bool {
        let [name] = path else { return replace(self, at, path, value, cx) };
        let Some(key) = Attribute::get_or_null(name) else {
            cx.patcher.warn(&format!("Unknown attribute: '{name}'"));
            return false;
        };
        if !value.is_number() {
            cx.patcher.warn(&format!("Attribute value must be a number: '{value}'"));
            return false;
        }
        self.set(key, value.as_float());
        true
    }
}

// ---- shared objects

/// `assign(object, field, value)`: `path` designates a field of `object`, or `value` is an object with the fields to assign.
pub fn patch_object(owner: Visited, object: &'static dyn FieldTable, at: &str, path: &[&str], value: &JsonValue, cx: &PatchCx) {
    cx.patcher.visiting(owner, || match path {
        [] => cx.each_child(value, |path, child| patch_field(owner, object, at, path, child, cx)),
        _ => patch_field(owner, object, at, path, value, cx),
    });
}

fn patch_field(owner: Visited, object: &'static dyn FieldTable, at: &str, path: &[&str], value: &JsonValue, cx: &PatchCx) {
    let Some((field, rest)) = path.split_first() else { return };
    let field_at = format!("{at}.{field}");

    if rest.is_empty() {
        if let Visited::Content(c) = owner {
            if cx.patcher.assign_special(c, field, value, cx) {
                return;
            }
        }
    }

    let mut class: Option<&'static dyn FieldTable> = Some(object);
    while let Some(table) = class {
        if table.no_patch_own(field) {
            cx.patcher.warn(&format!("Field '{field_at}' cannot be edited."));
            return;
        }
        if table.patch_own(field, &field_at, rest, value, cx) {
            return;
        }
        class = table.parent();
    }
    cx.patcher.warn(&format!("Unknown field '{field}' for class '{}'", object.class_name()));
}

/// `assignValue` for a reference to a shared object: replaced by a string/array or a `{type: ...}` object, edited in place otherwise.
macro_rules! shared_objects {
    ($($t:ty => |$o:ident| $visited:expr, $table:expr;)*) => {$(
        impl PatchValue for &'static $t {
            fn patch(&mut self, at: &str, path: &[&str], value: &JsonValue, cx: &PatchCx) -> bool {
                if path.is_empty() && !edits_in_place(value) {
                    return replace(self, at, path, value, cx);
                }
                let $o: &'static $t = *self;
                match $table {
                    Some(table) => patch_object($visited, table, at, path, value, cx),
                    None => cx.patcher.warn(&format!("Unknown field: '{at}'")),
                }
                false
            }
        }
    )*};
}
shared_objects! {
    Item => |o| Visited::Content(o), Some(o as &'static dyn FieldTable);
    StatusEffect => |o| Visited::Content(o), Some(o as &'static dyn FieldTable);
    crate::type_::planet::Planet => |o| Visited::Content(o), Some(o as &'static dyn FieldTable);
    crate::type_::sector_preset::SectorPreset => |o| Visited::Content(o), Some(o as &'static dyn FieldTable);
    crate::entities::bullet::mass_driver_bolt::MassDriverBolt => |o| Visited::Content(o), Some(o as &'static dyn FieldTable);
    dyn BlockT => |o| Visited::Content(o), tables::fields_of(o);
    dyn LiquidT => |o| Visited::Content(o), tables::fields_of(o);
    dyn UnitTypeT => |o| Visited::Content(o), tables::fields_of(o);
    dyn UnlockableT => |o| Visited::Content(o), tables::fields_of(o);
    dyn BulletTypeT => |o| Visited::Content(o), tables::fields_of(o);
    dyn WeaponT => |o| Visited::Weapon(o), Some(tables::weapon_fields(o));
    dyn AbilityT => |o| Visited::Other, Some(tables::ability_fields(o));
    dyn DrawPartT => |o| Visited::Other, tables::draw_part_fields(o);
    dyn DrawBlockT => |o| Visited::Other, tables::draw_block_fields(o);
    dyn ShootPatternT => |o| Visited::Other, Some(tables::shoot_pattern_fields(o));
    dyn EffectT => |o| Visited::Other, tables::effect_fields(o);
    dyn ConsumeT => |o| Visited::Other, tables::consume_fields(o);
}

// ---- the values that only patches read (`classParsers` and `Json.readValue` of the plan classes)

/// `Json.readFields` of a class kept by value: starts from its default object, ignores the unknown fields.
fn read_struct<T: PatchValue>(mut object: T, v: &JsonValue, set: impl Fn(&mut T, &str, &JsonValue) -> Option<Result<(), String>>) -> Result<T, String> {
    if !v.is_object() {
        return Err(format!("SerializationException: Expecting an object, but found: '{v}'"));
    }
    let mut child = v.child();
    while let Some(c) = child {
        let name = c.name().unwrap_or_default();
        if let Some(r) = set(&mut object, &name, &c) {
            r?;
        }
        child = c.next();
    }
    Ok(object)
}

macro_rules! struct_from_json {
    ($t:ty, $default:expr, { $($java:literal => $field:ident),* $(,)? }) => {
        impl FromJson for $t {
            fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String> {
                read_struct($default, v, |o: &mut $t, name, value| {
                    Some(match name {
                        $($java => FromJson::from_json(value, cx).map(|x| o.$field = x),)*
                        _ => return None,
                    })
                })
            }
        }
    };
}
struct_from_json!(crate::world::blocks::units::unit_factory::UnitPlan, Self::new_empty(), { "unit" => unit, "requirements" => requirements, "time" => time });
struct_from_json!(crate::world::blocks::units::unit_assembler::AssemblerUnitPlan, Self::new_empty(), {
    "unit" => unit, "requirements" => requirements, "itemReq" => item_req, "liquidReq" => liquid_req, "time" => time
});
struct_from_json!(crate::type_::unit_type::UnitEngine, Self::new(0.0, 0.0, 0.0, 0.0), { "x" => x, "y" => y, "radius" => radius, "rotation" => rotation, "color" => color });
struct_from_json!(crate::entities::part::draw_part::PartMove, Self::default(), { "progress" => progress, "x" => x, "y" => y, "gx" => gx, "gy" => gy, "rot" => rot });

struct_from_json!(crate::game::campaign_rules::CampaignRules, Self::new(), {
    "difficulty" => difficulty, "fog" => fog, "hideSpawns" => hide_spawns, "sectorInvasion" => sector_invasion, "randomWaveAI" => random_wave_ai,
    "legacyLaunchPads" => legacy_launch_pads, "rtsAI" => rts_ai, "clearSectorOnLose" => clear_sector_on_lose, "pauseDisabled" => pause_disabled
});
struct_from_json!(crate::entities::part::draw_part::PartParams, Self::default(), {
    "warmup" => warmup, "reload" => reload, "smoothReload" => smooth_reload, "heat" => heat, "recoil" => recoil, "life" => life, "charge" => charge,
    "x" => x, "y" => y, "rotation" => rotation, "sideOverride" => side_override, "sideMultiplier" => side_multiplier
});

impl FromJson for &'static crate::entities::bullet::mass_driver_bolt::MassDriverBolt {
    /// `classParsers.put(MassDriverBolt.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String> {
        let result = crate::entities::bullet::mass_driver_bolt::MassDriverBolt::new();
        crate::mod_::parse_fields::read_fields(result, v, cx)?;
        cx.parser.created(Created::Content(result));
        Ok(result)
    }
}

impl FromJson for crate::type_::payload_stack::PayloadStack {
    /// The `payloaditem/amount` syntax: a unit or a block.
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String> {
        use crate::ctype::content_type::ContentType;
        if let Some((name, amount)) = v.as_string().filter(|_| v.is_string()).as_deref().and_then(|s| s.split_once('/')) {
            let content = [ContentType::unit, ContentType::block].into_iter().find_map(|t| cx.parser.locate(t, name)).and_then(|c| c.as_unlockable());
            let item = content.unwrap_or_else(|| crate::content::blocks::Blocks::router());
            return Ok(Self { item, amount: Strings::parse_int_or(amount, 1) });
        }
        let item = <&'static dyn UnlockableT>::from_json(&v.get("item").ok_or("SerializationException: PayloadStack needs an 'item'")?, cx)?;
        Ok(Self { item, amount: v.get_int_or("amount", 1) })
    }
}

impl FromJson for &'static crate::type_::planet::Planet {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String> {
        let c = cx.parser.content_by_name(crate::ctype::content_type::ContentType::planet, &v.as_string().unwrap_or_default())?;
        Ok(c.find_class::<crate::type_::planet::Planet>().expect("ClassCastException: not a Planet"))
    }
}

fn string_of(v: &JsonValue, what: &str) -> Result<String, String> {
    if !v.is_string() {
        return Err(format!("IllegalArgumentException: {what} must be strings."));
    }
    Ok(v.as_string().unwrap_or_default())
}

impl FromJson for &'static crate::ai::unit_command::UnitCommand {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Self, String> {
        let name = string_of(v, "Unit commands")?;
        crate::vars::Vars::content()
            .get_by_name(crate::ctype::content_type::ContentType::unitCommand, Some(&name))
            .and_then(|c| c.find_class::<crate::ai::unit_command::UnitCommand>())
            .ok_or_else(|| format!("IllegalArgumentException: Unknown unit command name: {name}"))
    }
}

impl FromJson for &'static crate::ai::unit_stance::UnitStance {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Self, String> {
        let name = string_of(v, "Unit stances")?;
        crate::vars::Vars::content()
            .get_by_name(crate::ctype::content_type::ContentType::unitStance, Some(&name))
            .and_then(|c| c.find_class::<crate::ai::unit_stance::UnitStance>())
            .ok_or_else(|| format!("IllegalArgumentException: Unknown unit stance name: {name}"))
    }
}

impl FromJson for &'static crate::game::team::Team {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Self, String> {
        use crate::game::team::Team;
        let text = v.as_string().unwrap_or_default();
        if v.is_string() {
            return Team::base_teams().iter().flatten().copied().find(|t| *t.name.borrow() == text).ok_or_else(|| format!("IllegalArgumentException: Unknown team: {text}"));
        }
        if v.is_number() && (0..Team::all().len() as i32).contains(&v.as_int()) {
            return Ok(Team::get(v.as_int()));
        }
        Err(format!("IllegalArgumentException: Unknown team: {text}. Team must either be a string or a number."))
    }
}

impl FromJson for &'static dyn crate::graphics::cache_layer::CacheLayerT {
    /// `field(CacheLayer.class, data)`
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Self, String> {
        let name = v.as_string().unwrap_or_default();
        crate::graphics::cache_layer::CacheLayer::by_name(&name).ok_or_else(|| format!("RuntimeException: CacheLayer: not found: '{name}'"))
    }
}

impl FromJson for crate::entities::units_class::Sortf {
    /// `field(UnitSorts.class, data)`
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Self, String> {
        use crate::entities::unit_sorts::UnitSorts as U;
        let name = v.as_string().unwrap_or_default();
        Ok(match name.as_str() {
            "closest" => U::closest(),
            "farthest" => U::farthest(),
            "strongest" => U::strongest(),
            "weakest" => U::weakest(),
            "mostArmor" => U::most_armor(),
            "leastArmor" => U::least_armor(),
            "mostShield" => U::most_shield(),
            "leastShield" => U::least_shield(),
            _ => return Err(format!("RuntimeException: UnitSorts: not found: '{name}'")),
        })
    }
}

impl FromJson for &'static dyn ConsumeT {
    /// `classParsers.put(Consume.class, ...)` and `ConsumeLiquidBase.class`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String> {
        let name = v.get_string_or("type", "").unwrap_or_default();
        v.remove("type");
        let (object, fields) = tables::make_consume(&name).ok_or_else(|| format!("IllegalArgumentException: Type not found: {name}"))?;
        crate::mod_::parse_fields::read_fields(fields, v, cx)?;
        Ok(object)
    }
}

/// `Rc<T>` values are not edited in place.
impl<T: FromJson + 'static> PatchValue for Rc<T> {}
