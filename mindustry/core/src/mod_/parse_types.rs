// port of: Mindustry-160.8/core/src/mindustry/mod/ContentParser.java (`classParsers` and the typed reads of `Json.readValue`)

//! `FromJson` for the field types that mods can set: content references by name, effects, sounds, regions, item/liquid stacks,
//! the polymorphic families (`{type: "ClassName", ...}`: drawers, bullets, parts, abilities, weapons, shoot patterns) and the
//! `PartProgress` expression language.

use std::sync::Arc;

use arc_core::audio::music::Music;
use arc_core::audio::sound::Sound;
use arc_core::core::Core;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vec3::Vec3;
use arc_core::rt::throwable::{try_catch, Throwable};
use arc_core::util::serialization::json::JsonSerializable;
use arc_core::util::serialization::json_value::JsonValue;
use arc_core::util::strings::Strings;
use arc_ext_g3d::math::geom::mat3_d::Mat3D;

use crate::content::loadouts::Loadouts;
use crate::ctype::content_type::ContentType;
use crate::entities::abilities::ability::AbilityT;
use crate::entities::bullet::bullet_type::BulletTypeT;
use crate::entities::effect_class::EffectT;
use crate::entities::part::draw_part::{DrawPartT, PartProgress};
use crate::entities::pattern::shoot_pattern::ShootPatternT;
use crate::game::schematic::Schematic;
use crate::game::schematics::Schematics;
use crate::game::spawn_group::SpawnGroup;
use crate::io::json_io::JsonIO;
use crate::maps::generators::planet_generator::PlanetGeneratorT;
use crate::maps::planet::asteroid_generator::AsteroidGenerator;
use crate::mod_::class_map;
use crate::mod_::parse_fields::{check_null_fields, no_such_field, array_from_json, read_object, struct_from_json, FromJson, Made, ParseCx};
use crate::mod_::patch_fields::Created;
use crate::type_::item::Item;
use crate::type_::item_stack::ItemStack;
use crate::type_::liquid::LiquidT;
use crate::type_::liquid_stack::LiquidStack;
use crate::type_::sector_preset::SectorPreset;
use crate::type_::status_effect::StatusEffect;
use crate::type_::unit_type::UnitTypeT;
use crate::type_::weapon::WeaponT;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::draw::draw_block::DrawBlockT;

/// `data.asString()` of a value that must not be null
fn name_of(v: &JsonValue) -> Result<String, Throwable> {
    v.as_string().ok_or_else(|| "NullPointerException".into())
}

// ---- content references (`Content.class.isAssignableFrom(type)`)

impl FromJson for &'static Item {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<&'static Item, Throwable> {
        let c = cx.parser.content_by_name(ContentType::item, v)?;
        Ok(c.find_class::<Item>().expect("ClassCastException: not an Item"))
    }
}

impl FromJson for &'static StatusEffect {
    /// `classParsers.put(StatusEffect.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<&'static StatusEffect, Throwable> {
        if v.is_string() {
            let s = v.as_string().unwrap_or_default();
            return match cx.parser.locate(ContentType::status, &s) {
                Some(c) => Ok(c.find_class::<StatusEffect>().expect("ClassCastException: not a StatusEffect")),
                None => Err(format!("IllegalArgumentException: Unknown status effect: '{s}'").into()),
            };
        }
        let prefix = cx.parser.current_mod.borrow().as_ref().map(|m| format!("{}-", m.name)).unwrap_or_default();
        let effect = StatusEffect::new(&format!("{prefix}{}", v.get_string("name").as_deref().unwrap_or("null")));
        effect.minfo.borrow_mut().mod_ = cx.parser.current_mod.borrow().clone();
        // (Java overwrites the `name` field too, which only loses the prefix that its registration keeps)
        v.remove("name");
        read_object(effect, v, cx)?;
        cx.parser.created(Created::Content(effect));
        Ok(effect)
    }
}

impl FromJson for &'static dyn BlockT {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<&'static dyn BlockT, Throwable> {
        Ok(crate::world::block::Block::of(cx.parser.content_by_name(ContentType::block, v)?).this())
    }
}

impl FromJson for &'static dyn LiquidT {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<&'static dyn LiquidT, Throwable> {
        Ok(crate::type_::liquid::Liquid::of(cx.parser.content_by_name(ContentType::liquid, v)?).this())
    }
}

impl FromJson for &'static dyn UnitTypeT {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<&'static dyn UnitTypeT, Throwable> {
        Ok(crate::type_::unit_type::UnitType::of(cx.parser.content_by_name(ContentType::unit, v)?).this())
    }
}

impl FromJson for &'static dyn crate::ctype::unlockable_content::UnlockableT {
    /// `type == UnlockableContent.class`: searches across the content types.
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<&'static dyn crate::ctype::unlockable_content::UnlockableT, Throwable> {
        let name = v.as_string().unwrap_or_else(|| "null".to_string());
        for t in [ContentType::block, ContentType::item, ContentType::unit, ContentType::liquid, ContentType::planet] {
            if let Some(c) = cx.parser.locate(t, &name) {
                if let Some(u) = c.as_unlockable() {
                    cx.parser.check_content(c)?;
                    return Ok(u);
                }
            }
        }
        Err(format!("IllegalArgumentException: \"{}\": No content found with name '{}'.", v.name().unwrap_or_default(), name).into())
    }
}

// ---- assets

impl FromJson for TextureRegion {
    /// `classParsers.put(TextureRegion.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<TextureRegion, Throwable> {
        let s = name_of(v)?;
        if !Core::has_atlas() {
            return Ok(TextureRegion::default()); // (null in Java, accepted for regions on a server)
        }
        if let Some(icon) = s.strip_prefix("icon-").and_then(|n| crate::gen_::Icon::icons().get(&n.to_string()).cloned()) {
            if let Some(mut region) = icon.as_texture_region_drawable().and_then(|d| d.get_region()) {
                region.scale = 1.0 / arc_core::scene::ui::layout::scl::Scl::scl(1.0);
                return Ok(region);
            }
        }
        let result = Core::atlas().find(&s);
        if !result.found() {
            cx.parser.warn(&format!("Sprite not found: '{s}'"));
        }
        Ok(result)
    }
}

impl FromJson for Arc<Sound> {
    /// `classParsers.put(Sound.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Arc<Sound>, Throwable> {
        if v.is_array() {
            return Ok(Arc::new(arc_core::audio::random_sound::RandomSound::new(Vec::<Arc<Sound>>::from_json(v, cx)?)));
        }
        if crate::vars::Vars::headless() {
            return Ok(crate::gen_::Sounds::none()); //no reason to fetch on a server
        }
        let s = name_of(v)?;
        if let Some(f) = crate::gen_::Sounds::by_name(&s) {
            return Ok(f);
        }
        //try grabbing it from the asset manager directly (relevant for data patches)
        if let Some(f) = loaded_asset::<Arc<Sound>>(&s) {
            return Ok(f);
        }
        if !cx.parser.allow_asset_loading.get() {
            cx.parser.warn(&format!("Sound not found: {s}"));
            return Ok(crate::gen_::Sounds::none());
        }
        Ok(crate::vars::Vars::tree().load_sound(&s))
    }
}

/// The asset `name`, `name.ogg` or `name.mp3` if it is loaded.
fn loaded_asset<T: arc_core::assets::asset_descriptor::Asset + Clone>(name: &str) -> Option<T> {
    [".ogg", ".mp3", ""].iter().find_map(|ext| {
        let asset = Core::assets().get_or_null(&format!("{name}{ext}"), arc_core::assets::asset_descriptor::AssetType::of::<T>())?;
        asset.downcast::<T>().ok().map(|f| (*f).clone())
    })
}

impl FromJson for Arc<Music> {
    /// `classParsers.put(Music.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Arc<Music>, Throwable> {
        if crate::vars::Vars::headless() {
            return Ok(Arc::new(Music::new())); //no reason to fetch on a server
        }
        let s = name_of(v)?;
        if let Some(m) = crate::gen_::Musics::by_name(&s).or_else(|| loaded_asset::<Arc<Music>>(&s)) {
            return Ok(m);
        }
        if !cx.parser.allow_asset_loading.get() {
            cx.parser.warn(&format!("Music not found: {s}"));
            return Ok(Arc::new(Music::new()));
        }
        Ok(crate::vars::Vars::tree().load_music(&s))
    }
}

impl FromJson for &'static dyn arc_core::math::interp::Interp {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Self, Throwable> {
        let s = name_of(v)?;
        class_map::interp_by_name(&s).ok_or_else(|| no_such_field(&s))
    }
}

// ---- value classes

struct_from_json!(Vec2, "arc.math.geom.Vec2", Vec2::new(0.0, 0.0), { "x" => x, "y" => y });

impl FromJson for Vec3 {
    /// `classParsers.put(Vec3.class, ...)`
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Vec3, Throwable> {
        if v.is_array() {
            let values = v.as_float_array();
            let at = |i: usize| values.get(i).copied().unwrap_or_else(|| panic!("ArrayIndexOutOfBoundsException: Index {i} out of bounds for length {}", values.len()));
            return Ok(Vec3::new(at(0), at(1), at(2)));
        }
        Ok(Vec3::new(v.get_float_or("x", 0.0), v.get_float_or("y", 0.0), v.get_float_or("z", 0.0)))
    }
}

impl FromJson for Mat3D {
    /// `classParsers.put(Mat3D.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Mat3D, Throwable> {
        let mut mat = Mat3D::new();
        //transform x y z format
        if v.has("x") && v.has("y") && v.has("z") {
            mat.translate_xyz(v.get_float_or("x", 0.0), v.get_float_or("y", 0.0), v.get_float_or("z", 0.0));
            return Ok(mat);
        }

        //transform array format
        if v.is_array() && v.size() == 3 {
            mat.set_to_translation(&Vec3::from_json(v, cx)?);
            return Ok(mat);
        }

        //TODO this is kinda bad
        for val in v.iter() {
            let name = val.name().unwrap_or_default();
            match name.as_str() {
                "translate" | "trans" => {
                    mat.translate(&Vec3::from_json(v, cx)?);
                }
                "scale" | "scl" => {
                    mat.scale(&Vec3::from_json(v, cx)?);
                }
                "rotate" | "rot" => {
                    mat.rotate(&Vec3::from_json(v, cx)?, v.get_float_or("degrees", 0.0));
                }
                // (`parser.readValue(Mat3D.class, data)` reads the same object again, without end)
                "multiply" | "mul" => return Err("StackOverflowError".into()),
                "x" | "y" | "z" => {}
                _ => return Err(format!("RuntimeException: Unknown matrix transformation: '{name}'").into()),
            }
        }

        Ok(mat)
    }
}

impl FromJson for &'static dyn PlanetGeneratorT {
    /// `classParsers.put(PlanetGenerator.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, Throwable> {
        let result = AsteroidGenerator::new(); //only one type for now
        if v.is_object() {
            crate::mod_::parse_fields::read_fields(result, v, cx)?;
        }
        Ok(result)
    }
}

impl FromJson for Schematic {
    /// `classParsers.put(Schematic.class, ...)`
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Schematic, Throwable> {
        let s = name_of(v)?;
        if let Some(loadout) = Loadouts::by_name(&s) {
            return Ok(loadout.copy_data());
        }
        try_catch(|| {
            if s.starts_with(Vars::schematicBaseStart) {
                Schematics::read_base64(&s)
            } else {
                let file = Vars::tree().get(&format!("schematics/{s}.{}", Vars::schematicExtension));
                // (an `IOException` is not a `RuntimeException`: the parser wraps it)
                Schematics::read_file(&file).unwrap_or_else(|e| panic!("RuntimeException: java.io.IOException: {e}"))
            }
        })
    }
}

impl FromJson for &'static SectorPreset {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<&'static SectorPreset, Throwable> {
        Ok(cx.parser.content_by_name(ContentType::sector, v)?.find_class::<SectorPreset>().expect("ClassCastException: not a SectorPreset"))
    }
}

impl FromJson for Rect {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, Throwable> {
        //try to parse Rect as array
        if v.is_array() && v.size() == 4 {
            let at = |i: i32| v.get_index(i).expect("NullPointerException").as_float();
            return Ok(Rect::new(at(0), at(1), at(2), at(3)));
        }
        RectFields::from_json(v, cx).map(|r| r.0)
    }
}

/// The fields of a `Rect`: `{x: 0, y: 0, width: 8, height: 8}`.
struct RectFields(Rect);

impl std::ops::Deref for RectFields {
    type Target = Rect;
    fn deref(&self) -> &Rect {
        &self.0
    }
}

impl std::ops::DerefMut for RectFields {
    fn deref_mut(&mut self) -> &mut Rect {
        &mut self.0
    }
}
struct_from_json!(RectFields, "arc.math.geom.Rect", RectFields(Rect::new(0.0, 0.0, 0.0, 0.0)), { "x" => x, "y" => y, "width" => width, "height" => height });

struct_from_json!(ItemStack, "mindustry.type.ItemStack", ItemStack::new(crate::content::items::Items::copper(), 0), shorthand "item", { "item" => item, "amount" => amount });
struct_from_json!(LiquidStack, "mindustry.type.LiquidStack", LiquidStack::new(crate::content::liquids::Liquids::water(), 0.0), shorthand "liquid", { "liquid" => liquid, "amount" => amount });

impl FromJson for SpawnGroup {
    /// `SpawnGroup.read(Json json, JsonValue data)` with the Json of the parser: the items accept the `item/amount` syntax.
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, Throwable> {
        let items = if v.has("items") { v.remove("items") } else { None };
        let mut group = SpawnGroup::new_default();
        JsonSerializable::read(&mut group, JsonIO::json(), v).map_err(|e| e.to_throwable())?;
        if let Some(items) = items {
            group.items = Option::<ItemStack>::from_json(&items, cx)?;
        }
        Ok(group)
    }
}

impl FromJson for &'static crate::world::meta::attribute::Attribute {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Self, Throwable> {
        let s = name_of(v)?;
        Ok(if crate::world::meta::attribute::Attribute::exists(&s) { crate::world::meta::attribute::Attribute::get(&s) } else { crate::world::meta::attribute::Attribute::add(&s) })
    }
}

impl FromJson for crate::world::blocks::attributes::Attributes {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Self, Throwable> {
        if !v.is_object() {
            return Err("IllegalArgumentException: Attribute definitions must be objects, e.g. {heat: 10}".into());
        }
        let mut attr = crate::world::blocks::attributes::Attributes::new();
        let mut c = v.child();
        while let Some(child) = c {
            let n = child.name().unwrap_or_default();
            let a = if crate::world::meta::attribute::Attribute::exists(&n) { crate::world::meta::attribute::Attribute::get(&n) } else { crate::world::meta::attribute::Attribute::add(&n) };
            attr.set(a, child.as_float());
            c = child.next();
        }
        Ok(attr)
    }
}

// ---- effects, bullets and the other polymorphic families (`{type: "Name", ...}`)

/// The name that `resolve(base)` looks up in `ClassMap`: the first letter is capitalized.
pub(crate) fn class_name(base: &str) -> String {
    if base.chars().next().is_some_and(|c| c.is_lowercase()) { Strings::capitalize(base) } else { base.to_string() }
}

/// A constructor of a class of `ClassMap`.
type Maker<T> = fn() -> Made<T>;

/// `resolve(base, def)` among the classes of a family; without a default class an unknown name is an error.
fn resolve<T>(table: &[(&str, Maker<T>)], base: &str, default: Option<&str>, cx: &ParseCx) -> Result<Maker<T>, Throwable> {
    let find = |name: &str| table.iter().find(|(n, _)| *n == name).map(|(_, make)| *make);
    if let Some(make) = find(&class_name(base)) {
        return Ok(make);
    }
    let make = default.and_then(find).ok_or_else(|| Throwable::from(format!("IllegalArgumentException: Type not found: {base}")))?;
    if !base.is_empty() {
        cx.parser.warn_unknown_type(base, default.unwrap_or_default());
    }
    Ok(make)
}

/// `resolve(type, def)` + `make(class)` + `readFields(result, data)` of a family whose objects are built without arguments.
fn make_family<T>(table: &[(&str, Maker<T>)], data: &JsonValue, default: Option<&str>, cx: &ParseCx) -> Result<T, Throwable> {
    let made = resolve(table, &data.get_string_or("type", "").unwrap_or_default(), default, cx)?();
    data.remove("type");
    read_object(made.fields, data, cx)?;
    Ok(made.obj)
}

impl FromJson for &'static dyn EffectT {
    /// `classParsers.put(Effect.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, Throwable> {
        if v.is_string() {
            let s = v.as_string().unwrap_or_default();
            return crate::content::fx::Fx::by_name(&s).map(|e| e.this()).ok_or_else(|| no_such_field(&s));
        }
        if v.is_array() {
            let list: Vec<&'static dyn EffectT> = array_from_json(v, cx, "mindustry.entities.Effect")?;
            return Ok(crate::entities::effect::multi_effect::MultiEffect::new_effects(list).this());
        }
        make_family(class_map::EFFECT, v, Some("ParticleEffect"), cx)
    }
}

impl FromJson for &'static dyn BulletTypeT {
    /// `classParsers.put(BulletType.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, Throwable> {
        if v.is_string() {
            let s = v.as_string().unwrap_or_default();
            return bullet_by_name(&s).ok_or_else(|| no_such_field(&s));
        }
        if v.is_array() {
            let list: Vec<&'static dyn BulletTypeT> = array_from_json(v, cx, "mindustry.entities.bullet.BulletType")?;
            return Ok(crate::entities::bullet::multi_bullet_type::MultiBulletType::new_bullets(list));
        }
        // the short names (`basic`, `laser`...) go first
        let alternate = format!("{}BulletType", Strings::capitalize(&v.get_string_or("type", "basic").unwrap_or_default()));
        let make = match class_map::BULLET.iter().find(|(n, _)| *n == alternate) {
            Some((_, make)) => *make,
            None => resolve(class_map::BULLET, &v.get_string_or("type", "").unwrap_or_default(), Some("BasicBulletType"), cx)?,
        };
        let made = make();
        v.remove("type");
        made.obj.content().minfo.borrow_mut().mod_ = cx.parser.current_mod.borrow().clone();
        read_object(made.fields, v, cx)?;
        cx.parser.created(Created::Content(made.obj));
        Ok(made.obj)
    }
}

impl FromJson for &'static dyn DrawBlockT {
    /// `classParsers.put(DrawBlock.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, Throwable> {
        if v.is_string() {
            //try to instantiate
            let made = resolve(class_map::DRAW_BLOCK, &v.as_string().unwrap_or_default(), None, cx)?();
            check_null_fields(made.fields)?;
            return Ok(made.obj);
        }
        //array is shorthand for DrawMulti
        if v.is_array() {
            let list: Vec<&'static dyn DrawBlockT> = array_from_json(v, cx, "mindustry.world.draw.DrawBlock")?;
            return Ok(crate::world::draw::draw_multi::DrawMulti::new_drawers(list));
        }
        let drawer = make_family(class_map::DRAW_BLOCK, v, Some("DrawDefault"), cx)?;
        cx.parser.created(Created::Drawer(drawer));
        Ok(drawer)
    }
}

impl FromJson for &'static dyn DrawPartT {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, Throwable> {
        let part = make_family(class_map::DRAW_PART, v, Some("RegionPart"), cx)?;
        cx.parser.created(Created::Part(part));
        Ok(part)
    }
}

impl FromJson for &'static dyn ShootPatternT {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, Throwable> {
        make_family(class_map::SHOOT_PATTERN, v, Some("ShootPattern"), cx)
    }
}

impl FromJson for &'static dyn AbilityT {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, Throwable> {
        make_family(class_map::ABILITY, v, None, cx)
    }
}

impl FromJson for &'static dyn WeaponT {
    /// `classParsers.put(Weapon.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, Throwable> {
        let w = make_family(class_map::WEAPON, v, Some("Weapon"), cx)?;
        if let Some(m) = cx.parser.current_mod.borrow().as_ref() {
            let new_name = format!("{}-{}", m.name, w.weapon().name.borrow());
            *w.weapon().name.borrow_mut() = new_name;
        }
        cx.parser.created(Created::Weapon(w));
        Ok(w)
    }
}

// ---- PartProgress

impl FromJson for PartProgress {
    /// `classParsers.put(PartProgress.class, ...)`
    fn from_json(data: &JsonValue, cx: &ParseCx) -> Result<PartProgress, Throwable> {
        //simple case: it's a string or number constant
        if data.is_string() {
            return progress_constant(&data.as_string().unwrap_or_default());
        }
        if data.is_number() {
            return Ok(PartProgress::constant(data.as_float()));
        }

        if !data.has("type") {
            return Err("RuntimeException: PartProgress object need a 'type' string field. Check the PartProgress class for a list of constants.".into());
        }

        let mut base = progress_constant(&data.get_string("type").unwrap_or_default())?;

        let opval = if data.has("operation") { data.get("operation") } else if data.has("op") { data.get("op") } else { None };

        //no singular operation, check for multi-operation
        let Some(opval) = opval else {
            let ops_val = if data.has("operations") { data.get("operations") } else if data.has("ops") { data.get("ops") } else { None };
            if let Some(ops) = ops_val {
                if !ops.is_array() {
                    return Err("RuntimeException: Chained PartProgress operations must be an array.".into());
                }
                let mut c = ops.child();
                while let Some(val) = c {
                    let op = if val.has("operation") { val.get("operation") } else if val.has("op") { val.get("op") } else { None };
                    let op = op.ok_or("NullPointerException: missing operation")?;
                    base = parse_progress_op(base, &op.as_string().unwrap_or_default(), &val, cx)?;
                    c = val.next();
                }
            }
            return Ok(base);
        };

        //this is the name of the method to call
        parse_progress_op(base, &opval.as_string().unwrap_or_default(), data, cx)
    }
}

fn progress_constant(name: &str) -> Result<PartProgress, Throwable> {
    Ok(match name {
        "reload" => PartProgress::reload(),
        "smoothReload" => PartProgress::smooth_reload(),
        "warmup" => PartProgress::warmup(),
        "charge" => PartProgress::charge(),
        "recoil" => PartProgress::recoil(),
        "heat" => PartProgress::heat(),
        "life" => PartProgress::life(),
        "time" => PartProgress::time(),
        _ => return Err(no_such_field(name)),
    })
}

/// `parseProgressOp(PartProgress base, String op, JsonValue data)`
fn parse_progress_op(base: PartProgress, op: &str, data: &JsonValue, cx: &ParseCx) -> Result<PartProgress, Throwable> {
    let f = |k: &str| data.get_float(k);
    let fd = |k: &str, d: f32| data.get_float_or(k, d);
    let other = || -> Result<PartProgress, Throwable> { PartProgress::from_json(&data.get("other").ok_or("NullPointerException")?, cx) };
    Ok(match op {
        "inv" => base.inv(),
        "slope" => base.slope(),
        "clamp" => base.clamp(),
        "delay" => base.delay(f("amount")),
        "sustain" => base.sustain(fd("offset", 0.0), fd("grow", 0.0), f("sustain")),
        "shorten" => base.shorten(f("amount")),
        "compress" => base.compress(f("start"), f("end")),
        "add" => {
            if data.has("amount") {
                base.add(f("amount"))
            } else {
                base.add_progress(other()?)
            }
        }
        "blend" => base.blend(other()?, f("amount")),
        "mul" => {
            if data.has("amount") {
                base.mul(f("amount"))
            } else {
                base.mul_progress(other()?)
            }
        }
        "min" => base.min(other()?),
        "sin" => base.sin_offset(fd("offset", 0.0), f("scl"), f("mag")),
        "absin" => base.absin(f("scl"), f("mag")),
        "mod" => base.mod_(f("amount")),
        "loop" => base.loop_(f("time")),
        "curve" => {
            if data.has("interp") {
                base.curve_interp(<&'static dyn arc_core::math::interp::Interp>::from_json(&data.get("interp").unwrap(), cx)?)
            } else {
                base.curve(f("offset"), f("duration"))
            }
        }
        _ => return Err(format!("RuntimeException: Unknown operation '{op}', check PartProgress class for a list of methods.").into()),
    })
}

/// `field(Bullets.class, data)`
fn bullet_by_name(name: &str) -> Option<&'static dyn BulletTypeT> {
    use crate::content::bullets::Bullets;
    match name {
        "placeholder" => Bullets::placeholder_opt(),
        "spaceLiquid" => Bullets::space_liquid_opt(),
        "damageLightning" => Bullets::damage_lightning_opt(),
        "damageLightningGround" => Bullets::damage_lightning_ground_opt(),
        "damageLightningAir" => Bullets::damage_lightning_air_opt(),
        "fireball" => Bullets::fireball_opt(),
        _ => None,
    }
}

impl FromJson for arc_core::graphics::blending::Blending {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Self, Throwable> {
        use arc_core::graphics::blending::Blending;
        let s = name_of(v)?;
        match s.as_str() {
            "normal" => Ok(Blending::normal),
            "additive" => Ok(Blending::additive),
            "disabled" => Ok(Blending::disabled),
            _ => Err(no_such_field(&s)),
        }
    }
}

impl FromJson for &'static crate::world::meta::build_visibility::BuildVisibility {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Self, Throwable> {
        use crate::world::meta::build_visibility::BuildVisibility as B;
        let s = name_of(v)?;
        Ok(match s.as_str() {
            "hidden" => B::hidden(),
            "shown" => B::shown(),
            "debugOnly" => B::debugOnly(),
            "editorOnly" => B::editorOnly(),
            "coreZoneOnly" => B::coreZoneOnly(),
            "worldProcessorOnly" => B::worldProcessorOnly(),
            "sandboxOnly" => B::sandboxOnly(),
            "campaignOnly" => B::campaignOnly(),
            "legacyLaunchPadOnly" => B::legacyLaunchPadOnly(),
            "notLegacyLaunchPadOnly" => B::notLegacyLaunchPadOnly(),
            "lightingOnly" => B::lightingOnly(),
            "fogOnly" => B::fogOnly(),
            _ => return Err(no_such_field(&s)),
        })
    }
}
