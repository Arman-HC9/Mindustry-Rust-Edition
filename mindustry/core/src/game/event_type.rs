// port of: Mindustry-160.8/core/src/mindustry/game/EventType.java


//! Port notes: an event class is a Rust struct fired with `Events::fire(&event)` (listeners by type).

use crate::ctype::unlockable_content::UnlockableT;

arc_core::java_enum! {
    pub enum Trigger {
        shock,
        cannotUpgrade,
        fireCreate,
        openConsole,
        blastFreeze,
        impactPower,
        blastGenerator,
        shockwaveTowerUse,
        forceProjectorBreak,
        thoriumReactorOverheat,
        neoplasmReact,
        fireExtinguish,
        acceleratorUse,
        newGame,
        tutorialComplete,
        flameAmmo,
        resupplyTurret,
        turretCool,
        enablePixelation,
        exclusionDeath,
        suicideBomb,
        openWiki,
        teamCoreDamage,
        socketConfigChanged,
        update,
        beforeGameUpdate,
        afterGameUpdate,
        unitCommandChange,
        unitCommandPosition,
        unitCommandAttack,
        unitCommandBoost,
        importMod,
        draw,
        drawOver,
        preDraw,
        postDraw,
        uiDrawBegin,
        uiDrawEnd,
        ///before/after bloom used, skybox or planets drawn
        universeDrawBegin,
        ///skybox drawn and bloom is enabled - use Vars.renderer.planets
        universeDraw,
        ///planets drawn and bloom disabled
        universeDrawEnd,
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WinEvent;

#[derive(Clone, Copy, Debug, Default)]
pub struct LoseEvent;

#[derive(Clone, Copy, Debug, Default)]
pub struct ResizeEvent;

#[derive(Clone, Copy, Debug, Default)]
pub struct MapMakeEvent;

#[derive(Clone, Copy, Debug, Default)]
pub struct MapPublishEvent;

#[derive(Clone, Copy, Debug, Default)]
pub struct SaveWriteEvent;

#[derive(Clone, Copy, Debug, Default)]
pub struct ClientCreateEvent;

#[derive(Clone, Copy, Debug, Default)]
pub struct ServerLoadEvent;

#[derive(Clone, Copy, Debug, Default)]
pub struct DisposeEvent;

#[derive(Clone, Copy, Debug, Default)]
pub struct PlayEvent;

#[derive(Clone, Copy, Debug, Default)]
pub struct ResetEvent;

#[derive(Clone, Copy, Debug, Default)]
pub struct HostEvent;

#[derive(Clone, Copy, Debug, Default)]
pub struct WaveEvent;

#[derive(Clone, Copy, Debug, Default)]
pub struct TurnEvent;

/// Called when the player places a line, mobile or desktop.
#[derive(Clone, Copy, Debug, Default)]
pub struct LineConfirmEvent;

/// Called when the player opens info for a specific block.
#[derive(Clone, Copy, Debug, Default)]
pub struct BlockInfoEvent;

/// Called *after* all content has been initialized.
#[derive(Clone, Copy, Debug, Default)]
pub struct ContentInitEvent;

/// Called *after* all mod content has been loaded, but before it has been initialized.
#[derive(Clone, Copy, Debug, Default)]
pub struct ModContentLoadEvent;

/// Called when the client game is first loaded.
#[derive(Clone, Copy, Debug, Default)]
pub struct ClientLoadEvent;

/// Called after SoundControl registers its music.
#[derive(Clone, Copy, Debug, Default)]
pub struct MusicRegisterEvent;

/// Called *after* all the modded files have been added into Vars.tree
#[derive(Clone, Copy, Debug, Default)]
pub struct FileTreeInitEvent;

/// Called when a game begins and the world tiles are loaded, just set `generating = false`. Entities are not yet loaded at this stage.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorldLoadEvent;

/// Called when the world begin to load, just set `generating = true`.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorldLoadBeginEvent;

/// Called when a game begins and the world tiles are initiated. About to updates tile proximity and sets up physics for the world(Before WorldLoadEvent)
#[derive(Clone, Copy, Debug, Default)]
pub struct WorldLoadEndEvent;

pub struct UnlockEvent {
    pub content: &'static dyn UnlockableT,
}

/// `StateChangeEvent`
pub struct StateChangeEvent {
    pub from: crate::core::game_state::State,
    pub to: crate::core::game_state::State,
}

/// Called *before* a tile has changed.
/// WARNING! This event is special: its instance is reused in Java! Do not cache or use with a timer.
/// Do not modify any tiles inside listener code.
pub struct TilePreChangeEvent {
    pub tile: std::rc::Rc<crate::world::tile::Tile>,
}

/// Called *after* a tile has changed.
/// WARNING! This event is special: its instance is reused in Java! Do not cache or use with a timer.
/// Do not modify any tiles inside listener code.
pub struct TileChangeEvent {
    pub tile: std::rc::Rc<crate::world::tile::Tile>,
}

/// Called when a tile changes its floor. Do not cache or use with a timer.
/// Do not modify any tiles inside listener code.
pub struct TileFloorChangeEvent {
    pub tile: std::rc::Rc<crate::world::tile::Tile>,
    pub previous: &'static crate::world::blocks::environment::floor::Floor,
    pub floor: &'static crate::world::blocks::environment::floor::Floor,
}

/// Called when a tile changes its overlay. Do not cache or use with a timer.
/// Do not modify any tiles inside listener code.
pub struct TileOverlayChangeEvent {
    pub tile: std::rc::Rc<crate::world::tile::Tile>,
    pub previous: &'static crate::world::blocks::environment::floor::Floor,
    pub overlay: &'static crate::world::blocks::environment::floor::Floor,
}

/// Called when a building changes team (`EventType.BuildTeamChangeEvent`).
pub struct BuildTeamChangeEvent {
    pub previous: &'static crate::game::team::Team,
    pub build: std::rc::Rc<dyn crate::gen_::Buildingc>,
}

/// Called when a core is created, destroyed or changes team (`EventType.CoreChangeEvent`).
pub struct CoreChangeEvent {
    pub core: std::rc::Rc<dyn crate::gen_::Buildingc>,
}

/// Called when a block build finishes (`EventType.BlockBuildEndEvent`).
pub struct BlockBuildEndEvent {
    pub tile: std::rc::Rc<crate::world::tile::Tile>,
    pub unit: Option<std::rc::Rc<dyn crate::gen_::Unitc>>,
    pub team: &'static crate::game::team::Team,
    pub breaking: bool,
    pub config: Option<crate::io::type_io::JObj>,
}

/// Called when a building is configured (`EventType.ConfigEvent`).
pub struct ConfigEvent {
    pub tile: std::rc::Rc<dyn crate::gen_::Buildingc>,
    pub player: Option<std::rc::Rc<dyn crate::gen_::Playerc>>,
    pub value: Option<crate::io::type_io::JObj>,
}

/// Called when a unit is destroyed (`EventType.UnitDestroyEvent`).
pub struct UnitDestroyEvent {
    pub unit: std::rc::Rc<dyn crate::gen_::Unitc>,
}

/// Called when a unit is created by a block or another unit (`EventType.UnitCreateEvent`).
pub struct UnitCreateEvent {
    pub unit: std::rc::Rc<dyn crate::gen_::Unitc>,
    pub spawner: Option<std::rc::Rc<dyn crate::gen_::Buildingc>>,
    pub spawner_unit: Option<std::rc::Rc<dyn crate::gen_::Unitc>>,
}

/// Called when a unit is spawned by a wave (`EventType.UnitSpawnEvent`).
pub struct UnitSpawnEvent {
    pub unit: std::rc::Rc<dyn crate::gen_::Unitc>,
}

/// Called when a building is damaged by a bullet (`EventType.BuildDamageEvent`).
pub struct BuildDamageEvent {
    pub build: std::rc::Rc<dyn crate::gen_::Buildingc>,
    pub source: std::rc::Rc<dyn crate::gen_::Bulletc>,
}

/// Called when a unit is damaged by a bullet (`EventType.UnitDamageEvent`).
pub struct UnitDamageEvent {
    pub unit: std::rc::Rc<dyn crate::gen_::Unitc>,
    pub bullet: std::rc::Rc<dyn crate::gen_::Bulletc>,
}

/// Called when a building is directly killed by a bullet (`EventType.BuildingBulletDestroyEvent`).
pub struct BuildingBulletDestroyEvent {
    pub build: std::rc::Rc<dyn crate::gen_::Buildingc>,
    pub bullet: std::rc::Rc<dyn crate::gen_::Bulletc>,
}

/// Called when a block is destroyed (`EventType.BlockDestroyEvent`).
pub struct BlockDestroyEvent {
    pub tile: std::rc::Rc<crate::world::tile::Tile>,
}

/// Called when a bullet is created (`EventType.BulletCreateEvent`).
pub struct BulletCreateEvent {
    pub bullet: Option<std::rc::Rc<dyn crate::gen_::Bulletc>>,
}

/// Called when a unit is destroyed by a bullet (`EventType.UnitBulletDestroyEvent`).
pub struct UnitBulletDestroyEvent {
    pub unit: std::rc::Rc<dyn crate::gen_::Unitc>,
    pub bullet: std::rc::Rc<dyn crate::gen_::Bulletc>,
}

/// `EventType.GeneratorPressureExplodeEvent`
pub struct GeneratorPressureExplodeEvent {
    pub build: std::rc::Rc<dyn crate::gen_::Buildingc>,
}

/// Called when a block build begins (`EventType.BlockBuildBeginEvent`).
pub struct BlockBuildBeginEvent {
    pub tile: std::rc::Rc<crate::world::tile::Tile>,
    pub team: &'static crate::game::team::Team,
    pub unit: Option<std::rc::Rc<dyn crate::gen_::Unitc>>,
    pub breaking: bool,
}

/// Called when a building is rotated by a builder (`EventType.BuildRotateEvent`).
pub struct BuildRotateEvent {
    pub build: std::rc::Rc<dyn crate::gen_::Buildingc>,
    pub unit: Option<std::rc::Rc<dyn crate::gen_::Unitc>>,
    pub previous: i32,
}

/// Called when a unit picks up a unit or a building (`EventType.PickupEvent`).
pub struct PickupEvent {
    pub carrier: std::rc::Rc<dyn crate::gen_::Unitc>,
    pub unit: Option<std::rc::Rc<dyn crate::gen_::Unitc>>,
    pub build: Option<std::rc::Rc<dyn crate::gen_::Buildingc>>,
}

/// Called when a unit drops a unit or a building (`EventType.PayloadDropEvent`).
pub struct PayloadDropEvent {
    pub carrier: std::rc::Rc<dyn crate::gen_::Unitc>,
    pub unit: Option<std::rc::Rc<dyn crate::gen_::Unitc>>,
    pub build: Option<std::rc::Rc<dyn crate::gen_::Buildingc>>,
}

/// Called when a unit is unloaded from a payload (`EventType.UnitUnloadEvent`).
pub struct UnitUnloadEvent {
    pub unit: std::rc::Rc<dyn crate::gen_::Unitc>,
}

/// `EventType.TextureStreamEvent`: called when a new texture is received from the server.
pub struct TextureStreamEvent {
    pub name: String,
}

/// `EventType.SaveLoadEvent`
pub struct SaveLoadEvent {
    pub is_map: bool,
}

/// Called when a sector is destroyed by waves when you're not there (`EventType.SectorLoseEvent`).
pub struct SectorLoseEvent {
    pub sector: std::rc::Rc<crate::type_::sector::Sector>,
}

/// Called when a sector is invaded (`EventType.SectorInvasionEvent`).
pub struct SectorInvasionEvent {
    pub sector: std::rc::Rc<crate::type_::sector::Sector>,
}

/// `EventType.LaunchItemEvent`
pub struct LaunchItemEvent {
    pub stack: crate::type_::item_stack::ItemStack,
}

/// `EventType.SectorLaunchEvent`
pub struct SectorLaunchEvent {
    pub sector: std::rc::Rc<crate::type_::sector::Sector>,
}

/// `EventType.SectorLaunchLoadoutEvent`
pub struct SectorLaunchLoadoutEvent {
    pub sector: std::rc::Rc<crate::type_::sector::Sector>,
    pub from: std::rc::Rc<crate::type_::sector::Sector>,
    pub loadout: std::rc::Rc<crate::game::schematic::Schematic>,
}

/// `EventType.SchematicCreateEvent`
pub struct SchematicCreateEvent {
    pub schematic: std::rc::Rc<crate::game::schematic::Schematic>,
}

/// `EventType.ClientServerConnectEvent`
pub struct ClientServerConnectEvent {
    pub ip: String,
    pub port: i32,
}

/// Consider using Menus.registerMenu instead (`EventType.MenuOptionChooseEvent`).
pub struct MenuOptionChooseEvent {
    pub player: std::rc::Rc<dyn crate::gen_::Playerc>,
    pub menu_id: i32,
    pub option: i32,
}

/// Consider using Menus.registerMenu instead (`EventType.MenuBuilderOptionChooseEvent`).
pub struct MenuBuilderOptionChooseEvent {
    pub player: std::rc::Rc<dyn crate::gen_::Playerc>,
    pub menu_id: i32,
    pub result: crate::ui::builder::menu_result::MenuResult,
}

/// Consider using Menus.registerTextInput instead (`EventType.TextInputEvent`).
pub struct TextInputEvent {
    pub player: std::rc::Rc<dyn crate::gen_::Playerc>,
    pub text_input_id: i32,
    pub text: Option<String>,
}

/// `EventType.PlayerChatEvent`
pub struct PlayerChatEvent {
    pub player: std::rc::Rc<dyn crate::gen_::Playerc>,
    pub message: String,
}

/// Called when the client sends a chat message. This only fires clientside! (`EventType.ClientChatEvent`)
pub struct ClientChatEvent {
    pub message: String,
}

/// Called before connecting to a server (`EventType.ClientPreConnectEvent`).
pub struct ClientPreConnectEvent {
    pub host: crate::net::host::Host,
}

/// Called when a sector is conquered, e.g. a boss or base is defeated (`EventType.SectorCaptureEvent`).
pub struct SectorCaptureEvent {
    pub sector: std::rc::Rc<crate::type_::sector::Sector>,
    pub initial_capture: bool,
}

/// Called when the player withdraws items from a block (`EventType.WithdrawEvent`).
pub struct WithdrawEvent {
    pub tile: std::rc::Rc<dyn crate::gen_::Buildingc>,
    pub player: std::rc::Rc<dyn crate::gen_::Playerc>,
    pub item: &'static crate::type_::item::Item,
    pub amount: i32,
}

/// Called when a player deposits items to a block (`EventType.DepositEvent`).
pub struct DepositEvent {
    pub tile: std::rc::Rc<dyn crate::gen_::Buildingc>,
    pub player: std::rc::Rc<dyn crate::gen_::Playerc>,
    pub item: &'static crate::type_::item::Item,
    pub amount: i32,
}

/// Called when a player taps any tile (`EventType.TapEvent`).
pub struct TapEvent {
    pub player: Option<std::rc::Rc<dyn crate::gen_::Playerc>>,
    pub tile: std::rc::Rc<crate::world::tile::Tile>,
}

/// `EventType.UnitControlEvent`
pub struct UnitControlEvent {
    pub player: std::rc::Rc<dyn crate::gen_::Playerc>,
    pub unit: Option<std::rc::Rc<dyn crate::gen_::Unitc>>,
}

/// `EventType.BuildingCommandEvent`
pub struct BuildingCommandEvent {
    pub player: std::rc::Rc<dyn crate::gen_::Playerc>,
    pub building: std::rc::Rc<dyn crate::gen_::Buildingc>,
    pub position: arc_core::math::geom::vec2::Vec2,
}

/// `EventType.GameOverEvent`
pub struct GameOverEvent {
    pub winner: &'static crate::game::team::Team,
}

/// `EventType.ResearchEvent`
pub struct ResearchEvent {
    pub content: &'static dyn UnlockableT,
}

/// Called when all rules of the current map are loaded (`EventType.RulesLoadEvent`). The rules are the ones of
/// `Vars.state` (read them with `Vars::state().rules`).
pub struct RulesLoadEvent {
    pub from_save: bool,
}

/// Called when a builder starts or stops building something (`EventType.BuildSelectEvent`).
pub struct BuildSelectEvent {
    pub tile: std::rc::Rc<crate::world::tile::Tile>,
    pub team: &'static crate::game::team::Team,
    pub builder: std::rc::Rc<dyn crate::gen_::Unitc>,
    pub breaking: bool,
}

/// `EventType.UnitDrownEvent`
pub struct UnitDrownEvent {
    pub unit: std::rc::Rc<dyn crate::gen_::Unitc>,
}

/// `EventType.UnitChangeEvent`
pub struct UnitChangeEvent {
    pub player: std::rc::Rc<dyn crate::gen_::Playerc>,
    pub unit: std::rc::Rc<dyn crate::gen_::Unitc>,
}

/// Called when a connection is established to a client (`EventType.ConnectionEvent`).
pub struct ConnectionEvent {
    pub connection: std::sync::Arc<dyn crate::net::net_connection::NetConnection>,
}

/// Called when a player sends a connection packet (`EventType.ConnectPacketEvent`).
pub struct ConnectPacketEvent {
    pub connection: std::sync::Arc<dyn crate::net::net_connection::NetConnection>,
    pub packet: crate::net::packets::ConnectPacket,
}

/// Called after player confirmed it has received world data and is ready to play (`EventType.PlayerConnectionConfirmed`).
pub struct PlayerConnectionConfirmed {
    pub player: std::rc::Rc<dyn crate::gen_::Playerc>,
}

/// Called after connecting; when a player receives world data and is ready to play (`EventType.PlayerJoin`).
pub struct PlayerJoin {
    pub player: std::rc::Rc<dyn crate::gen_::Playerc>,
}

/// Called when a player connects, but has not joined the game yet (`EventType.PlayerConnect`).
pub struct PlayerConnect {
    pub player: std::rc::Rc<dyn crate::gen_::Playerc>,
}

/// Called before a player leaves the game (`EventType.PlayerLeave`).
pub struct PlayerLeave {
    pub player: std::rc::Rc<dyn crate::gen_::Playerc>,
}

/// `EventType.PlayerBanEvent`
pub struct PlayerBanEvent {
    pub player: Option<std::rc::Rc<dyn crate::gen_::Playerc>>,
    pub uuid: String,
}

/// `EventType.PlayerUnbanEvent`
pub struct PlayerUnbanEvent {
    pub player: Option<std::rc::Rc<dyn crate::gen_::Playerc>>,
    pub uuid: String,
}

/// `EventType.PlayerIpBanEvent`
pub struct PlayerIpBanEvent {
    pub ip: String,
}

/// `EventType.PlayerIpUnbanEvent`
pub struct PlayerIpUnbanEvent {
    pub ip: String,
}

/// `EventType.AdminRequestEvent`
pub struct AdminRequestEvent {
    pub player: std::rc::Rc<dyn crate::gen_::Playerc>,
    pub other: Option<std::rc::Rc<dyn crate::gen_::Playerc>>,
    pub action: crate::net::packets::AdminAction,
}

/// Called when data patches are loaded (`EventType.DataPatchLoadEvent`). `assets` is the list of loaded data assets.
pub struct DataPatchLoadEvent {
    pub assets: std::cell::RefCell<Vec<crate::mod_::data::data_asset::DataAssetRef>>,
}

/// Called when the sprites of the mods are packed into the atlas, before the packer is disposed.
/// `AtlasPackEvent`
pub struct AtlasPackEvent {
    pub packer: std::rc::Rc<std::cell::RefCell<crate::graphics::multi_packer::MultiPacker>>,
}
