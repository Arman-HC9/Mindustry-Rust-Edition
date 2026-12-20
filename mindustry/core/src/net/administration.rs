// port of: Mindustry-160.8/core/src/mindustry/net/Administration.java

// PORT-INCOMPLETE: `isIPBanned` of Steam addresses (`SteamAdmin`); the player methods `sendMessage`/`getInfo` used by the default
// filters go through `Vars.netServer` (not ported yet): `PlayerInfo` is read from `admins` directly.

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::rt::reflect::{self, DynList, DynMap, FromValue, ToValue, Value};
use arc_core::struct_::object_map::ObjectMap;
use arc_core::struct_::object_set::ObjectSet;
use arc_core::struct_::seq::Seq;
use arc_core::util::interval::Interval;
use arc_core::util::log::{Log, LogLevel};
use arc_core::util::ratekeeper::Ratekeeper;
use arc_core::util::strings::Strings;
use arc_core::util::time::Time;
use mindustry_attrs::Reflect;

use crate::ai::unit_command::UnitCommand;
use crate::game::event_type::{PlayerBanEvent, PlayerIpBanEvent, PlayerIpUnbanEvent, PlayerUnbanEvent, Trigger};
use crate::gen_::{Groups, Playerc, Unitc};
use crate::io::type_io::JObj;
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::payloads::payload::Payload;
use crate::world::tile::Tile;

/// Handles chat messages from players and changes their contents.
/// @return the filtered message; a null string signals that the message should not be sent.
pub type ChatFilter = Rc<dyn Fn(&Rc<dyn Playerc>, &str) -> Option<String>>;

/// Allows or disallows player actions.
/// @return whether this action should be permitted. if applicable, make sure to send this player a message specify why the action was prohibited.
pub type ActionFilter = Rc<dyn Fn(&PlayerAction) -> bool>;

arc_core::java_enum! {
    /// `Administration.ActionType`
    pub enum ActionType {
        breakBlock, placeBlock, rotate, configure, withdrawItem, depositItem, control, buildSelect, command, removePlanned,
        commandUnits, commandBuilding, respawn, pickupBlock, dropPayload, pingLocation,
    }
}

/// The default value of a `Config`.
#[derive(Clone, PartialEq)]
pub enum ConfigValue {
    Int(i32),
    Bool(bool),
    Str(String),
}

/// Server configuration definition. Each config value can be a string, boolean or number.
/// Creating a new Config instance implicitly adds it to the list of server configs. This can be used for custom plugin configuration.
pub struct Config {
    pub default_value: ConfigValue,
    pub name: String,
    pub key: String,
    pub description: String,
    changed: Option<fn()>,
}

fn socket_changed() {
    Events::fire_enum(Trigger::socketConfigChanged);
}

fn debug_changed() {
    Log::set_level(if Config::debug().bool() { LogLevel::debug } else { LogLevel::info });
}

struct ConfigTable {
    all: Vec<&'static Config>,
}

static TABLE: arc_core::rt::global::Global<ConfigTable> = arc_core::rt::global::Global::lazy(|| {
    let mut all: Vec<&'static Config> = Vec::new();
    let headless = Vars::headless();
    let mut add = |name: &str, description: &str, def: ConfigValue, key: Option<&str>, changed: Option<fn()>| {
        all.push(Box::leak(Box::new(Config {
            default_value: def,
            name: name.to_string(),
            key: key.unwrap_or(name).to_string(),
            description: description.to_string(),
            changed,
        })));
    };
    use ConfigValue::{Bool, Int, Str};
    add("name", "The server name as displayed on clients.", Str("Server".into()), Some("servername"), None);
    add("desc", "The server description, displayed under the name. Max 100 characters.", Str("off".into()), None, None);
    add("port", "The port to host on.", Int(Vars::port), None, None);
    add("autoUpdate", "Whether to auto-update and exit when a new bleeding-edge update arrives.", Bool(false), None, None);
    add("showConnectMessages", "Whether to display connect/disconnect messages.", Bool(true), None, None);
    add("enableVotekick", "Whether votekick is enabled.", Bool(true), None, None);
    add("startCommands", "Commands run at startup. This should be a comma-separated list.", Str(String::new()), None, None);
    add("logging", "Whether to log everything to files.", Bool(true), None, None);
    add("strict", "Whether strict mode is on - corrects positions and prevents duplicate UUIDs.", Bool(true), None, None);
    add("antiSpam", "Whether spammers are automatically kicked and rate-limited.", Bool(headless), None, None);
    add("interactRateWindow", "Block interaction rate limit window, in seconds.", Int(6), None, None);
    add("interactRateLimit", "Block interaction rate limit.", Int(25), None, None);
    add("interactRateKick", "How many times a player must interact inside the window to get kicked.", Int(60), None, None);
    add("messageRateLimit", "Message rate limit in seconds. 0 to disable.", Int(0), None, None);
    add("messageSpamKick", "How many times a player must send a message before the cooldown to get kicked. 0 to disable.", Int(3), None, None);
    add("packetSpamLimit", "Limit for packet count sent within 3sec that will lead to a blacklist + kick.", Int(300), None, None);
    add("uuidChangeLimit", "Limit for how many UUID changes an IP can send in the time frame specified by uuidChangeTimePeriod before it gets banned.", Int(10), None, None);
    add("uuidChangeTimePeriod", "Time window for the uuidChangeLimit config, in hours.", Int(3), None, None);
    add("chatSpamLimit", "Limit for chat packet count sent within 2sec that will lead to a blacklist + kick. Not the same as a rate limit.", Int(20), None, None);
    add("socketInput", "Allows a local application to control this server through a local TCP socket.", Bool(false), Some("socket"), Some(socket_changed));
    add("socketInputPort", "The port for socket input.", Int(6859), None, Some(socket_changed));
    add("socketInputAddress", "The bind address for socket input.", Str("localhost".into()), None, Some(socket_changed));
    add("allowCustomClients", "Whether custom clients are allowed to connect.", Bool(!headless), Some("allow-custom"), None);
    add("whitelist", "Whether the whitelist is used.", Bool(false), None, None);
    add("motd", "The message displayed to people on connection.", Str("off".into()), None, None);
    add("autosave", "Whether the periodically save the map when playing.", Bool(false), None, None);
    add("autosaveAmount", "The maximum amount of autosaves. Older ones get replaced.", Int(10), None, None);
    add("autosaveSpacing", "Spacing between autosaves in seconds.", Int(60 * 5), None, None);
    add("debug", "Enable debug logging.", Bool(false), None, Some(debug_changed));
    add("snapshotInterval", "Client entity snapshot interval in ms.", Int(200), None, None);
    add("autoPause", "Whether the game should pause when nobody is online.", Bool(false), None, None);
    add("roundExtraTime", "Time before loading a new map after the gameover, in seconds.", Int(12), None, None);
    add("maxLogLength", "The Maximum log file size, in bytes.", Int(1024 * 1024 * 5), None, None);
    add("logCommands", "Whether player commands should be logged.", Bool(true), None, None);
    ConfigTable { all }
});

macro_rules! configs {
    ($($fn_name:ident = $idx:expr),* $(,)?) => {
        impl Config {
            $(pub fn $fn_name() -> &'static Config { TABLE.get().all[$idx] })*
        }
    };
}

configs! {
    server_name = 0, desc = 1, port = 2, auto_update = 3, show_connect_messages = 4, enable_votekick = 5, start_commands = 6,
    logging = 7, strict = 8, anti_spam = 9, interact_rate_window = 10, interact_rate_limit = 11, interact_rate_kick = 12,
    message_rate_limit = 13, message_spam_kick = 14, packet_spam_limit = 15, uuid_change_limit = 16, uuid_change_time_period = 17,
    chat_spam_limit = 18, socket_input = 19, socket_input_port = 20, socket_input_address = 21, allow_custom_clients = 22,
    whitelist = 23, motd = 24, autosave = 25, autosave_amount = 26, autosave_spacing = 27, debug = 28, snapshot_interval = 29,
    auto_pause = 30, round_extra_time = 31, max_log_length = 32, log_commands = 33,
}

impl Config {
    /// `all`
    pub fn all() -> Vec<&'static Config> {
        TABLE.get().all.clone()
    }

    /// `isNum()`
    pub fn is_num(&self) -> bool {
        matches!(self.default_value, ConfigValue::Int(_))
    }

    /// `isBool()`
    pub fn is_bool(&self) -> bool {
        matches!(self.default_value, ConfigValue::Bool(_))
    }

    /// `isString()`
    pub fn is_string(&self) -> bool {
        matches!(self.default_value, ConfigValue::Str(_))
    }

    /// `get()`
    pub fn get(&self) -> ConfigValue {
        let s = Core::settings();
        match &self.default_value {
            ConfigValue::Int(d) => ConfigValue::Int(s.get_int_or(&self.key, *d)),
            ConfigValue::Bool(d) => ConfigValue::Bool(s.get_bool_or(&self.key, *d)),
            ConfigValue::Str(d) => ConfigValue::Str(s.get_string_or(&self.key, Some(d)).unwrap_or_else(|| d.clone())),
        }
    }

    /// `bool()`
    pub fn bool(&self) -> bool {
        let ConfigValue::Bool(d) = self.default_value else { panic!("ClassCastException: config {} is not a boolean", self.name) };
        Core::settings().get_bool_or(&self.key, d)
    }

    /// `num()`
    pub fn num(&self) -> i32 {
        let ConfigValue::Int(d) = self.default_value else { panic!("ClassCastException: config {} is not a number", self.name) };
        Core::settings().get_int_or(&self.key, d)
    }

    /// `string()`
    pub fn string(&self) -> String {
        let ConfigValue::Str(d) = &self.default_value else { panic!("ClassCastException: config {} is not a string", self.name) };
        Core::settings().get_string_or(&self.key, Some(d)).unwrap_or_else(|| d.clone())
    }

    /// `set(Object value)`
    pub fn set(&self, value: ConfigValue) {
        match value {
            ConfigValue::Int(i) => Core::settings().put_int(&self.key, i),
            ConfigValue::Bool(b) => Core::settings().put(&self.key, b),
            ConfigValue::Str(s) => Core::settings().put(&self.key, s),
        }
        if let Some(c) = self.changed {
            c();
        }
    }

    /// `isDefault()`
    pub fn is_default(&self) -> bool {
        self.get() == self.default_value
    }
}

#[derive(Clone, Reflect)]
#[java(class = "mindustry.net.Administration$PlayerInfo")]
pub struct PlayerInfo {
    pub id: String,
    pub last_name: String,
    pub last_ip: String,
    pub ips: Seq<String>,
    pub names: Seq<String>,
    pub admin_usid: Option<String>,
    pub times_kicked: i32,
    pub times_joined: i32,
    pub banned: bool,
    pub admin: bool,
    /// last kicked time to expiration
    pub last_kicked: i64,
    #[java(skip)]
    pub last_message_time: i64,
    #[java(skip)]
    pub last_sync_time: i64,
    #[java(skip)]
    pub last_sent_message: Option<String>,
    #[java(skip)]
    pub message_infractions: i32,
    #[java(skip)]
    pub rate: Ratekeeper,
    #[java(skip)]
    pub message_timer: Interval,
}

impl Default for PlayerInfo {
    fn default() -> Self {
        PlayerInfo {
            id: String::new(),
            last_name: "<unknown>".into(),
            last_ip: "<unknown>".into(),
            ips: Seq::new(),
            names: Seq::new(),
            admin_usid: None,
            times_kicked: 0,
            times_joined: 0,
            banned: false,
            admin: false,
            last_kicked: 0,
            last_message_time: 0,
            last_sync_time: 0,
            last_sent_message: None,
            message_infractions: 0,
            rate: Ratekeeper::new(),
            message_timer: Interval::new(),
        }
    }
}

impl PlayerInfo {
    /// `PlayerInfo(String id)`
    fn with_id(id: &str) -> PlayerInfo {
        PlayerInfo { id: id.to_string(), ..Default::default() }
    }

    /// `plainLastName()`
    pub fn plain_last_name(&self) -> String {
        Strings::strip_colors(&self.last_name)
    }
}

/// `Administration.TraceInfo`
#[derive(Clone)]
pub struct TraceInfo {
    pub ip: Option<String>,
    pub uuid: Option<String>,
    pub locale: Option<String>,
    pub modded: bool,
    pub mobile: bool,
    pub times_joined: i32,
    pub times_kicked: i32,
    pub ips: Vec<Option<String>>,
    pub names: Vec<Option<String>>,
}

/// Defines a (potentially dangerous) action that a player has done in the world.
/// These objects are pooled; do not cache them!
#[derive(Default)]
pub struct PlayerAction {
    pub player: Option<Rc<dyn Playerc>>,
    pub type_: Option<ActionType>,
    pub tile: Option<Rc<Tile>>,

    /// valid for block placement events only
    pub block: Option<&'static dyn BlockT>,
    pub rotation: i32,

    /// valid for configure and rotation-type events only.
    pub config: Option<JObj>,

    /// valid for item-type events only.
    pub item: Option<&'static Item>,
    pub item_amount: i32,

    /// valid for unit-type events only, and even in that case may be null.
    pub unit: Option<Rc<dyn Unitc>>,

    /// valid only for payload events
    pub payload: Option<Rc<dyn Payload>>,

    /// valid only for removePlanned events only; contains packed positions.
    pub plans: Option<Vec<i32>>,

    /// valid only for command unit events
    pub unit_ids: Option<Vec<i32>>,
    pub unit_command: Option<&'static UnitCommand>,

    /// valid only for command building events
    pub building_positions: Option<Vec<i32>>,

    /// valid only for location pings
    pub ping_text: Option<String>,
    pub ping_x: f32,
    pub ping_y: f32,
}

impl PlayerAction {
    /// `set(Player player, ActionType type, Tile tile)`
    pub fn set(&mut self, player: &Rc<dyn Playerc>, type_: ActionType, tile: Option<Rc<Tile>>) -> &mut Self {
        self.player = Some(player.clone());
        self.type_ = Some(type_);
        self.tile = tile;
        self
    }

    /// `set(Player player, ActionType type, Unit unit)`
    pub fn set_unit(&mut self, player: &Rc<dyn Playerc>, type_: ActionType, unit: Option<Rc<dyn Unitc>>) -> &mut Self {
        self.player = Some(player.clone());
        self.type_ = Some(type_);
        self.unit = unit;
        self
    }

    /// `reset()`
    pub fn reset(&mut self) {
        self.item = None;
        self.item_amount = 0;
        self.config = None;
        self.player = None;
        self.type_ = None;
        self.tile = None;
        self.block = None;
        self.unit = None;
        self.plans = None;
    }
}

#[derive(Default)]
struct IdEncounterInfo {
    initial_time: i64,
    ids: ObjectSet<String>,
}

/// `Administration.dosBlacklist` (shared with the network threads, which read it)
pub fn dos_blacklist() -> &'static std::sync::Mutex<std::collections::HashSet<String>> {
    static LIST: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> = std::sync::OnceLock::new();
    LIST.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()))
}

/// `Administration`
pub struct Administration {
    /// All player info. Maps UUIDs to info. This persists throughout restarts. Do not modify directly.
    pub player_info: RefCell<ObjectMap<String, Rc<RefCell<PlayerInfo>>>>,
    pub banned_ips: RefCell<Seq<String>>,
    pub whitelist: RefCell<Seq<String>>,
    pub chat_filters: RefCell<Vec<ChatFilter>>,
    pub action_filters: RefCell<Vec<ActionFilter>>,
    pub subnet_bans: RefCell<Seq<String>>,
    pub kicked_ips: RefCell<ObjectMap<String, i64>>,
    pub banned_names: RefCell<Vec<(String, arc_core::rt::jregex::Pattern)>>,

    modified: std::cell::Cell<bool>,
    loaded: std::cell::Cell<bool>,
    encountered_ids_for_ip: RefCell<ObjectMap<String, IdEncounterInfo>>,
}

impl Administration {
    /// `Administration()`
    pub fn new() -> Administration {
        let a = Administration {
            player_info: RefCell::new(ObjectMap::new()),
            banned_ips: RefCell::new(Seq::new()),
            whitelist: RefCell::new(Seq::new()),
            chat_filters: RefCell::new(Vec::new()),
            action_filters: RefCell::new(Vec::new()),
            subnet_bans: RefCell::new(Seq::new()),
            kicked_ips: RefCell::new(ObjectMap::new()),
            banned_names: RefCell::new(Vec::new()),
            modified: std::cell::Cell::new(false),
            loaded: std::cell::Cell::new(false),
            encountered_ids_for_ip: RefCell::new(ObjectMap::new()),
        };
        a.load();

        // anti-spam
        a.add_chat_filter(Rc::new(|player, message| {
            let reset_time = Config::message_rate_limit().num() as i64 * 1000;
            if Config::anti_spam().bool() && !player.is_local() && !player.admin() {
                let info = Vars::net_server_admins().get_info(&player.uuid());
                // prevent people from spamming messages quickly
                let last = info.borrow().last_message_time;
                if reset_time > 0 && Time::time_since_millis(last) < reset_time {
                    // supress message
                    // PORT-INCOMPLETE: player.sendMessage("[scarlet]You may only send messages every N seconds.") (NetServer)
                    info.borrow_mut().message_infractions += 1;
                    // kick player for spamming and prevent connection if they've done this several times
                    if info.borrow().message_infractions >= Config::message_spam_kick().num() && Config::message_spam_kick().num() != 0 {
                        player.kick_message_duration("You have been kicked for spamming.", 1000 * 60 * 2);
                    }
                    return None;
                } else {
                    info.borrow_mut().message_infractions = 0;
                }

                // prevent players from sending the same message twice in the span of 10 seconds
                if info.borrow().last_sent_message.as_deref() == Some(message) && Time::time_since_millis(info.borrow().last_message_time) < 1000 * 10 {
                    // PORT-INCOMPLETE: player.sendMessage("[scarlet]You may not send the same message twice.") (NetServer)
                    return None;
                }

                info.borrow_mut().last_sent_message = Some(message.to_string());
                info.borrow_mut().last_message_time = Time::millis();
            }

            Some(message.to_string())
        }));

        // block interaction rate limit
        a.add_action_filter(Rc::new(|action| {
            let t = action.type_;
            let player = action.player.clone().expect("player");
            if t != Some(ActionType::breakBlock)
                && t != Some(ActionType::placeBlock)
                && t != Some(ActionType::commandUnits)
                && Config::anti_spam().bool()
                && !player.is_local()
            {
                let info = Vars::net_server_admins().get_info(&player.uuid());
                let allowed = info.borrow_mut().rate.allow(Config::interact_rate_window().num() as i64 * 1000, Config::interact_rate_limit().num());
                if allowed {
                    return true;
                } else {
                    if info.borrow().rate.occurences > Config::interact_rate_kick().num() {
                        player.kick_message_duration("You are interacting with too many blocks.", 1000 * 30);
                    } else if info.borrow_mut().message_timer.get(60.0 * 2.0) {
                        // PORT-INCOMPLETE: player.sendMessage("[scarlet]You are interacting with blocks too quickly.") (NetServer)
                    }

                    return false;
                }
            }
            true
        }));
        a
    }

    /// `blacklistDos(String address)`
    pub fn blacklist_dos(&self, address: &str) {
        dos_blacklist().lock().unwrap().insert(address.to_string());
    }

    /// `unBlacklistDos(String address)`
    pub fn un_blacklist_dos(&self, address: &str) {
        dos_blacklist().lock().unwrap().remove(address);
    }

    /// `isDosBlacklisted(String address)`
    pub fn is_dos_blacklisted(&self, address: &str) -> bool {
        dos_blacklist().lock().unwrap().contains(address)
    }

    /// @return time at which a player would be pardoned for a kick (0 means they were never kicked)
    /// `getKickTime(String uuid, String ip)`
    pub fn get_kick_time(&self, uuid: &str, ip: &str) -> i64 {
        self.get_info(uuid).borrow().last_kicked.max(*self.kicked_ips.borrow().get_or(&ip.to_string(), &0))
    }

    /// Sets up kick duration for a player.
    /// `handleKicked(String uuid, String ip, long duration)`
    pub fn handle_kicked(&self, uuid: &str, ip: &str, duration: i64) {
        let prev = *self.kicked_ips.borrow().get_or(&ip.to_string(), &0);
        self.kicked_ips.borrow_mut().put(ip.to_string(), prev.max(Time::millis() + duration));

        let info = self.get_info(uuid);
        let mut info = info.borrow_mut();
        info.times_kicked += 1;
        info.last_kicked = (Time::millis() + duration).max(info.last_kicked);
    }

    /// `getSubnetBans()`
    pub fn get_subnet_bans(&self) -> Seq<String> {
        self.subnet_bans.borrow().clone()
    }

    /// `removeSubnetBan(String ip)`
    pub fn remove_subnet_ban(&self, ip: &str) {
        self.subnet_bans.borrow_mut().remove_value(&ip.to_string());
        self.save();
    }

    /// `addSubnetBan(String ip)`
    pub fn add_subnet_ban(&self, ip: &str) {
        self.subnet_bans.borrow_mut().add(ip.to_string());
        self.save();
    }

    /// `isSubnetBanned(String ip)`
    pub fn is_subnet_banned(&self, ip: &str) -> bool {
        self.subnet_bans.borrow().contains_by(|s| ip.starts_with(s.as_str()))
    }

    /// `addNameBan(String regex)`
    pub fn add_name_ban(&self, regex: &str) {
        let re = arc_core::rt::jregex::Pattern::compile(&format!("(?i){regex}"));
        self.banned_names.borrow_mut().push((regex.to_string(), re));
        self.save();
    }

    /// Adds a chat filter. This will transform the chat messages of every player.
    /// This functionality can be used to implement things like swear filters and special commands.
    /// Note that commands (starting with /) are not filtered.
    /// `addChatFilter(ChatFilter filter)`
    pub fn add_chat_filter(&self, filter: ChatFilter) {
        self.chat_filters.borrow_mut().push(filter);
    }

    /// Filters out a chat message.
    /// `filterMessage(Player player, String message)`
    pub fn filter_message(&self, player: &Rc<dyn Playerc>, message: &str) -> Option<String> {
        let mut current = message.to_string();
        let filters = self.chat_filters.borrow().clone();
        for f in filters {
            current = f(player, &current)?;
        }
        Some(current)
    }

    /// Add a filter to actions, preventing things such as breaking or configuring blocks.
    /// `addActionFilter(ActionFilter filter)`
    pub fn add_action_filter(&self, filter: ActionFilter) {
        self.action_filters.borrow_mut().push(filter);
    }

    /// @return whether this action is allowed by the action filters.
    /// `allowAction(Player player, ActionType type, Tile tile, Cons<PlayerAction> setter)`
    pub fn allow_action_tile(&self, player: Option<&Rc<dyn Playerc>>, type_: ActionType, tile: Option<Rc<Tile>>, setter: &mut dyn FnMut(&mut PlayerAction)) -> bool {
        let Some(p) = player else { return true };
        self.allow_action(player, type_, &mut |action| {
            action.set(p, type_, tile.clone());
            setter(action)
        })
    }

    /// @return whether this action is allowed by the action filters.
    /// `allowAction(Player player, ActionType type, Cons<PlayerAction> setter)`
    pub fn allow_action(&self, player: Option<&Rc<dyn Playerc>>, type_: ActionType, setter: &mut dyn FnMut(&mut PlayerAction)) -> bool {
        // some actions are done by the server (null player) and thus are always allowed
        let Some(player) = player else { return true };

        let mut act = PlayerAction { player: Some(player.clone()), type_: Some(type_), ..Default::default() };
        setter(&mut act);
        let filters = self.action_filters.borrow().clone();
        for filter in filters {
            if !filter(&act) {
                return false;
            }
        }
        true
    }

    /// `getPlayerLimit()`
    pub fn get_player_limit(&self) -> i32 {
        Core::settings().get_int_or("playerlimit", if Vars::headless() { 30 } else { 0 })
    }

    /// `setPlayerLimit(int limit)`
    pub fn set_player_limit(&self, limit: i32) {
        Core::settings().put_int("playerlimit", limit);
    }

    /// `isStrict()`
    pub fn is_strict(&self) -> bool {
        Config::strict().bool()
    }

    /// `allowsCustomClients()`
    pub fn allows_custom_clients(&self) -> bool {
        Config::allow_custom_clients().bool()
    }

    /// Call when a player joins to update their information here.
    /// `updatePlayerJoined(String id, String ip, String name)`
    pub fn update_player_joined(&self, id: &str, ip: &str, name: &str) {
        let info = self.get_create_info(id);
        let mut info = info.borrow_mut();
        info.last_name = name.to_string();
        info.last_ip = ip.to_string();
        info.times_joined += 1;
        if !info.names.contains(&name.to_string()) {
            info.names.add(name.to_string());
        }
        if !info.ips.contains(&ip.to_string()) {
            info.ips.add(ip.to_string());
        }
    }

    /// `banPlayer(String uuid)`
    pub fn ban_player(&self, uuid: &str) -> bool {
        let last_ip = self.get_info(uuid).borrow().last_ip.clone();
        self.ban_player_id(uuid) || self.ban_player_ip(&last_ip)
    }

    /// Bans a player by IP; returns whether this player was already banned.
    /// If there are players who at any point had this IP, they will be UUID banned as well.
    /// `banPlayerIP(String ip)`
    pub fn ban_player_ip(&self, ip: &str) -> bool {
        if self.banned_ips.borrow().contains(&ip.to_string()) {
            return false;
        }

        for info in self.player_info.borrow().values() {
            if info.borrow().ips.contains(&ip.to_string()) {
                info.borrow_mut().banned = true;
            }
        }

        self.banned_ips.borrow_mut().add(ip.to_string());
        self.save();
        Events::fire(&PlayerIpBanEvent { ip: ip.to_string() });
        true
    }

    /// Bans a player by UUID; returns whether this player was already banned.
    /// `banPlayerID(String id)`
    pub fn ban_player_id(&self, id: &str) -> bool {
        if self.player_info.borrow().get(&id.to_string()).is_some_and(|i| i.borrow().banned) {
            return false;
        }

        self.get_create_info(id).borrow_mut().banned = true;

        self.save();
        let player = Groups::player().find(|p| p.uuid() == id);
        Events::fire(&PlayerBanEvent { player, uuid: id.to_string() });
        true
    }

    /// Unbans a player by IP; returns whether this player was banned in the first place.
    /// This method also unbans any player that was banned and had this IP.
    /// `unbanPlayerIP(String ip)`
    pub fn unban_player_ip(&self, ip: &str) -> bool {
        let mut found = self.banned_ips.borrow().contains(&ip.to_string());

        for info in self.player_info.borrow().values() {
            if info.borrow().ips.contains(&ip.to_string()) {
                info.borrow_mut().banned = false;
                found = true;
            }
        }

        self.banned_ips.borrow_mut().remove_value(&ip.to_string());

        if found {
            self.save();
            Events::fire(&PlayerIpUnbanEvent { ip: ip.to_string() });
        }
        found
    }

    /// Unbans a player by ID; returns whether this player was banned in the first place.
    /// This also unbans all IPs the player used.
    /// `unbanPlayerID(String id)`
    pub fn unban_player_id(&self, id: &str) -> bool {
        let info = self.get_create_info(id);

        if !info.borrow().banned {
            return false;
        }

        info.borrow_mut().banned = false;
        let ips = info.borrow().ips.clone();
        for ip in ips.iter() {
            self.banned_ips.borrow_mut().remove_value(ip);
        }
        self.save();
        let player = Groups::player().find(|p| p.uuid() == id);
        Events::fire(&PlayerUnbanEvent { player, uuid: id.to_string() });
        true
    }

    /// `checkUuidChanges(String address, String uuid)`
    pub fn check_uuid_changes(&self, address: &str, uuid: &str) -> bool {
        if Config::uuid_change_limit().num() <= 1 {
            return false;
        }

        let over = {
            let mut map = self.encountered_ids_for_ip.borrow_mut();
            let set = map.get_or_insert_with(address.to_string(), IdEncounterInfo::default);
            // clear encountered list every hour
            if Time::time_since_millis(set.initial_time) > 1000i64 * 60 * 60 * Config::uuid_change_time_period().num() as i64 {
                set.ids.clear();
                set.initial_time = Time::millis();
            }
            set.ids.add(uuid.to_string());

            set.ids.size() > Config::uuid_change_limit().num()
        };
        if over {
            self.ban_player_ip(address);
            return true;
        }
        false
    }

    /// Returns list of all players with admin status
    /// `getAdmins()`
    pub fn get_admins(&self) -> Vec<Rc<RefCell<PlayerInfo>>> {
        self.player_info.borrow().values().filter(|i| i.borrow().admin).cloned().collect()
    }

    /// Returns list of all players which are banned
    /// `getBanned()`
    pub fn get_banned(&self) -> Vec<Rc<RefCell<PlayerInfo>>> {
        self.player_info.borrow().values().filter(|i| i.borrow().banned).cloned().collect()
    }

    /// Returns all banned IPs. This does not include the IPs of ID-banned players.
    /// `getBannedIPs()`
    pub fn get_banned_ips(&self) -> Seq<String> {
        self.banned_ips.borrow().clone()
    }

    /// Makes a player an admin.
    /// @return whether this player was already an admin.
    /// `adminPlayer(String id, String usid)`
    pub fn admin_player(&self, id: &str, usid: &str) -> bool {
        let info = self.get_create_info(id);

        let was_admin = info.borrow().admin;

        info.borrow_mut().admin_usid = Some(usid.to_string());
        info.borrow_mut().admin = true;
        self.save();

        was_admin
    }

    /// Makes a player no longer an admin.
    /// @return whether this player was an admin in the first place.
    /// `unAdminPlayer(String id)`
    pub fn un_admin_player(&self, id: &str) -> bool {
        let info = self.get_create_info(id);

        if !info.borrow().admin {
            return false;
        }

        info.borrow_mut().admin = false;
        self.save();

        true
    }

    /// `isWhitelistEnabled()`
    pub fn is_whitelist_enabled(&self) -> bool {
        Config::whitelist().bool()
    }

    /// `isWhitelisted(String id, String usid)`
    pub fn is_whitelisted(&self, id: &str, usid: Option<&str>) -> bool {
        !self.is_whitelist_enabled() || self.whitelist.borrow().contains(&format!("{}{}", usid.unwrap_or("null"), id))
    }

    /// `whitelist(String id)`
    pub fn whitelist(&self, id: &str) -> bool {
        let info = self.get_create_info(id);
        let key = format!("{}{}", info.borrow().admin_usid.as_deref().unwrap_or("null"), id);
        if self.whitelist.borrow().contains(&key) {
            return false;
        }
        self.whitelist.borrow_mut().add(key);
        self.save();
        true
    }

    /// `unwhitelist(String id)`
    pub fn unwhitelist(&self, id: &str) -> bool {
        let info = self.get_create_info(id);
        let key = format!("{}{}", info.borrow().admin_usid.as_deref().unwrap_or("null"), id);
        if self.whitelist.borrow().contains(&key) {
            self.whitelist.borrow_mut().remove_value(&key);
            self.save();
            return true;
        }
        false
    }

    /// `isIPBanned(String ip)`
    pub fn is_ip_banned(&self, ip: &str) -> bool {
        // PORT-INCOMPLETE: `(steam && ip.startsWith("steam") && SteamAdmin.isBanned(ip))`
        self.banned_ips.borrow().contains(&ip.to_string()) || self.find_by_ip(ip).is_some_and(|i| i.borrow().banned)
    }

    /// `isIDBanned(String uuid)`
    pub fn is_id_banned(&self, uuid: &str) -> bool {
        self.get_create_info(uuid).borrow().banned
    }

    /// `isNameBanned(String name)`
    pub fn is_name_banned(&self, name: &str) -> bool {
        let names = self.banned_names.borrow();
        !names.is_empty() && names.iter().any(|(_, p)| p.matcher(name).find())
    }

    /// `isAdmin(String id, String usid)`
    pub fn is_admin(&self, id: &str, usid: &str) -> bool {
        let info = self.get_create_info(id);
        let info = info.borrow();
        info.admin && info.admin_usid.as_deref() == Some(usid)
    }

    /// Finds player info by IP, UUID and name.
    /// `findByName(String name)`
    pub fn find_by_name(&self, name: &str) -> Vec<Rc<RefCell<PlayerInfo>>> {
        let mut result: Vec<Rc<RefCell<PlayerInfo>>> = Vec::new();

        for info in self.player_info.borrow().values() {
            let i = info.borrow();
            if i.last_name.eq_ignore_ascii_case(name)
                || i.names.contains(&name.to_string())
                || Strings::strip_colors(&Strings::strip_colors(&i.last_name)) == name
                || i.ips.contains(&name.to_string())
                || i.id == name
            {
                if !result.iter().any(|r| Rc::ptr_eq(r, info)) {
                    result.push(info.clone());
                }
            }
        }

        result
    }

    /// Finds by name, using contains().
    /// `searchNames(String name)`
    pub fn search_names(&self, name: &str) -> Vec<Rc<RefCell<PlayerInfo>>> {
        let mut result: Vec<Rc<RefCell<PlayerInfo>>> = Vec::new();

        for info in self.player_info.borrow().values() {
            let found = info
                .borrow()
                .names
                .contains_by(|n| n.to_lowercase().contains(&name.to_lowercase()) || Strings::strip_colors(n).trim().to_lowercase().contains(name));
            if found && !result.iter().any(|r| Rc::ptr_eq(r, info)) {
                result.push(info.clone());
            }
        }

        result
    }

    /// `findByIPs(String ip)`
    pub fn find_by_ips(&self, ip: &str) -> Vec<Rc<RefCell<PlayerInfo>>> {
        self.player_info.borrow().values().filter(|i| i.borrow().ips.contains(&ip.to_string())).cloned().collect()
    }

    /// `getInfo(String id)`
    pub fn get_info(&self, id: &str) -> Rc<RefCell<PlayerInfo>> {
        self.get_create_info(id)
    }

    /// `getInfoOptional(String id)`
    pub fn get_info_optional(&self, id: &str) -> Option<Rc<RefCell<PlayerInfo>>> {
        self.player_info.borrow().get(&id.to_string()).cloned()
    }

    /// `findByIP(String ip)`
    pub fn find_by_ip(&self, ip: &str) -> Option<Rc<RefCell<PlayerInfo>>> {
        self.player_info.borrow().values().find(|i| i.borrow().ips.contains(&ip.to_string())).cloned()
    }

    /// `getWhitelisted()`
    pub fn get_whitelisted(&self) -> Vec<Rc<RefCell<PlayerInfo>>> {
        self.player_info.borrow().values().filter(|p| self.is_whitelisted(&p.borrow().id, p.borrow().admin_usid.as_deref())).cloned().collect()
    }

    /// `getCreateInfo(String id)`
    fn get_create_info(&self, id: &str) -> Rc<RefCell<PlayerInfo>> {
        if let Some(i) = self.player_info.borrow().get(&id.to_string()) {
            return i.clone();
        }
        let info = Rc::new(RefCell::new(PlayerInfo::with_id(id)));
        self.player_info.borrow_mut().put(id.to_string(), info.clone());
        self.save();
        info
    }

    /// `save()`
    pub fn save(&self) {
        self.modified.set(true);
    }

    /// `forceSave()`
    pub fn force_save(&self) {
        if self.modified.get() && self.loaded.get() {
            let s = Core::settings();

            let mut players = DynMap::new(&reflect::OBJECT_MAP);
            for (k, v) in self.player_info.borrow().entries() {
                players.put(Value::str(k), v.borrow().to_value());
            }
            s.put_json("player-data", &Value::obj(players));

            let mut kicks = DynMap::new(&reflect::OBJECT_MAP);
            for (k, v) in self.kicked_ips.borrow().entries() {
                kicks.put(Value::str(k), Value::Long(*v));
            }
            s.put_json("ip-kicks", &Value::obj(kicks));

            let strings = |seq: &Seq<String>| DynList::with_items(&reflect::SEQ, seq.iter().map(|x| Value::str(x)).collect());
            s.put_json_typed("ip-bans", Some(&reflect::STRING), &strings(&self.banned_ips.borrow()));
            s.put_json_typed("whitelist-ids", Some(&reflect::STRING), &strings(&self.whitelist.borrow()));
            s.put_json_typed("banned-subnets", Some(&reflect::STRING), &strings(&self.subnet_bans.borrow()));
            let names = DynList::with_items(&reflect::SEQ, self.banned_names.borrow().iter().map(|(p, _)| Value::str(p)).collect());
            s.put_json_typed("banned-names", Some(&reflect::STRING), &names);
            self.modified.set(false);
        }
    }

    /// `load()`
    fn load(&self) {
        self.loaded.set(true);
        let s = Core::settings();
        // load default data
        let players = s.get_json("player-data", Some(&reflect::OBJECT_MAP), || DynMap::new_value(&reflect::OBJECT_MAP));
        if let Value::Obj(o) = &players {
            if let Some(m) = o.borrow().downcast_ref::<DynMap>() {
                let mut info = self.player_info.borrow_mut();
                for (k, v) in &m.entries {
                    if let Value::Str(k) = k {
                        info.put(k.to_string(), Rc::new(RefCell::new(PlayerInfo::from_value(v))));
                    }
                }
            }
        }
        let kicks = s.get_json("ip-kicks", Some(&reflect::OBJECT_MAP), || DynMap::new_value(&reflect::OBJECT_MAP));
        if let Value::Obj(o) = &kicks {
            if let Some(m) = o.borrow().downcast_ref::<DynMap>() {
                let mut kicked = self.kicked_ips.borrow_mut();
                for (k, v) in &m.entries {
                    if let (Value::Str(k), Value::Long(v)) = (k, v) {
                        kicked.put(k.to_string(), *v);
                    }
                }
            }
        }
        let mut read_seq = |key: &str| -> Vec<String> {
            let v = s.get_json_typed(key, Some(&reflect::SEQ), Some(&reflect::STRING), || DynList::new_value(&reflect::SEQ));
            match &v {
                Value::Obj(o) => o.borrow().downcast_ref::<DynList>().map_or(Vec::new(), |l| l.items.iter().filter_map(|x| if let Value::Str(s) = x { Some(s.to_string()) } else { None }).collect()),
                _ => Vec::new(),
            }
        };
        *self.banned_ips.borrow_mut() = Seq::from(read_seq("ip-bans"));
        *self.whitelist.borrow_mut() = Seq::from(read_seq("whitelist-ids"));
        *self.subnet_bans.borrow_mut() = Seq::from(read_seq("banned-subnets"));

        for regex in read_seq("banned-names") {
            if let Ok(re) = arc_core::rt::throwable::try_catch(|| arc_core::rt::jregex::Pattern::compile(&format!("(?i){regex}"))) {
                self.banned_names.borrow_mut().push((regex, re));
            }
        }
    }
}

impl Default for Administration {
    fn default() -> Self {
        Self::new()
    }
}

#[allow(dead_code)]
fn _unused(_: &dyn Unitc) {}
