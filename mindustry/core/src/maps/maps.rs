// port of: Mindustry-160.8/core/src/mindustry/maps/Maps.java

// Deviation from the Java: workshop maps (Steam) are not loaded.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::texture::Texture;
use arc_core::rt::jio::DataOutputStream;
use arc_core::struct_::string_map::StringMap;
use arc_core::util::log::Log;
use arc_core::util::strings::Strings;

use crate::content::blocks::Blocks;
use crate::game::gamemode::Gamemode;
use crate::io::map_io::MapIO;
use crate::maps::filters::generate_filter::GenerateFilterT;
use crate::maps::filters::ore_filter::OreFilter;
use crate::maps::filters::scatter_filter::ScatterFilter;
use crate::maps::map::Map;
use crate::vars::Vars;
use crate::world::blocks::storage::core_block::CoreBlock;

/// List of all built-in maps. Filenames only.
const DEFAULT_MAP_NAMES: &[&str] = &[
    "maze", "fortress", "labyrinth", "islands", "tendrils", "caldera", "wasteland", "shattered", "fork", "triad", "mudFlats",
    "moltenLake", "archipelago", "debrisField", "domain", "veins", "glacier", "passage",
];
/// Maps tagged as PvP
const PVP_MAPS: &[&str] = &["veins", "glacier", "passage"];
/// If true, the defaultMapNames are prefixed with default/
const USE_DEFAULT_FOLDER: bool = true;

/// `Maps.MapProvider`
pub trait MapProvider {
    /// `next(Gamemode mode, Map previous)`
    fn next(&self, mode: Gamemode, previous: Option<&Rc<Map>>) -> Option<Rc<Map>>;
}

arc_core::java_enum! {
    /// `Maps.ShuffleMode`
    pub enum ShuffleMode {
        none,
        all,
        custom,
        builtin,
    }
}

impl ShuffleMode {
    fn valid(mode: Gamemode, map: &Map) -> bool {
        let pvp = !map.custom && PVP_MAPS.contains(&map.file.name_without_extension().as_str());
        if mode == Gamemode::survival || mode == Gamemode::attack || mode == Gamemode::sandbox {
            return !pvp;
        }
        if mode == Gamemode::pvp {
            return map.custom || pvp;
        }
        true
    }

    fn next_of(mode: Gamemode, prev: Option<&Rc<Map>>, arrays: Vec<Vec<Rc<Map>>>) -> Option<Rc<Map>> {
        let mut maps: arc_core::struct_::seq::Seq<Rc<Map>> = arc_core::struct_::seq::Seq::new();
        for a in arrays {
            for m in a {
                maps.add(m);
            }
        }
        maps.shuffle();

        let size = maps.size();
        maps.find(|m| (prev.is_none_or(|p| !Rc::ptr_eq(m, p)) || size == 1) && Self::valid(mode, m)).cloned()
    }
}

impl MapProvider for ShuffleMode {
    fn next(&self, mode: Gamemode, previous: Option<&Rc<Map>>) -> Option<Rc<Map>> {
        let maps = Vars::maps();
        match self {
            ShuffleMode::none => None,
            ShuffleMode::all => Self::next_of(mode, previous, vec![maps.default_maps(), maps.custom_maps()]),
            ShuffleMode::custom => {
                let custom = maps.custom_maps();
                Self::next_of(mode, previous, vec![if custom.is_empty() { maps.default_maps() } else { custom }])
            }
            ShuffleMode::builtin => Self::next_of(mode, previous, vec![maps.default_maps()]),
        }
    }
}

/// `Maps`
pub struct Maps {
    /// All maps stored in an ordered array.
    maps: RefCell<Vec<Rc<Map>>>,
    shuffle_mode: Cell<ShuffleMode>,
    shuffler: RefCell<Option<Rc<dyn MapProvider>>>,
    next_map_override: RefCell<Option<Rc<Map>>>,
    /// maps whose preview has to be generated once the content is loaded
    preview_list: RefCell<Vec<Rc<Map>>>,
}

impl Default for Maps {
    fn default() -> Self {
        Self::new()
    }
}

impl Maps {
    /// `Maps()`
    pub fn new() -> Maps {
        std::mem::forget(arc_core::events::Events::on(|_: &crate::game::event_type::ClientLoadEvent| Vars::maps().sort()));

        Maps { maps: RefCell::new(Vec::new()), shuffle_mode: Cell::new(ShuffleMode::all), shuffler: RefCell::new(None), next_map_override: RefCell::new(None), preview_list: RefCell::new(Vec::new()) }
    }

    /// `getShuffleMode()`
    pub fn get_shuffle_mode(&self) -> ShuffleMode {
        self.shuffle_mode.get()
    }

    /// `setShuffleMode(ShuffleMode mode)`
    pub fn set_shuffle_mode(&self, mode: ShuffleMode) {
        self.shuffle_mode.set(mode);
    }

    /// Set the provider for the map(s) to be played on. Will override the default shuffle mode setting.
    /// `setMapProvider(MapProvider provider)`
    pub fn set_map_provider(&self, provider: Rc<dyn MapProvider>) {
        *self.shuffler.borrow_mut() = Some(provider);
    }

    /// Set the map that will override the next selected map.
    /// `setNextMapOverride(Map nextMapOverride)`
    pub fn set_next_map_override(&self, next_map_override: Option<Rc<Map>>) {
        *self.next_map_override.borrow_mut() = next_map_override;
    }

    /// @return the next map to shuffle to. May be null, in which case the server should be stopped.
    /// `getNextMap(Gamemode mode, Map previous)`
    pub fn get_next_map(&self, mode: Gamemode, previous: Option<&Rc<Map>>) -> Option<Rc<Map>> {
        if let Some(next) = self.next_map_override.borrow_mut().take() {
            return Some(next);
        }

        let shuffler = self.shuffler.borrow().clone();
        if let Some(s) = shuffler {
            return s.next(mode, previous);
        }
        self.shuffle_mode.get().next(mode, previous)
    }

    /// Returns a list of all maps, including custom ones.
    /// `all()`
    pub fn all(&self) -> Vec<Rc<Map>> {
        self.maps.borrow().clone()
    }

    /// Returns a list of only custom maps.
    /// `customMaps()`
    pub fn custom_maps(&self) -> Vec<Rc<Map>> {
        self.maps.borrow().iter().filter(|m| m.custom).cloned().collect()
    }

    /// Returns a list of only default maps.
    /// `defaultMaps()`
    pub fn default_maps(&self) -> Vec<Rc<Map>> {
        self.maps.borrow().iter().filter(|m| !m.custom && m.mod_.borrow().is_none()).cloned().collect()
    }

    /// Returns a list of only modded maps.
    /// `moddedMaps()`
    pub fn modded_maps(&self) -> Vec<Rc<Map>> {
        self.maps.borrow().iter().filter(|m| m.mod_.borrow().is_some()).cloned().collect()
    }

    /// `byName(String name)`
    pub fn by_name(&self, name: &str) -> Option<Rc<Map>> {
        self.maps.borrow().iter().find(|m| m.name() == name).cloned()
    }

    /// Loads a map from the map folder and returns it. Should only be used for zone maps.
    /// Does not add this map to the map list.
    /// `loadInternalMap(String name)`
    pub fn load_internal_map(&self, name: &str) -> Rc<Map> {
        let file = Vars::tree().get(&format!("maps/{name}.{}", Vars::mapExtension));

        MapIO::create_map(&file, false).unwrap_or_else(|e| panic!("RuntimeException: {e}"))
    }

    /// Load all maps. Should be called at application start.
    /// `load()`
    pub fn load(&self) {
        // defaults; must work
        for name in DEFAULT_MAP_NAMES {
            let file = Vars::tree().get(&format!("{}{}.{}", if USE_DEFAULT_FOLDER { "maps/default/" } else { "maps/" }, name, Vars::mapExtension));
            self.load_map(&file, false).unwrap_or_else(|e| panic!("RuntimeException: {e}"));
        }

        // custom
        Vars::custom_map_directory().walk(&mut |file| {
            if file.extension().eq_ignore_ascii_case(Vars::mapExtension) {
                if let Err(e) = self.load_map(&file, true) {
                    Log::err("Failed to load custom map file '@'!", &[&file.path()]);
                    Log::err("@", &[&e]);
                }
            }
        });
        // (workshop maps: Steam, deferred)

        // mod
        let mut mod_maps: Vec<(Rc<crate::mod_::mods::LoadedMod>, arc_core::files::fi::Fi)> = Vec::new();
        Vars::mods().list_files("maps", |mod_, file| mod_maps.push((mod_.clone(), file.clone())));
        for (mod_, file) in mod_maps {
            match self.load_map(&file, false) {
                Ok(map) => *map.mod_.borrow_mut() = Some(mod_),
                Err(e) => {
                    Log::err("Failed to load mod map file '@'!", &[&file.path()]);
                    Log::err("@", &[&e]);
                }
            }
        }
    }

    /// `reload()`
    pub fn reload(&self) {
        for map in self.all() {
            dispose_texture(&map);
        }
        self.maps.borrow_mut().clear();
        self.load();
    }

    /// `saveMap(ObjectMap<String, String> baseTags)`
    pub fn save_map(&self, base_tags: &StringMap) -> Rc<Map> {
        self.save_map_embed(base_tags, true)
    }

    /// Save a custom map to the directory. This updates all values and stored data necessary.
    /// The tags are copied to prevent mutation later.
    /// `saveMap(ObjectMap<String, String> baseTags, boolean embedAssets)`
    pub fn save_map_embed(&self, base_tags: &StringMap, embed_assets: bool) -> Rc<Map> {
        let tags = base_tags.clone();
        let name = tags.get(&"name".to_string()).cloned().unwrap_or_else(|| panic!("IllegalArgumentException: Can't save a map with no name. How did this happen?"));

        // find map with the same exact display name
        let other = self.maps.borrow().iter().find(|m| m.name() == name).cloned();
        let file = match other {
            Some(other) => {
                // dispose of map if it's already there
                dispose_texture(&other);
                self.maps.borrow_mut().retain(|m| !Rc::ptr_eq(m, &other));
                other.file.clone()
            }
            None => self.find_file(&name),
        };

        // create map, write it, etc etc etc
        let map = Map::new(file.clone(), Vars::world().width(), Vars::world().height(), tags, true);
        Vars::fog_control().reset_fog();
        MapIO::write_map_embed(&file, &map, embed_assets).unwrap_or_else(|e| panic!("RuntimeException: {e}"));

        if !Vars::headless() {
            // reset attributes
            map.teams.borrow_mut().clear();
            map.spawns.set(0);

            for x in 0..map.width.get() {
                for y in 0..map.height.get() {
                    let tile = Vars::world().raw_tile(x, y);

                    if (tile.block() as &dyn crate::ctype::content::ContentT).find_class::<CoreBlock>().is_some() {
                        map.teams.borrow_mut().add(tile.get_team_id());
                    }

                    if std::ptr::addr_eq(tile.overlay(), Blocks::spawn()) {
                        map.spawns.set(map.spawns.get() + 1);
                    }
                }
            }

            let asset = preview_asset(&map);
            if Core::assets().is_loaded(Some(&asset)) {
                Core::assets().unload(&asset);
            }

            let mut pix = MapIO::generate_preview_tiles(&Vars::world().tiles());
            self.write_cache(&map).unwrap_or_else(|e| panic!("RuntimeException: {e}"));

            *map.texture.borrow_mut() = Some(Rc::new(Texture::new_pixmap(&pix)));
            map.preview_file().write_png(&pix);
            pix.dispose();
        }
        self.maps.borrow_mut().push(map.clone());
        self.sort();

        map
    }

    /// Imports a map, then saves it. This updates all values and stored data necessary.
    /// `importMap(Fi file)`
    pub fn import_map(&self, file: &Fi) -> std::io::Result<Rc<Map>> {
        let dest = self.find_file(&file.name());
        file.copy_to(&dest);

        let map = self.load_map(&dest, true)?;

        let mut error: Option<String> = None;
        self.create_new_preview(&map, |e| error = Some(e.to_string()));
        if let Some(e) = error {
            self.maps.borrow_mut().retain(|m| !Rc::ptr_eq(m, &map));
            map.file.delete();
            return Err(std::io::Error::other(e));
        }

        Ok(map)
    }

    /// Removes a map completely.
    /// `removeMap(Map map)`
    pub fn remove_map(&self, map: &Rc<Map>) {
        dispose_texture(map);

        self.maps.borrow_mut().retain(|m| !Rc::ptr_eq(m, map));
        map.file.delete();
    }

    /// `writeWaves(Seq<SpawnGroup> groups)`
    pub fn write_waves(&self, groups: Option<&[crate::game::spawn_group::SpawnGroup]>) -> String {
        use arc_core::rt::reflect::ToValue;
        let Some(groups) = groups else { return "[]".to_string() };
        let seq = arc_core::struct_::seq::Seq::from(groups.to_vec());
        crate::io::json_io::JsonIO::json()
            .to_json_typed(&seq.to_value(), Some(&arc_core::rt::reflect::SEQ), Some(<crate::game::spawn_group::SpawnGroup as arc_core::rt::reflect::ClassOf>::CLASS))
            .unwrap_or_else(|_| "[]".to_string())
    }

    /// `readWaves(String str)`
    pub fn read_waves(&self, str_: Option<&str>) -> Option<Vec<crate::game::spawn_group::SpawnGroup>> {
        use arc_core::rt::reflect::FromValue;
        let s = str_?;
        if s == "[]" {
            return Some(Vec::new());
        }
        let v = crate::io::json_io::JsonIO::json()
            .from_json_elem(Some(&arc_core::rt::reflect::SEQ), Some(<crate::game::spawn_group::SpawnGroup as arc_core::rt::reflect::ClassOf>::CLASS), s)
            .unwrap_or_else(|e| panic!("{e}"));
        let seq = <arc_core::struct_::seq::Seq<crate::game::spawn_group::SpawnGroup> as FromValue>::from_value(&v);
        Some(seq.iter().cloned().collect())
    }

    /// Reads JSON of filters, returning a new default array if not found.
    /// `allFilterTypes`
    pub fn all_filter_types() -> Vec<fn() -> Rc<dyn GenerateFilterT>> {
        use crate::maps::filters::*;
        vec![
            || Rc::new(noise_filter::NoiseFilter::new()),
            || Rc::new(scatter_filter::ScatterFilter::new()),
            || Rc::new(terrain_filter::TerrainFilter::new()),
            || Rc::new(distort_filter::DistortFilter::new()),
            || Rc::new(river_noise_filter::RiverNoiseFilter::new()),
            || Rc::new(ore_filter::OreFilter::new()),
            || Rc::new(ore_median_filter::OreMedianFilter::new()),
            || Rc::new(median_filter::MedianFilter::new()),
            || Rc::new(blend_filter::BlendFilter::new()),
            || Rc::new(mirror_filter::MirrorFilter::new()),
            || Rc::new(clear_filter::ClearFilter::new()),
            || Rc::new(core_spawn_filter::CoreSpawnFilter::new()),
            || Rc::new(enemy_spawn_filter::EnemySpawnFilter::new()),
            || Rc::new(spawn_path_filter::SpawnPathFilter::new()),
            || Rc::new(logic_filter::LogicFilter::new()),
        ]
    }

    /// `readFilters(String str)`
    pub fn read_filters(&self, str_: Option<&str>) -> Vec<Rc<dyn GenerateFilterT>> {
        if let Some(text) = str_.filter(|s| !s.is_empty()) {
            return match arc_core::rt::throwable::try_catch(|| crate::io::json_io::JsonIO::read_filters(text)) {
                Ok(filters) => filters,
                Err(e) => {
                    arc_core::util::log::Log::err_throwable(&e);
                    self.read_filters(None)
                }
            };
        }
        // create default filters list
        let mut filters: Vec<Rc<dyn GenerateFilterT>> = Vec::new();

        for block in Vars::content().blocks() {
            if block.is_floor() && block.in_editor.get() {
                let floor = crate::world::blocks::environment::floor::Floor::of_block(block);
                if let Some(deco) = floor.decoration.get() {
                    if !std::ptr::addr_eq(deco, Blocks::air()) {
                        let filter = ScatterFilter::new();
                        filter.flooronto.set(block);
                        filter.block.set(deco);
                        filters.push(Rc::new(filter));
                    }
                }
            }
        }

        self.add_default_ores(&mut filters);

        filters
    }

    /// `addDefaultOres(Seq<GenerateFilter> filters)`
    pub fn add_default_ores(&self, filters: &mut Vec<Rc<dyn GenerateFilterT>>) {
        for block in Vars::content().blocks() {
            if block.is_overlay() && crate::world::blocks::environment::floor::Floor::of_block(block).ore_default.get() {
                let floor = crate::world::blocks::environment::floor::Floor::of_block(block);
                let filter = OreFilter::new();
                filter.threshold.set(floor.ore_threshold.get());
                filter.scl.set(floor.ore_scale.get());
                filter.ore.set(block);
                filters.push(Rc::new(filter));
            }
        }
    }

    /// `loadPreviews()`: loads the cached preview of every map, or queues the creation of a new one.
    pub fn load_previews(&self) {
        let maps: Vec<Rc<Map>> = self.maps.borrow().clone();
        for map in maps {
            // try to load preview
            if map.preview_file().exists() {
                // this may fail, but calls queueNewPreview
                let params: arc_core::assets::asset_loader_parameters::ParamsRef = Rc::new(crate::maps::map_preview_loader::MapPreviewParameter::new(map.clone()));
                let desc = Core::assets().load_params(&preview_asset(&map), arc_core::assets::asset_descriptor::AssetType::of::<Texture>(), Some(params));
                let m = map.clone();
                desc.borrow_mut().loaded = Rc::new(move |t| {
                    if let Ok(t) = t.clone().downcast::<Texture>() {
                        *m.texture.borrow_mut() = Some(t);
                    }
                });

                if let Err(e) = self.read_cache(&map) {
                    Log::err(&e.to_string(), &[]);
                    self.queue_new_preview(&map);
                }
            } else {
                self.queue_new_preview(&map);
            }
        }
    }

    /// `createAllPreviews()`: the content is loaded, so the queued previews can be generated.
    pub fn create_all_previews(&self) {
        arc_core::rt::main_post::post(|| {
            let me = Vars::maps();
            let list: Vec<Rc<Map>> = std::mem::take(&mut *me.preview_list.borrow_mut());
            for map in list {
                me.create_new_preview(&map, |_e| {
                    *map.texture.borrow_mut() = Some(Core::assets().get_typed::<Texture>("sprites/error.png"));
                });
            }
        });
    }

    /// `queueNewPreview(Map map)`
    pub fn queue_new_preview(&self, map: &Rc<Map>) {
        self.preview_list.borrow_mut().push(map.clone());
    }

    /// `createNewPreview(Map map, Cons<Exception> failed)`
    fn create_new_preview(&self, map: &Rc<Map>, failed: impl FnOnce(&dyn std::fmt::Display)) {
        // if it's here, then the preview failed to load or doesn't exist, make it
        // this has to be done synchronously!
        let result = arc_core::rt::throwable::try_catch(|| MapIO::generate_preview(map));
        match result {
            Ok(Ok(mut pix)) => {
                *map.texture.borrow_mut() = Some(Rc::new(Texture::new_pixmap(&pix)));
                map.preview_file().write_png(&pix);
                if let Err(e) = self.write_cache(map) {
                    Log::err(&e.to_string(), &[]);
                }
                pix.dispose();
            }
            Ok(Err(e)) => {
                failed(&e);
                Log::err(&format!("Failed to generate preview! {e}"), &[]);
            }
            Err(e) => {
                failed(&e.stack_trace_string());
                Log::err_with("Failed to generate preview!", &e);
            }
        }
    }

    /// `writeCache(Map map)`
    pub fn write_cache(&self, map: &Map) -> std::io::Result<()> {
        use arc_core::rt::jio::DataOutput;
        let mut stream = DataOutputStream::new(map.cache_file().write());
        stream.write_byte(0)?;
        stream.write_int(map.spawns.get())?;
        stream.write_byte(map.teams.borrow().size())?;
        for t in map.teams.borrow().iter() {
            stream.write_byte(t)?;
        }
        stream.flush()
    }

    /// `readCache(Map map)`
    pub fn read_cache(&self, map: &Map) -> std::io::Result<()> {
        use arc_core::rt::jio::DataInput;
        let mut stream = arc_core::rt::jio::DataInputStream::new(map.cache_file().read());
        stream.read_unsigned_byte()?; // version
        map.spawns.set(stream.read_int()?);
        let teamsize = stream.read_byte()?;
        for _ in 0..teamsize {
            map.teams.borrow_mut().add(stream.read_unsigned_byte()?);
        }
        Ok(())
    }

    /// Find a new filename to put a map to.
    /// `findFile(String unsanitizedName)`
    fn find_file(&self, unsanitized_name: &str) -> Fi {
        let mut name = Strings::sanitize_filename(unsanitized_name);
        if name.is_empty() {
            name = "blank".to_string();
        }

        let mut index = 0;
        loop {
            let result = Vars::custom_map_directory().child(&format!("{}{}.{}", name, if index == 0 { String::new() } else { format!("_{index}") }, Vars::mapExtension));
            index += 1;
            if !result.exists() {
                return result;
            }
        }
    }

    /// `loadMap(Fi file, boolean custom)`
    fn load_map(&self, file: &Fi, custom: bool) -> std::io::Result<Rc<Map>> {
        let map = MapIO::create_map(file, custom)?;

        if map.name().is_empty() {
            return Err(std::io::Error::other(format!("Map name cannot be empty! File: {}", file.path())));
        }

        self.maps.borrow_mut().push(map.clone());
        self.sort();
        Ok(map)
    }

    /// `maps.sort()` (`Seq.sort()` on `Comparable` maps)
    fn sort(&self) {
        // stable, like `Arrays.sort` on objects
        self.maps.borrow_mut().sort_by(|a, b| a.compare_to(b).cmp(&0));
    }
}

/// The asset name of the preview of a map (`map.previewFile().path() + "." + mapExtension`: the suffix of the `MapPreviewLoader`).
fn preview_asset(map: &Map) -> String {
    format!("{}.{}", map.preview_file().path(), Vars::mapExtension)
}

/// `if(map.texture != null){ map.texture.dispose(); map.texture = null; }`
fn dispose_texture(map: &Map) {
    if let Some(t) = map.texture.borrow_mut().take() {
        arc_core::graphics::gl_texture::GLTexture::dispose(&t);
    }
}
