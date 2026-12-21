// port of: Mindustry-160.8/annotations/src/main/java/mindustry/annotations/remote/SerializerResolver.java

//! The `TypeIO` functions that write and read each parameter type of a remote method.
//!
//! Port notes: javac finds the serializer of a parameter by the Java type; here by the Rust type as written in the
//! signature of the remote function (normalized without spaces). A serializer is a pair of expression templates: the
//! writer uses `$w` (the `Writes`) and `$v` (a reference to the value), the reader `$r` (the `Reads`) and yields the
//! value. Entities are read with `readEntity` and cast to the parameter's entity interface.

/// A serializer of a parameter type.
pub struct NetSerializer {
    pub write: String,
    pub read: String,
}

fn ser(write: &str, read: &str) -> Option<NetSerializer> {
    Some(NetSerializer { write: write.to_string(), read: read.to_string() })
}

/// `serializer.getNetWriter/getNetReader` for the Rust type `ty` (spaces removed).
pub fn locate(ty: &str) -> Option<NetSerializer> {
    // the type as written, without spaces and without the module paths (`std::sync::Arc<arc_core::audio::sound::Sound>` is `Arc<Sound>`)
    let t = ty.replace(' ', "");
    let t = {
        let mut out = String::new();
        let mut word = String::new();
        let mut chars = t.chars().peekable();
        while let Some(c) = chars.next() {
            if c == ':' && chars.peek() == Some(&':') {
                chars.next();
                word.clear();
            } else if c.is_alphanumeric() || c == '_' {
                word.push(c);
            } else {
                out.push_str(&word);
                word.clear();
                out.push(c);
            }
        }
        out.push_str(&word);
        out
    };
    let io = "crate::io::type_io::TypeIO";
    match t.as_str() {
        "bool" => ser("$w.bool(*$v)", "$r.bool()"),
        "i8" => ser("$w.b(*$v as i32)", "$r.b()"),
        "i16" => ser("$w.s(*$v as i32)", "$r.s()"),
        "i32" => ser("$w.i(*$v)", "$r.i()"),
        "i64" => ser("$w.l(*$v)", "$r.l()"),
        "f32" => ser("$w.f(*$v)", "$r.f()"),
        "f64" => ser("$w.d(*$v)", "$r.d()"),
        "Option<String>" => ser(&format!("{io}::write_string($w, $v.as_deref())"), &format!("{io}::read_string($r)")),
        "Option<Rc<dyn Unitc>>" => ser(&format!("{io}::write_unit($w, $v.as_deref())"), &format!("{io}::read_unit($r)")),
        "Option<Rc<dyn Buildingc>>" => ser(&format!("{io}::write_building($w, $v.as_deref())"), &format!("{io}::read_building($r)")),
        "Option<Rc<Tile>>" => ser(&format!("{io}::write_tile($w, $v.as_ref())"), &format!("{io}::read_tile($r)")),
        "Option<&'staticTeam>" => ser(&format!("{io}::write_team($w, *$v)"), &format!("Some({io}::read_team($r))")),
        "Option<&'staticdynBlockT>" => ser(&format!("{io}::write_block($w, *$v)"), &format!("{io}::read_block($r)")),
        "Option<&'staticItem>" => ser(&format!("{io}::write_item($w, *$v)"), &format!("{io}::read_item($r)")),
        "Option<&'staticdynLiquidT>" => ser(&format!("{io}::write_liquid($w, *$v)"), &format!("{io}::read_liquid($r)")),
        "Option<&'staticdynUnitTypeT>" => ser(&format!("{io}::write_unit_type($w, $v.unwrap())"), &format!("{io}::read_unit_type($r)")),
        "Option<&'staticdynWeatherT>" => ser(&format!("{io}::write_weather($w, $v.map(|w| w as &dyn crate::ctype::content::ContentT))"), &format!("{io}::read_weather($r).map(|c| crate::type_::weather_class::Weather::of(c).this())")),
        "Option<&'staticdynContentT>" => ser(&format!("{io}::write_content($w, $v.unwrap())"), &format!("{io}::read_content($r)")),
        "Option<&'staticdynBulletTypeT>" => ser(&format!("{io}::write_bullet_type($w, $v.unwrap().as_dyn())"), &format!("{io}::read_bullet_type($r).map(|c| c.find_class::<crate::entities::bullet::bullet_type::BulletType>().unwrap().this())")),
        "Option<&'staticdynEffectT>" => ser(&format!("{io}::write_effect($w, $v.unwrap())"), &format!("{io}::read_effect($r)")),
        "Option<&'staticUnitCommand>" => ser(&format!("{io}::write_command($w, *$v)"), &format!("{io}::read_command($r)")),
        "Option<&'staticUnitStance>" => ser(&format!("{io}::write_stance($w, *$v)"), &format!("Some({io}::read_stance($r))")),
        "Arc<Sound>" => ser(&format!("{io}::write_sound($w, $v)"), &format!("{io}::read_sound($r)")),
        "Option<Vec2>" => ser(&format!("{io}::write_vec2($w, $v.as_ref())"), &format!("Some({io}::read_vec2($r))")),
        "Vec2" => ser(&format!("{io}::write_vec2($w, Some($v))"), &format!("{io}::read_vec2($r)")),
        "Color" => ser(&format!("{io}::write_color($w, $v)"), &format!("{io}::read_color($r)")),
        "Option<JObj>" => ser(&format!("{io}::write_object($w, $v.as_ref())"), &format!("{io}::read_object_safe($r)")),
        "Vec<i32>" => ser(&format!("{io}::write_ints($w, $v)"), &format!("{io}::read_ints($r)")),
        "Vec<i16>" => ser(&format!("{io}::write_shorts($w, $v)"), &format!("{io}::read_shorts($r)")),
        "Vec<u8>" => ser(&format!("{io}::write_bytes($w, $v)"), &format!("{io}::read_bytes($r)")),
        "IntSeq" => ser(&format!("{io}::write_int_seq($w, $v)"), &format!("{io}::read_int_seq($r)")),
        "Vec<Option<String>>" => ser(&format!("{io}::write_strings($w, $v)"), &format!("{io}::read_strings($r)")),
        "Vec<Vec<Option<String>>>" => ser(&format!("{io}::write_string_array($w, $v)"), &format!("{io}::read_string_array($r)")),
        "Vec<ItemStack>" => ser(&format!("{io}::write_item_stacks($w, $v)"), &format!("{io}::read_item_stacks($r)")),
        "Vec<LiquidStack>" => ser(&format!("{io}::write_liquid_stacks($w, $v)"), &format!("{io}::read_liquid_stacks($r)")),
        "VecDeque<Rc<BuildPlan>>" => ser(&format!("{io}::write_plans_queue_net($w, $v)"), &format!("{io}::read_plans_queue_net($r)")),
        "Option<Vec<Rc<BuildPlan>>>" => ser(&format!("{io}::write_client_plans($w, $v.as_ref())"), &format!("{io}::read_client_plans($r)")),
        "Rules" => ser(&format!("{io}::write_rules($w, $v)"), &format!("{io}::read_rules($r)")),
        "MapObjectives" => ser(&format!("{io}::write_objectives($w, $v)"), &format!("{io}::read_objectives($r)")),
        "MarkerRef" => ser(&format!("{io}::write_objective_marker($w, $v)"), &format!("{io}::read_objective_marker($r)")),
        "Option<UnitSyncContainer>" => ser(&format!("{io}::write_unit_container($w, $v.as_ref().unwrap())"), &format!("{io}::read_unit_container($r)")),
        "KickReason" => ser(&format!("{io}::write_kick($w, *$v)"), &format!("{io}::read_kick($r)")),
        "AdminAction" => ser(&format!("{io}::write_action($w, *$v)"), &format!("{io}::read_action($r)")),
        "TraceInfo" => ser(&format!("{io}::write_trace_info($w, $v)"), &format!("{io}::read_trace_info($r)")),
        "NodeBuilder" => ser(&format!("{io}::write_ui_builder($w, $v)"), &format!("{io}::read_ui_builder($r)")),
        "MenuResult" => ser(&format!("{io}::write_menu_result($w, $v)"), &format!("{io}::read_menu_result($r)")),
        "LMarkerControl" => ser(&format!("{io}::write_marker_control($w, *$v)"), &format!("{io}::read_marker_control($r)")),
        _ => {
            // an entity interface: `Option<Rc<dyn Playerc>>`
            let inner = t.strip_prefix("Option<Rc<dyn")?.strip_suffix(">>")?;
            if !inner.ends_with('c') {
                return None;
            }
            let rc = format!("rc_{}", crate::annotations::util::selement::snake_name(inner));
            ser(
                &format!("{io}::write_entity($w, $v.as_deref().map(|e| e as &dyn crate::gen_::Entityc))"),
                &format!("{io}::read_entity($r).and_then(|e| crate::gen_::Entityc::{rc}(&*e))"),
            )
        }
    }
}
