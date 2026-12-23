// port of: Mindustry-160.8/core/src/mindustry/mod/DataPatcher.java

//! Port notes: `apply` works like Java (content assets are parsed by a dedicated `ContentParser`, then patches are assigned),
//! the nested assignments are in `patch_fields.rs`, `unapply` restores the content loader, replays the recorded old field values in reverse order and removes the added globals.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use arc_core::files::fi::Fi;
use arc_core::rt::throwable::{try_catch, Throwable};
use arc_core::util::log::Log;
use arc_core::util::serialization::json_reader::JsonReader;
use arc_core::util::serialization::json_value::JsonValue;
use arc_core::util::serialization::jval::{Jformat, Jval};
use arc_core::util::strings::Strings;

use crate::core::content_loader::ContentLoader;
use crate::ctype::content::{ContentExt, ContentT};
use crate::ctype::content_type::ContentType;
use crate::io::type_io::JObj;
use crate::logic::l_var::LVarRef;
use crate::mod_::class_tables::fields_of;
use crate::mod_::content_parser::{ContentParser, ParseEvent};
use crate::mod_::data::content_asset::ContentAsset;
use crate::mod_::data::data_asset::DataAssetRef;
use crate::mod_::data::patch_asset::PatchAsset;
use crate::mod_::mods::{LoadedMod, ModMeta};
use crate::mod_::parse_fields::ParseCx;
use crate::mod_::patch_fields::{patch_object, split_path, Created, PatchCx, Visited};
use crate::vars::Vars;
use crate::world::block::BlockT;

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
    visit_stack: RefCell<Vec<Visited>>,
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
            visit_stack: RefCell::new(Vec::new()),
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
                match self.collect_parse_events(|| try_catch(|| self.parser.parse(&Self::dp_mod(), &name, &data, &file, type_)).unwrap_or_else(Err)) {
                    Ok(c) => {
                        c.content().minfo.borrow_mut().asset = Some(asset.clone());
                        if let Some(a) = asset.borrow_mut().as_any_mut().downcast_mut::<ContentAsset>() {
                            a.content = Some(c);
                        }
                    }
                    Err(e) => {
                        if let Some(a) = asset.borrow_mut().as_any_mut().downcast_mut::<ContentAsset>() {
                            a.warnings.push(Strings::get_final_message(&e).unwrap_or_else(|| "null".to_string()));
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
                            Log::err_with(&format!("Error loading content: {path}"), &e);
                        }
                    }
                }
            }

            *self.current_content.borrow_mut() = None;

            let _ = self.collect_parse_events(|| {
                self.parser.finish_parsing();
                Ok(())
            });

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
                    let r = try_catch(|| if step == 0 { cont.init() } else { cont.post_init() });
                    if let Err(t) = r {
                        Vars::content().remove(Some(cont));
                        self.mark_asset_error(cont);
                        let file = cont.content().minfo.borrow().source_file.clone().unwrap_or_else(|| Fi::new(""));
                        self.parser.mark_error_file(cont, &Self::dp_mod(), &file, &t);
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
                    let r = try_catch(|| {
                        cont.load_icon();
                        cont.load();
                        Self::warn_missing_icon(cont);
                    });
                    if let Err(t) = r {
                        // not removed here, as this code is only called clientside, and removing it would cause a desync
                        self.mark_asset_error(cont);
                        let file = cont.content().minfo.borrow().source_file.clone().unwrap_or_else(|| Fi::new(""));
                        self.parser.mark_error_file(cont, &Self::dp_mod(), &file, &t);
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
            let parsed = try_catch(|| {
                let plain = Jval::read(&text).to_string_format(Jformat::plain);
                JsonReader::new().parse(&plain)
            });
            let value = match parsed {
                Ok(v) if v.is_object() => v,
                other => {
                    let error = other.err().unwrap_or_else(|| "SerializationException: Patch must be a JSON object.".into());
                    Self::patch_failed(set, &text, &error);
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
            self.visit_stack.borrow_mut().clear();
            let assigned = try_catch(|| {
                let cx = PatchCx { parse: ParseCx { parser: &self.parser }, patcher: self };
                self.assign_children(&[], &value, &cx);
            });
            if let Err(e) = assigned {
                Self::patch_failed(set, &text, &e);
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

    fn patch_failed(set: &DataAssetRef, text: &str, error: &Throwable) {
        if let Some(p) = set.borrow_mut().as_any_mut().downcast_mut::<PatchAsset>() {
            p.error = true;
            p.base.name = String::new();
            p.warnings.push(Strings::get_simple_message(error));
        }
        Log::err_with(&format!("Failed to apply patch: {text}"), error);
    }

    /// The warning about a content of a patch that has no icon.
    fn warn_missing_icon(cont: &'static dyn ContentT) {
        let (asset, mod_name) = {
            let minfo = cont.content().minfo.borrow();
            (minfo.asset.clone(), minfo.mod_.as_ref().map(|m| m.name.clone()))
        };
        let (Some(asset), Some(mod_name), Some(u)) = (asset, mod_name, cont.as_unlockable()) else { return };
        let has_icon = u.ui_icon.borrow().as_ref().is_some_and(|icon| icon.found());
        if !has_icon && !matches!(cont.get_content_type(), ContentType::planet | ContentType::weather) {
            let name = &u.mappable.name;
            let warning = format!(
                "[{}] Could not find an icon. Ensure that you have an image named '{name}' loaded. Remember that imported images always have the 'dp-' prefix automatically applied.",
                &name[mod_name.len() + 1..]
            );
            if let Some(a) = asset.borrow_mut().as_any_mut().downcast_mut::<ContentAsset>() {
                a.warnings.push(warning);
            }
        }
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
            if let Err(e) = try_catch(r) {
                Log::err_with("Failed to un-apply patch!", &e);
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
            if block.last_config.borrow().as_ref().is_some_and(|c| matches!(c, JObj::Content(c) if c.content().removed.get())) {
                *block.last_config.borrow_mut() = None;
            }

            block.check_content_array_capacity(items, liquids);
        }

        // resize capacities in the world (editor). this SHOULD be the only time when fixing arrays is necessary
        if !Vars::headless() && crate::core::control::editor_shown() {
            let world = Vars::world();
            for i in 0..world.width() * world.height() {
                let Some(tile) = world.tiles().geti(i) else { continue };

                // stale checks for floor/overlay
                if tile.floor().content().removed.get() {
                    tile.set_floor(Self::get_replacement_block(tile.floor().this()));
                }
                if tile.overlay().content().removed.get() {
                    tile.set_overlay(Self::get_replacement_block(tile.overlay().this()));
                }

                if tile.block().content().removed.get() {
                    let mapped = Self::get_replacement_block(tile.block());
                    // tile refers to stale content; get rid of it.
                    if same(mapped, crate::content::blocks::Blocks::air()) {
                        tile.remove();
                    } else {
                        // update internal reference of block to point to the new one with correct ID
                        tile.update_block_reference(mapped);
                    }
                }

                let Some(b) = tile.build().filter(|_| tile.is_center()) else { continue };
                if let Some(i) = b.items() {
                    i.check_array_capacity(items);
                }
                if let Some(l) = b.liquids() {
                    // (the number of items, like in Java)
                    l.check_array_capacity(items);
                }
            }
        }

        // TODO (as in Java): extensive ItemSeq usage across the codebase and sectors are not updated
        NEEDS_ARRAY_FIX.with(|n| n.set(false));
    }

    /// `getReplacementBlock(Block existing)`
    fn get_replacement_block(existing: &'static dyn BlockT) -> &'static dyn BlockT {
        let air = crate::content::blocks::Blocks::air();
        let name = &crate::world::block::Block::of(existing).name;
        // make sure they are type compatible; if there is no equivalent, clear it
        match Vars::content().block_by_name(name) {
            Some(other) if other.vt().class_name == existing.vt().class_name => other,
            _ => air,
        }
    }

    fn visit(&self, object: &'static dyn ContentT) {
        if self.usedpatches.borrow_mut().insert(key(object)) {
            self.after(Box::new(move || object.after_patch()));
        }
    }

    /// `visitStack.add(object)` for the time of `run`, and `visit(object)`.
    pub(crate) fn visiting(&self, object: Visited, run: impl FnOnce()) {
        self.visit_stack.borrow_mut().push(object);
        if let Visited::Content(c) = object {
            self.visit(c);
        }
        run();
        self.visit_stack.borrow_mut().pop();
    }

    /// Runs a read of the parser, then handles what it reported: the warnings go to the asset that is being applied, and the objects it
    /// created are initialized (`created`).
    pub(crate) fn collect_parse_events<T>(&self, read: impl FnOnce() -> Result<T, Throwable>) -> Result<T, Throwable> {
        let outer = self.parser.events.replace(Some(Vec::new()));
        let result = read();
        let events = self.parser.events.replace(outer).unwrap_or_default();
        for event in events {
            match event {
                ParseEvent::Warning(content, message) => self.warn_context(content, &message),
                ParseEvent::Created(object) if result.is_ok() && self.current_patch.borrow().is_some() => {
                    try_catch(|| self.created(object))?;
                }
                ParseEvent::Created(_) => {}
            }
        }
        result
    }

    /// `created(Object object)`: initializes (and loads, on a client) an object that a patch made.
    fn created(&self, object: Created) {
        match object {
            Created::Weapon(weapon) => weapon.init(),
            Created::Content(cont) => {
                cont.init();
                cont.post_init();
            }
            _ => {}
        }

        if Vars::headless() {
            return;
        }
        // the last object on the stack that can be mapped to this part or weapon
        let parent = self.visit_stack.borrow().iter().rev().copied().find(|o| match (o, object) {
            (Visited::Content(a), Created::Content(b)) => !same(*a, b),
            (Visited::Weapon(a), Created::Weapon(b)) => !std::ptr::addr_eq(*a as *const dyn crate::type_::weapon::WeaponT, b as *const dyn crate::type_::weapon::WeaponT),
            (Visited::Other, _) => false,
            _ => true,
        });
        match (object, parent) {
            (Created::Part(part), Some(Visited::Content(c))) => {
                if let Some(m) = c.as_mappable() {
                    part.load(&m.name);
                }
            }
            (Created::Part(part), Some(Visited::Weapon(w))) => part.load(&w.weapon().name.borrow().clone()),
            (Created::Drawer(drawer), Some(Visited::Content(c))) => {
                if let Some(b) = c.find_class::<crate::world::block::Block>() {
                    drawer.load(b.this());
                }
            }
            (Created::Weapon(weapon), _) => weapon.load(),
            (Created::Content(cont), _) => cont.load(),
            _ => {}
        }
    }

    /// The entries of a JSON object under the path `prefix` (`type.name...`).
    fn assign_children(&self, prefix: &[&str], value: &JsonValue, cx: &PatchCx) {
        let mut child = value.child();
        while let Some(c) = child {
            child = c.next();
            let name = c.name().unwrap_or_default();
            if !name.is_empty() {
                let mut path = prefix.to_vec();
                path.extend(split_path(&name));
                self.assign_root(&path, &c, cx);
            }
        }
    }

    /// `assign(root, field, value, ...)`: a path from the root (`type.name.field...`).
    fn assign_root(&self, path: &[&str], value: &JsonValue, cx: &PatchCx) {
        match path {
            [] => {}
            [_] if value.is_object() => self.assign_children(path, value, cx),
            [field] => self.warn(&format!("Content '{field}' cannot be assigned.")),
            [type_, name, rest @ ..] => {
                let Some(ctype) = ContentType::all.iter().copied().find(|t| !t.name().contains('_') && t.name().to_lowercase() == *type_) else {
                    self.warn(&format!("Invalid content type: {type_}"));
                    return;
                };
                let content = Vars::content().get_names_by(ctype).get(&name.to_string()).copied();
                let Some(content) = content else {
                    self.warn(&format!("No key found: '{name}'"));
                    return;
                };
                let Some(table) = fields_of(content) else {
                    self.warn(&format!("Unknown field: '{}' for '{name}'", rest.join(".")));
                    return;
                };
                if rest.is_empty() && !value.is_object() {
                    self.warn(&format!("Failed to assign {type_}.{name} = {value}: an object is expected."));
                    return;
                }
                patch_object(Visited::Content(content), table, name, rest, value, cx);
            }
        }
    }

    /// The fields that `assign` handles itself: the consumers of a block, the entity class and the controllers of a unit type.
    pub(crate) fn assign_special(&self, content: &'static dyn ContentT, field: &str, value: &JsonValue, cx: &PatchCx) -> bool {
        if let Some(block) = content.find_class::<crate::world::block::Block>() {
            if field == "consumes" && value.is_object() {
                self.assign_consumers(content, block, value, cx);
                return true;
            }
        }
        let Some(unit) = content.find_class::<crate::type_::unit_type::UnitType>() else { return false };
        match field {
            "controller" | "aiController" => {
                let name = value.as_string().unwrap_or_default();
                let make = match self.collect_parse_events(|| self.parser.resolve_controller(&name)) {
                    Ok(make) => make,
                    Err(e) => {
                        self.warn(&format!("Failed to assign {}.{field} = {value}: {}", unit.name, e.stack_trace_string()));
                        return true;
                    }
                };
                if field == "controller" {
                    let previous = unit.controller.replace(Rc::new(move |_, _| make()));
                    self.reset(Box::new(move || *unit.controller.borrow_mut() = previous));
                } else {
                    let previous = unit.ai_controller.replace(Rc::new(move |_| make()));
                    self.reset(Box::new(move || *unit.ai_controller.borrow_mut() = previous));
                }
                true
            }
            "type" => {
                match self.parser.unit_type_constructor(Some(value)) {
                    Ok(constructor) => {
                        let previous = unit.constructor.replace(Some(constructor));
                        self.reset(Box::new(move || unit.constructor.set(previous)));
                    }
                    Err(e) => self.warn(&format!("Failed to assign {}.type = {value}: {}", unit.name, e.stack_trace_string())),
                }
                true
            }
            _ => false,
        }
    }

    /// `assign` of `consumes`: `parser.readBlockConsumers(bl, jsv)`, undone as a whole.
    fn assign_consumers(&self, content: &'static dyn ContentT, block: &'static crate::world::block::Block, value: &JsonValue, cx: &PatchCx) {
        let builder = block.consume_builder.borrow().clone();
        let (items, liquids, power, accepts) = (block.has_items.get(), block.has_liquids.get(), block.has_power.get(), block.accepts_items.get());
        let restore = Rc::new(move || {
            if Self::is_patch_content(content) {
                return; // useless
            }
            *block.consume_builder.borrow_mut() = builder.clone();
            block.reinitialize_consumers();
            block.has_items.set(items);
            block.has_liquids.set(liquids);
            block.has_power.set(power);
            block.accepts_items.set(accepts);
        });
        {
            let restore = restore.clone();
            self.reset(Box::new(move || restore()));
        }

        // if a block doesn't have a power consumer, hasPower should be false. if it does, it will get set to true in reinitializeConsumers
        block.has_power.set(false);
        match self.collect_parse_events(|| try_catch(|| cx.parse.parser.read_block_consumers(block, value)).unwrap_or_else(Err)) {
            Ok(()) => block.reinitialize_consumers(),
            Err(e) => {
                restore();
                Log::err_throwable(&e);
                self.warn(&format!("Failed to read consumers for '{}': {}", block.name, Strings::get_simple_message(&e)));
            }
        }
    }

    pub(crate) fn reset(&self, run: Box<dyn FnOnce()>) {
        self.resetters.borrow_mut().push(run);
    }

    fn after(&self, run: Box<dyn Fn()>) {
        self.after_callbacks.borrow_mut().push(run);
    }

    /// `warn(String error, Object... fmt)`
    pub(crate) fn warn(&self, formatted: &str) {
        self.warn_context(None, formatted);
    }

    /// `warnContext(Content currentContent, Fi currentFile, String error, Object... fmt)`
    fn warn_context(&self, content: Option<&'static dyn ContentT>, formatted: &str) {
        fn push(asset: &DataAssetRef, message: &str) {
            let mut asset = asset.borrow_mut();
            let any = asset.as_any_mut();
            if let Some(p) = any.downcast_mut::<PatchAsset>() {
                p.warnings.push(message.to_string());
            } else if let Some(a) = any.downcast_mut::<ContentAsset>() {
                a.warnings.push(message.to_string());
            }
        }
        let patch = self.current_patch.borrow().clone();
        let applying = self.current_content.borrow().clone();
        if let Some(asset) = patch.or(applying) {
            push(&asset, formatted);
        } else if let Some(asset) = content.and_then(|c| c.content().minfo.borrow().asset.clone()) {
            push(&asset, formatted);
        }

        Log::warn("[ContentPatcher] @", &[&formatted]);
    }
}
