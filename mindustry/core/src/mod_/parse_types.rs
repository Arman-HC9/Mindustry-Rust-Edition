// port of: Mindustry-160.8/core/src/mindustry/mod/ContentParser.java (`classParsers` and the typed reads of `Json.readValue`)

//! `FromJson` for the field types that mods can set: content references by name, effects, sounds, regions, item/liquid stacks,
//! the polymorphic families (`{type: "ClassName", ...}`: drawers, bullets, parts, abilities, weapons, shoot patterns) and the
//! `PartProgress` expression language.

use std::rc::Rc;
use std::sync::Arc;

use arc_core::audio::music::Music;
use arc_core::audio::sound::Sound;
use arc_core::core::Core;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vec3::Vec3;
use arc_core::util::serialization::json_value::JsonValue;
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
use crate::maps::generators::planet_generator::PlanetGeneratorT;
use crate::maps::planet::asteroid_generator::AsteroidGenerator;
use crate::mod_::class_map;
use crate::mod_::parse_fields::{read_fields, FromJson, Made, ParseCx};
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

/// `getString(name)` that throws `IllegalArgumentException` for a missing key
fn jstr(v: &JsonValue, key: &str) -> String {
    v.get_string(key).unwrap_or_else(|| panic!("IllegalArgumentException: Named value not found: {key}"))
}

fn name_of(v: &JsonValue) -> Result<String, String> {
    if v.is_null() {
        return Err("NullPointerException".to_string());
    }
    Ok(v.as_string().unwrap_or_default())
}

// ---- content references (`Content.class.isAssignableFrom(type)`)

impl FromJson for &'static Item {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<&'static Item, String> {
        let c = cx.parser.content_by_name(ContentType::item, &name_of(v)?)?;
        Ok(c.find_class::<Item>().expect("ClassCastException: not an Item"))
    }
}

impl FromJson for &'static StatusEffect {
    /// `classParsers.put(StatusEffect.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<&'static StatusEffect, String> {
        if v.is_string() {
            let s = v.as_string().unwrap_or_default();
            return match cx.parser.locate(ContentType::status, &s) {
                Some(c) => Ok(c.find_class::<StatusEffect>().expect("ClassCastException: not a StatusEffect")),
                None => Err(format!("IllegalArgumentException: Unknown status effect: '{s}'")),
            };
        }
        let prefix = cx.parser.current_mod.borrow().as_ref().map(|m| format!("{}-", m.name)).unwrap_or_default();
        let effect = StatusEffect::new(&format!("{prefix}{}", jstr(v, "name")));
        effect.minfo.borrow_mut().mod_ = cx.parser.current_mod.borrow().clone();
        // (Java overwrites the `name` field too, which only loses the prefix that its registration keeps)
        v.remove("name");
        read_fields(effect, v, cx)?;
        cx.parser.created(Created::Content(effect));
        Ok(effect)
    }
}

impl FromJson for &'static dyn BlockT {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<&'static dyn BlockT, String> {
        Ok(crate::world::block::Block::of(cx.parser.content_by_name(ContentType::block, &name_of(v)?)?).this())
    }
}

impl FromJson for &'static dyn LiquidT {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<&'static dyn LiquidT, String> {
        Ok(crate::type_::liquid::Liquid::of(cx.parser.content_by_name(ContentType::liquid, &name_of(v)?)?).this())
    }
}

impl FromJson for &'static dyn UnitTypeT {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<&'static dyn UnitTypeT, String> {
        Ok(crate::type_::unit_type::UnitType::of(cx.parser.content_by_name(ContentType::unit, &name_of(v)?)?).this())
    }
}

impl FromJson for &'static dyn crate::ctype::unlockable_content::UnlockableT {
    /// `type == UnlockableContent.class`: searches across the content types.
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<&'static dyn crate::ctype::unlockable_content::UnlockableT, String> {
        let name = name_of(v)?;
        for t in [ContentType::block, ContentType::item, ContentType::unit, ContentType::liquid, ContentType::planet] {
            if let Some(c) = cx.parser.locate(t, &name) {
                if let Some(u) = c.as_unlockable() {
                    return Ok(u);
                }
            }
        }
        Err(format!("IllegalArgumentException: \"{}\": No content found with name '{}'.", v.name().unwrap_or_default(), name))
    }
}

// ---- assets

impl FromJson for TextureRegion {
    /// `classParsers.put(TextureRegion.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<TextureRegion, String> {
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
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Arc<Sound>, String> {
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
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Arc<Music>, String> {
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
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Self, String> {
        let s = name_of(v)?;
        class_map::interp_by_name(&s).ok_or_else(|| format!("RuntimeException: Interp: not found: '{s}'"))
    }
}

// ---- value classes

impl FromJson for Vec2 {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Vec2, String> {
        if v.is_array() {
            let a = v.as_float_array();
            return Ok(Vec2::new(a.first().copied().unwrap_or(0.0), a.get(1).copied().unwrap_or(0.0)));
        }
        Ok(Vec2::new(v.get_float_or("x", 0.0), v.get_float_or("y", 0.0)))
    }
}

impl FromJson for Vec3 {
    /// `classParsers.put(Vec3.class, ...)`
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Vec3, String> {
        if v.is_array() {
            let a = v.as_float_array();
            return Ok(Vec3::new(a.first().copied().unwrap_or(0.0), a.get(1).copied().unwrap_or(0.0), a.get(2).copied().unwrap_or(0.0)));
        }
        Ok(Vec3::new(v.get_float_or("x", 0.0), v.get_float_or("y", 0.0), v.get_float_or("z", 0.0)))
    }
}

impl FromJson for Mat3D {
    /// `classParsers.put(Mat3D.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Mat3D, String> {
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
                "multiply" | "mul" => return Err("StackOverflowError".to_string()),
                "x" | "y" | "z" => {}
                _ => return Err(format!("RuntimeException: Unknown matrix transformation: '{name}'")),
            }
        }

        Ok(mat)
    }
}

impl FromJson for &'static dyn PlanetGeneratorT {
    /// `classParsers.put(PlanetGenerator.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String> {
        let result = AsteroidGenerator::new(); //only one type for now
        if v.is_object() {
            crate::mod_::parse_fields::read_fields(result, v, cx)?;
        }
        Ok(result)
    }
}

impl FromJson for Schematic {
    /// `classParsers.put(Schematic.class, ...)`
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Schematic, String> {
        let s = name_of(v)?;
        if let Some(loadout) = Loadouts::by_name(&s) {
            return Ok(loadout.copy_data());
        }
        arc_core::rt::throwable::try_catch(|| {
            if s.starts_with(Vars::schematicBaseStart) {
                Schematics::read_base64(&s)
            } else {
                let file = Vars::tree().get(&format!("schematics/{s}.{}", Vars::schematicExtension));
                Schematics::read_file(&file).unwrap_or_else(|e| panic!("RuntimeException: {e}"))
            }
        })
        .map_err(|e| e.to_string())
    }
}

impl FromJson for &'static SectorPreset {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<&'static SectorPreset, String> {
        cx.parser.content_by_name(ContentType::sector, &name_of(v)?)?.find_class::<SectorPreset>().ok_or("ClassCastException: not a SectorPreset".to_string())
    }
}

impl FromJson for arc_core::math::geom::rect::Rect {
    /// `Json.readFields`: `{x, y, width, height}`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String> {
        if !v.is_object() {
            return Err(format!("SerializationException: Unable to convert value to required type: {v} (arc.math.geom.Rect)"));
        }
        let field = |name: &str| v.get(name).map_or(Ok(0.0), |c| f32::from_json(&c, cx));
        Ok(Self::new(field("x")?, field("y")?, field("width")?, field("height")?))
    }
}

/// Splits the `"name/amount"` syntax.
fn split_amount(v: &JsonValue) -> Option<(String, String)> {
    if !v.is_string() {
        return None;
    }
    let s = v.as_string().unwrap_or_default();
    s.split_once('/').map(|(a, b)| (a.to_string(), b.to_string()))
}

impl FromJson for ItemStack {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<ItemStack, String> {
        if let Some((item, amount)) = split_amount(v) {
            let item = cx.parser.content_by_name(ContentType::item, &item)?.find_class::<Item>().expect("ClassCastException");
            return Ok(ItemStack::new(item, amount.trim().parse::<i32>().map_err(|e| format!("NumberFormatException: {e}"))?));
        }
        let item_v = v.get("item").ok_or("SerializationException: ItemStack needs an 'item'")?;
        let item = <&'static Item>::from_json(&item_v, cx)?;
        let amount = match v.get("amount") {
            Some(a) => i32::from_json(&a, cx)?,
            None => 0,
        };
        Ok(ItemStack::new(item, amount))
    }
}

impl FromJson for LiquidStack {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<LiquidStack, String> {
        if let Some((liquid, amount)) = split_amount(v) {
            let l = crate::type_::liquid::Liquid::of(cx.parser.content_by_name(ContentType::liquid, &liquid)?).this();
            return Ok(LiquidStack::new(l, amount.trim().parse::<f32>().map_err(|e| format!("NumberFormatException: {e}"))?));
        }
        let liquid_v = v.get("liquid").ok_or("SerializationException: LiquidStack needs a 'liquid'")?;
        let liquid = <&'static dyn LiquidT>::from_json(&liquid_v, cx)?;
        let amount = match v.get("amount") {
            Some(a) => f32::from_json(&a, cx)?,
            None => 0.0,
        };
        Ok(LiquidStack::new(liquid, amount))
    }
}

impl FromJson for &'static crate::world::meta::attribute::Attribute {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Self, String> {
        let s = name_of(v)?;
        Ok(if crate::world::meta::attribute::Attribute::exists(&s) { crate::world::meta::attribute::Attribute::get(&s) } else { crate::world::meta::attribute::Attribute::add(&s) })
    }
}

impl FromJson for crate::world::blocks::attributes::Attributes {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Self, String> {
        if !v.is_object() {
            return Err("IllegalArgumentException: Attribute definitions must be objects, e.g. {heat: 10}".to_string());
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
    if base.chars().next().is_some_and(|c| c.is_lowercase()) { arc_core::util::strings::Strings::capitalize(base) } else { base.to_string() }
}

/// `resolve(type, def)` + `make(class)` + `readFields(result, data)` of a family whose objects are built without arguments.
fn make_family<T>(table: &[(&str, fn() -> Made<T>)], data: &JsonValue, default: &str, cx: &ParseCx) -> Result<T, String> {
    let type_name = data.get_string_or("type", "").unwrap_or_default();
    let wanted = class_name(&type_name);
    let found = table.iter().find(|(n, _)| *n == wanted).or_else(|| {
        if !type_name.is_empty() {
            cx.parser.warn(&format!("No type '{type_name}' found, defaulting to type '{default}'"));
        }
        table.iter().find(|(n, _)| *n == default)
    });
    let Some((_, f)) = found else { return Err(format!("IllegalArgumentException: Type not found: {type_name}")) };
    let made = f();
    data.remove("type");
    read_fields(made.fields, data, cx)?;
    Ok(made.obj)
}

impl FromJson for &'static dyn EffectT {
    /// `classParsers.put(Effect.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String> {
        if v.is_string() {
            let s = v.as_string().unwrap_or_default();
            return crate::content::fx::Fx::by_name(&s).map(|e| e.this()).ok_or_else(|| format!("RuntimeException: Fx: not found: '{s}'"));
        }
        if v.is_array() {
            let list = Vec::<&'static dyn EffectT>::from_json(v, cx)?;
            return Ok(crate::entities::effect::multi_effect::MultiEffect::new_effects(list).this());
        }
        make_family(class_map::EFFECT, v, "ParticleEffect", cx)
    }
}

impl FromJson for &'static dyn BulletTypeT {
    /// `classParsers.put(BulletType.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String> {
        if v.is_string() {
            let s = v.as_string().unwrap_or_default();
            return bullet_by_name(&s).ok_or_else(|| format!("RuntimeException: Bullets: not found: '{s}'"));
        }
        if v.is_array() {
            let list = Vec::<&'static dyn BulletTypeT>::from_json(v, cx)?;
            return Ok(crate::entities::bullet::multi_bullet_type::MultiBulletType::new_bullets(list));
        }
        let type_name = v.get_string_or("type", "basic").unwrap_or_default();
        let capitalized = format!("{}BulletType", arc_core::util::strings::Strings::capitalize(&type_name));
        let table = class_map::BULLET;
        let alt = table.iter().find(|(n, _)| *n == capitalized);
        let made = match alt {
            Some((_, f)) => f(),
            None => {
                let wanted = if type_name.is_empty() { "BasicBulletType".to_string() } else { class_name(&type_name) };
                match table.iter().find(|(n, _)| *n == wanted) {
                    Some((_, f)) => f(),
                    None => {
                        cx.parser.warn(&format!("No type '{type_name}' found, defaulting to type 'BasicBulletType'"));
                        (table.iter().find(|(n, _)| *n == "BasicBulletType").ok_or("BasicBulletType missing")?.1)()
                    }
                }
            }
        };
        v.remove("type");
        made.obj.content().minfo.borrow_mut().mod_ = cx.parser.current_mod.borrow().clone();
        read_fields(made.fields, v, cx)?;
        cx.parser.created(Created::Content(made.obj));
        Ok(made.obj)
    }
}

impl FromJson for &'static dyn DrawBlockT {
    /// `classParsers.put(DrawBlock.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String> {
        if v.is_string() {
            let s = v.as_string().unwrap_or_default();
            let table = class_map::DRAW_BLOCK;
            return match table.iter().find(|(n, _)| *n == class_name(&s)) {
                Some((_, f)) => Ok(f().obj),
                None => Err(format!("IllegalArgumentException: Type not found: {s}")),
            };
        }
        //array is shorthand for DrawMulti
        if v.is_array() {
            let list = Vec::<&'static dyn DrawBlockT>::from_json(v, cx)?;
            return Ok(crate::world::draw::draw_multi::DrawMulti::new_drawers(list));
        }
        let drawer = make_family(class_map::DRAW_BLOCK, v, "DrawDefault", cx)?;
        cx.parser.created(Created::Drawer(drawer));
        Ok(drawer)
    }
}

impl FromJson for &'static dyn DrawPartT {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String> {
        let part = make_family(class_map::DRAW_PART, v, "RegionPart", cx)?;
        cx.parser.created(Created::Part(part));
        Ok(part)
    }
}

impl FromJson for &'static dyn ShootPatternT {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String> {
        make_family(class_map::SHOOT_PATTERN, v, "ShootPattern", cx)
    }
}

impl FromJson for &'static dyn AbilityT {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String> {
        make_family(class_map::ABILITY, v, "", cx)
    }
}

impl FromJson for &'static dyn WeaponT {
    /// `classParsers.put(Weapon.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String> {
        let w = make_family(class_map::WEAPON, v, "Weapon", cx)?;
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
    fn from_json(data: &JsonValue, cx: &ParseCx) -> Result<PartProgress, String> {
        //simple case: it's a string or number constant
        if data.is_string() {
            return progress_constant(&data.as_string().unwrap_or_default());
        }
        if data.is_number() {
            return Ok(PartProgress::constant(data.as_float()));
        }

        if !data.has("type") {
            return Err("RuntimeException: PartProgress object need a 'type' string field. Check the PartProgress class for a list of constants.".to_string());
        }

        let mut base = progress_constant(&jstr(data, "type"))?;

        let opval = if data.has("operation") { data.get("operation") } else if data.has("op") { data.get("op") } else { None };

        //no singular operation, check for multi-operation
        let Some(opval) = opval else {
            let ops_val = if data.has("operations") { data.get("operations") } else if data.has("ops") { data.get("ops") } else { None };
            if let Some(ops) = ops_val {
                if !ops.is_array() {
                    return Err("RuntimeException: Chained PartProgress operations must be an array.".to_string());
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

fn progress_constant(name: &str) -> Result<PartProgress, String> {
    Ok(match name {
        "reload" => PartProgress::reload(),
        "smoothReload" => PartProgress::smooth_reload(),
        "warmup" => PartProgress::warmup(),
        "charge" => PartProgress::charge(),
        "recoil" => PartProgress::recoil(),
        "heat" => PartProgress::heat(),
        "life" => PartProgress::life(),
        "time" => PartProgress::time(),
        _ => return Err(format!("RuntimeException: PartProgress: not found: '{name}'")),
    })
}

/// `parseProgressOp(PartProgress base, String op, JsonValue data)`
fn parse_progress_op(base: PartProgress, op: &str, data: &JsonValue, cx: &ParseCx) -> Result<PartProgress, String> {
    let f = |k: &str| data.get(k).map(|v| v.as_float()).ok_or_else(|| format!("IllegalArgumentException: Field '{k}' not found on JsonValue"));
    let fd = |k: &str, d: f32| data.get(k).map_or(d, |v| v.as_float());
    let other = |cx: &ParseCx| -> Result<PartProgress, String> { PartProgress::from_json(&data.get("other").ok_or("NullPointerException: other")?, cx) };
    Ok(match op {
        "inv" => base.inv(),
        "slope" => base.slope(),
        "clamp" => base.clamp(),
        "delay" => base.delay(f("amount")?),
        "sustain" => base.sustain(fd("offset", 0.0), fd("grow", 0.0), f("sustain")?),
        "shorten" => base.shorten(f("amount")?),
        "compress" => base.compress(f("start")?, f("end")?),
        "add" => {
            if data.has("amount") {
                base.add(f("amount")?)
            } else {
                base.add_progress(other(cx)?)
            }
        }
        "blend" => base.blend(other(cx)?, f("amount")?),
        "mul" => {
            if data.has("amount") {
                base.mul(f("amount")?)
            } else {
                base.mul_progress(other(cx)?)
            }
        }
        "min" => base.min(other(cx)?),
        "sin" => base.sin_offset(fd("offset", 0.0), f("scl")?, f("mag")?),
        "absin" => base.absin(f("scl")?, f("mag")?),
        "mod" => base.mod_(f("amount")?),
        "loop" => base.loop_(f("time")?),
        "curve" => {
            if data.has("interp") {
                base.curve_interp(<&'static dyn arc_core::math::interp::Interp>::from_json(&data.get("interp").unwrap(), cx)?)
            } else {
                base.curve(f("offset")?, f("duration")?)
            }
        }
        _ => return Err(format!("RuntimeException: Unknown operation '{op}', check PartProgress class for a list of methods.")),
    })
}

#[allow(dead_code)]
fn _rc(_: Rc<()>) {}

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
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Self, String> {
        use arc_core::graphics::blending::Blending;
        let s = name_of(v)?;
        match s.as_str() {
            "normal" => Ok(Blending::normal),
            "additive" => Ok(Blending::additive),
            "disabled" => Ok(Blending::disabled),
            _ => Err(format!("RuntimeException: Blending: not found: '{s}'")),
        }
    }
}

impl FromJson for &'static crate::world::meta::build_visibility::BuildVisibility {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Self, String> {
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
            _ => return Err(format!("RuntimeException: BuildVisibility: not found: '{s}'")),
        })
    }
}
