// port of: Mindustry-160.8/annotations/src/main/java/mindustry/annotations/entity/EntityIO.java

//! Port notes: the serialization code of the generated entities. The revisions (`annotations/src/main/resources/
//! revisions/<name>/<n>.json`) are read only: they are a resource of the Java sources, and the Rust fields of an
//! entity must match its latest revision (Java writes a new revision when they differ; here it is a generation error).
//! The Java `TypeIOResolver` (reader and writer methods found by their signatures in the `@TypeIOHandler` classes) is
//! the table [`io`] of the serialized Java types: each maps to the `TypeIO` functions of the port, as Java code
//! would call them. The generated code reaches the entity fields directly (`self.x` is a `Cell`/`RefCell`).

use std::path::Path;

use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};

use super::entity_process::{FieldDef, FieldKind};

/// suffixes for sync fields
pub const TARGET_SUF: &str = "_target_";
pub const LAST_SUF: &str = "_last_";

/// `Revision`
#[derive(Clone, Debug)]
pub struct Revision {
    pub version: i32,
    pub fields: Vec<RevisionField>,
}

/// `RevisionField`
#[derive(Clone, Debug)]
pub struct RevisionField {
    pub name: String,
    pub r#type: String,
}

/// The Java name of a Rust field: camelCase, without the trailing `_` of keywords (`type_` -> `type`).
pub fn java_field_name(rust: &str) -> String {
    let rust = rust.trim_end_matches('_');
    let mut out = String::new();
    let mut upper = false;
    for c in rust.chars() {
        if c == '_' {
            upper = true;
        } else if upper {
            out.extend(c.to_uppercase());
            upper = false;
        } else {
            out.push(c);
        }
    }
    out
}

/// Loads the revisions of an entity (`directory.list()` parsed with Arc's Json, sorted by version).
pub fn load_revisions(directory: &Path) -> Result<Vec<Revision>, String> {
    let mut revisions = Vec::new();
    let Ok(dir) = std::fs::read_dir(directory) else { return Ok(revisions) };
    for entry in dir.flatten() {
        let text = std::fs::read_to_string(entry.path()).map_err(|e| format!("{}: {e}", entry.path().display()))?;
        let value = arc_core::util::serialization::json_reader::JsonReader::new().parse(&text);
        let version = value.get("version").map_or(0, |v| v.as_int());
        let mut fields = Vec::new();
        if let Some(fs) = value.get("fields") {
            for f in fs.iter() {
                fields.push(RevisionField {
                    name: f.get("name").and_then(|v| v.as_string()).unwrap_or_default(),
                    r#type: f.get("type").and_then(|v| v.as_string()).unwrap_or_default(),
                });
            }
        }
        revisions.push(Revision { version, fields });
    }
    revisions.sort_by_key(|r| r.version);
    Ok(revisions)
}

/// `EntityIO`: the revisions of an entity and the fields it serializes.
pub struct EntityIo<'a> {
    pub name: String,
    pub revisions: Vec<Revision>,
    /// every field of the entity (not imported)
    pub all_fields: Vec<&'a FieldDef>,
}

fn is_option(ty: &syn::Type) -> bool {
    matches!(ty, syn::Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "Option"))
}

/// Primitive Java types and their `Reads`/`Writes` method.
fn primitive(ty: &str) -> Option<&'static str> {
    Some(match ty {
        "boolean" => "bool",
        "float" => "f",
        "int" => "i",
        "short" => "s",
        "byte" => "b",
        "double" => "d",
        "long" => "l",
        _ => return None,
    })
}

/// Java content types (`instanceOf(type, "mindustry.ctype.Content")`, except UnitStance and UnitCommand) and how to
/// turn a `&dyn ContentT` of their content type into the Rust field type.
fn content(ty: &str) -> Option<(TokenStream, TokenStream)> {
    Some(match ty {
        "mindustry.type.UnitType" => (quote!(unit), quote!(crate::type_::unit_type::UnitType::of(c).this())),
        "mindustry.world.Block" => (quote!(block), quote!(crate::world::block::Block::of(c).this())),
        "mindustry.type.Item" => (quote!(item), quote!(c.find_class::<crate::type_::item::Item>().unwrap())),
        "mindustry.type.Liquid" => (quote!(liquid), quote!(crate::type_::liquid::Liquid::of(c).this())),
        "mindustry.type.Weather" => (quote!(weather), quote!(crate::type_::weather_class::Weather::of(c).this())),
        _ => return None,
    })
}

impl<'a> EntityIo<'a> {
    /// `EntityIO(...)`: loads the revisions and checks that the latest one matches the serialized fields.
    pub fn new(name: &str, directory: &Path, all_fields: Vec<&'a FieldDef>) -> Result<EntityIo<'a>, String> {
        let revisions = load_revisions(directory)?;

        // resolve preferred field order based on fields that fit: non-transient fields, sorted by name
        let mut fields: Vec<&FieldDef> = all_fields.iter().copied().filter(|f| !f.transient).collect();
        fields.sort_by(|a, b| a.java_name.cmp(&b.java_name));

        let Some(latest) = revisions.last() else {
            return Err(format!("{name}: no revision in {} (the Java processor would create one)", directory.display()));
        };
        let current: Vec<&str> = fields.iter().map(|f| f.java_name.as_str()).collect();
        let latest_names: Vec<&str> = latest.fields.iter().map(|f| f.name.as_str()).collect();
        if current != latest_names {
            return Err(format!(
                "{name}: the serialized fields differ from revision {} ({}).\nRevision = {:?}\nRust     = {:?}\n(port the missing fields or mark them #[transient] like Java)",
                latest.version,
                directory.display(),
                latest_names,
                current
            ));
        }

        Ok(EntityIo { name: name.to_string(), revisions, all_fields })
    }

    fn field(&self, java: &str) -> Option<&'a FieldDef> {
        self.all_fields.iter().copied().find(|f| f.java_name == java)
    }

    /// `write(MethodSpec.Builder method, boolean write, Seq<Svar> allFields)` for `write`
    pub fn write(&self, w: &Ident) -> Result<Vec<TokenStream>, String> {
        let rev = self.revisions.last().unwrap();
        let version = rev.version;
        // write short revision
        let mut out = vec![quote!(#w.s(#version);)];
        // write uses most recent revision
        for field in &rev.fields {
            let f = self.field(&field.name).unwrap();
            if f.no_serialize {
                continue;
            }
            out.push(self.io_write(&field.r#type, f, w, false)?);
        }
        Ok(out)
    }

    /// `write(MethodSpec.Builder method, boolean write, Seq<Svar> allFields)` for `read`
    pub fn read(&self, r: &Ident) -> Result<Vec<TokenStream>, String> {
        let mut arms = Vec::new();
        for rev in &self.revisions {
            let version = rev.version as i16;
            let mut body = Vec::new();
            for field in &rev.fields {
                // `presentFields`: the serialized (non-transient) fields of the entity
                let f = self.field(&field.name).filter(|f| !f.transient);
                if self.field(&field.name).is_some_and(|f| f.no_serialize) {
                    continue;
                }
                // if the field doesn't exist, the value is read and dropped
                body.push(self.io_read(&field.r#type, f, r, false)?);
            }
            arms.push(quote!(#version => { #(#body)* }));
        }
        let name = &self.name;
        Ok(vec![quote!(
            #[allow(clippy::match_single_binding)]
            match #r.s() as i16 {
                #(#arms)*
                // throw exception on illegal revisions
                rev => panic!("IllegalArgumentException: Unknown revision '{}' for entity type '{}'", rev, #name),
            }
        )])
    }

    /// `writeSync(MethodSpec.Builder method, boolean write, Seq<Svar> allFields)` for `writeSync`
    pub fn write_sync(&self, w: &Ident) -> Result<Vec<TokenStream>, String> {
        let rev = self.revisions.last().unwrap();
        let mut out = Vec::new();
        // write uses most recent revision
        for field in &rev.fields {
            let f = self.field(&field.name).unwrap();
            if f.no_sync {
                continue;
            }
            out.push(self.io_write(&field.r#type, f, w, true)?);
        }
        Ok(out)
    }

    /// `writeSync(MethodSpec.Builder method, boolean write, Seq<Svar> allFields)` for `readSync`
    pub fn read_sync(&self, r: &Ident, sync: bool) -> Result<Vec<TokenStream>, String> {
        let rev = self.revisions.last().unwrap();
        // base read code
        let mut out = vec![quote!(
            if self.last_updated.get() != 0 {
                self.update_spacing.set(arc_core::util::time::Time::time_since_millis(self.last_updated.get()));
            }
            self.last_updated.set(arc_core::util::time::Time::millis());
            let islocal = self.is_local();
        )];

        // add code for reading revision
        for field in &rev.fields {
            let Some(f) = self.field(&field.name) else { continue };
            if f.no_sync {
                continue;
            }
            let sf = f.sync_field.is_some() && sync;
            let sl = f.sync_local;
            let n = &f.name;
            let target = format_ident!("{}{}", f.name, TARGET_SUF);
            let last = format_ident!("{}{}", f.name, LAST_SUF);

            let mut main = Vec::new();
            if sf {
                main.push(quote!(self.#last.set(self.#n.get());));
                // TODO adding + targetSuf to the assignment fixes units being interpolated incorrectly during physics,
                // but makes interpolation snap instead.
                main.push(self.io_read_into(&field.r#type, f, &quote!(self.#target), r)?);
            } else {
                main.push(self.io_read(&field.r#type, Some(f), r, true)?);
            }

            if sl {
                let mut other = vec![self.io_read(&field.r#type, None, r, true)?];
                // just assign the two values so jumping does not occur on de-possession
                if sf {
                    other.push(quote!(self.#last.set(self.#n.get()); self.#target.set(self.#n.get());));
                }
                out.push(quote!(if !islocal { #(#main)* } else { #(#other)* }));
            } else {
                out.extend(main);
            }
        }

        out.push(quote!(self.after_sync();));
        Ok(out)
    }

    /// `writeSyncManual(...)` for `writeSyncManual`
    pub fn write_sync_manual(&self, buffer: &Ident, synced: &[&FieldDef]) -> Vec<TokenStream> {
        synced.iter().map(|f| {
            let n = &f.name;
            quote!(#buffer.put(self.#n.get());)
        }).collect()
    }

    /// `writeSyncManual(...)` for `readSyncManual`
    pub fn read_sync_manual(&self, buffer: &Ident, synced: &[&FieldDef]) -> Vec<TokenStream> {
        let mut out = vec![quote!(
            if self.last_updated.get() != 0 {
                self.update_spacing.set(arc_core::util::time::Time::time_since_millis(self.last_updated.get()));
            }
            self.last_updated.set(arc_core::util::time::Time::millis());
        )];
        // just read the field
        for f in synced {
            let n = &f.name;
            let target = format_ident!("{}{}", f.name, TARGET_SUF);
            let last = format_ident!("{}{}", f.name, LAST_SUF);
            out.push(quote!(self.#last.set(self.#n.get()); self.#target.set(#buffer.get());));
        }
        out
    }

    /// `writeInterpolate(MethodSpec.Builder method, Seq<Svar> fields)`
    pub fn interpolate(&self, synced: &[&FieldDef]) -> Vec<TokenStream> {
        let lerps = synced.iter().map(|f| {
            let n = &f.name;
            let target = format_ident!("{}{}", f.name, TARGET_SUF);
            let last = format_ident!("{}{}", f.name, LAST_SUF);
            let fun = if f.sync_field == Some(true) { quote!(lerp) } else { quote!(slerp) };
            let v = quote!(arc_core::math::mathf::Mathf::#fun(self.#last.get(), self.#target.get(), alpha));
            if f.sync_clamped {
                quote!(self.#n.set(arc_core::math::mathf::Mathf::clamp(#v, 0.0, 1.0));)
            } else {
                quote!(self.#n.set(#v);)
            }
        });
        let direct = synced.iter().map(|f| {
            let n = &f.name;
            let target = format_ident!("{}{}", f.name, TARGET_SUF);
            quote!(self.#n.set(self.#target.get());)
        });
        vec![quote!(
            if self.last_updated.get() != 0 && self.update_spacing.get() != 0 {
                // base calculations
                let time_since_update = arc_core::util::time::Time::time_since_millis(self.last_updated.get()) as f32;
                let alpha = arc_core::math::mathf::java_fmin(time_since_update / self.update_spacing.get() as f32, 2.0);
                // write interpolated data, using slerp / lerp
                #(#lerps)*
            } else if self.last_updated.get() != 0 {
                // check if no meaningful data has arrived yet: write values directly to targets
                #(#direct)*
            }
        )]
    }

    /// `snapSync()`: snap to the target position after being read for the first time
    pub fn snap_sync(&self, synced: &[&FieldDef]) -> Vec<TokenStream> {
        let mut out = vec![quote!(self.update_spacing.set(16); self.last_updated.set(arc_core::util::time::Time::millis());)];
        for f in synced {
            let n = &f.name;
            let target = format_ident!("{}{}", f.name, TARGET_SUF);
            let last = format_ident!("{}{}", f.name, LAST_SUF);
            // reset last+current state to target position
            out.push(quote!(self.#last.set(self.#target.get()); self.#n.set(self.#target.get());));
        }
        out
    }

    /// `snapInterpolation()`: snap to the current position so interpolation doesn't go wild
    pub fn snap_interpolation(&self, synced: &[&FieldDef]) -> Vec<TokenStream> {
        let mut out = vec![quote!(self.update_spacing.set(16); self.last_updated.set(arc_core::util::time::Time::millis());)];
        for f in synced {
            let n = &f.name;
            let target = format_ident!("{}{}", f.name, TARGET_SUF);
            let last = format_ident!("{}{}", f.name, LAST_SUF);
            out.push(quote!(self.#last.set(self.#n.get()); self.#target.set(self.#n.get());));
        }
        out
    }

    /// `io(type, "this.field", network)` when writing
    fn io_write(&self, ty: &str, f: &FieldDef, w: &Ident, network: bool) -> Result<TokenStream, String> {
        let ty = normalize(ty);
        let n = &f.name;
        let copy = matches!(f.kind, FieldKind::Copy);
        // a reference to the value
        let rf = if copy { quote!(&self.#n.get()) } else { quote!(&*self.#n.borrow()) };
        if let Some(m) = primitive(&ty) {
            let m = format_ident!("{}", m);
            let v = if copy { quote!(self.#n.get()) } else { quote!(*self.#n.borrow()) };
            return Ok(match m.to_string().as_str() {
                "bool" | "f" | "d" | "l" => quote!(#w.#m(#v);),
                _ => quote!(#w.#m(#v as i32);),
            });
        }
        if content(&ty).is_some() {
            let v = if copy { quote!(self.#n.get()) } else { quote!(self.#n.borrow().clone()) };
            return Ok(if is_option(&f.ty) {
                quote!(#w.s(#v.map_or(-1, |c| c.id.get() as i32));)
            } else {
                quote!(#w.s(#v.id.get() as i32);)
            });
        }
        Ok(match ty.as_str() {
            "mindustry.entities.abilities.Ability[]" => quote!(crate::io::type_io::TypeIO::write_abilities(#w, #rf);),
            "mindustry.entities.units.UnitController" => quote!(crate::io::type_io::TypeIO::write_controller(#w, (#rf).as_ref());),
            "mindustry.world.Tile" => quote!(crate::io::type_io::TypeIO::write_tile(#w, (#rf).as_ref());),
            "mindustry.entities.units.WeaponMount[]" => quote!(crate::io::type_io::TypeIO::write_mounts(#w, #rf);),
            "mindustry.type.ItemStack" => quote!(crate::io::type_io::TypeIO::write_items(#w, #rf);),
            "mindustry.game.Team" => quote!(crate::io::type_io::TypeIO::write_team(#w, Some(self.#n.get()));),
            "arc.math.geom.Vec2" => quote!(crate::io::type_io::TypeIO::write_vec2(#w, Some(#rf));),
            "java.lang.String" => quote!(crate::io::type_io::TypeIO::write_string(#w, Some(#rf));),
            "arc.graphics.Color" => quote!(crate::io::type_io::TypeIO::write_color(#w, #rf);),
            "Unit" => quote!(crate::io::type_io::TypeIO::write_unit(#w, (#rf).as_deref());),
            "Building" => quote!(crate::io::type_io::TypeIO::write_building(#w, (#rf).as_deref());),
            "Posc" => quote!(crate::io::type_io::TypeIO::write_pos_entity(#w, (#rf).as_deref());),
            "mindustry.ai.UnitCommand" => quote!(crate::io::type_io::TypeIO::write_command(#w, self.#n.get());),
            "arc.struct.Queue<mindustry.entities.units.BuildPlan>" if network => {
                quote!(crate::io::type_io::TypeIO::write_plans_queue_net(#w, #rf);)
            }
            // `Queue`/`Seq` without a writer: the length, then each element
            "arc.struct.Queue<mindustry.entities.units.BuildPlan>" => quote!(
                #w.i((#rf).len() as i32);
                for item in (#rf).iter() { crate::io::type_io::TypeIO::write_plan(#w, item); }
            ),
            "arc.struct.Seq<mindustry.entities.units.StatusEntry>" => quote!(
                #w.i((#rf).len() as i32);
                for item in (#rf).iter() { crate::io::type_io::TypeIO::write_status(#w, item); }
            ),
            "arc.struct.Seq<mindustry.type.ItemStack>" => quote!(
                #w.i((#rf).size());
                for item in (#rf).iter() { crate::io::type_io::TypeIO::write_items(#w, item); }
            ),
            "arc.struct.Seq<mindustry.world.blocks.payloads.Payload>" => quote!(
                #w.i((#rf).len() as i32);
                for item in (#rf).iter() { crate::io::type_io::TypeIO::write_payload(#w, Some(item)); }
            ),
            _ => return Err(format!("Missing serialization code for type '{ty}' in '{}' (field {})", self.name, f.java_name)),
        })
    }

    /// `io(type, "this.field = " or "", network)` when reading: assigns the field, or reads and drops the value
    fn io_read(&self, ty: &str, f: Option<&FieldDef>, r: &Ident, network: bool) -> Result<TokenStream, String> {
        let ty = normalize(&ty.replace("mindustry.entities.units.BuildRequest", "mindustry.entities.units.BuildPlan"));
        let Some(f) = f else {
            return self.io_discard(&ty, r, network);
        };
        let n = &f.name;
        let copy = matches!(f.kind, FieldKind::Copy);
        let set = |v: TokenStream| {
            if copy {
                quote!(self.#n.set(#v);)
            } else {
                quote!({
                    let v = #v;
                    *self.#n.borrow_mut() = v;
                })
            }
        };
        if let Some(m) = primitive(&ty) {
            let m = format_ident!("{}", m);
            return Ok(match m.to_string().as_str() {
                "bool" | "f" | "d" | "l" => set(quote!(#r.#m())),
                _ => set(quote!(#r.#m() as _)),
            });
        }
        if let Some((ct, conv)) = content(&ty) {
            let get = quote!({
                #[allow(unused_imports)]
                use crate::ctype::content::ContentT as _;
                crate::vars::Vars::content().get_by_id(crate::ctype::content_type::ContentType::#ct, #r.s() as i32).map(|c| #conv)
            });
            let name = &f.java_name;
            return Ok(if is_option(&f.ty) {
                set(get)
            } else {
                set(quote!(#get.unwrap_or_else(|| panic!("NullPointerException: null content read for field {}", #name))))
            });
        }
        Ok(match ty.as_str() {
            "mindustry.entities.abilities.Ability[]" => {
                set(quote!(crate::io::type_io::TypeIO::read_abilities_mut(#r, self.#n.borrow().clone())))
            }
            "mindustry.entities.units.UnitController" => {
                set(quote!(crate::io::type_io::TypeIO::read_controller(#r, self.#n.borrow().clone())))
            }
            "mindustry.world.Tile" => set(quote!(crate::io::type_io::TypeIO::read_tile(#r))),
            "mindustry.entities.units.WeaponMount[]" => set(quote!(crate::io::type_io::TypeIO::read_mounts_mut(#r, self.#n.borrow().clone()))),
            "mindustry.type.ItemStack" => {
                if copy {
                    quote!({ let mut v = self.#n.get(); crate::io::type_io::TypeIO::read_items_mut(#r, &mut v); self.#n.set(v); })
                } else {
                    quote!(crate::io::type_io::TypeIO::read_items_mut(#r, &mut self.#n.borrow_mut());)
                }
            }
            "mindustry.game.Team" => set(quote!(crate::io::type_io::TypeIO::read_team(#r))),
            "arc.math.geom.Vec2" => {
                if copy {
                    quote!({ let mut v = self.#n.get(); crate::io::type_io::TypeIO::read_vec2_mut(#r, &mut v); self.#n.set(v); })
                } else {
                    quote!(crate::io::type_io::TypeIO::read_vec2_mut(#r, &mut self.#n.borrow_mut());)
                }
            }
            "java.lang.String" => set(quote!(crate::io::type_io::TypeIO::read_string(#r).unwrap_or_default())),
            "arc.graphics.Color" => {
                if copy {
                    quote!({ let mut v = self.#n.get(); crate::io::type_io::TypeIO::read_color_mut(#r, &mut v); self.#n.set(v); })
                } else {
                    quote!(crate::io::type_io::TypeIO::read_color_mut(#r, &mut self.#n.borrow_mut());)
                }
            }
            "Unit" => set(quote!(crate::io::type_io::TypeIO::read_unit(#r))),
            "Building" => set(quote!(crate::io::type_io::TypeIO::read_building(#r))),
            "Posc" => set(quote!(crate::io::type_io::TypeIO::read_pos_entity(#r).and_then(|e| e.rc_posc()))),
            "mindustry.ai.UnitCommand" => set(quote!(crate::io::type_io::TypeIO::read_command(#r))),
            "arc.struct.Queue<mindustry.entities.units.BuildPlan>" if network => {
                set(quote!(crate::io::type_io::TypeIO::read_plans_queue_net(#r)))
            }
            "arc.struct.Queue<mindustry.entities.units.BuildPlan>" => set(quote!(crate::io::type_io::TypeIO::read_plans_queue(#r))),
            "arc.struct.Seq<mindustry.entities.units.StatusEntry>" => quote!({
                let len = #r.i();
                self.#n.borrow_mut().clear();
                for _ in 0..len {
                    let item = crate::io::type_io::TypeIO::read_status(#r);
                    self.#n.borrow_mut().push(item);
                }
            }),
            "arc.struct.Seq<mindustry.type.ItemStack>" => quote!({
                let len = #r.i();
                self.#n.borrow_mut().clear();
                for _ in 0..len {
                    let item = crate::io::type_io::TypeIO::read_items(#r);
                    self.#n.borrow_mut().add(item);
                }
            }),
            "arc.struct.Seq<mindustry.world.blocks.payloads.Payload>" => quote!({
                let len = #r.i();
                self.#n.borrow_mut().clear();
                for _ in 0..len {
                    if let Some(item) = crate::io::type_io::TypeIO::read_payload(#r) {
                        self.#n.borrow_mut().push(item);
                    }
                }
            }),
            _ => return Err(format!("Missing serialization code for type '{ty}' in '{}' (field {})", self.name, f.java_name)),
        })
    }

    /// reads a sync field (a float) into another cell (`this.x_TARGET_ = read.f()`)
    fn io_read_into(&self, ty: &str, f: &FieldDef, target: &TokenStream, r: &Ident) -> Result<TokenStream, String> {
        match primitive(&normalize(ty)) {
            Some("f") => Ok(quote!(#target.set(#r.f());)),
            _ => Err(format!("All SyncFields must be of type float ({}.{})", self.name, f.java_name)),
        }
    }

    /// reads a value of a type and drops it (a field that is not in the entity anymore, or not assigned)
    fn io_discard(&self, ty: &str, r: &Ident, network: bool) -> Result<TokenStream, String> {
        if let Some(m) = primitive(ty) {
            let m = format_ident!("{}", m);
            return Ok(quote!(#r.#m();));
        }
        if content(ty).is_some() {
            return Ok(quote!(#r.s();));
        }
        Ok(match ty {
            "mindustry.entities.abilities.Ability[]" => quote!(crate::io::type_io::TypeIO::read_abilities(#r);),
            "mindustry.world.Tile" => quote!(crate::io::type_io::TypeIO::read_tile(#r);),
            "mindustry.entities.units.WeaponMount[]" => quote!(crate::io::type_io::TypeIO::read_mounts(#r);),
            "mindustry.type.ItemStack" => quote!(crate::io::type_io::TypeIO::read_items(#r);),
            "mindustry.game.Team" => quote!(crate::io::type_io::TypeIO::read_team(#r);),
            "arc.math.geom.Vec2" => quote!(crate::io::type_io::TypeIO::read_vec2(#r);),
            "java.lang.String" => quote!(crate::io::type_io::TypeIO::read_string(#r);),
            "arc.graphics.Color" => quote!(crate::io::type_io::TypeIO::read_color(#r);),
            "Unit" => quote!(crate::io::type_io::TypeIO::read_unit(#r);),
            "Building" => quote!(crate::io::type_io::TypeIO::read_building(#r);),
            "Posc" => quote!(crate::io::type_io::TypeIO::read_pos_entity(#r);),
            "mindustry.ai.UnitCommand" => quote!(crate::io::type_io::TypeIO::read_command(#r);),
            "arc.struct.Queue<mindustry.entities.units.BuildPlan>" if network => quote!(crate::io::type_io::TypeIO::read_plans_queue_net(#r);),
            "arc.struct.Queue<mindustry.entities.units.BuildPlan>" => quote!(crate::io::type_io::TypeIO::read_plans_queue(#r);),
            "arc.struct.Seq<mindustry.entities.units.StatusEntry>" => quote!({
                let len = #r.i();
                for _ in 0..len {
                    crate::io::type_io::TypeIO::read_status(#r);
                }
            }),
            "arc.struct.Seq<mindustry.type.ItemStack>" => quote!({
                let len = #r.i();
                for _ in 0..len {
                    crate::io::type_io::TypeIO::read_items(#r);
                }
            }),
            "arc.struct.Seq<mindustry.world.blocks.payloads.Payload>" => quote!({
                let len = #r.i();
                for _ in 0..len {
                    crate::io::type_io::TypeIO::read_payload(#r);
                }
            }),
            _ => return Err(format!("Missing serialization code for type '{ty}' in '{}' (a removed field)", self.name)),
        })
    }
}

/// `type.replace("mindustry.gen.", "")`
fn normalize(ty: &str) -> String {
    ty.replace("mindustry.gen.", "")
}
