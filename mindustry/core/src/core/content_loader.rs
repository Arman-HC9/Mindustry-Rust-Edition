// port of: Mindustry-160.8/core/src/mindustry/core/ContentLoader.java

//! Loads all game content.
//! Call load() before doing anything with content.
//!
//! Port notes: the loader is shared (`Vars::content()`), so its maps use interior mutability. `getBy` returns a borrow
//! of the content list (Java returns the live `Seq`).

use std::cell::{Ref, RefCell};

use arc_core::files::fi::Fi;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::util::log::Log;

use crate::ctype::content::{same, ContentExt, ContentT};
use crate::ctype::content_type::ContentType;
use crate::ctype::mappable_content::mappable;

/// `Content::init`, `Content::postInit`… (the `Cons<Content>` passed to `initialize`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ContentStage {
    Init,
    PostInit,
    LoadIcon,
    Load,
}

/// `MappableContent[][] temporaryMapper`: per content type, content by saved id.
pub type TemporaryMapper = Vec<Vec<Option<&'static dyn ContentT>>>;

pub struct ContentLoader {
    content_name_map: RefCell<Vec<ObjectMap<String, &'static dyn ContentT>>>,
    content_map: RefCell<Vec<Vec<&'static dyn ContentT>>>,
    name_map: RefCell<ObjectMap<String, &'static dyn ContentT>>,
    temporary_mapper: RefCell<Option<TemporaryMapper>>,
    current_mod: RefCell<Option<std::rc::Rc<crate::mod_::mods::LoadedMod>>>,
    last_added: RefCell<Option<&'static dyn ContentT>>,
    initialization: RefCell<Vec<ContentStage>>,
}

impl Default for ContentLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl ContentLoader {
    /// Creates all base types.
    /// `createBaseContent()` (a static call on the content lists: `Vars.content` must be this loader)
    pub fn create_base_content() {
        crate::ai::unit_command::UnitCommand::load_all();
        crate::content::team_entries::TeamEntries::load();
        crate::content::items::Items::load();
        // needs to access items
        crate::ai::unit_stance::UnitStance::load_all();
        crate::content::status_effects::StatusEffects::load();
        crate::content::liquids::Liquids::load();
        crate::content::bullets::Bullets::load();
        crate::content::unit_types::UnitTypes::load();
        crate::content::blocks::Blocks::load();
        crate::content::loadouts::Loadouts::load();
        crate::content::weathers::Weathers::load();
        crate::content::planets::Planets::load();
        crate::content::sector_presets::SectorPresets::load();
        crate::content::serpulo_tech_tree::SerpuloTechTree::load();
        crate::content::erekir_tech_tree::ErekirTechTree::load();
    }

    pub fn new() -> Self {
        let n = ContentType::all.len();
        ContentLoader {
            content_name_map: RefCell::new((0..n).map(|_| ObjectMap::new()).collect()),
            content_map: RefCell::new((0..n).map(|_| Vec::new()).collect()),
            name_map: RefCell::new(ObjectMap::new()),
            temporary_mapper: RefCell::new(None),
            current_mod: RefCell::new(None),
            last_added: RefCell::new(None),
            initialization: RefCell::new(Vec::new()),
        }
    }

    pub fn copy(&self) -> ContentLoader {
        let result = ContentLoader::new();
        result.initialization.borrow_mut().extend(self.initialization.borrow().iter().copied());
        *result.last_added.borrow_mut() = *self.last_added.borrow();
        *result.current_mod.borrow_mut() = self.current_mod.borrow().clone();
        *result.temporary_mapper.borrow_mut() = self.temporary_mapper.borrow().clone();
        result.name_map.borrow_mut().put_all(&self.name_map.borrow());
        for (i, list) in self.content_map.borrow().iter().enumerate() {
            result.content_map.borrow_mut()[i].extend(list.iter().copied());
            result.content_name_map.borrow_mut()[i].put_all(&self.content_name_map.borrow()[i]);
        }
        result
    }

    /// Logs content statistics.
    pub fn log_content(&self) {
        //check up ID mapping, make sure it's linear (debug only)
        for arr in self.content_map.borrow().iter() {
            for (i, c) in arr.iter().enumerate() {
                let id = c.id.get() as i32;
                if id != i as i32 {
                    panic!("IllegalArgumentException: Out-of-order IDs for content '{}' (expected {i} but got {id})", c.to_string_());
                }
            }
        }

        Log::debug("--- CONTENT INFO ---", &[]);
        let map = self.content_map.borrow();
        for (k, list) in map.iter().enumerate() {
            Log::debug("[@]: loaded @", &[&ContentType::all[k].name(), &list.len()]);
        }
        Log::debug("Total content loaded: @", &[&map.iter().map(|l| l.len()).sum::<usize>()]);
        Log::debug("-------------------", &[]);
    }

    /// Calls Content#init() on everything. Use only after all modules have been created.
    /// Loads block colors.
    /// `loadColors()`
    pub fn load_colors(&self) {
        let mut pixmap = arc_core::graphics::pixmap::Pixmap::new_file(&arc_core::core::Core::files().internal("sprites/block_colors.png"));
        let blocks = self.blocks();
        for i in 0..pixmap.width {
            if blocks.len() as i32 > i {
                let color = pixmap.get(i, 0);

                if color == 0 || color == 255 {
                    continue;
                }

                let block = self.block(i);
                let mut c = block.map_color.get();
                c.set_rgba8888(color);
                // partial alpha colors indicate a square sprite
                block.square_sprite.set(c.a > 0.5);
                c.a = 1.0;
                block.map_color.set(c);
                block.has_color.set(true);
            }
        }
        pixmap.dispose();
        crate::world::color_mapper::ColorMapper::load();
    }

    /// Creates mod content, if applicable.
    /// `createModContent()`
    pub fn create_mod_content(&self) {
        if let Some(mods) = crate::vars::Vars::mods_opt() {
            mods.load_content();
        }
    }

    /// `init()`
    pub fn init(&self) {
        self.initialize(ContentStage::Init);
        self.initialize(ContentStage::PostInit);
        if let Some(lv) = crate::vars::Vars::logic_vars_opt() {
            lv.init();
        }
        arc_core::events::Events::fire(&crate::game::event_type::ContentInitEvent);
    }

    /// Calls Content#loadIcon() and Content#load() on everything. Use only after all modules have been created on the
    /// client.
    pub fn load(&self) {
        self.initialize(ContentStage::LoadIcon);
        self.initialize(ContentStage::Load);
    }

    /// Initializes all content with the specified function.
    pub fn initialize(&self, callable: ContentStage) {
        if self.initialization.borrow().contains(&callable) {
            return;
        }

        for type_ in ContentType::all {
            let list: Vec<&'static dyn ContentT> = self.content_map.borrow()[type_.ordinal() as usize].clone();
            for content in list {
                let r = arc_core::rt::throwable::try_catch(|| match callable {
                    ContentStage::Init => content.init(),
                    ContentStage::PostInit => content.post_init(),
                    ContentStage::LoadIcon => content.load_icon(),
                    ContentStage::Load => content.load(),
                });
                if let Err(e) = r {
                    if content.content().minfo.borrow().mod_.is_some() {
                        arc_core::util::log::Log::err_throwable(&e);
                        crate::vars::Vars::mods().handle_content_error(content, &e);
                    } else {
                        panic!("RuntimeException: {}", e.get_message().unwrap_or("null"));
                    }
                }
            }
        }

        self.initialization.borrow_mut().push(callable);
    }

    /// Get last piece of content created for error-handling purposes.
    pub fn get_last_added(&self) -> Option<&'static dyn ContentT> {
        *self.last_added.borrow()
    }

    /// Remove last content added in case of an exception.
    pub fn remove_last(&self) {
        let Some(last) = *self.last_added.borrow() else { return };
        let type_ = last.get_content_type().ordinal() as usize;
        let mut map = self.content_map.borrow_mut();
        if map[type_].last().is_some_and(|c| same(*c, last)) {
            map[type_].pop();
            if let Some(c) = last.as_mappable() {
                self.content_name_map.borrow_mut()[type_].remove(&c.name);
            }
        }
    }

    pub fn handle_content(&self, content: &'static dyn ContentT) {
        *self.last_added.borrow_mut() = Some(content);
        self.content_map.borrow_mut()[content.get_content_type().ordinal() as usize].push(content);
    }

    /// `setCurrentMod(LoadedMod mod)`
    pub fn set_current_mod(&self, mod_: Option<std::rc::Rc<crate::mod_::mods::LoadedMod>>) {
        *self.current_mod.borrow_mut() = mod_;
    }

    pub fn transform_name(&self, name: &str) -> String {
        match &*self.current_mod.borrow() {
            None => name.to_string(),
            Some(m) => format!("{}-{name}", m.name),
        }
    }

    pub fn handle_mappable_content(&self, content: &'static dyn ContentT) {
        let type_ = content.get_content_type().ordinal() as usize;
        let name = mappable(content).name.clone();
        if self.content_name_map.borrow()[type_].contains_key(&name) {
            let mut map = self.content_map.borrow_mut();
            let list = &mut map[type_];
            //this method is only called when registering content, and after handleContent.
            //If this is the last registered content, and it is invalid, make sure to remove it from the list to prevent
            //invalid stuff from being registered
            if list.last().is_some_and(|c| same(*c, content)) {
                list.pop();
            }
            panic!("IllegalArgumentException: Two content objects defined with the same name: '{name}'");
        }
        if let Some(m) = &*self.current_mod.borrow() {
            let mut minfo = content.minfo.borrow_mut();
            minfo.mod_ = Some(m.clone());
            if minfo.source_file.is_none() {
                minfo.source_file = Some(Fi::new(&name));
            }
        }
        self.content_name_map.borrow_mut()[type_].put(name.clone(), content);
        self.name_map.borrow_mut().put(name, content);
    }

    /// `setTemporaryMapper(MappableContent[][] temporaryMapper)`
    pub fn set_temporary_mapper(&self, temporary_mapper: Option<TemporaryMapper>) {
        *self.temporary_mapper.borrow_mut() = temporary_mapper;
    }

    /// @return the last registered content with the specified name. Note that the content loader makes no attempt to
    /// resolve name conflicts. This method can be unreliable.
    pub fn by_name(&self, name: &str) -> Option<&'static dyn ContentT> {
        self.name_map.borrow().get(&name.to_string()).copied()
    }

    /// `getContentMap()`
    pub fn get_content_map(&self) -> Ref<'_, Vec<Vec<&'static dyn ContentT>>> {
        self.content_map.borrow()
    }

    pub fn each(&self, mut cons: impl FnMut(&'static dyn ContentT)) {
        let all: Vec<&'static dyn ContentT> = self.content_map.borrow().iter().flatten().copied().collect();
        for c in all {
            cons(c);
        }
    }

    /// `getByName(ContentType type, String name)`
    pub fn get_by_name(&self, type_: ContentType, name: Option<&str>) -> Option<&'static dyn ContentT> {
        let mut name = name?;
        //load fallbacks
        if type_ == ContentType::block {
            if let Some(n) = crate::io::save_file_reader::SaveFileReader::mod_content_name(name) {
                name = n;
            }
        }
        self.content_name_map.borrow().get(type_.ordinal() as usize)?.get(&name.to_string()).copied()
    }

    /// `content.block(id)` that returns `null` for an unknown ID
    pub fn block_by_id(&self, id: i32) -> Option<&'static dyn crate::world::block::BlockT> {
        self.get_by_id(ContentType::block, id).map(|c| crate::world::block::Block::of(c).this())
    }

    /// `blocks()`
    pub fn blocks(&self) -> Vec<&'static dyn crate::world::block::BlockT> {
        self.get_by(ContentType::block).iter().map(|c| crate::world::block::Block::of(*c).this()).collect()
    }

    /// `block(int id)`
    pub fn block(&self, id: i32) -> &'static dyn crate::world::block::BlockT {
        let c = self.get_by_id(ContentType::block, id).unwrap_or_else(|| panic!("NullPointerException: no block {id}"));
        crate::world::block::Block::of(c).this()
    }

    /// `block(String name)`
    pub fn block_by_name(&self, name: &str) -> Option<&'static dyn crate::world::block::BlockT> {
        self.get_by_name(ContentType::block, Some(name)).map(|c| crate::world::block::Block::of(c).this())
    }

    /// `getByID(ContentType type, int id)`
    pub fn get_by_id(&self, type_: ContentType, id: i32) -> Option<&'static dyn ContentT> {
        let t = type_.ordinal() as usize;
        if let Some(mapper) = &*self.temporary_mapper.borrow() {
            if mapper.get(t).is_some_and(|m| !m.is_empty()) {
                //-1 = invalid content
                if id < 0 {
                    return None;
                }
                let m = &mapper[t];
                if m.len() as i32 <= id || m[id as usize].is_none() {
                    return self.content_map.borrow()[t].first().copied(); //default value is always ID 0
                }
                return m[id as usize];
            }
        }

        let map = self.content_map.borrow();
        if id >= map[t].len() as i32 || id < 0 {
            return None;
        }
        Some(map[t][id as usize])
    }

    /// `planets()`
    pub fn planets(&self) -> Vec<&'static crate::type_::planet::Planet> {
        self.get_by(ContentType::planet).iter().map(|c| c.find_class::<crate::type_::planet::Planet>().expect("ClassCastException")).collect()
    }

    /// `sectors()`
    pub fn sectors(&self) -> Vec<&'static crate::type_::sector_preset::SectorPreset> {
        self.get_by(ContentType::sector).iter().map(|c| c.find_class::<crate::type_::sector_preset::SectorPreset>().expect("ClassCastException")).collect()
    }

    /// `items()`
    pub fn items(&self) -> Vec<&'static crate::type_::item::Item> {
        self.get_by(ContentType::item).iter().map(|c| c.find_class::<crate::type_::item::Item>().expect("ClassCastException")).collect()
    }

    /// `item(int id)`
    pub fn item(&self, id: i32) -> Option<&'static crate::type_::item::Item> {
        self.get_by_id(ContentType::item, id).map(|c| c.find_class::<crate::type_::item::Item>().expect("ClassCastException"))
    }

    /// `item(String name)`
    pub fn item_by_name(&self, name: &str) -> Option<&'static crate::type_::item::Item> {
        self.get_by_name(ContentType::item, Some(name)).map(|c| c.find_class::<crate::type_::item::Item>().expect("ClassCastException"))
    }

    /// `sector(String name)`
    pub fn sector(&self, name: &str) -> Option<&'static crate::type_::sector_preset::SectorPreset> {
        self.get_by_name(ContentType::sector, Some(name)).map(|c| c.find_class::<crate::type_::sector_preset::SectorPreset>().expect("ClassCastException"))
    }

    /// `planet(String name)`
    pub fn planet(&self, name: &str) -> Option<&'static crate::type_::planet::Planet> {
        self.get_by_name(ContentType::planet, Some(name)).map(|c| c.find_class::<crate::type_::planet::Planet>().expect("ClassCastException"))
    }

    /// `bullets()`
    pub fn bullets(&self) -> Vec<&'static dyn crate::entities::bullet::bullet_type::BulletTypeT> {
        self.get_by(ContentType::bullet).iter().map(|c| crate::entities::bullet::bullet_type::BulletType::of(*c).this()).collect()
    }

    /// `bullet(int id)`
    pub fn bullet(&self, id: i32) -> Option<&'static dyn crate::entities::bullet::bullet_type::BulletTypeT> {
        self.get_by_id(ContentType::bullet, id).map(|c| crate::entities::bullet::bullet_type::BulletType::of(c).this())
    }

    /// `statusEffect(String name)`
    pub fn status_effect(&self, name: &str) -> Option<&'static crate::type_::status_effect::StatusEffect> {
        self.get_by_name(ContentType::status, Some(name)).map(|c| c.find_class::<crate::type_::status_effect::StatusEffect>().expect("ClassCastException"))
    }

    /// `weathers()`
    pub fn weathers(&self) -> Vec<&'static dyn crate::type_::weather_class::WeatherT> {
        self.get_by(ContentType::weather).iter().map(|c| crate::type_::weather_class::Weather::of(*c).this()).collect()
    }

    /// `weather(String name)`
    pub fn weather(&self, name: &str) -> Option<&'static dyn crate::type_::weather_class::WeatherT> {
        self.get_by_name(ContentType::weather, Some(name)).map(|c| crate::type_::weather_class::Weather::of(c).this())
    }

    /// `statusEffects()`
    pub fn status_effects(&self) -> Vec<&'static crate::type_::status_effect::StatusEffect> {
        self.get_by(ContentType::status).iter().map(|c| c.find_class::<crate::type_::status_effect::StatusEffect>().expect("ClassCastException")).collect()
    }

    /// `liquids()`
    pub fn liquids(&self) -> Vec<&'static dyn crate::type_::liquid::LiquidT> {
        self.get_by(ContentType::liquid).iter().map(|c| crate::type_::liquid::Liquid::of(*c).this()).collect()
    }

    /// `units()`
    pub fn units(&self) -> Vec<&'static dyn crate::type_::unit_type::UnitTypeT> {
        self.get_by(ContentType::unit).iter().map(|c| crate::type_::unit_type::UnitType::of(*c).this()).collect()
    }

    /// `unit(int id)`
    pub fn unit(&self, id: i32) -> Option<&'static dyn crate::type_::unit_type::UnitTypeT> {
        self.get_by_id(ContentType::unit, id).map(|c| crate::type_::unit_type::UnitType::of(c).this())
    }

    /// `unit(String name)`
    pub fn unit_by_name(&self, name: &str) -> Option<&'static dyn crate::type_::unit_type::UnitTypeT> {
        self.get_by_name(ContentType::unit, Some(name)).map(|c| crate::type_::unit_type::UnitType::of(c).this())
    }

    /// `liquid(String name)`
    pub fn liquid_by_name(&self, name: &str) -> Option<&'static dyn crate::type_::liquid::LiquidT> {
        self.get_by_name(ContentType::liquid, Some(name)).map(|c| crate::type_::liquid::Liquid::of(c).this())
    }

    /// `liquid(int id)`
    pub fn liquid(&self, id: i32) -> Option<&'static dyn crate::type_::liquid::LiquidT> {
        self.get_by_id(ContentType::liquid, id).map(|c| crate::type_::liquid::Liquid::of(c).this())
    }

    /// `unitCommands()`
    pub fn unit_commands(&self) -> Vec<&'static crate::ai::unit_command::UnitCommand> {
        self.get_by(ContentType::unitCommand).iter().map(|c| c.find_class::<crate::ai::unit_command::UnitCommand>().expect("ClassCastException")).collect()
    }

    /// `unitCommand(int id)`
    pub fn unit_command(&self, id: i32) -> Option<&'static crate::ai::unit_command::UnitCommand> {
        self.get_by_id(ContentType::unitCommand, id)
            .map(|c| c.find_class::<crate::ai::unit_command::UnitCommand>().expect("ClassCastException"))
    }

    /// `unitStances()`
    pub fn unit_stances(&self) -> Vec<&'static crate::ai::unit_stance::UnitStance> {
        self.get_by(ContentType::unitStance).iter().map(|c| c.find_class::<crate::ai::unit_stance::UnitStance>().expect("ClassCastException")).collect()
    }

    /// `unitStance(int id)`
    pub fn unit_stance(&self, id: i32) -> Option<&'static crate::ai::unit_stance::UnitStance> {
        self.get_by_id(ContentType::unitStance, id)
            .map(|c| c.find_class::<crate::ai::unit_stance::UnitStance>().expect("ClassCastException"))
    }

    /// `unitCommand(String name)`
    pub fn unit_command_by_name(&self, name: &str) -> Option<&'static crate::ai::unit_command::UnitCommand> {
        self.get_by_name(ContentType::unitCommand, Some(name)).map(|c| c.find_class::<crate::ai::unit_command::UnitCommand>().expect("ClassCastException"))
    }

    /// `unitStance(String name)`
    pub fn unit_stance_by_name(&self, name: &str) -> Option<&'static crate::ai::unit_stance::UnitStance> {
        self.get_by_name(ContentType::unitStance, Some(name)).map(|c| c.find_class::<crate::ai::unit_stance::UnitStance>().expect("ClassCastException"))
    }

    /// `liquids().size`
    pub fn liquids_size(&self) -> i32 {
        self.get_by(ContentType::liquid).len() as i32
    }

    /// `items().size`
    pub fn items_size(&self) -> i32 {
        self.get_by(ContentType::item).len() as i32
    }

    /// `getBy(ContentType type)`
    pub fn get_by(&self, type_: ContentType) -> Ref<'_, Vec<&'static dyn ContentT>> {
        Ref::map(self.content_map.borrow(), |m| &m[type_.ordinal() as usize])
    }

    /// `getNamesBy(ContentType type)`
    pub fn get_names_by(&self, type_: ContentType) -> Ref<'_, ObjectMap<String, &'static dyn ContentT>> {
        Ref::map(self.content_name_map.borrow(), |m| &m[type_.ordinal() as usize])
    }

    /// Only use this for modded/data patcher content.
    pub fn remove(&self, content: Option<&'static dyn ContentT>) {
        let Some(content) = content else { return };
        let type_ = content.get_content_type().ordinal() as usize;
        {
            let mut map = self.content_map.borrow_mut();
            if let Some(i) = map[type_].iter().position(|c| same(*c, content)) {
                map[type_].remove(i);
            }
        }
        if let Some(m) = content.as_mappable() {
            self.content_name_map.borrow_mut()[type_].remove(&m.name);
            let is_same = self.name_map.borrow().get(&m.name).is_some_and(|c| same(*c, content));
            if is_same {
                self.name_map.borrow_mut().remove(&m.name);
            }
        }
        content.remove_content();
    }
}
