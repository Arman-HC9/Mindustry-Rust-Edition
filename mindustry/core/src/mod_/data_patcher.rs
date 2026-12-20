// port of: Mindustry-160.8/core/src/mindustry/mod/DataPatcher.java

// PORT-INCOMPLETE: patches that reach into nested objects (`weapons.0.reload`, `consumes`, `+` array syntax, ObjectMap/Attributes
// edits) and new objects created by a patch (`created`): Java reaches them by reflection (`Json.getFields`, `Reflect.get/set`), the
// port only has the generated `FieldTable`s (`mod_/class_tables.rs`), which set a field from JSON and read primitive/String fields
// as JSON text. A patch is therefore applied (and undone) for the fields of a content that can be read back; anything else is
// reported as a warning of the patch, never applied half-way.

//! Port notes: `apply` works like Java (content assets are parsed by a dedicated `ContentParser`, then patches are assigned),
//! `unapply` restores the content loader, replays the recorded old field values in reverse order and removes the added globals.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use arc_core::files::fi::Fi;
use arc_core::util::log::Log;
use arc_core::util::serialization::json_reader::JsonReader;
use arc_core::util::serialization::json_value::JsonValue;
use arc_core::util::serialization::jval::{Jformat, Jval};

use crate::core::content_loader::ContentLoader;
use crate::ctype::content::{ContentExt, ContentT};
use crate::ctype::content_type::ContentType;
use crate::logic::l_var::LVarRef;
use crate::mod_::class_tables::fields_of;
use crate::mod_::content_parser::ContentParser;
use crate::mod_::data::content_asset::ContentAsset;
use crate::mod_::data::data_asset::DataAssetRef;
use crate::mod_::data::patch_asset::PatchAsset;
use crate::mod_::mods::{LoadedMod, ModMeta};
use crate::mod_::parse_fields::{get_field, set_field, ParseCx};
use crate::vars::Vars;

thread_local! {
    static DP_MOD: Rc<LoadedMod> = {
        let meta = ModMeta { name: Some("dp".to_string()), internal_name: Some("dp".to_string()), ..ModMeta::default() };
        Rc::new(LoadedMod::new(Fi::new("dp"), Fi::new(""), None, None, meta))
    };
    static NEEDS_ARRAY_FIX: Cell<bool> = const { Cell::new(false) };
}

fn same(a: &dyn ContentT, b: &dyn ContentT) -> bool {
    std::ptr::addr_eq(a as *const dyn ContentT, b as *const dyn ContentT)
}

fn key(c: &dyn ContentT) -> usize {
    c as *const dyn ContentT as *const u8 as usize
}

/// `DataPatcher`
pub struct DataPatcher {
    applied: Cell<bool>,
    content_loader: RefCell<Option<ContentLoader>>,
    usedpatches: RefCell<HashSet<usize>>,
    resetters: RefCell<Vec<Box<dyn FnOnce()>>>,
    after_callbacks: RefCell<Vec<Box<dyn Fn()>>>,
    added_content: RefCell<Vec<&'static dyn ContentT>>,
    added_vars: RefCell<Vec<LVarRef>>,
    parser: ContentParser,
    current_patch: RefCell<Option<DataAssetRef>>,
    current_content: RefCell<Option<DataAssetRef>>,
}

impl Default for DataPatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl DataPatcher {
    pub const maxImageSize: i32 = 2000;
    pub const patchFormatVersion: i32 = 2;

    /// `dpMod`
    pub fn dp_mod() -> Rc<LoadedMod> {
        DP_MOD.with(|m| m.clone())
    }

    /// `Content.isPatchContent()`: whether the content comes from `dpMod`.
    pub fn is_patch_content(c: &dyn ContentT) -> bool {
        c.content().minfo.borrow().mod_.as_ref().is_some_and(|m| Rc::ptr_eq(m, &Self::dp_mod()))
    }

    /// `new DataPatcher()`
    pub fn new() -> DataPatcher {
        let parser = ContentParser::new();
        parser.allow_class_resolution.set(false);
        parser.allow_asset_loading.set(false);
        parser.allow_patching.set(false);
        DataPatcher {
            applied: Cell::new(false),
            content_loader: RefCell::new(None),
            usedpatches: RefCell::new(HashSet::new()),
            resetters: RefCell::new(Vec::new()),
            after_callbacks: RefCell::new(Vec::new()),
            added_content: RefCell::new(Vec::new()),
            added_vars: RefCell::new(Vec::new()),
            parser,
            current_patch: RefCell::new(None),
            current_content: RefCell::new(None),
        }
    }

    /// `isPatched(Object object)`
    pub fn is_patched(&self, object: &dyn ContentT) -> bool {
        self.usedpatches.borrow().contains(&key(object))
    }

    /// `apply(Seq<PatchAsset> patches, Seq<ContentAsset> content)`
    pub fn apply(&self, patches: &[DataAssetRef], content: &[DataAssetRef]) {
        self.apply_reload(patches, content, true);
    }

    /// `apply(Seq<PatchAsset> patches, Seq<ContentAsset> content, boolean reloadContentWorld)`
    pub fn apply_reload(&self, patches: &[DataAssetRef], content: &[DataAssetRef], reload_content_world: bool) {
        // if you're un-applying data patches, and it throws an error, just crash. this is not recoverable.
        if self.applied.get() {
            self.unapply_reload(reload_content_world);
            self.applied.set(false);
        }

        if patches.is_empty() && content.is_empty() {
            return;
        }

        self.applied.set(true);
        *self.content_loader.borrow_mut() = Some(Vars::content().copy());

        let old_attributes = crate::world::meta::attribute::Attribute::snapshot();
        self.reset(Box::new(move || crate::world::meta::attribute::Attribute::restore(old_attributes)));

        if !content.is_empty() {
            let mut content: Vec<DataAssetRef> = content.to_vec();
            content.sort_by(|a, b| a.borrow().compare_to(&*b.borrow()).cmp(&0));

            Self::dp_mod().errored_content.borrow_mut().clear();

            for asset in &content {
                let (type_, path, name, data) = {
                    let mut b = asset.borrow_mut();
                    let a = b.as_any_mut().downcast_mut::<ContentAsset>().expect("ContentAsset");
                    a.errored = false;
                    a.content = None;
                    a.warnings.clear();
                    (a.type_, a.base.path.clone(), a.base.name.clone(), a.data.clone())
                };
                *self.current_content.borrow_mut() = Some(asset.clone());

                if !ContentAsset::loadableContent.contains(&type_) {
                    self.warn(&format!("Content {path} is of type '{}', which is not supported. Skipping.", type_.name()));
                    continue;
                }

                let current = Vars::content().get_last_added();
                let file = Fi::new(&path);

                // this is very important for resizing various arrays used in the game
                if matches!(type_, ContentType::item | ContentType::liquid | ContentType::block) {
                    NEEDS_ARRAY_FIX.with(|n| n.set(true));
                }

                // this binds the content but does not load it entirely
                match self.parser.parse(&Self::dp_mod(), &name, &data, &file, type_) {
                    Ok(c) => {
                        c.content().minfo.borrow_mut().asset = Some(asset.clone());
                        if let Some(a) = asset.borrow_mut().as_any_mut().downcast_mut::<ContentAsset>() {
                            a.content = Some(c);
                        }
                    }
                    Err(e) => {
                        if let Some(a) = asset.borrow_mut().as_any_mut().downcast_mut::<ContentAsset>() {
                            a.warnings.push(e.clone());
                            a.errored = true;
                        }
                        let last_added = Vars::content().get_last_added();
                        let changed = match (current, last_added) {
                            (Some(c), Some(l)) => !same(c, l),
                            (None, Some(_)) => true,
                            _ => false,
                        };
                        if changed {
                            let l = last_added.unwrap();
                            Vars::content().remove(Some(l));
                            // markError should log it already
                            self.parser.mark_error_file(l, &Self::dp_mod(), &file, &e);
                        } else {
                            Log::err("Error loading content: @", &[&path]);
                        }
                    }
                }
            }

            *self.current_content.borrow_mut() = None;

            self.parser.finish_parsing();

            let mut all: Vec<&'static dyn ContentT> = Vec::new();
            for arr in Vars::content().get_content_map().iter() {
                all.extend(arr.iter().copied().filter(|c| Self::is_patch_content(*c)));
            }
            *self.added_content.borrow_mut() = all.clone();

            let errored: Vec<&'static dyn ContentT> = Self::dp_mod().errored_content.borrow().clone();
            for e in errored {
                let (err, asset) = {
                    let m = e.content().minfo.borrow();
                    (m.error.clone(), m.asset.clone())
                };
                if let (Some(err), Some(asset)) = (err, asset) {
                    if let Some(a) = asset.borrow_mut().as_any_mut().downcast_mut::<ContentAsset>() {
                        a.warnings.push(err);
                    }
                }
                Vars::content().remove(Some(e));
            }

            for step in 0..2 {
                for cont in &all {
                    let cont: &'static dyn ContentT = *cont;
                    let r = arc_core::rt::throwable::try_catch(|| if step == 0 { cont.init() } else { cont.post_init() });
                    if let Err(t) = r {
                        Vars::content().remove(Some(cont));
                        self.mark_asset_error(cont);
                        let file = cont.content().minfo.borrow().source_file.clone().unwrap_or_else(|| Fi::new(""));
                        self.parser.mark_error_file(cont, &Self::dp_mod(), &file, t.get_message().unwrap_or("null"));
                    }
                }
            }

            // register global variables
            for cont in &all {
                if cont.content().minfo.borrow().error.is_some() {
                    continue;
                }
                if let Some(u) = cont.as_unlockable() {
                    let prefix = if (*cont).find_class::<crate::type_::status_effect::StatusEffect>().is_some() { "status-" } else { "" };
                    let name = format!("@{prefix}{}", u.mappable.name);
                    if Vars::logic_vars().get(&name, false).is_none() {
                        let v = Vars::logic_vars().put_content(&name, *cont);
                        self.added_vars.borrow_mut().push(v);
                    }
                }
            }

            if !Vars::headless() {
                for cont in &all {
                    let cont: &'static dyn ContentT = *cont;
                    let r = arc_core::rt::throwable::try_catch(|| {
                        cont.load_icon();
                        cont.load();
                    });
                    if let Err(t) = r {
                        // not removed here, as this code is only called clientside, and removing it would cause a desync
                        self.mark_asset_error(cont);
                        let file = cont.content().minfo.borrow().source_file.clone().unwrap_or_else(|| Fi::new(""));
                        self.parser.mark_error_file(cont, &Self::dp_mod(), &file, t.get_message().unwrap_or("null"));
                    }
                }
            }

            if reload_content_world {
                Self::fix_content_arrays();
            }
        }

        let mut kept: Vec<DataAssetRef> = Vec::new();
        for set in patches {
            if let Some(p) = set.borrow_mut().as_any_mut().downcast_mut::<PatchAsset>() {
                p.warnings.clear();
                p.error = false;
            }
            let text = set.borrow().as_any().downcast_ref::<PatchAsset>().map(|p| p.patch.clone()).unwrap_or_default();
            let parsed = arc_core::rt::throwable::try_catch(|| {
                let plain = Jval::read(&text).to_string_format(Jformat::plain);
                JsonReader::new().parse(&plain)
            });
            let value = match parsed {
                Ok(v) if v.is_object() => v,
                other => {
                    let msg = match other {
                        Ok(_) => "Patch must be a JSON object.".to_string(),
                        Err(e) => e.get_message().unwrap_or("null").to_string(),
                    };
                    if let Some(p) = set.borrow_mut().as_any_mut().downcast_mut::<PatchAsset>() {
                        p.error = true;
                        p.base.name = String::new();
                        p.warnings.push(msg.clone());
                    }
                    Log::err("Failed to apply patch: @ (@)", &[&text, &msg]);
                    kept.push(set.clone());
                    continue;
                }
            };

            if Vars::state().rules.planet.is_some() && value.has("requiredPlanets") {
                let req = value.get("requiredPlanets").unwrap();
                value.remove("requiredPlanets");

                // this should be ignored unless this instance is a dedicated server
                if Vars::headless() {
                    let planets: Vec<String> = if req.is_array() { req.as_string_array().into_iter().flatten().collect() } else { vec![req.as_string().unwrap_or_default()] };
                    if !planets.contains(&Vars::state().rules.planet.unwrap().mappable.name) {
                        continue;
                    }
                }
            }

            if let Some(p) = set.borrow_mut().as_any_mut().downcast_mut::<PatchAsset>() {
                p.json = value.clone();
                p.base.name = value.get_string_or("name", "").unwrap_or_default();
            }
            value.remove("name"); // patchsets can have a name, ignore it if present
            *self.current_patch.borrow_mut() = Some(set.clone());
            for child in value.iter() {
                self.assign(&[child.name().unwrap_or_default()], &child);
            }
            *self.current_patch.borrow_mut() = None;
            kept.push(set.clone());
        }

        let callbacks: Vec<_> = std::mem::take(&mut *self.after_callbacks.borrow_mut());
        for cb in &callbacks {
            cb();
        }
        *self.after_callbacks.borrow_mut() = callbacks;
    }

    fn mark_asset_error(&self, cont: &'static dyn ContentT) {
        let asset = cont.content().minfo.borrow().asset.clone();
        if let Some(asset) = asset {
            if let Some(a) = asset.borrow_mut().as_any_mut().downcast_mut::<ContentAsset>() {
                a.errored = true;
            }
        }
    }

    /// `unapply()`
    pub fn unapply(&self) {
        self.unapply_reload(true);
    }

    /// `unapply(boolean reloadContentWorld)`
    pub fn unapply_reload(&self, reload_content_world: bool) {
        if !self.applied.get() {
            return;
        }

        self.call_content_remove();
        if let Some(loader) = self.content_loader.borrow_mut().take() {
            Vars::set_content(loader);
        }
        self.applied.set(false);

        let mut resetters: Vec<_> = std::mem::take(&mut *self.resetters.borrow_mut());
        resetters.reverse();
        for r in resetters {
            if let Err(e) = arc_core::rt::throwable::try_catch(r) {
                Log::err("Failed to un-apply patch! @", &[&e.get_message().unwrap_or("null")]);
            }
        }
        for v in self.added_vars.borrow_mut().drain(..) {
            Vars::logic_vars().remove_var(&v);
        }

        // this should never throw an exception
        for cb in self.after_callbacks.borrow().iter() {
            cb();
        }
        self.after_callbacks.borrow_mut().clear();
        self.usedpatches.borrow_mut().clear();
        self.added_content.borrow_mut().clear();

        if reload_content_world {
            Self::fix_content_arrays();
        }
    }

    /// `getAddedContent()`
    pub fn get_added_content(&self) -> Vec<&'static dyn ContentT> {
        self.added_content.borrow().clone()
    }

    fn call_content_remove(&self) {
        let all: Vec<&'static dyn ContentT> = Vars::content().get_content_map().iter().flatten().copied().collect();
        for value in all {
            if value.is_modded() && Self::is_patch_content(value) {
                value.content().removed.set(true);
                value.remove_content();
            }
        }
    }

    /// `fixContentArrays()`
    pub fn fix_content_arrays() {
        if !NEEDS_ARRAY_FIX.with(|n| n.get()) {
            return;
        }
        let items = Vars::content().items().len() as i32;
        let liquids = Vars::content().liquids().len() as i32;
        crate::world::modules::item_module::ItemModule::empty_module().check_array_capacity(items);

        // block item/liquid filter
        for block in Vars::content().blocks() {
            let block = crate::world::block::Block::of(block);
            // don't waste time resizing arrays for blocks that can't use them
            if !block.synthetic() {
                continue;
            }
            block.check_content_array_capacity(items, liquids);
        }

        // TODO (as in Java): extensive ItemSeq usage across the codebase and sectors are not updated
        NEEDS_ARRAY_FIX.with(|n| n.set(false));
    }

    fn visit(&self, object: &'static dyn ContentT) {
        if self.usedpatches.borrow_mut().insert(key(object)) {
            self.after(Box::new(move || object.after_patch()));
        }
    }

    /// `assign(root, field, value, ...)` for a path from the root (`type.name.field`).
    fn assign(&self, path: &[String], value: &JsonValue) {
        if path.is_empty() || path[0].is_empty() {
            return;
        }
        // "a.b.c" syntax
        let mut full: Vec<String> = Vec::new();
        for p in path {
            full.extend(p.split('.').map(|s| s.to_string()));
        }

        if value.is_object() && full.len() <= 2 {
            for child in value.iter() {
                let mut next = full.clone();
                next.push(child.name().unwrap_or_default());
                self.assign(&next, &child);
            }
            return;
        }
        if full.len() == 1 || full.len() == 2 {
            self.warn(&format!("Content '{}' cannot be assigned.", full.join(".")));
            return;
        }

        let Some(ctype) = ContentType::all.iter().copied().find(|t| !t.name().contains('_') && t.name().to_lowercase() == full[0]) else {
            self.warn(&format!("Invalid content type: {}", full[0]));
            return;
        };
        let content = Vars::content().get_names_by(ctype).get(&full[1]).copied();
        let Some(content) = content else {
            self.warn(&format!("No key found: '{}'", full[1]));
            return;
        };
        if full.len() > 3 {
            self.warn(&format!("Nested field '{}' of '{}' cannot be patched in this port.", full[3..].join("."), content.to_string_()));
            return;
        }
        let field = &full[2];
        let Some(table) = fields_of(content) else {
            self.warn(&format!("Unknown field: '{field}' for '{}'", content.to_string_()));
            return;
        };

        self.visit(content);

        let Some(old) = get_field(table, field) else {
            self.warn(&format!("Field '{field}' of '{}' cannot be patched in this port (it cannot be read back to be restored).", content.to_string_()));
            return;
        };
        if value.is_object() || value.is_array() {
            self.warn(&format!("Failed to assign {}.{field}: a primitive value is expected.", content.to_string_()));
            return;
        }

        let cx = ParseCx { parser: &self.parser };
        match set_field(table, field, value, &cx) {
            Some(Ok(())) => {
                let field = field.clone();
                self.reset(Box::new(move || {
                    let parser = ContentParser::new();
                    let cx = ParseCx { parser: &parser };
                    if let (Some(table), v) = (fields_of(content), JsonReader::new().parse(&old)) {
                        let _ = set_field(table, &field, &v, &cx);
                    }
                }));
            }
            Some(Err(e)) => self.warn(&format!("Failed to assign {}.{field} = {}: {e}", content.to_string_(), value)),
            None => self.warn(&format!("Unknown field '{field}' for class '{}'", table.class_name())),
        }
    }

    fn reset(&self, run: Box<dyn FnOnce()>) {
        self.resetters.borrow_mut().push(run);
    }

    fn after(&self, run: Box<dyn Fn()>) {
        self.after_callbacks.borrow_mut().push(run);
    }

    fn warn(&self, formatted: &str) {
        if let Some(p) = self.current_patch.borrow().as_ref() {
            if let Some(p) = p.borrow_mut().as_any_mut().downcast_mut::<PatchAsset>() {
                p.warnings.push(formatted.to_string());
            }
        } else if let Some(c) = self.current_content.borrow().as_ref() {
            if let Some(a) = c.borrow_mut().as_any_mut().downcast_mut::<ContentAsset>() {
                a.warnings.push(formatted.to_string());
            }
        }

        Log::warn("[ContentPatcher] @", &[&formatted]);
    }
}
