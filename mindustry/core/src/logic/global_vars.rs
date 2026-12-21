// port of: Mindustry-160.8/core/src/mindustry/logic/GlobalVars.java

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use arc_core::audio::sound::Sound;
use arc_core::core::Core;
use arc_core::graphics::colors::Colors;
use arc_core::math::mathf;
use arc_core::math::rand::Rand;
use arc_core::rt::jio::{DataInput, DataInputStream};
use arc_core::util::log::Log;
use arc_core::util::strings::Strings;

use crate::ctype::content::{Content, ContentExt, ContentT};
use crate::ctype::content_type::ContentType;
use crate::ctype::mappable_content::MappableContent;
use crate::game::team::Team;
use crate::gen_::Sounds;
use crate::logic::l_access::LAccess;
use crate::logic::l_statement::name_to_align;
use crate::logic::l_var::{LObj, LVar, LVarRef};
use crate::vars::Vars;

thread_local! {
    static RAND: RefCell<Rand> = RefCell::new(Rand::new());
}

/// `VarEntry`: an entry that describes a variable for documentation purposes. This is *only* used inside UI for global variables.
#[derive(Clone, Default)]
pub struct VarEntry {
    pub name: String,
    pub description: String,
    pub icon: String,
    pub privileged: bool,
}

/// The initial value of a global variable (`Object value`).
pub enum GValue {
    Num(f64),
    Obj(Option<LObj>),
}

impl From<f64> for GValue {
    fn from(v: f64) -> Self {
        GValue::Num(v)
    }
}

impl From<i32> for GValue {
    fn from(v: i32) -> Self {
        GValue::Num(v as f64)
    }
}

impl From<f32> for GValue {
    fn from(v: f32) -> Self {
        GValue::Num(v as f64)
    }
}

/// Stores global logic variables for logic processors.
/// `GlobalVars`
#[derive(Default)]
pub struct GlobalVars {
    vars_: RefCell<HashMap<String, LVarRef>>,
    var_entries: RefCell<Vec<VarEntry>>,
    privileged_names: RefCell<std::collections::HashSet<String>>,
    logic_id_to_content: RefCell<Vec<Vec<Option<&'static dyn ContentT>>>>,
    content_id_to_logic_id: RefCell<Vec<Vec<i32>>>,
    var_time: RefCell<Option<LVarRef>>,
    var_tick: RefCell<Option<LVarRef>>,
    var_second: RefCell<Option<LVarRef>>,
    var_minute: RefCell<Option<LVarRef>>,
    var_wave: RefCell<Option<LVarRef>>,
    var_wave_time: RefCell<Option<LVarRef>>,
    var_map_w: RefCell<Option<LVarRef>>,
    var_map_h: RefCell<Option<LVarRef>>,
    var_wait: RefCell<Option<LVarRef>>,
    var_server: RefCell<Option<LVarRef>>,
    var_client: RefCell<Option<LVarRef>>,
    var_client_team: RefCell<Option<LVarRef>>,
    var_client_mobile: RefCell<Option<LVarRef>>,
    var_client_unit: RefCell<Option<LVarRef>>,
    var_client_name: RefCell<Option<LVarRef>>,
    var_client_locale: RefCell<Option<LVarRef>>,
    var_client_music_playing: RefCell<Option<LVarRef>>,
    var_client_current_music: RefCell<Option<LVarRef>>,
}

impl GlobalVars {
    pub const ctrlProcessor: i32 = 1;
    pub const ctrlPlayer: i32 = 2;
    pub const ctrlCommand: i32 = 3;
    pub const lookableContent: [ContentType; 5] = [ContentType::block, ContentType::unit, ContentType::item, ContentType::liquid, ContentType::team];
    pub const writableLookableContent: [ContentType; 4] = [ContentType::block, ContentType::unit, ContentType::item, ContentType::liquid];

    /// `rand` (a thread_local)
    pub fn with_rand<R>(f: impl FnOnce(&mut Rand) -> R) -> R {
        RAND.with(|r| f(&mut r.borrow_mut()))
    }

    /// `GlobalVars()`
    pub fn new() -> GlobalVars {
        GlobalVars::default()
    }

    fn slot(cell: &RefCell<Option<LVarRef>>) -> LVarRef {
        cell.borrow().clone().expect("NullPointerException: global variable")
    }

    /// `init()`
    pub fn init(&self) {
        self.put_entry_only("sectionProcessor");

        self.put_entry_only("@this");
        self.put_entry_only("@thisx");
        self.put_entry_only("@thisy");
        self.put_entry_only("@links");
        self.put_entry_only("@ipt");

        self.put_entry_only("sectionGeneral");

        self.put_full("the end", GValue::Obj(None), false, true);
        // add default constants
        self.put_entry("false", 0);
        self.put_entry("true", 1);
        self.put_full("null", GValue::Obj(None), false, true);

        // math
        self.put_entry("@pi", mathf::PI);
        self.put_full("π", GValue::Num(mathf::PI as f64), false, true); // for the "cool" kids
        self.put_entry("@e", mathf::E);
        self.put_entry("@degToRad", mathf::degRad);
        self.put_entry("@radToDeg", mathf::radDeg);

        self.put_entry_only("sectionMap");

        // time
        *self.var_time.borrow_mut() = Some(self.put_entry("@time", 0));
        *self.var_tick.borrow_mut() = Some(self.put_entry("@tick", 0));
        *self.var_second.borrow_mut() = Some(self.put_entry("@second", 0));
        *self.var_minute.borrow_mut() = Some(self.put_entry("@minute", 0));
        *self.var_wave.borrow_mut() = Some(self.put_entry("@waveNumber", 0));
        *self.var_wave_time.borrow_mut() = Some(self.put_entry("@waveTime", 0));

        *self.var_map_w.borrow_mut() = Some(self.put_entry("@mapw", 0));
        *self.var_map_h.borrow_mut() = Some(self.put_entry("@maph", 0));
        *self.var_wait.borrow_mut() = Some(self.put_full("@wait", GValue::Obj(None), true, true));

        self.put_entry_only("sectionNetwork");

        *self.var_server.borrow_mut() = Some(self.put_entry_priv("@server", GValue::Num(0.0), true));
        *self.var_client.borrow_mut() = Some(self.put_entry_priv("@client", GValue::Num(0.0), true));

        // privileged desynced client variables
        *self.var_client_locale.borrow_mut() = Some(self.put_entry_priv("@clientLocale", GValue::Obj(None), true));
        *self.var_client_unit.borrow_mut() = Some(self.put_entry_priv("@clientUnit", GValue::Obj(None), true));
        *self.var_client_name.borrow_mut() = Some(self.put_entry_priv("@clientName", GValue::Obj(None), true));
        *self.var_client_team.borrow_mut() = Some(self.put_entry_priv("@clientTeam", GValue::Num(0.0), true));
        *self.var_client_mobile.borrow_mut() = Some(self.put_entry_priv("@clientMobile", GValue::Num(0.0), true));
        *self.var_client_music_playing.borrow_mut() = Some(self.put_entry_priv("@clientMusicPlaying", GValue::Num(0.0), true));
        *self.var_client_current_music.borrow_mut() = Some(self.put_entry_priv("@clientCurrentMusic", GValue::Obj(None), true));

        // special enums
        self.put("@ctrlProcessor", Self::ctrlProcessor);
        self.put("@ctrlPlayer", Self::ctrlPlayer);
        self.put("@ctrlCommand", Self::ctrlCommand);

        // sounds
        if Core::has_assets() {
            for sound in Core::assets().get_all_typed::<std::sync::Arc<Sound>>().iter() {
                if !std::sync::Arc::ptr_eq(sound, &Sounds::none()) {
                    let name = sound.file.read().unwrap().as_ref().map(|f| f.name_without_extension());
                    if let Some(name) = name {
                        self.put(&format!("@sfx-{name}"), Sounds::get_sound_id(sound));
                    }
                }
            }
        }

        // store base content
        for team in Team::base_teams().iter().flatten() {
            self.put_full(&format!("@{}", team.name.borrow()), GValue::Obj(Some(LObj::Team(team))), false, true);
        }

        let content = Vars::content();
        for item in content.items() {
            self.put_content(&format!("@{}", item.name), item);
        }

        for liquid in content.liquids() {
            self.put_content(&format!("@{}", liquid.name), liquid);
        }

        for block in content.blocks() {
            // only register blocks that have no item equivalent (this skips sand)
            if content.get_by_name(ContentType::item, Some(&block.name)).is_none() && (block as &dyn ContentT).find_class::<crate::world::blocks::legacy::legacy_block::LegacyBlock>().is_none() {
                self.put_content(&format!("@{}", block.name), block);
            }
        }

        for type_ in content.units() {
            if !type_.internal.get() {
                self.put_content(&format!("@{}", type_.name), type_);
            }
        }

        for weather in content.get_by(ContentType::weather).iter() {
            let name = weather.find_class::<MappableContent>().unwrap().name.clone();
            self.put_content(&format!("@{name}"), *weather);
        }

        for effect in content.get_by(ContentType::status).iter() {
            let name = effect.find_class::<MappableContent>().unwrap().name.clone();
            self.put_content(&format!("@status-{name}"), *effect);
        }

        for (key, value) in Colors::get_colors().entries() {
            // ignore uppercase variants, they are duplicates
            if key.chars().next().is_some_and(|c| c.is_uppercase()) {
                continue;
            }

            self.put(&format!("@color{}", Strings::capitalize(key)), value.to_double_bits());
        }

        // store sensor constants
        for sensor in LAccess::all {
            self.put_full(&format!("@{}", sensor.name()), GValue::Obj(Some(LObj::Other(Rc::new(*sensor)))), false, true);
        }

        for (name, align) in name_to_align() {
            self.put(&format!("@{name}"), *align);
        }

        *self.logic_id_to_content.borrow_mut() = vec![Vec::new(); ContentType::all.len()];
        *self.content_id_to_logic_id.borrow_mut() = vec![Vec::new(); ContentType::all.len()];

        self.put_entry_only("sectionLookup");

        let ids = Core::files().internal("logicids.dat");
        if ids.exists() {
            // read logic ID mapping data (generated in ImagePacker)
            let result = (|| -> std::io::Result<()> {
                let mut input = DataInputStream::new(ids.read_byte_stream());
                for ctype in Self::writableLookableContent {
                    let amount = input.read_short()? as i32;
                    let by = Vars::content().get_by(ctype).len();
                    let mut to_content: Vec<Option<&'static dyn ContentT>> = vec![None; amount.max(0) as usize];
                    let mut to_logic = vec![0i32; by];

                    // store count constants
                    self.put_entry(&format!("@{}Count", ctype.name()), amount);

                    for i in 0..amount {
                        let name = input.read_utf()?;
                        let fetched = Vars::content().get_by_name(ctype, Some(&name));

                        if let Some(fetched) = fetched {
                            to_content[i as usize] = Some(fetched);
                            let id = fetched.find_class::<Content>().unwrap().id.get() as usize;
                            if id < to_logic.len() {
                                to_logic[id] = i;
                            }
                        }
                    }
                    self.logic_id_to_content.borrow_mut()[ctype as usize] = to_content;
                    self.content_id_to_logic_id.borrow_mut()[ctype as usize] = to_logic;
                }
                Ok(())
            })();
            if let Err(e) = result {
                // don't crash?
                Log::err("Error reading logic ID mapping: @", &[&e]);
            }
        }
    }

    /// Updates global time and other state variables.
    /// `update()`
    pub fn update(&self) {
        let state = Vars::state();
        // set up time; note that @time is now only updated once every invocation and directly based off of @tick.
        // having time be based off of user system time was a very bad idea.
        Self::slot(&self.var_time).borrow_mut().numval = state.tick / 60.0 * 1000.0;
        Self::slot(&self.var_tick).borrow_mut().numval = state.tick;

        // shorthands for seconds/minutes spent in save
        Self::slot(&self.var_second).borrow_mut().numval = state.tick / 60.0;
        Self::slot(&self.var_minute).borrow_mut().numval = state.tick / 60.0 / 60.0;

        // wave state
        Self::slot(&self.var_wave).borrow_mut().numval = state.wave as f64;
        Self::slot(&self.var_wave_time).borrow_mut().numval = (state.wavetime / 60.0) as f64;

        Self::slot(&self.var_map_w).borrow_mut().numval = Vars::world().width() as f64;
        Self::slot(&self.var_map_h).borrow_mut().numval = Vars::world().height() as f64;

        // network
        Self::slot(&self.var_server).borrow_mut().numval = if Vars::net().server() || !Vars::net().active() { 1.0 } else { 0.0 };
        Self::slot(&self.var_client).borrow_mut().numval = if Vars::net().client() { 1.0 } else { 0.0 };

        // client
        if let Some(player) = Vars::player_opt() {
            Self::slot(&self.var_client_locale).borrow_mut().objval = Some(LObj::Str(Rc::from(player.locale().as_str())));
            Self::slot(&self.var_client_unit).borrow_mut().objval = player.unit_ref().and_then(|u| u.rc_entityc()).map(LObj::Entity);
            Self::slot(&self.var_client_name).borrow_mut().objval = Some(LObj::Str(Rc::from(player.name().as_str())));
            Self::slot(&self.var_client_team).borrow_mut().numval = player.team().id as f64;
            Self::slot(&self.var_client_mobile).borrow_mut().numval = if Vars::mobile() { 1.0 } else { 0.0 };
            if let Some(control) = Vars::control_opt() {
                Self::slot(&self.var_client_music_playing).borrow_mut().numval = if control.sound.is_playing() { 1.0 } else { 0.0 };

                let file = control.sound.get_current().and_then(|m| m.file.read().unwrap().clone());
                let name = file.map(|f| Vars::state().data.get_audio_name(Some(&f)).unwrap_or_else(|| f.name_without_extension()));
                Self::slot(&self.var_client_current_music).borrow_mut().objval = name.map(|n| LObj::Str(Rc::from(n.as_str())));
            }
        }
    }

    /// `waitVar()`
    pub fn wait_var(&self) -> LVarRef {
        Self::slot(&self.var_wait)
    }

    /// `getEntries()`
    pub fn get_entries(&self) -> Vec<VarEntry> {
        self.var_entries.borrow().clone()
    }

    /// @return a piece of content based on its logic ID. This is not equivalent to content ID. In the case of teams, the return value may not be Content.
    /// `lookupContent(ContentType type, int id)`
    pub fn lookup_content(&self, type_: ContentType, id: i32) -> Option<LObj> {
        // teams are a special case; they are not technically content, but can be looked up
        if type_ == ContentType::team {
            return if (0..256).contains(&id) { Team::all()[id as usize].map(LObj::Team) } else { None };
        }

        let arrs = self.logic_id_to_content.borrow();
        let arr = arrs.get(type_ as usize)?;
        if id >= 0 && (id as usize) < arr.len() { arr[id as usize].map(LObj::Content) } else { None }
    }

    /// @return the integer logic ID of content, or -1 if invalid.
    /// `lookupLogicId(UnlockableContent content)`
    pub fn lookup_logic_id(&self, content: &dyn ContentT) -> i32 {
        let arrs = self.content_id_to_logic_id.borrow();
        // (no array for the types without a mapping)
        let Some(arr) = arrs.get(content.get_content_type() as usize) else { return -1 };
        let id = content.find_class::<Content>().unwrap().id.get() as i32;
        if !arr.is_empty() && id >= 0 && (id as usize) < arr.len() { arr[id as usize] } else { -1 }
    }

    /// @return a constant variable if there is a constant with this name, or null.
    /// `get(String name)`
    pub fn get_var(&self, name: &str) -> Option<LVarRef> {
        self.vars_.borrow().get(name).cloned()
    }

    /// @return a constant variable by name.
    /// Attempting to get privileged variable from a non-privileged logic executor returns a null constant.
    /// `get(String name, boolean privileged)`
    pub fn get(&self, name: &str, privileged: bool) -> Option<LVarRef> {
        if !privileged && self.privileged_names.borrow().contains(name) {
            return self.vars_.borrow().get("null").cloned();
        }
        self.vars_.borrow().get(name).cloned()
    }

    /// Sets a global variable by name.
    /// `set(String name, double value)`
    pub fn set(&self, name: &str, value: f64) {
        self.get(name, true).expect("NullPointerException: global variable").borrow_mut().numval = value;
    }

    /// Adds a constant value by name.
    /// `put(String name, Object value, boolean privileged, boolean hidden)`
    pub fn put_full(&self, name: &str, value: GValue, privileged: bool, hidden: bool) -> LVarRef {
        if let Some(existing) = self.vars_.borrow().get(name) {
            // don't overwrite existing vars (see #6910)
            Log::debug("Failed to add global logic variable '@', as it already exists.", &[&name]);
            return existing.clone();
        }

        let mut var = LVar::new(name);
        var.constant = true;
        match value {
            GValue::Num(n) => {
                var.isobj = false;
                var.numval = n;
            }
            GValue::Obj(o) => {
                var.isobj = true;
                var.objval = o;
            }
        }
        let var = Rc::new(RefCell::new(var));

        self.vars_.borrow_mut().insert(name.to_string(), var.clone());
        if privileged {
            self.privileged_names.borrow_mut().insert(name.to_string());
        }

        if !hidden {
            self.var_entries.borrow_mut().push(VarEntry { name: name.to_string(), description: String::new(), icon: String::new(), privileged });
        }
        var
    }

    /// `put(String name, Object value)` (a number)
    pub fn put(&self, name: &str, value: impl Into<GValue>) -> LVarRef {
        self.put_full(name, value.into(), false, true)
    }

    /// `put(String name, Object value)` (content)
    pub fn put_content(&self, name: &str, value: &'static dyn ContentT) -> LVarRef {
        self.put_full(name, GValue::Obj(Some(LObj::Content(value))), false, true)
    }

    /// `putEntry(String name, Object value)`
    pub fn put_entry(&self, name: &str, value: impl Into<GValue>) -> LVarRef {
        self.put_full(name, value.into(), false, false)
    }

    /// `putEntry(String name, Object value, boolean privileged)`
    pub fn put_entry_priv(&self, name: &str, value: GValue, privileged: bool) -> LVarRef {
        self.put_full(name, value, privileged, false)
    }

    /// `putEntryOnly(String name)`
    pub fn put_entry_only(&self, name: &str) {
        self.var_entries.borrow_mut().push(VarEntry { name: name.to_string(), description: String::new(), icon: String::new(), privileged: false });
    }

    /// Removes a global variable - used for data patch reset. This variable is assumed not to be privileged or have a documentation entry.
    /// `remove(LVar lvar)`
    pub fn remove_var(&self, lvar: &LVarRef) {
        let name = lvar.borrow().name.clone();
        let matches = self.vars_.borrow().get(&name).is_some_and(|m| Rc::ptr_eq(m, lvar));
        if matches {
            self.vars_.borrow_mut().remove(&name);
        }
    }

    /// `remove(String name)`
    pub fn remove(&self, name: &str) {
        self.vars_.borrow_mut().remove(name);
    }
}
