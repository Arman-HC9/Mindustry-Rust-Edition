// port of: Mindustry-160.8/core/src/mindustry/game/Saves.java

//! Port notes: Java's inner class `SaveSlot` reads/writes the outer `Saves` (`current`, `totalPlaytime`); here the manager is a
//! shared object (`Saves::instance()`, set by `Control`) that the slots reach through that accessor. The `Vars.control.saves`
//! of Java is that instance.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::files::fi::Fi;
use arc_core::rt::global::Global;
use arc_core::rt::reflect::Value;
use arc_core::util::log::Log;
use arc_core::util::strings::Strings;
use arc_core::util::time::Time;

use crate::core::game_state::State;
use crate::game::event_type::StateChangeEvent;
use crate::game::gamemode::Gamemode;
use crate::game::sector_info::SectorInfo;
use crate::io::save_io::{SaveException, SaveIO};
use crate::io::save_meta::SaveMeta;
use crate::io::save_options::SaveOptions;
use crate::maps::map::Map;
use crate::type_::sector::Sector;
use crate::vars::Vars;
use crate::world::world_context::WorldContext;

static INSTANCE: Global<Option<Rc<Saves>>> = Global::lazy(|| None);

/// `Remap` (local class of `load()`): a legacy sector save that moves to the sector that its preset has now
struct Remap {
    /// file in the temp folder
    source_file: Fi,
    /// slot of source sector to move file for
    slot: Rc<SaveSlot>,
    source_sector: Rc<Sector>,
    /// sector info from source sector to move into
    source_info: Value,
    /// file to copy to
    dest_file: Fi,
    /// destination sector to move to
    dest_sector: Rc<Sector>,
}

/// The settings key of the info of a sector.
fn info_key(sector: &Sector) -> String {
    format!("{}-s-{}-info", sector.planet.name, sector.id)
}

/// `Saves`
pub struct Saves {
    saves: RefCell<Vec<Rc<SaveSlot>>>,
    current: RefCell<Option<Rc<SaveSlot>>>,
    last_sector_save: RefCell<Option<Rc<SaveSlot>>>,
    saving: Cell<bool>,
    time: Cell<f32>,

    total_playtime: Cell<i64>,
    last_timestamp: Cell<i64>,
}

impl Saves {
    /// `Vars.control.saves`
    pub fn instance() -> Rc<Saves> {
        INSTANCE.get().clone().unwrap_or_else(|| panic!("NullPointerException: Vars.control.saves is null"))
    }

    /// `Vars.control.saves` (nullable)
    pub fn instance_opt() -> Option<Rc<Saves>> {
        INSTANCE.get().clone()
    }

    /// `new Saves()` (also installs it as the shared instance)
    pub fn new() -> Rc<Saves> {
        Core::assets().set_loader_suffix(
            arc_core::assets::asset_descriptor::AssetType::of::<arc_core::graphics::texture::Texture>(),
            Some(".spreview"),
            Rc::new(RefCell::new(crate::io::save_preview_loader::SavePreviewLoader::new())),
        );
        let s = Rc::new(Saves {
            saves: RefCell::new(Vec::new()),
            current: RefCell::new(None),
            last_sector_save: RefCell::new(None),
            saving: Cell::new(false),
            time: Cell::new(0.0),
            total_playtime: Cell::new(0),
            last_timestamp: Cell::new(0),
        });
        *INSTANCE.get() = Some(s.clone());

        let weak = Rc::downgrade(&s);
        Events::on(move |event: &StateChangeEvent| {
            if let Some(s) = weak.upgrade() {
                if event.to == State::menu {
                    s.total_playtime.set(0);
                    s.last_timestamp.set(0);
                    *s.current.borrow_mut() = None;
                }
            }
        });
        s
    }

    /// `clearOldMegabaseSectors()`
    fn clear_old_megabase_sectors(&self) {
        let serpulo_removal = [27, 245, 244, 243, 242, 247, 246, 237, 150, 157, 138, 251, 103];

        // clear old megabase sectors from the beta period
        self.saves.borrow_mut().retain(|s| {
            if let Some(sector) = s.get_sector() {
                let meta = s.meta.borrow();
                let build = meta.as_ref().map_or(0, |m| m.build);
                if std::ptr::eq(sector.planet, crate::content::planets::Planets::serpulo()) && serpulo_removal.contains(&sector.id) && build < 157 && build > 146 {
                    sector.clear_info();
                    s.file.borrow().delete();
                    return false;
                }
            }
            true
        });
    }

    /// `load()`
    pub fn load(&self) {
        self.saves.borrow_mut().clear();

        let mut found = Vec::new();
        Vars::save_directory().walk(&mut |file| {
            if !file.name().contains("backup") && SaveIO::is_save_valid(&file) {
                found.push(file);
            }
        });

        for file in found {
            let slot = SaveSlot::new(file.clone());
            match SaveIO::get_meta(&file) {
                Ok(mut meta) => {
                    // (no Java equivalent) the first versions of the Rust port wrote sector saves without `rules.sector`: the file name of a
                    // sector save (`sector-<planet>-<id>`) says which sector it is
                    if meta.rules.sector.is_none() {
                        let name = file.name_without_extension();
                        if let Some((planet, id)) = name.strip_prefix("sector-").and_then(|r| r.rsplit_once('-')) {
                            let found = Vars::content().get_by_name(crate::ctype::content_type::ContentType::planet, Some(planet)).and_then(|c| c.find_class::<crate::type_::planet::Planet>());
                            if let (Some(planet), Ok(id)) = (found, id.parse::<usize>()) {
                                meta.rules.sector = planet.sectors.borrow().get(id).cloned().into();
                            }
                        }
                    }
                    *slot.meta.borrow_mut() = Some(meta);
                    self.saves.borrow_mut().push(Rc::new(slot));
                }
                Err(e) => Log::err(&e.to_string(), &[]),
            }
        }

        self.clear_old_megabase_sectors();

        let last = Core::settings().get_string_or("last-sector-save", Some("<none>")).unwrap_or_default();
        *self.last_sector_save.borrow_mut() = self.saves.borrow().iter().find(|s| s.is_sector() && s.get_name() == last).cloned();

        // automatically assign sector save slots
        let mut remaps: Vec<Remap> = Vec::new();
        let mut remapped: Vec<Rc<Sector>> = Vec::new();

        let slots: Vec<Rc<SaveSlot>> = self.saves.borrow().clone();
        for slot in &slots {
            let Some(sector) = slot.get_sector() else { continue };
            let name = slot.meta.borrow().as_ref().and_then(|m| m.tags.get(&"sectorPreset".to_string()).cloned());
            // the sector of a preset, when it is not the one of the save
            let target_of = |preset: Option<&'static crate::type_::sector_preset::SectorPreset>| {
                let preset = preset.filter(|p| p.require_unlock.get())?;
                let target = preset.sector.borrow().clone();
                target.filter(|t| !Rc::ptr_eq(t, &sector))
            };

            let remap_target = match name {
                // if this save had a preset defined, place it in the right sector according to its preset
                Some(name) => (!name.is_empty()).then(|| target_of(Vars::content().sector(&name))).flatten(),
                // there was no sector preset in the meta at all, which means this is a legacy save that may need mapping:
                // is there a sector preset that used to have this ID?
                None => target_of(Vars::content().sectors().into_iter().find(|s| s.planet.get().is_some_and(|p| std::ptr::eq(p, sector.planet)) && s.original_position.get() == sector.id)),
            };

            if let Some(target) = remap_target {
                // if the file name matches the destination of the remap, assume it has already been remapped, and skip the file movement procedure
                let dest = self.get_sector_file(&target);
                let source = slot.file.borrow().clone();
                if source != dest {
                    Log::info("Remapping sector: @ -> @ (@)", &[&sector.id, &target.id, &target.preset.get().map_or("null".to_string(), |p| p.name.clone())]);

                    let r = arc_core::rt::throwable::try_catch(|| {
                        let info = Core::settings().get_json(&info_key(&sector), Some(&crate::game::sector_info::SECTOR_INFO_CLASS), || Value::obj(SectorInfo::new()));
                        let tmp = Vars::save_directory().child(&format!("remap_{}_{}.{}", sector.planet.name, sector.id, Vars::saveExtension));
                        source.move_to(&tmp);
                        Remap { source_file: tmp, slot: slot.clone(), source_sector: sector.clone(), source_info: info, dest_file: dest, dest_sector: target.clone() }
                    });
                    match r {
                        Ok(remap) => {
                            remaps.push(remap);
                            remapped.push(target.clone());
                        }
                        Err(e) => Log::err_with(&format!("Failed to move sector files when remapping: {} -> {}", sector.id, target.id), &e),
                    }
                }

                *target.save.borrow_mut() = Some(slot.clone());
                if let Some(meta) = slot.meta.borrow_mut().as_mut() {
                    meta.rules.sector = Some(target).into();
                }
            } else {
                let prev = sector.save.borrow().clone();
                if let Some(prev) = prev {
                    Log::warn("Sector @ has two corresponding saves: @ and @", &[&sector.java_to_string(), &prev.file.borrow().path(), &slot.file.borrow().path()]);
                }
                *sector.save.borrow_mut() = Some(slot.clone());
            }
        }

        // process remaps later to allow swaps of sectors
        for remap in &remaps {
            if std::ptr::eq(remap.source_sector.planet, crate::content::planets::Planets::serpulo()) {
                Vars::set_had_serpulo_remaps(true);
            }
            let target = &remap.dest_sector;

            // overwrite the target sector's info with the save's info
            Core::settings().put_json(&info_key(target), &remap.source_info);
            target.load_info();

            *target.save.borrow_mut() = Some(remap.slot.clone());
            // move file from tmp directory back into the correct location
            match arc_core::rt::throwable::try_catch(|| remap.source_file.move_to(&remap.dest_file)) {
                Ok(()) => *remap.slot.file.borrow_mut() = remap.dest_file.clone(),
                Err(e) => Log::err_with(&format!("Failed to move back sector files when remapping: {} -> {}", remap.source_sector.id, target.id), &e),
            }

            // clear the info, assuming it wasn't a sector that got mapped to
            if !remapped.iter().any(|s| Rc::ptr_eq(s, &remap.source_sector)) {
                remap.source_sector.clear_info();
            }
        }
    }

    /// `getLastSector()`
    pub fn get_last_sector(&self) -> Option<Rc<SaveSlot>> {
        self.last_sector_save.borrow().clone()
    }

    /// `getCurrent()`
    pub fn get_current(&self) -> Option<Rc<SaveSlot>> {
        self.current.borrow().clone()
    }

    /// `update()`
    pub fn update(&self) {
        let state = Vars::state();
        let has_dialog = Core::scene().has_dialog();
        if self.current.borrow().is_some() && state.is_game() && !(state.is_paused() && has_dialog) {
            if self.last_timestamp.get() != 0 {
                let change = Time::time_since_millis(self.last_timestamp.get());
                self.total_playtime.set(self.total_playtime.get() + change);
                if state.is_campaign() {
                    state.get_planet().expect("planet").stats().playtime += change;
                }
            }
            self.last_timestamp.set(Time::millis());
        }

        let state = Vars::state();
        let autosave = self.current.borrow().as_ref().is_some_and(|c| c.is_autosave());
        if state.is_game() && !state.game_over && autosave {
            self.time.set(self.time.get() + Time::get().delta);
            if self.time.get() > (Core::settings().get_int_or("saveinterval", 60) * 60) as f32 && !Vars::disable_save() {
                self.saving.set(true);

                let current = self.current.borrow().clone();
                if let Some(c) = current {
                    if let Err(t) = arc_core::rt::throwable::try_catch(|| c.save()) {
                        Log::err_throwable(&t);
                    }
                }

                let me = INSTANCE.get().clone();
                Time::run_task(3.0, move || {
                    if let Some(s) = &me {
                        s.saving.set(false);
                    }
                });

                self.time.set(0.0);
            }
        } else {
            self.time.set(0.0);
        }
    }

    /// `getTotalPlaytime()`
    pub fn get_total_playtime(&self) -> i64 {
        self.total_playtime.get()
    }

    /// `resetSave()`
    pub fn reset_save(&self) {
        *self.current.borrow_mut() = None;
    }

    /// `isSaving()`
    pub fn is_saving(&self) -> bool {
        self.saving.get()
    }

    /// `getSectorFile(Sector sector)`
    pub fn get_sector_file(&self, sector: &Sector) -> Fi {
        Vars::save_directory().child(&format!("sector-{}-{}.{}", sector.planet.name, sector.id, Vars::saveExtension))
    }

    /// `saveSector(Sector sector)`
    pub fn save_sector(&self, sector: &Sector) {
        if sector.save.borrow().is_none() {
            let slot = Rc::new(SaveSlot::new(self.get_sector_file(sector)));
            slot.set_name(&slot.file.borrow().name_without_extension());
            self.saves.borrow_mut().push(slot.clone());
            *sector.save.borrow_mut() = Some(slot);
        }
        let slot = sector.save.borrow().clone().expect("slot");
        slot.set_autosave(true);
        slot.save();
        *self.last_sector_save.borrow_mut() = Some(slot.clone());
        Core::settings().put("last-sector-save", slot.get_name());
    }

    /// `addSave(String name)`
    pub fn add_save(&self, name: &str) -> Rc<SaveSlot> {
        let slot = Rc::new(SaveSlot::new(self.get_next_slot_file()));
        slot.set_name(name);
        self.saves.borrow_mut().push(slot.clone());
        slot.save();
        slot
    }

    /// `importSave(Fi file)`
    pub fn import_save(&self, file: &Fi) -> Result<Rc<SaveSlot>, String> {
        let slot = Rc::new(SaveSlot::new(self.get_next_slot_file()));
        slot.import_file(file)?;
        slot.set_name(&file.name_without_extension());

        self.saves.borrow_mut().push(slot.clone());
        *slot.meta.borrow_mut() = Some(SaveIO::get_meta(&slot.file.borrow()).map_err(|e| e.to_string())?);
        *self.current.borrow_mut() = Some(slot.clone());
        Ok(slot)
    }

    /// `getNextSlotFile()`
    pub fn get_next_slot_file(&self) -> Fi {
        let mut i = 0;
        loop {
            let file = Vars::save_directory().child(&format!("{}.{}", i, Vars::saveExtension));
            if !file.exists() {
                return file;
            }
            i += 1;
        }
    }

    /// `getSaveSlots()`
    pub fn get_save_slots(&self) -> Vec<Rc<SaveSlot>> {
        self.saves.borrow().clone()
    }

    /// `deleteAll()`
    pub fn delete_all(&self) {
        let all = self.saves.borrow().clone();
        for slot in all {
            if !slot.is_sector() {
                slot.delete();
            }
        }
    }
}

/// `Saves.SaveSlot`
pub struct SaveSlot {
    pub file: RefCell<Fi>,
    requested_preview: Cell<bool>,
    /// the loaded preview texture (the `.spreview` asset of Java)
    preview: RefCell<Option<Rc<arc_core::graphics::texture::Texture>>>,
    pub meta: RefCell<Option<SaveMeta>>,
}

impl SaveSlot {
    /// `SaveSlot(Fi file)`
    pub fn new(file: Fi) -> Self {
        Self { file: RefCell::new(file), requested_preview: Cell::new(false), preview: RefCell::new(None), meta: RefCell::new(None) }
    }

    /// `load()`
    pub fn load(self: &Rc<Self>) -> Result<(), SaveException> {
        self.load_context(Vars::world().context())
    }

    /// `load(WorldContext context)`
    pub fn load_context(self: &Rc<Self>, context: Rc<dyn WorldContext>) -> Result<(), SaveException> {
        let file = self.file.borrow().clone();
        SaveIO::load_context(&file, context)?;
        let meta = SaveIO::get_meta(&file)?;
        let played = meta.time_played;
        *self.meta.borrow_mut() = Some(meta);
        let saves = Saves::instance();
        *saves.current.borrow_mut() = Some(self.clone());
        saves.total_playtime.set(played);
        self.save_preview();
        Ok(())
    }

    /// `save()`
    pub fn save(self: &Rc<Self>) {
        let saves = Saves::instance();
        let prev = saves.total_playtime.get();

        let file = self.file.borrow().clone();
        SaveIO::save(&file);
        *self.meta.borrow_mut() = SaveIO::get_meta(&file).ok();
        if Vars::state().is_game() {
            *saves.current.borrow_mut() = Some(self.clone());
        }

        saves.total_playtime.set(prev);
        self.save_preview();
    }

    /// `savePreview()`
    fn save_preview(&self) {
        *self.preview.borrow_mut() = None;
        // the png is written synchronously here (Java submits it to `mainExecutor`)
        if let Some(r) = Vars::renderer_opt() {
            r.minimap.with_pixmap(|p| self.preview_file().write_png(p));
        }
        self.requested_preview.set(false);
    }

    /// `previewTexture()`
    pub fn preview_texture(&self) -> Option<Rc<arc_core::graphics::texture::Texture>> {
        if !self.preview_file().exists() {
            return None;
        }
        if let Some(t) = self.preview.borrow().as_ref() {
            return Some(t.clone());
        }
        if !self.requested_preview.get() {
            self.requested_preview.set(true);
            let file = self.preview_file();
            if let Ok(t) = arc_core::rt::throwable::try_catch(|| arc_core::graphics::texture::Texture::new_file(&file)) {
                *self.preview.borrow_mut() = Some(Rc::new(t));
            }
        }
        self.preview.borrow().clone()
    }

    /// `index()`
    fn index(&self) -> String {
        self.file.borrow().name_without_extension()
    }

    /// `previewFile()`
    fn preview_file(&self) -> Fi {
        Vars::map_preview_directory().child(&format!("save_slot_{}.png", self.index()))
    }

    /// `isHidden()`
    pub fn is_hidden(&self) -> bool {
        self.is_sector()
    }

    /// `getPlayTime()`
    pub fn get_play_time(self: &Rc<Self>) -> String {
        let is_current = Saves::instance().current.borrow().as_ref().is_some_and(|c| Rc::ptr_eq(c, self));
        let t = if is_current { Saves::instance().total_playtime.get() } else { self.meta.borrow().as_ref().map_or(0, |m| m.time_played) };
        Strings::format_millis(t)
    }

    /// `getTimestamp()`
    pub fn get_timestamp(&self) -> i64 {
        self.meta.borrow().as_ref().expect("NullPointerException: meta").timestamp
    }

    /// `getDate()`
    pub fn get_date(&self) -> String {
        // `DateFormat.getDateTimeInstance()` of the default (en_US) locale
        arc_core::rt::date::simple_date_format("MMM d, yyyy, h:mm:ss a", self.get_timestamp())
    }

    /// `getMap()`
    pub fn get_map(&self) -> Option<Rc<Map>> {
        self.meta.borrow().as_ref().and_then(|m| m.map.clone())
    }

    /// `getName()`
    pub fn get_name(&self) -> String {
        Core::settings().get_string_or(&format!("save-{}-name", self.index()), Some("untitled")).unwrap_or_default()
    }

    /// `setName(String name)`
    pub fn set_name(&self, name: &str) {
        Core::settings().put(&format!("save-{}-name", self.index()), name.to_string());
    }

    /// `cautiousLoad(Runnable run)`: asks for confirmation when the save was made with mods that are not loaded.
    pub fn cautious_load(&self, run: std::rc::Rc<dyn Fn()>) {
        let mut mods = self.get_mods();
        let loaded = crate::vars::Vars::mods().get_mod_strings();
        mods.retain(|m| !loaded.contains(m));

        if !mods.is_empty() {
            crate::vars::Vars::ui().show_confirm("@warning", &Core::bundle().format("mod.missing", &[arc_core::rt::message_format::FmtArg::Str(mods.join("\n"))]), run);
        } else {
            run();
        }
    }

    /// `getMods()`
    pub fn get_mods(&self) -> Vec<String> {
        self.meta.borrow().as_ref().map_or(Vec::new(), |m| m.mods.clone())
    }

    /// `getSector()`
    pub fn get_sector(&self) -> Option<Rc<Sector>> {
        // TODO remap sectors
        self.meta.borrow().as_ref().and_then(|m| m.rules.sector.0.clone())
    }

    /// `isSector()`
    pub fn is_sector(&self) -> bool {
        self.get_sector().is_some()
    }

    /// `mode()`
    pub fn mode(&self) -> Gamemode {
        self.meta.borrow().as_ref().expect("NullPointerException: meta").rules.mode()
    }

    /// `getBuild()`
    pub fn get_build(&self) -> i32 {
        self.meta.borrow().as_ref().expect("NullPointerException: meta").build
    }

    /// `getWave()`
    pub fn get_wave(&self) -> i32 {
        self.meta.borrow().as_ref().expect("NullPointerException: meta").wave
    }

    /// `isAutosave()`
    pub fn is_autosave(&self) -> bool {
        Core::settings().get_bool_or(&format!("save-{}-autosave", self.index()), true)
    }

    /// `setAutosave(boolean save)`
    pub fn set_autosave(&self, save: bool) {
        Core::settings().put(&format!("save-{}-autosave", self.index()), save);
    }

    /// `isBeingPlayed()`
    pub fn is_being_played(self: &Rc<Self>) -> bool {
        Saves::instance().current.borrow().as_ref().is_some_and(|c| Rc::ptr_eq(c, self))
    }

    /// `hasExternalAssets()`
    pub fn has_external_assets(&self) -> bool {
        self.meta.borrow().as_ref().is_some_and(|m| m.tags.get_bool("hasExternalAssets"))
    }

    /// `importFile(Fi from)`
    pub fn import_file(&self, from: &Fi) -> Result<(), String> {
        from.copy_to(&self.file.borrow());
        if self.preview_file().exists() {
            self.requested_preview.set(false);
            *self.preview.borrow_mut() = None;
            self.preview_file().delete();
        }
        Ok(())
    }

    /// `exportFile(Fi to)`
    pub fn export_file(self: &Rc<Self>, to: &Fi) -> Result<(), String> {
        if self.is_being_played() && self.has_external_assets() {
            let mut options = SaveOptions::new();
            options.embed_assets = true;
            SaveIO::write_file(to, &options);
        } else {
            self.file.borrow().copy_to(to);
        }
        Ok(())
    }

    /// `delete()`
    pub fn delete(self: &Rc<Self>) {
        let file = self.file.borrow().clone();
        if SaveIO::backup_file_for(&file).exists() {
            SaveIO::backup_file_for(&file).delete();
        }
        file.delete();
        let saves = Saves::instance();
        saves.saves.borrow_mut().retain(|s| !Rc::ptr_eq(s, self));
        if saves.current.borrow().as_ref().is_some_and(|c| Rc::ptr_eq(c, self)) {
            *saves.current.borrow_mut() = None;
        }
    }
}
