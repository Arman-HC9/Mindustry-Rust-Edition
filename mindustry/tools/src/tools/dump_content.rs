// no Java equivalent: a diagnostic for the content and the JSON mods (its Java twin is oracle/modcheck/ModDump.java)

//! `mindustry-tools dump-content <data folder> <out>`: loads the game with the mods of a data folder and writes every field of every
//! content, one `<type>:<name>.<field>... = <value>` line per value, nested objects (weapons, bullets, effects, drawers, parts, consumers)
//! included. `tools/content-compare.sh` compares it with what the original game writes for the same folder: a difference is a value that
//! the port sets wrongly, a line that only Java has is a field that the port does not know.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::fmt::Write;
use std::rc::Rc;
use std::sync::Arc;

use arc_core::audio::music::Music;
use arc_core::audio::random_sound::RandomSound;
use arc_core::audio::sound::Sound;
use arc_core::graphics::blending::Blending;
use arc_core::graphics::color::Color;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vec3::Vec3;
use arc_core::math::interp::Interp;
use arc_core::rt::java::float_to_string;
use arc_core::struct_::object_float_map::ObjectFloatMap;
use arc_core::struct_::object_set::ObjectSet;
use mindustry::ai::unit_command::UnitCommand;
use mindustry::ai::unit_stance::UnitStance;
use mindustry::content::fx::Fx;
use mindustry::content::tech_tree::TechNode;
use mindustry::ctype::content::{ContentExt, ContentT};
use mindustry::ctype::content_type::ContentType;
use mindustry::ctype::unlockable_content::UnlockableT;
use mindustry::entities::abilities::ability::AbilityT;
use mindustry::entities::bullet::bullet_type::BulletTypeT;
use mindustry::entities::effect_class::EffectT;
use mindustry::entities::part::draw_part::{DrawPartT, PartMove, PartParams, PartProgress};
use mindustry::entities::pattern::shoot_pattern::ShootPatternT;
use mindustry::entities::units_class::Sortf;
use mindustry::game::team::Team;
use mindustry::gen_::{Musics, Sounds};
use mindustry::graphics::cache_layer::{CacheLayer, CacheLayerT};
use mindustry::mod_::class_tables as tables;
use mindustry::mod_::parse_fields::FieldTable;
use mindustry::type_::item::Item;
use mindustry::type_::item_stack::ItemStack;
use mindustry::type_::liquid::LiquidT;
use mindustry::type_::liquid_stack::LiquidStack;
use mindustry::type_::payload_stack::PayloadStack;
use mindustry::type_::planet::Planet;
use mindustry::type_::sector_preset::SectorPreset;
use mindustry::type_::status_effect::StatusEffect;
use mindustry::type_::unit_type::{UnitEngine, UnitTypeT};
use mindustry::type_::weapon::WeaponT;
use mindustry::vars::Vars;
use mindustry::world::block::BlockT;
use mindustry::world::blocks::attributes::Attributes;
use mindustry::world::blocks::units::unit_assembler::AssemblerUnitPlan;
use mindustry::world::blocks::units::unit_factory::UnitPlan;
use mindustry::world::consumers::consume::ConsumeT;
use mindustry::world::draw::draw_block::DrawBlockT;
use mindustry::world::meta::attribute::Attribute;
use mindustry::world::meta::block_flag::BlockFlag;
use mindustry::world::meta::build_visibility::BuildVisibility;

use crate::tools::headless_setup;

fn f(v: f32) -> String {
    float_to_string(if v == 0.0 { 0.0 } else { v })
}

fn f3(v: f32) -> String {
    let s = format!("{v:.3}");
    if s == "-0.000" { "0.000".into() } else { s }
}

fn key(c: &dyn ContentT) -> String {
    format!("{}:{}", c.get_content_type().name(), c.as_mappable().map(|m| m.name.clone()).unwrap_or_default())
}

struct Dump {
    out: String,
    stack: Vec<*const ()>,
    params: [PartParams; 2],
}

/// A value of a field, written at `path`.
trait DumpValue {
    fn dump(&self, path: &str, d: &mut Dump);
}

macro_rules! text_values {
    ($($t:ty => |$o:ident| $text:expr;)*) => {$(
        impl DumpValue for $t {
            fn dump(&self, path: &str, d: &mut Dump) {
                let $o = self;
                d.line(path, &$text);
            }
        }
    )*};
}
text_values! {
    f32 => |o| f(*o);
    f64 => |o| arc_core::rt::java::double_to_string(*o);
    i8 => |o| o.to_string();
    i16 => |o| o.to_string();
    i32 => |o| o.to_string();
    i64 => |o| o.to_string();
    bool => |o| o.to_string();
    String => |o| format!("\"{o}\"");
    Color => |o| o.to_string();
    Vec2 => |o| format!("{},{}", f(o.x), f(o.y));
    Vec3 => |o| format!("{},{},{}", f(o.x), f(o.y), f(o.z));
    Rect => |o| format!("{},{},{},{}", f(o.x), f(o.y), f(o.width), f(o.height));
    &'static dyn Interp => |o| format!("interp {} {} {} {} {} {}", f3(o.apply(0.0)), f3(o.apply(0.1)), f3(o.apply(0.3)), f3(o.apply(0.5)), f3(o.apply(0.8)), f3(o.apply(1.0)));
    &'static Item => |o| key(*o);
    &'static StatusEffect => |o| key(*o);
    &'static Planet => |o| key(*o);
    &'static SectorPreset => |o| key(*o);
    &'static UnitCommand => |o| key(*o);
    &'static UnitStance => |o| key(*o);
    &'static dyn BlockT => |o| key(*o);
    &'static dyn LiquidT => |o| key(*o);
    &'static dyn UnitTypeT => |o| key(*o);
    &'static dyn UnlockableT => |o| key(*o);
    &'static Team => |o| format!("team:{}", o.name.borrow());
    &'static Attribute => |o| format!("attribute:{}", o.name);
    ItemStack => |o| format!("{}*{}", key(o.item), o.amount);
    LiquidStack => |o| format!("{}*{}", key(o.liquid), f(o.amount));
    PayloadStack => |o| format!("{}*{}", key(o.item), o.amount);
    BlockFlag => |o| format!("{o:?}");
    mindustry::world::meta::block_group::BlockGroup => |o| format!("{o:?}");
    mindustry::type_::category::Category => |o| format!("{o:?}");
}

impl DumpValue for PartProgress {
    fn dump(&self, path: &str, d: &mut Dump) {
        let text = format!("progress {} {}", f3(self.get(&d.params[0])), f3(self.get(&d.params[1])));
        d.line(path, &text);
    }
}

impl DumpValue for Arc<Sound> {
    fn dump(&self, path: &str, d: &mut Dump) {
        if let Some(n) = Sounds::NAMES.iter().find(|n| Sounds::by_name(n).is_some_and(|s| Arc::ptr_eq(&s, self))) {
            d.line(path, &format!("sound:{n}"));
        } else if Arc::ptr_eq(self, &Sounds::none()) {
            d.line(path, "sound:none");
        } else if Arc::ptr_eq(self, &Sounds::unset()) {
            d.line(path, "sound:unset");
        } else {
            RandomSound::sounds(self).dump(&format!("{path}.sounds"), d);
        }
    }
}

impl DumpValue for Arc<Music> {
    fn dump(&self, path: &str, d: &mut Dump) {
        let name = Musics::NAMES.iter().find(|n| Musics::by_name(n).is_some_and(|s| Arc::ptr_eq(&s, self)));
        d.line(path, &name.map_or("?Music".into(), |n| format!("music:{n}")));
    }
}

impl DumpValue for Blending {
    fn dump(&self, path: &str, d: &mut Dump) {
        let name = [("normal", Blending::normal), ("additive", Blending::additive), ("disabled", Blending::disabled)].into_iter().find(|(_, b)| b == self);
        d.line(path, &name.map_or("?Blending".into(), |(n, _)| format!("blending:{n}")));
    }
}

impl DumpValue for &'static dyn CacheLayerT {
    fn dump(&self, path: &str, d: &mut Dump) {
        let name = ["water", "mud", "cryofluid", "tar", "slag", "arkycite", "space", "normal", "walls"]
            .into_iter()
            .find(|n| CacheLayer::by_name(n).is_some_and(|l| std::ptr::addr_eq(l as *const dyn CacheLayerT, *self as *const dyn CacheLayerT)));
        d.line(path, &name.map_or("?CacheLayer".into(), |n| format!("layer:{n}")));
    }
}

impl DumpValue for &'static BuildVisibility {
    fn dump(&self, path: &str, d: &mut Dump) {
        use BuildVisibility as B;
        let all = [
            ("hidden", B::hidden()),
            ("shown", B::shown()),
            ("debugOnly", B::debugOnly()),
            ("editorOnly", B::editorOnly()),
            ("coreZoneOnly", B::coreZoneOnly()),
            ("worldProcessorOnly", B::worldProcessorOnly()),
            ("sandboxOnly", B::sandboxOnly()),
            ("campaignOnly", B::campaignOnly()),
            ("legacyLaunchPadOnly", B::legacyLaunchPadOnly()),
        ];
        let name = all.iter().find(|(_, v)| std::ptr::eq(*v, *self));
        d.line(path, &name.map_or("?BuildVisibility".into(), |(n, _)| format!("visibility:{n}")));
    }
}

impl DumpValue for Attributes {
    fn dump(&self, path: &str, d: &mut Dump) {
        let mut copy = self.clone();
        for a in Attribute::all() {
            let v = copy.get(a);
            if v != 0.0 {
                d.line(&format!("{path}[{}]", a.name), &f(v));
            }
        }
    }
}

impl DumpValue for &'static TechNode {
    fn dump(&self, path: &str, d: &mut Dump) {
        let needs: Vec<String> = self.requirements.borrow().iter().map(|s| s.to_string()).collect();
        let parent = self.parent.get().map_or("root".into(), |p| key(p.content));
        d.line(path, &format!("{parent} depth {} needs [{}]", self.depth.get(), needs.join(", ")));
        for (i, o) in self.objectives.borrow().iter().enumerate() {
            d.line(&format!("{path}.objective.{i}"), &o.java_to_string());
        }
    }
}

impl<T: DumpValue> DumpValue for Option<T> {
    fn dump(&self, path: &str, d: &mut Dump) {
        match self {
            Some(v) => v.dump(path, d),
            None => d.line(path, "null"),
        }
    }
}

impl<T: DumpValue> DumpValue for Vec<T> {
    fn dump(&self, path: &str, d: &mut Dump) {
        d.line(&format!("{path}.size"), &self.len().to_string());
        for (i, v) in self.iter().enumerate() {
            v.dump(&format!("{path}.{i}"), d);
        }
    }
}

/// `ObjectMap` fields are kept as entries.
impl<K: ContentKey, V: DumpValue> DumpValue for Entries<'_, K, V> {
    fn dump(&self, path: &str, d: &mut Dump) {
        d.line(&format!("{path}.size"), &self.0.len().to_string());
        for (k, v) in self.0 {
            v.dump(&format!("{path}[{}]", k.key()), d);
        }
    }
}

struct Entries<'a, K, V>(&'a Vec<(K, V)>);

trait ContentKey {
    fn key(&self) -> String;
}
macro_rules! content_keys {
    ($($t:ty),*) => {$(impl ContentKey for $t { fn key(&self) -> String { key(*self) } })*};
}
content_keys!(&'static Item, &'static dyn LiquidT, &'static dyn UnlockableT, &'static dyn BlockT, &'static StatusEffect);

impl DumpValue for ObjectFloatMap<&'static Item> {
    fn dump(&self, path: &str, d: &mut Dump) {
        d.line(&format!("{path}.size"), &self.size().to_string());
        for e in self.iter() {
            d.line(&format!("{path}[{}]", key(*e.0)), &f(e.1));
        }
    }
}

impl DumpValue for ObjectSet<&'static StatusEffect> {
    fn dump(&self, path: &str, d: &mut Dump) {
        let all: BTreeSet<String> = self.iter().map(|e| key(*e)).collect();
        d.line(path, &format!("[{}]", all.into_iter().collect::<Vec<_>>().join(", ")));
    }
}

impl DumpValue for arc_core::struct_::enum_set::EnumSet<BlockFlag> {
    fn dump(&self, path: &str, d: &mut Dump) {
        let all: BTreeSet<String> = self.array.iter().map(|e| format!("{e:?}")).collect();
        d.line(path, &format!("[{}]", all.into_iter().collect::<Vec<_>>().join(", ")));
    }
}

macro_rules! object_values {
    ($($t:ty => |$o:ident| $fields:expr;)*) => {$(
        impl DumpValue for &'static $t {
            fn dump(&self, path: &str, d: &mut Dump) {
                let $o = *self;
                match $fields {
                    Some(t) => d.object(path, $o as *const $t as *const (), t),
                    None => d.line(path, "?"),
                }
            }
        }
    )*};
}
object_values! {
    dyn WeaponT => |o| Some(tables::weapon_fields(o));
    dyn AbilityT => |o| Some(tables::ability_fields(o));
    dyn ShootPatternT => |o| Some(tables::shoot_pattern_fields(o));
    dyn DrawPartT => |o| tables::draw_part_fields(o);
    dyn DrawBlockT => |o| tables::draw_block_fields(o);
    dyn ConsumeT => |o| tables::consume_fields(o);
}

impl DumpValue for &'static dyn EffectT {
    fn dump(&self, path: &str, d: &mut Dump) {
        if let Some(n) = Fx::NAMES.iter().find(|n| Fx::by_name(n).is_some_and(|e| std::ptr::addr_eq(e as *const _, *self as *const dyn EffectT))) {
            d.line(path, &format!("fx:{n}"));
        } else if let Some(t) = tables::effect_fields(*self) {
            d.object(path, *self as *const dyn EffectT as *const (), t);
        }
    }
}

impl DumpValue for &'static dyn BulletTypeT {
    fn dump(&self, path: &str, d: &mut Dump) {
        d.line(&format!("{path}.id"), &self.content().id.get().to_string());
        if let Some(t) = tables::fields_of(*self) {
            d.object(path, *self as *const dyn BulletTypeT as *const (), t);
        }
    }
}

macro_rules! struct_values {
    ($($t:ty, $name:literal { $($java:literal => $field:ident),* };)*) => {$(
        impl DumpValue for $t {
            fn dump(&self, path: &str, d: &mut Dump) {
                d.line(&format!("{path}.class"), $name);
                $(self.$field.dump(&format!("{path}.{}", $java), d);)*
            }
        }
    )*};
}
struct_values! {
    PartMove, "PartMove" { "progress" => progress, "x" => x, "y" => y, "gx" => gx, "gy" => gy, "rot" => rot };
    UnitEngine, "UnitEngine" { "x" => x, "y" => y, "radius" => radius, "rotation" => rotation, "color" => color };
    UnitPlan, "UnitPlan" { "unit" => unit, "requirements" => requirements, "time" => time };
    AssemblerUnitPlan, "AssemblerUnitPlan" { "unit" => unit, "requirements" => requirements, "itemReq" => item_req, "liquidReq" => liquid_req, "time" => time };
}

impl DumpValue for Sortf {
    fn dump(&self, path: &str, d: &mut Dump) {
        use mindustry::entities::unit_sorts::UnitSorts as U;
        let all = [
            ("closest", U::closest()),
            ("farthest", U::farthest()),
            ("strongest", U::strongest()),
            ("weakest", U::weakest()),
            ("mostArmor", U::most_armor()),
            ("leastArmor", U::least_armor()),
            ("mostShield", U::most_shield()),
            ("leastShield", U::least_shield()),
        ];
        let name = all.iter().find(|(_, s)| same_sort(s, self));
        d.line(path, &name.map_or("?Sortf".into(), |(n, _)| format!("sort:{n}")));
    }
}

fn same_sort(a: &Sortf, b: &Sortf) -> bool {
    Rc::as_ptr(a) as *const () == Rc::as_ptr(b) as *const () && Rc::ptr_eq(a, b)
}

/// Writes the value of a field if its cell is one of the known types.
macro_rules! try_cells {
    ($v:expr, $path:expr, $d:expr; cell $($c:ty),*; refcell $($r:ty),*; plain $($p:ty),*; map $(($k:ty, $mv:ty)),*) => {
        $(if let Some(c) = $v.downcast_ref::<Cell<$c>>() { c.get().dump($path, $d); return true; })*
        $(if let Some(c) = $v.downcast_ref::<RefCell<$r>>() { c.borrow().dump($path, $d); return true; })*
        $(if let Some(c) = $v.downcast_ref::<$p>() { c.dump($path, $d); return true; })*
        $(if let Some(c) = $v.downcast_ref::<RefCell<Vec<($k, $mv)>>>() { Entries(&*c.borrow()).dump($path, $d); return true; })*
    };
}

fn cell(v: &dyn Any, path: &str, d: &mut Dump) -> bool {
    try_cells!(v, path, d;
        cell f32, f64, i8, i16, i32, i64, bool, Color, Option<Color>, Vec2, Vec3, Blending,
            &'static dyn EffectT, Option<&'static dyn EffectT>, &'static dyn Interp, Option<&'static dyn Interp>, &'static dyn LiquidT, Option<&'static dyn LiquidT>,
            &'static dyn BlockT, Option<&'static dyn BlockT>, Option<&'static dyn UnitTypeT>, Option<&'static StatusEffect>, Option<&'static dyn BulletTypeT>,
            &'static dyn DrawBlockT, Option<&'static dyn DrawBlockT>, Option<&'static Item>, Option<&'static dyn ConsumeT>, Option<&'static Planet>,
            Option<&'static TechNode>, Option<&'static dyn ShootPatternT>, &'static dyn ShootPatternT, Option<&'static dyn CacheLayerT>,
            &'static Attribute, Option<&'static Attribute>, &'static BuildVisibility, Option<&'static Team>, Option<&'static UnitCommand>,
            mindustry::world::meta::block_group::BlockGroup, mindustry::type_::category::Category, Option<&'static SectorPreset>;
        refcell String, Option<String>, Option<Vec<String>>, Arc<Sound>, Arc<Music>, PartProgress, Sortf, Attributes, Vec<bool>, Vec<f32>, Vec<i32>, Vec<Color>, Vec<Rect>,
            Vec<&'static dyn DrawPartT>, Vec<&'static dyn ConsumeT>, Vec<&'static dyn EffectT>, Vec<&'static dyn BulletTypeT>, Vec<&'static dyn DrawBlockT>,
            Vec<&'static dyn ShootPatternT>, Vec<&'static dyn AbilityT>, Vec<&'static dyn WeaponT>, Vec<PartMove>, Vec<UnitEngine>, Vec<UnitPlan>, Vec<AssemblerUnitPlan>,
            Vec<&'static Planet>, Option<Vec<&'static Planet>>, Vec<&'static dyn UnlockableT>, Vec<&'static dyn LiquidT>, Vec<&'static StatusEffect>, Vec<&'static Item>,
            Option<Vec<&'static Item>>, Vec<&'static dyn BlockT>, Vec<Vec<&'static dyn UnitTypeT>>, Vec<&'static UnitCommand>, Vec<&'static UnitStance>, Vec<Option<BlockFlag>>,
            Vec<ItemStack>, Option<Vec<ItemStack>>, Option<ItemStack>, Option<LiquidStack>, Vec<LiquidStack>, Option<Vec<LiquidStack>>, Vec<PayloadStack>, Vec<&'static TechNode>,
            ObjectFloatMap<&'static Item>, Option<ObjectFloatMap<&'static Item>>, ObjectSet<&'static StatusEffect>, arc_core::struct_::enum_set::EnumSet<BlockFlag>;
        plain f32, i32, bool, String, &'static Item, &'static dyn LiquidT, Vec<ItemStack>, Vec<LiquidStack>, Vec<PayloadStack>, Vec<&'static dyn UnlockableT>;
        map (&'static Item, &'static dyn BulletTypeT), (&'static dyn LiquidT, &'static dyn BulletTypeT), (&'static dyn UnlockableT, &'static dyn BulletTypeT),
            (&'static dyn BlockT, &'static dyn BlockT)
    );
    false
}

impl Dump {
    fn line(&mut self, path: &str, value: &str) {
        let _ = writeln!(self.out, "{path} = {}", value.replace('\\', "\\\\").replace('\n', "\\n"));
    }

    fn object(&mut self, path: &str, id: *const (), table: &dyn FieldTable) {
        if self.stack.contains(&id) {
            self.line(path, "cycle");
            return;
        }
        self.stack.push(id);
        self.line(&format!("{path}.class"), table.class_name());
        let mut chain: Vec<&dyn FieldTable> = Vec::new();
        let mut cur = Some(table);
        while let Some(t) = cur {
            chain.push(t);
            cur = t.parent();
        }
        for t in chain.iter().rev() {
            t.each_own(&mut |name, value| {
                if matches!(name, "minfo" | "stats" | "id" | "removed") {
                    return;
                }
                let path = format!("{path}.{name}");
                // `ObjectSet` fields kept as lists
                let set: Option<BTreeSet<String>> = if let Some(l) = value.downcast_ref::<RefCell<Vec<&'static Planet>>>().filter(|_| name == "shownPlanets") {
                    Some(l.borrow().iter().map(|c| key(*c)).collect())
                } else if let Some(l) = value.downcast_ref::<RefCell<Vec<&'static dyn UnlockableT>>>().filter(|_| name == "databaseTabs") {
                    Some(l.borrow().iter().map(|c| key(*c)).collect())
                } else if let Some(l) = value.downcast_ref::<RefCell<Vec<&'static dyn LiquidT>>>().filter(|_| name == "canStayOn") {
                    Some(l.borrow().iter().map(|c| key(*c)).collect())
                } else {
                    value
                        .downcast_ref::<RefCell<Vec<&'static StatusEffect>>>()
                        .filter(|_| matches!(name, "affinities" | "opposites"))
                        .map(|l| l.borrow().iter().map(|c| key(*c)).collect())
                };
                if let Some(set) = set {
                    self.line(&path, &format!("[{}]", set.into_iter().collect::<Vec<_>>().join(", ")));
                } else if !cell(value, &path, self) {
                    // a type that this tool does not compare
                    self.line(&path, "?");
                }
            });
        }
        self.stack.pop();
    }
}

/// `dump-content`
pub fn main(args: &[String]) {
    let [data, out] = args else {
        eprintln!("usage: mindustry-tools dump-content <data folder> <out>");
        std::process::exit(2);
    };
    std::fs::write(out, dump(data)).expect("write the dump");
}

/// Loads the game with the mods of the folder `data` and returns the text of the dump.
pub fn dump(data: &str) -> String {
    headless_setup::setup_in(Some(data));

    let part = |warmup, reload, smooth_reload, heat, recoil, life, charge| PartParams { warmup, reload, smooth_reload, heat, recoil, life, charge, ..PartParams::default() };
    let mut d = Dump { out: String::new(), stack: Vec::new(), params: [part(0.3, 0.2, 0.4, 0.5, 0.6, 0.7, 0.8), part(0.9, 0.75, 0.1, 0.05, 0.35, 0.15, 0.65)] };
    for type_ in ContentType::all {
        for c in Vars::content().get_by(*type_).iter() {
            let id = c.content().id.get();
            let path = format!("{type_}:{}", c.as_mappable().map_or_else(|| id.to_string(), |m| m.name.clone()));
            d.line(&format!("{path}.id"), &id.to_string());
            match tables::fields_of(*c) {
                Some(t) => d.object(&path, *c as *const dyn ContentT as *const (), t),
                None => d.line(&path, "?"),
            }
        }
    }
    // what the "content errors" dialog shows
    let mut errors = Vec::new();
    for m in Vars::mods().list().iter() {
        for c in m.errored_content.borrow().iter() {
            let content = c.content();
            let minfo = content.minfo.borrow();
            let file = minfo.source_file.as_ref().map(|f| f.name()).unwrap_or_default();
            errors.push(format!("{}/{file}.error = {}", m.name, minfo.error.clone().unwrap_or_default().replace('\\', "\\\\").replace('\n', "\\n")));
        }
    }
    errors.sort();
    for error in errors {
        let _ = writeln!(d.out, "error:{error}");
    }
    d.out
}
