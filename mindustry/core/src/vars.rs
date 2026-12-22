// port of: Mindustry-160.8/core/src/mindustry/Vars.java


//! Global game state: constants, settings and the game's subsystems.
//!
//! Port notes (PORTING.md, core conventions): `final` constants are `Vars::name` (Java names); mutable statics are
//! accessors `Vars::headless()` / `Vars::set_headless(v)`; subsystems are `Vars::content()` etc., set once at startup
//! (`Vars::set_content(..)` leaks the new instance: Java replaces the reference, the old object is never used again).

use arc_core::graphics::color::Color;
use arc_core::rt::global::Global;

use crate::core::content_loader::ContentLoader;
use crate::ctype::content_type::ContentType;
use crate::world::meta::env::Env;

pub struct Vars;

macro_rules! statics {
    ($($(#[$m:meta])* $name:ident, $setter:ident : $ty:ty = $init:expr;)*) => {
        struct VarsData {
            $($name: $ty,)*
            content: Option<&'static ContentLoader>,
            world: Option<&'static crate::core::world::World>,
            collisions: Option<&'static crate::entities::entity_collisions::EntityCollisions>,
            net: Option<&'static mut crate::net::net::Net>,
            player: Option<std::rc::Rc<dyn crate::gen_::Playerc>>,
            empty_tile: Option<std::rc::Rc<crate::world::tile::Tile>>,
            state: Option<&'static mut crate::core::game_state::GameState>,
            indexer: Option<&'static crate::ai::block_indexer::BlockIndexer>,
            spawner: Option<&'static crate::ai::wave_spawner::WaveSpawner>,
            pathfinder: Option<&'static crate::ai::pathfinder::Pathfinder>,
            fog_control: Option<&'static crate::game::fog_control::FogControl>,
            control_path: Option<&'static crate::ai::control_pathfinder::ControlPathfinder>,
            universe: Option<&'static crate::game::universe::Universe>,
            logic: Option<&'static crate::core::logic::Logic>,
            maps: Option<&'static crate::maps::maps::Maps>,
            control: Option<std::rc::Rc<crate::core::control::Control>>,
            platform: Option<std::rc::Rc<dyn crate::core::platform::Platform>>,
            schematics: Option<&'static crate::game::schematics::Schematics>,
            net_server_admins: Option<&'static crate::net::administration::Administration>,
            net_server: Option<&'static crate::core::net_server::NetServer>,
            net_client: Option<&'static crate::core::net_client::NetClient>,
            bases: Option<&'static crate::ai::base_registry::BaseRegistry>,
            waves: Option<&'static mut crate::game::waves::Waves>,
            logic_vars: Option<&'static crate::logic::global_vars::GlobalVars>,
            editor: Option<&'static crate::editor::map_editor::MapEditor>,
        }

        static DATA: Global<VarsData> = Global::lazy(|| VarsData { $($name: $init,)* content: None, world: None, collisions: None, net: None, player: None, empty_tile: None, state: None, indexer: None, spawner: None, pathfinder: None, fog_control: None, control_path: None, universe: None, logic: None, maps: None, control: None, platform: None, schematics: None, net_server_admins: None, net_server: None, net_client: None, bases: None, waves: None, logic_vars: None, editor: None });

        #[allow(clippy::all)]
        impl Vars {
            $(
                $(#[$m])*
                pub fn $name() -> $ty {
                    DATA.get().$name.clone()
                }

                pub fn $setter(value: $ty) {
                    DATA.get().$name = value;
                }
            )*
        }
    };
}

statics! {
    /// Whether the game failed to launch last time.
    failed_to_launch, set_failed_to_launch: bool = false;
    /// `locales`: the available locales (their `toString()`, `fr_FR` style).
    locales, set_locales: Vec<String> = Vec::new();
    /// Whether to load locales.
    load_locales, set_load_locales: bool = true;
    /// Whether the logger is loaded.
    loaded_logger, set_loaded_logger: bool = false;
    /// Whether the logger is loaded.
    loaded_file_logger, set_loaded_file_logger: bool = false;
    /// Name of current Steam player.
    steam_player_name, set_steam_player_name: String = String::from("");
    /// If true, a button to view sector submission threads is shown.
    show_sector_submissions, set_show_sector_submissions: bool = false;
    /// If true, the BE server list is always used.
    force_be_servers, set_force_be_servers: bool = false;
    /// If true, mod code and scripts do not run. For internal testing only. This WILL break mods if enabled.
    skip_mod_code, set_skip_mod_code: bool = false;
    /// macbook screen notch height
    mac_notch_height, set_mac_notch_height: f32 = 32.0;
    /// for map generator dialog
    update_editor_on_change, set_update_editor_on_change: bool = false;
    /// Maximum delta time. If the actual delta time (*60) between frames is higher than this number, the game will start to slow down.
    max_delta_client, set_max_delta_client: f32 = 4.0;
    /// Maximum delta time. If the actual delta time (*60) between frames is higher than this number, the game will start to slow down.
    max_delta_server, set_max_delta_server: f32 = 4.0;
    /// whether the graphical game client has loaded
    client_loaded, set_client_loaded: bool = false;
    /// whether the serpulo campaign sectors were remapped (older save)
    had_serpulo_remaps, set_had_serpulo_remaps: bool = false;
    /// max GL texture size
    max_texture_size, set_max_texture_size: i32 = 2048;
    /// Maximum schematic size.
    max_schematic_size, set_max_schematic_size: i32 = 64;
    /// Whether to show sector info upon landing.
    show_sector_land_info, set_show_sector_land_info: bool = true;
    /// Whether to check for memory use before taking screenshots.
    check_screenshot_memory, set_check_screenshot_memory: bool = true;
    /// Whether to prompt the user to confirm exiting.
    confirm_exit, set_confirm_exit: bool = true;
    /// if true, UI is not drawn
    disable_ui, set_disable_ui: bool = false;
    /// if true, most autosaving is disabled. internal use only!
    disable_save, set_disable_save: bool = false;
    /// if true, game is set up in mobile mode, even on desktop. used for debugging
    test_mobile, set_test_mobile: bool = false;
    /// whether the game is running on a mobile device
    mobile, set_mobile: bool = false;
    /// whether the game is running on an iOS device
    ios, set_ios: bool = false;
    /// whether the game is running on an Android device
    android, set_android: bool = false;
    /// whether the game is running on a headless server
    headless, set_headless: bool = false;
    /// whether steam is enabled for this game
    steam, set_steam: bool = false;
    /// `tree`: handles files in a modded context.
    tree, set_tree: std::rc::Rc<crate::core::file_tree::FileTree> = std::rc::Rc::new(crate::core::file_tree::FileTree::new());
    data_directory_opt, set_data_directory: Option<arc_core::files::fi::Fi> = None;
    screenshot_directory_opt, set_screenshot_directory: Option<arc_core::files::fi::Fi> = None;
    custom_map_directory_opt, set_custom_map_directory: Option<arc_core::files::fi::Fi> = None;
    map_preview_directory_opt, set_map_preview_directory: Option<arc_core::files::fi::Fi> = None;
    asset_cache_directory_opt, set_asset_cache_directory: Option<arc_core::files::fi::Fi> = None;
    /// `ui` (null on a headless launch)
    ui_opt, set_ui: Option<std::rc::Rc<crate::core::ui::UI>> = None;
    /// the game service (achievements, stats); the default implementation does nothing
    service_opt, set_service: Option<std::rc::Rc<crate::service::game_service::GameService>> = None;
    /// `becontrol`
    becontrol_opt, set_becontrol: Option<std::rc::Rc<crate::net::be_control::BeControl>> = None;
    /// `mods`
    mods_opt, set_mods: Option<std::rc::Rc<crate::mod_::mods::Mods>> = None;
    /// `renderer` (null on a headless launch)
    renderer_opt, set_renderer: Option<std::rc::Rc<crate::core::renderer::Renderer>> = None;
    /// `unitPhysics` (replaced by the process of `AsyncCore()`)
    unit_physics, set_unit_physics: std::rc::Rc<crate::async_::physics_process::PhysicsProcess> = std::rc::Rc::new(crate::async_::physics_process::PhysicsProcess::new());
    /// `avoidance`
    avoidance_opt, set_avoidance: Option<std::rc::Rc<crate::async_::avoidance_process::AvoidanceProcess>> = None;
    /// `asyncCore`
    async_core_opt, set_async_core: Option<std::rc::Rc<crate::async_::async_core::AsyncCore>> = None;
    /// `assetCache`
    asset_cache, set_asset_cache: std::rc::Rc<crate::mod_::data_asset_cache::DataAssetCache> = std::rc::Rc::new(crate::mod_::data_asset_cache::DataAssetCache::new());
    tmp_directory_opt, set_tmp_directory: Option<arc_core::files::fi::Fi> = None;
    save_directory_opt, set_save_directory: Option<arc_core::files::fi::Fi> = None;
    mod_directory_opt, set_mod_directory: Option<arc_core::files::fi::Fi> = None;
    schematic_directory_opt, set_schematic_directory: Option<arc_core::files::fi::Fi> = None;
    bebuild_directory_opt, set_bebuild_directory: Option<arc_core::files::fi::Fi> = None;
    launch_id_file_opt, set_launch_id_file: Option<arc_core::files::fi::Fi> = None;
    server_cache_file_opt, set_server_cache_file: Option<arc_core::files::fi::Fi> = None;
    /// whether to clear sector saves when landing
    clear_sectors, set_clear_sectors: bool = false;
    /// whether any light rendering is enabled
    enable_light, set_enable_light: bool = true;
    /// Whether to draw shadows of blocks at map edges and static blocks.
    /// Do not change unless you know exactly what you are doing.
    enable_darkness, set_enable_darkness: bool = true;
    /// Whether to draw avoidance fields.
    debug_draw_avoidance, set_debug_draw_avoidance: bool = false;
    /// Whether the on-disk server file cache has been loaded.
    loaded_server_cache, set_loaded_server_cache: bool = false;
    /// Whether the server list has been fetched from Github.
    fetched_servers, set_fetched_servers: bool = false;
    /// the community servers (`JoinDialog` statics: `defaultServers`, `cachedServers`)
    default_servers, set_default_servers: Vec<std::rc::Rc<crate::net::server_group::ServerGroup>> = Vec::new();
    cached_servers, set_cached_servers: Vec<std::rc::Rc<crate::net::server_group::ServerGroup>> = Vec::new();
    /// path to the java executable
    java_path, set_java_path: String = String::new();
}

#[allow(non_upper_case_globals)]
impl Vars {
    /// Default accessible content types used for player-selectable icons.
    pub const defaultContentIcons: &[ContentType] =
        &[ContentType::item, ContentType::liquid, ContentType::block, ContentType::unit, ContentType::status];
    /// Min game version for all mods.
    pub const minModGameVersion: i32 = 136;
    /// Min game version for java mods specifically - this is higher, as Java mods have more breaking changes.
    pub const minJavaModGameVersion: i32 = 154;
    /// Default rule environment.
    pub const defaultEnv: i32 = Env::terrestrial | Env::spores | Env::groundOil | Env::groundWater | Env::oxygen;
    /// Wall darkness radius.
    pub const darkRadius: i32 = 4;
    /// Maximum extra padding around deployment schematics.
    pub const maxLoadoutSchematicPad: i32 = 5;
    /// All schematic base64 starts with this string.
    pub const schematicBaseStart: &str = "bXNjaA";
    /// IO buffer size.
    pub const bufferSize: i32 = 8192;
    /// main application name, capitalized
    pub const appName: &str = "Mindustry";
    /// Github API URL.
    pub const ghApi: &str = "https://api.github.com";
    /// URL for discord invite.
    pub const discordURL: &str = "https://discord.gg/mindustry";
    /// Link to the wiki's modding guide.
    pub const modGuideURL: &str = "https://mindustrygame.github.io/wiki/modding/1-modding/";
    /// Link to the wiki's patch guide.
    pub const patchesGuideURL: &str = "https://mindustrygame.github.io/wiki/datapatches/";
    /// URLs to the JSON file containing all the BE servers. Only queried in BE.
    pub const serverJsonBeURLs: &[&str] = &["https://raw.githubusercontent.com/Anuken/MindustryServerList/master/servers_be.json", "https://cdn.jsdelivr.net/gh/anuken/mindustryserverlist/servers_be.json"];
    /// URLs to the JSON file containing all the stable servers.
    pub const serverJsonURLs: &[&str] = &["https://raw.githubusercontent.com/Anuken/MindustryServerList/master/servers_v8.json", "https://cdn.jsdelivr.net/gh/anuken/mindustryserverlist/servers_v8.json"];
    /// URLs to the JSON files containing the list of mods.
    pub const modJsonURLs: &[&str] = &["https://raw.githubusercontent.com/Anuken/MindustryMods/master/mods.json", "https://cdn.jsdelivr.net/gh/anuken/mindustrymods/mods.json"];
    /// URLs to the JSON file containing players banned from Steam.
    pub const steamBansURLs: &[&str] = &["https://raw.githubusercontent.com/Anuken/MindustrySteamBans/master/data.json", "https://cdn.jsdelivr.net/gh/anuken/mindustrysteambans/data.json"];
    /// URL of the github issue report template.
    pub const reportIssueURL: &str = "https://github.com/Anuken/Mindustry/issues/new?labels=bug&template=bug_report.md";
    /// maximum openGL errors logged
    pub const maxGlErrors: i32 = 100;
    /// maximum size of any block, do not change unless you know what you're doing
    pub const maxBlockSize: i32 = 16;
    /// maximum distance between mine and core that supports automatic transferring
    pub const mineTransferRange: f32 = 220.0;
    /// maximum number of preview plans for remote players
    pub const maxPlayerPreviewPlans: i32 = 1000;
    /// max chat message length
    pub const maxTextLength: i32 = 150;
    /// max length of ping marker text
    pub const maxPingTextLength: i32 = 40;
    /// max player name length in bytes
    pub const maxNameLength: i32 = 40;
    /// displayed item size when ingame.
    pub const itemSize: f32 = 5.0;
    /// units outside this bound will die instantly
    pub const finalWorldBounds: f32 = 250.0;
    /// default range for building
    pub const buildingRange: f32 = 220.0;
    /// scaling for unit circle collider radius, based on hitbox size
    pub const unitCollisionRadiusScale: f32 = 0.6;
    /// range for moving items
    pub const itemTransferRange: f32 = 220.0;
    /// range for moving items for logic units
    pub const logicItemTransferRange: f32 = 45.0;
    /// duration of time between turns in ticks
    pub const turnDuration: f32 = 2.0 * arc_core::util::time::toMinutes;
    /// chance of an invasion per turn, 1 = 100%
    pub const baseInvasionChance: f32 = 1.0 / 100.0;
    /// how many minutes have to pass before invasions in a *captured* sector start
    pub const invasionGracePeriod: f32 = 20.0;
    /// min armor fraction damage; e.g. 0.05 = at least 5% damage
    pub const minArmorDamage: f32 = 0.1;
    /// size of tiles in units
    pub const tilesize: i32 = 8;
    /// size of one tile payload (^2)
    pub const tilePayload: f32 = (Vars::tilesize as f32) * (Vars::tilesize as f32);
    /// icon sizes for UI
    pub const iconXLarge: f32 = 8.0*6.0;
    /// icon sizes for UI
    pub const iconLarge: f32 = 8.0*5.0;
    /// icon sizes for UI
    pub const iconMed: f32 = 8.0*4.0;
    /// icon sizes for UI
    pub const iconSmall: f32 = 8.0*3.0;
    /// Icons available to the user for customization in certain dialogs.
    pub const accessibleIcons: &[&str] = &["effect", "power", "logic", "units", "liquid", "production", "defense", "turret", "distribution", "crafting",
    "settings", "cancel", "zoom", "ok", "star", "home", "pencil", "up", "down", "left", "right",
    "hammer", "warning", "tree", "admin", "map", "modePvp", "terrain",
    "modeSurvival", "commandRally", "commandAttack"];
    /// maximum TCP packet size
    pub const maxTcpSize: i32 = 1100;
    /// default server port
    pub const port: i32 = 6567;
    /// multicast discovery port.
    pub const multicastPort: i32 = 20151;
    /// Maximum char length of mod subtitles in browser/viewer.
    pub const maxModSubtitleLength: i32 = 40;
    /// multicast group for discovery.
    pub const multicastGroup: &str = "227.2.7.7";
    /// map file extension
    pub const mapExtension: &str = "msav";
    /// save file extension
    pub const saveExtension: &str = "msav";
    /// schematic file extension
    pub const schematicExtension: &str = "msch";
    /// all choosable player colors in join/host dialog
    /// `maxDeltaClient`
    pub const maxDeltaClient: f32 = 4.0;
    /// `maxDeltaServer`
    pub const maxDeltaServer: f32 = 4.0;
    pub const playerColors: [Color; 16] = [
        Color::from_rgba8888(0x82759affu32 as i32),
        Color::from_rgba8888(0xc0c1c5ffu32 as i32),
        Color::from_rgba8888(0xffffffffu32 as i32),
        Color::from_rgba8888(0x7d2953ffu32 as i32),
        Color::from_rgba8888(0xff074effu32 as i32),
        Color::from_rgba8888(0xff072affu32 as i32),
        Color::from_rgba8888(0xff76a6ffu32 as i32),
        Color::from_rgba8888(0xa95238ffu32 as i32),
        Color::from_rgba8888(0xffa108ffu32 as i32),
        Color::from_rgba8888(0xfeeb2cffu32 as i32),
        Color::from_rgba8888(0xffcaa8ffu32 as i32),
        Color::from_rgba8888(0x008551ffu32 as i32),
        Color::from_rgba8888(0x00e339ffu32 as i32),
        Color::from_rgba8888(0x423c7bffu32 as i32),
        Color::from_rgba8888(0x4b5ef1ffu32 as i32),
        Color::from_rgba8888(0x2cabfeffu32 as i32),
    ];

    /// `content`
    pub fn content() -> &'static ContentLoader {
        DATA.get().content.unwrap_or_else(|| panic!("NullPointerException: Vars.content is null"))
    }

    /// `content` (nullable)
    pub fn content_opt() -> Option<&'static ContentLoader> {
        DATA.get().content
    }

    /// `content = value`
    pub fn set_content(value: ContentLoader) {
        DATA.get().content = Some(Box::leak(Box::new(value)));
    }

    /// `state`
    #[allow(clippy::mut_from_ref)]
    pub fn state() -> &'static mut crate::core::game_state::GameState {
        Self::state_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.state is null"))
    }

    /// `state` (nullable: `Vars.state == null` before `Vars.init()`)
    pub fn state_opt() -> Option<&'static mut crate::core::game_state::GameState> {
        // the game state is a Java static object shared by everything, mutated in place
        DATA.get().state.as_deref_mut()
    }

    /// `state = value`
    pub fn set_state(value: crate::core::game_state::GameState) {
        DATA.get().state = Some(Box::leak(Box::new(value)));
    }

    /// `world`
    pub fn world() -> &'static crate::core::world::World {
        DATA.get().world.unwrap_or_else(|| panic!("NullPointerException: Vars.world is null"))
    }

    /// `world` (nullable)
    pub fn world_opt() -> Option<&'static crate::core::world::World> {
        DATA.get().world
    }

    /// `world = value`
    pub fn set_world(value: crate::core::world::World) {
        DATA.get().world = Some(Box::leak(Box::new(value)));
    }

    /// `collisions`
    pub fn collisions() -> &'static crate::entities::entity_collisions::EntityCollisions {
        DATA.get().collisions.unwrap_or_else(|| panic!("NullPointerException: Vars.collisions is null"))
    }

    /// `collisions = value`
    pub fn set_collisions(value: crate::entities::entity_collisions::EntityCollisions) {
        DATA.get().collisions = Some(Box::leak(Box::new(value)));
    }

    /// `player` (null on a headless server)
    pub fn player_opt() -> Option<std::rc::Rc<dyn crate::gen_::Playerc>> {
        DATA.get().player.clone()
    }

    /// `player` (NullPointerException when unset)
    pub fn player() -> std::rc::Rc<dyn crate::gen_::Playerc> {
        Self::player_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.player is null"))
    }

    /// `player = value`
    pub fn set_player(value: Option<std::rc::Rc<dyn crate::gen_::Playerc>>) {
        DATA.get().player = value;
    }

    /// `net`
    #[allow(clippy::mut_from_ref)]
    pub fn net() -> &'static mut crate::net::net::Net {
        Self::net_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.net is null"))
    }

    /// `net` (nullable)
    pub fn net_opt() -> Option<&'static mut crate::net::net::Net> {
        DATA.get().net.as_deref_mut()
    }

    /// `net = value`
    pub fn set_net(value: crate::net::net::Net) {
        DATA.get().net = Some(Box::leak(Box::new(value)));
    }

    /// `emptyTile`: the tile of buildings that are not in the world (payloads), created by `Vars.init()`.
    pub fn empty_tile() -> Option<std::rc::Rc<crate::world::tile::Tile>> {
        DATA.get().empty_tile.clone()
    }

    /// `emptyTile = value`
    pub fn set_empty_tile(value: Option<std::rc::Rc<crate::world::tile::Tile>>) {
        DATA.get().empty_tile = value;
    }


    /// `waves`
    #[allow(clippy::mut_from_ref)]
    pub fn waves() -> &'static mut crate::game::waves::Waves {
        DATA.get().waves.as_deref_mut().unwrap_or_else(|| panic!("NullPointerException: Vars.waves is null"))
    }

    /// `waves = value`
    pub fn set_waves(value: crate::game::waves::Waves) {
        DATA.get().waves = Some(Box::leak(Box::new(value)));
    }

    /// `dataDirectory`
    pub fn data_directory() -> arc_core::files::fi::Fi {
        Self::data_directory_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.dataDirectory is null"))
    }

    /// `screenshotDirectory`
    pub fn screenshot_directory() -> arc_core::files::fi::Fi {
        Self::screenshot_directory_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.screenshotDirectory is null"))
    }

    /// `customMapDirectory`
    pub fn custom_map_directory() -> arc_core::files::fi::Fi {
        Self::custom_map_directory_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.customMapDirectory is null"))
    }

    /// `mapPreviewDirectory`
    pub fn map_preview_directory() -> arc_core::files::fi::Fi {
        Self::map_preview_directory_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.mapPreviewDirectory is null"))
    }

    /// `assetCacheDirectory`
    pub fn asset_cache_directory() -> arc_core::files::fi::Fi {
        Self::asset_cache_directory_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.assetCacheDirectory is null"))
    }

    /// `tmpDirectory`
    pub fn tmp_directory() -> arc_core::files::fi::Fi {
        Self::tmp_directory_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.tmpDirectory is null"))
    }

    /// `saveDirectory`
    pub fn save_directory() -> arc_core::files::fi::Fi {
        Self::save_directory_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.saveDirectory is null"))
    }

    /// `modDirectory`
    pub fn mod_directory() -> arc_core::files::fi::Fi {
        Self::mod_directory_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.modDirectory is null"))
    }

    /// `schematicDirectory`
    pub fn schematic_directory() -> arc_core::files::fi::Fi {
        Self::schematic_directory_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.schematicDirectory is null"))
    }

    /// `bebuildDirectory`
    pub fn bebuild_directory() -> arc_core::files::fi::Fi {
        Self::bebuild_directory_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.bebuildDirectory is null"))
    }

    /// `launchIDFile`
    pub fn launch_id_file() -> arc_core::files::fi::Fi {
        Self::launch_id_file_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.launchIDFile is null"))
    }

    /// `serverCacheFile`
    pub fn server_cache_file() -> arc_core::files::fi::Fi {
        Self::server_cache_file_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.serverCacheFile is null"))
    }

    /// `bases`
    pub fn bases() -> &'static crate::ai::base_registry::BaseRegistry {
        DATA.get().bases.unwrap_or_else(|| panic!("NullPointerException: Vars.bases is null"))
    }

    /// `bases.load()`: the registry is loaded before it is shared
    pub fn load_bases() {
        let mut bases = crate::ai::base_registry::BaseRegistry::new();
        bases.load();
        Self::set_bases(bases);
    }

    /// `bases = value`
    pub fn set_bases(value: crate::ai::base_registry::BaseRegistry) {
        DATA.get().bases = Some(Box::leak(Box::new(value)));
    }

    /// `avoidance`
    pub fn avoidance() -> std::rc::Rc<crate::async_::avoidance_process::AvoidanceProcess> {
        Self::avoidance_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.avoidance is null"))
    }

    /// `asyncCore`
    pub fn async_core() -> std::rc::Rc<crate::async_::async_core::AsyncCore> {
        Self::async_core_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.asyncCore is null"))
    }

    /// `netServer`
    pub fn net_server() -> &'static crate::core::net_server::NetServer {
        DATA.get().net_server.unwrap_or_else(|| panic!("NullPointerException: Vars.netServer is null"))
    }

    /// `netServer` (nullable)
    pub fn net_server_opt() -> Option<&'static crate::core::net_server::NetServer> {
        DATA.get().net_server
    }

    /// `netServer = value`
    pub fn set_net_server(value: crate::core::net_server::NetServer) {
        DATA.get().net_server = Some(Box::leak(Box::new(value)));
    }

    /// `netClient`
    pub fn net_client() -> &'static crate::core::net_client::NetClient {
        DATA.get().net_client.unwrap_or_else(|| panic!("NullPointerException: Vars.netClient is null"))
    }

    /// `netClient` (nullable)
    pub fn net_client_opt() -> Option<&'static crate::core::net_client::NetClient> {
        DATA.get().net_client
    }

    /// `netClient = value`
    pub fn set_net_client(value: crate::core::net_client::NetClient) {
        DATA.get().net_client = Some(Box::leak(Box::new(value)));
    }

    /// `netServer.admins`
    pub fn net_server_admins() -> &'static crate::net::administration::Administration {
        DATA.get().net_server_admins.unwrap_or_else(|| panic!("NullPointerException: Vars.netServer is null"))
    }

    /// `netServer.admins = value`
    pub fn set_net_server_admins(value: crate::net::administration::Administration) {
        DATA.get().net_server_admins = Some(Box::leak(Box::new(value)));
    }

    /// `maps`
    pub fn maps() -> &'static crate::maps::maps::Maps {
        DATA.get().maps.unwrap_or_else(|| panic!("NullPointerException: Vars.maps is null"))
    }

    /// `maps` (nullable)
    pub fn maps_opt() -> Option<&'static crate::maps::maps::Maps> {
        DATA.get().maps
    }

    /// `maps = value`
    pub fn set_maps(value: crate::maps::maps::Maps) {
        DATA.get().maps = Some(Box::leak(Box::new(value)));
    }

    /// `logic`
    pub fn logic() -> &'static crate::core::logic::Logic {
        DATA.get().logic.unwrap_or_else(|| panic!("NullPointerException: Vars.logic is null"))
    }

    /// `logic = value`
    pub fn set_logic(value: crate::core::logic::Logic) {
        DATA.get().logic = Some(Box::leak(Box::new(value)));
    }

    /// `platform` (defaults to `new Platform(){}`)
    pub fn platform() -> std::rc::Rc<dyn crate::core::platform::Platform> {
        DATA.get().platform.clone().unwrap_or_else(|| std::rc::Rc::new(crate::core::platform::DefaultPlatform))
    }

    /// `platform = value`
    pub fn set_platform(value: std::rc::Rc<dyn crate::core::platform::Platform>) {
        DATA.get().platform = Some(value);
    }

    /// `control`
    pub fn control() -> std::rc::Rc<crate::core::control::Control> {
        DATA.get().control.clone().unwrap_or_else(|| panic!("NullPointerException: Vars.control is null"))
    }

    /// `control` (nullable)
    pub fn control_opt() -> Option<std::rc::Rc<crate::core::control::Control>> {
        DATA.get().control.clone()
    }

    /// `control = value`
    pub fn set_control(value: std::rc::Rc<crate::core::control::Control>) {
        DATA.get().control = Some(value);
    }

    /// `schematics`
    pub fn schematics() -> &'static crate::game::schematics::Schematics {
        DATA.get().schematics.unwrap_or_else(|| panic!("NullPointerException: Vars.schematics is null"))
    }

    /// `schematics` (nullable)
    pub fn schematics_opt() -> Option<&'static crate::game::schematics::Schematics> {
        DATA.get().schematics
    }

    /// `schematics = value`
    pub fn set_schematics(value: crate::game::schematics::Schematics) {
        DATA.get().schematics = Some(Box::leak(Box::new(value)));
    }

    /// `editor`
    pub fn editor() -> &'static crate::editor::map_editor::MapEditor {
        // created on first use: Java creates it in `Vars.init()`, where `Blocks.stone` is still null (the editor resets it in `beginEdit`)
        if Self::editor_opt().is_none() {
            Self::set_editor(crate::editor::map_editor::MapEditor::new());
        }
        Self::editor_opt().unwrap()
    }

    /// `editor` (nullable)
    pub fn editor_opt() -> Option<&'static crate::editor::map_editor::MapEditor> {
        DATA.get().editor
    }

    /// `editor = value`
    pub fn set_editor(value: crate::editor::map_editor::MapEditor) {
        DATA.get().editor = Some(Box::leak(Box::new(value)));
    }

    /// `universe`
    pub fn universe() -> &'static crate::game::universe::Universe {
        DATA.get().universe.unwrap_or_else(|| panic!("NullPointerException: Vars.universe is null"))
    }

    /// `universe` (nullable)
    pub fn universe_opt() -> Option<&'static crate::game::universe::Universe> {
        DATA.get().universe
    }

    /// `universe = value`
    pub fn set_universe(value: crate::game::universe::Universe) {
        DATA.get().universe = Some(Box::leak(Box::new(value)));
    }

    /// `logicVars`
    pub fn logic_vars() -> &'static crate::logic::global_vars::GlobalVars {
        Self::logic_vars_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.logicVars is null"))
    }

    /// `logicVars` (nullable)
    pub fn logic_vars_opt() -> Option<&'static crate::logic::global_vars::GlobalVars> {
        DATA.get().logic_vars
    }

    /// `logicVars = value`
    pub fn set_logic_vars(value: crate::logic::global_vars::GlobalVars) {
        DATA.get().logic_vars = Some(Box::leak(Box::new(value)));
    }

    /// `indexer`
    pub fn indexer() -> &'static crate::ai::block_indexer::BlockIndexer {
        Self::indexer_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.indexer is null"))
    }

    /// `indexer` (nullable)
    pub fn indexer_opt() -> Option<&'static crate::ai::block_indexer::BlockIndexer> {
        DATA.get().indexer
    }

    /// `indexer = value`
    pub fn set_indexer(value: crate::ai::block_indexer::BlockIndexer) {
        DATA.get().indexer = Some(Box::leak(Box::new(value)));
    }

    /// `spawner`
    pub fn spawner() -> &'static crate::ai::wave_spawner::WaveSpawner {
        Self::spawner_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.spawner is null"))
    }

    /// `spawner` (nullable)
    pub fn spawner_opt() -> Option<&'static crate::ai::wave_spawner::WaveSpawner> {
        DATA.get().spawner
    }

    /// `spawner = value`
    pub fn set_spawner(value: crate::ai::wave_spawner::WaveSpawner) {
        DATA.get().spawner = Some(Box::leak(Box::new(value)));
    }

    /// `pathfinder`
    pub fn pathfinder() -> &'static crate::ai::pathfinder::Pathfinder {
        Self::pathfinder_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.pathfinder is null"))
    }

    /// `pathfinder` (nullable)
    pub fn pathfinder_opt() -> Option<&'static crate::ai::pathfinder::Pathfinder> {
        DATA.get().pathfinder
    }

    /// `controlPath`
    pub fn control_path() -> &'static crate::ai::control_pathfinder::ControlPathfinder {
        DATA.get().control_path.unwrap_or_else(|| panic!("NullPointerException: Vars.controlPath is null"))
    }

    /// `controlPath` (nullable)
    pub fn control_path_opt() -> Option<&'static crate::ai::control_pathfinder::ControlPathfinder> {
        DATA.get().control_path
    }

    /// `controlPath = value`
    pub fn set_control_path(value: crate::ai::control_pathfinder::ControlPathfinder) {
        DATA.get().control_path = Some(Box::leak(Box::new(value)));
    }

    /// `fogControl`
    pub fn fog_control() -> &'static crate::game::fog_control::FogControl {
        DATA.get().fog_control.unwrap_or_else(|| panic!("NullPointerException: Vars.fogControl is null"))
    }

    /// `fogControl = value`
    pub fn set_fog_control(value: crate::game::fog_control::FogControl) {
        DATA.get().fog_control = Some(Box::leak(Box::new(value)));
    }

    /// `pathfinder = value`
    pub fn set_pathfinder(value: crate::ai::pathfinder::Pathfinder) {
        DATA.get().pathfinder = Some(Box::leak(Box::new(value)));
    }

    /// `service`
    pub fn service() -> std::rc::Rc<crate::service::game_service::GameService> {
        if Self::service_opt().is_none() {
            Self::set_service(Some(crate::service::game_service::GameService::new()));
        }
        Self::service_opt().unwrap()
    }

    /// `becontrol`
    pub fn becontrol() -> std::rc::Rc<crate::net::be_control::BeControl> {
        Self::becontrol_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.becontrol is null"))
    }

    /// `mods`
    pub fn mods() -> std::rc::Rc<crate::mod_::mods::Mods> {
        Self::mods_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.mods is null"))
    }

    /// `ui`
    pub fn ui() -> std::rc::Rc<crate::core::ui::UI> {
        Self::ui_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.ui is null"))
    }

    /// `renderer`
    pub fn renderer() -> std::rc::Rc<crate::core::renderer::Renderer> {
        Self::renderer_opt().unwrap_or_else(|| panic!("NullPointerException: Vars.renderer is null"))
    }

    /// `checkLaunch()`
    pub fn check_launch() {
        use arc_core::core::Core;
        let settings = Core::settings();
        settings.set_app_name(Self::appName);
        let file = settings.get_data_directory().child("launchid.dat");
        Self::set_launch_id_file(Some(file.clone()));

        if file.exists() {
            Self::set_failed_to_launch(true);
        } else {
            Self::set_failed_to_launch(false);
            file.write_string("go away");
        }
    }

    /// Cleans up after a successful launch.
    /// `finishLaunch()`
    pub fn finish_launch() {
        use arc_core::core::Core;
        Core::settings().put("lastBuild", crate::core::version::Version::get().build);
        Core::settings().put("lastBuildString", crate::core::version::Version::build_string());

        if let Some(f) = Self::launch_id_file_opt() {
            f.delete();
        }
    }

    /// `loadLogger()`
    pub fn load_logger() {
        use arc_core::util::log::{Log, LogLevel};
        if Self::loaded_logger() {
            return;
        }

        let tags = ["[green][D][]", "[royal][I][]", "[yellow][W][]", "[scarlet][E][]", ""];
        let stags = ["&lc&fb[D]", "&lb&fb[I]", "&ly&fb[W]", "&lr&fb[E]", ""];
        let main = std::thread::current().id();

        Log::set_logger(move |level: LogLevel, text: &str| {
            let raw_text = Log::format(&format!("{}&fr {}", stags[level as usize], text), &[]);
            println!("{raw_text}");

            // messages of any thread wait in `logBuffer` until the main thread, which owns `headless` and the UI, shows them in the
            // in-game console
            let on_main = std::thread::current().id() == main;
            if !on_main || !Self::headless() {
                LOG_BUFFER.lock().unwrap_or_else(|e| e.into_inner()).push(format!("{} {}", tags[level as usize], text));
                if on_main {
                    Self::flush_log_buffer();
                } else {
                    // (`appPost` only does nothing without an application)
                    let _ = arc_core::core::Core::app_post(Box::new(Self::flush_log_buffer));
                }
            }
        });

        std::mem::forget(arc_core::events::Events::on(|_: &crate::game::event_type::ClientLoadEvent| Self::flush_log_buffer()));

        Self::set_loaded_logger(true);
    }

    /// Shows the messages of `logBuffer` in the in-game console, once it exists.
    fn flush_log_buffer() {
        if Self::headless() {
            LOG_BUFFER.lock().unwrap_or_else(|e| e.into_inner()).clear();
            return;
        }
        let Some(ui) = Self::ui_opt() else { return };
        let Ok(frag) = ui.consolefrag.try_borrow() else { return };
        let Some(frag) = frag.as_ref() else { return };
        let messages = std::mem::take(&mut *LOG_BUFFER.lock().unwrap_or_else(|e| e.into_inner()));
        for mut message in messages {
            if !arc_core::util::os::OS::get().is_windows {
                for code in arc_core::util::color_codes::ColorCodes::get().values.iter() {
                    message = message.replace(code, "");
                }
            }
            frag.add_message(&arc_core::util::log::Log::remove_colors(&message));
        }
    }

    /// `loadFileLogger()`
    pub fn load_file_logger() {
        use arc_core::core::Core;
        if Self::loaded_file_logger() {
            return;
        }

        Core::settings().set_app_name(Self::appName);

        Self::load_file_logger_file(&Core::settings().get_data_directory().child("last_log.txt"));
    }

    /// `loadFileLogger(Fi file)`
    pub fn load_file_logger_file(file: &arc_core::files::fi::Fi) {
        use arc_core::util::log::{Log, LogLevel};
        if Self::loaded_file_logger() {
            return;
        }

        file.parent().mkdirs();

        let writer = std::sync::Mutex::new(file.writer(false));
        let log = Log::logger();
        Log::set_logger(move |level: LogLevel, text: &str| {
            log.log(level, text);

            let initial = format!("{:?}", level).chars().next().map(|c| c.to_ascii_uppercase()).unwrap_or('?');
            let mut w = writer.lock().unwrap();
            let _ = w.write_str(&format!("[{}] {}\n", initial, Log::remove_colors(text)));
            let _ = w.flush();
        });

        Self::set_loaded_file_logger(true);
    }

    /// `loadSettings()`
    pub fn load_settings() {
        use arc_core::core::Core;
        let settings = Core::settings();
        settings.set_json(crate::io::json_io::JsonIO::new_json());
        settings.set_app_name(Self::appName);

        if Self::steam() {
            settings.set_data_directory(Core::files().local("saves/"));
        }

        // needed to make sure binding values are correct
        Self::set_android(Core::app().is_android());
        settings.defaults(vec![("locale", arc_core::settings::SettingValue::Str("default".into())), ("blocksync", arc_core::settings::SettingValue::Bool(true))]);
        settings.set_autosave(false);
        settings.load();

        // this should not be necessary, but in case Binding is initialized before Settings#load(), do that here
        for bind in arc_core::input::key_bind::KeyBind::all() {
            bind.load();
        }

        crate::input::binding::Binding::init();

        // https://github.com/Anuken/Mindustry/issues/8483
        if settings.get_int("uiscale") == 5 {
            settings.put("uiscale", 100);
        }

        arc_core::scene::ui::layout::scl::Scl::set_product(settings.get_int_or("uiscale", 100).max(25) as f32 / 100.0);

        if !Self::load_locales() {
            return;
        }

        use arc_core::util::i18_n_bundle::I18NBundle;
        let external = Core::files().local("bundle");
        let loaded = arc_core::rt::throwable::try_catch(|| I18NBundle::create_bundle_locale(&external, &arc_core::rt::locale::Locale::new("en")));
        match loaded {
            Ok(b) => {
                Core::set_bundle(b);
                arc_core::util::log::Log::info("NOTE: external translation bundle has been loaded.", &[]);

                if !Self::headless() {
                    let path = external.absolute_path();
                    arc_core::util::time::Time::run(10.0, move || {
                        if let Some(ui) = Self::ui_opt() {
                            ui.show_info(&Core::bundle().format("bundle.external", &[arc_core::rt::message_format::FmtArg::Str(path.clone())]));
                        }
                    });
                }
            }
            Err(_) => {
                // no external bundle found
                use arc_core::rt::locale::Locale;
                let handle = Core::files().internal("bundles/bundle");
                let loc = settings.get_string("locale").unwrap_or_else(|| "default".into());
                let locale = if loc == "default" {
                    Locale::get_default()
                } else if let Some((l, c)) = loc.split_once('_') {
                    Locale::with_country(l, c)
                } else {
                    Locale::new(&loc)
                };

                Locale::set_default(locale.clone());
                Core::set_bundle(I18NBundle::create_bundle_locale(&handle, &locale));

                // router
                if locale.to_string() == "router" {
                    let def_bundle = I18NBundle::create_bundle(&Core::files().internal("bundles/bundle"));
                    let router = char::from_u32(crate::gen_::Iconc::blockRouter as u32).unwrap().to_string();
                    let bundle = Core::bundle();
                    for k in bundle.get_keys() {
                        let stripped = arc_core::util::strings::Strings::strip_colors(&def_bundle.get(&k));
                        let replaced: String = stripped.chars().map(|c| if c.is_whitespace() { c.to_string() } else { router.clone() }).collect();
                        bundle.with_properties(|p| {
                            p.put(k.clone(), replaced);
                        });
                    }
                }
            }
        }

        let mut global_bundle = arc_core::struct_::string_map::StringMap::new();
        arc_core::util::io::properties_utils::PropertiesUtils::load(&mut global_bundle, &Core::files().internal("bundles/global.properties").read_string());
        let bundle = Core::bundle();
        bundle.with_properties(|p| p.put_all(&global_bundle));

        if !Self::headless() {
            arc_core::rt::main_post::post(crate::ui::fonts::Fonts::load_extra_fonts);
        }
    }

    /// `state = new GameState()` (after the content creation, see `init`)
    pub fn init_state() {
        Self::set_state(crate::core::game_state::GameState::new());
    }

    /// `init()`
        pub fn init() {
        use arc_core::core::Core;
        crate::gen_::Groups::init();

        if Self::load_locales() && Core::files().internal("locales").exists() {
            let text = Core::files().internal("locales").read_string();
            let mut locales: Vec<String> = text
                .trim_end_matches('\n')
                .split('\n')
                .map(|code| match code.split_once('_') {
                    // `new Locale(language, country)`
                    Some((l, c)) => arc_core::rt::locale::Locale::with_country(l, c).to_string(),
                    None => arc_core::rt::locale::Locale::new(code).to_string(),
                })
                .collect();
            locales.sort_by_key(|l| crate::ui::dialogs::language_dialog::LanguageDialog::get_display_name(l).to_lowercase());
            locales.push(arc_core::rt::locale::Locale::new("router").to_string());
            Self::set_locales(locales);
        }

        crate::core::version::Version::init();
        crate::graphics::cache_layer::CacheLayer::init();

        if !Self::headless() {
            arc_core::util::log::Log::info("[Mindustry] Version: @", &[&crate::core::version::Version::build_string()]);
        }

        let data = Core::settings().get_data_directory();
        Self::set_data_directory(Some(data.clone()));
        Self::set_screenshot_directory(Some(data.child("screenshots/")));
        Self::set_custom_map_directory(Some(data.child("maps/")));
        Self::set_map_preview_directory(Some(data.child("previews/")));
        Self::set_save_directory(Some(data.child("saves/")));
        Self::set_tmp_directory(Some(data.child("tmp/")));
        Self::set_mod_directory(Some(data.child("mods/")));
        Self::set_asset_cache_directory(Some(data.child("assetCache")));
        Self::set_schematic_directory(Some(data.child("schematics/")));
        Self::set_bebuild_directory(Some(data.child("be_builds/")));
        Self::set_server_cache_file(Some(data.child("server_list.json")));

        Self::set_content(ContentLoader::new());
        Self::set_waves(crate::game::waves::Waves::new());
        Self::set_collisions(crate::entities::entity_collisions::EntityCollisions::new());
        Self::set_world(crate::core::world::World::new());
        Self::set_universe(crate::game::universe::Universe::new());
        Self::set_async_core(Some(crate::async_::async_core::AsyncCore::new()));

        Self::set_maps(crate::maps::maps::Maps::new());
        Self::set_spawner(crate::ai::wave_spawner::WaveSpawner::new());
        Self::set_indexer(crate::ai::block_indexer::BlockIndexer::new());
        Self::set_pathfinder(crate::ai::pathfinder::Pathfinder::new());
        Self::set_fog_control(crate::game::fog_control::FogControl::new());
        Self::set_control_path(crate::ai::control_pathfinder::ControlPathfinder::new());
        Self::set_bases(crate::ai::base_registry::BaseRegistry::new());
        Self::set_logic_vars(crate::logic::global_vars::GlobalVars::new());
        Self::set_becontrol(Some(std::rc::Rc::new(crate::net::be_control::BeControl::new())));
        {
            let java_home = arc_core::util::os::OS::prop("java.home").map(|h| arc_core::files::fi::Fi::get(&h).child("bin/java"));
            let local = |p: &str| Core::files().local(p);
            Self::set_java_path(match java_home {
                Some(j) if j.exists() => j.absolute_path(),
                _ if local("jre/bin/java").exists() => local("jre/bin/java").absolute_path(),
                _ if local("jre/bin/java.exe").exists() => local("jre/bin/java.exe").absolute_path(),
                _ => "java".to_string(),
            });
        }

        // `state = new GameState()`: its default rules read `Items.copper`, so the launcher creates it once the content exists
        // (`Vars::init_state`)

        Self::set_mobile(Core::app().is_mobile() || Self::test_mobile());
        Self::set_ios(Core::app().is_ios());
        Self::set_android(Core::app().is_android());

        Self::becontrol().init();

        Self::mod_directory().mkdirs();

        if Self::mods_opt().is_none() {
            Self::set_mods(Some(crate::mod_::mods::Mods::new()));
        }

        arc_core::events::Events::on(|_: &crate::game::event_type::ContentInitEvent| {
            Self::set_empty_tile(Some(crate::world::tile::Tile::new(i16::MAX as i32 - 20, i16::MAX as i32 - 20)));
        });

        Self::asset_cache().load();
        Self::mods().load();
        Self::maps().load();
    }
}

/// `logBuffer`: the log messages that the in-game console does not show yet.
static LOG_BUFFER: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
