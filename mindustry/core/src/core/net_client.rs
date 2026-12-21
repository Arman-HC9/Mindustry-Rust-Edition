// port of: Mindustry-160.8/core/src/mindustry/core/NetClient.java

// PORT-INCOMPLETE: everything that talks to the UI or the client-only systems: the `net.handleClient(...)` listeners (they show
// `ui.loadfrag`/dialogs, read the world with `NetworkIO.loadWorld`, answer asset requirements), `playMusic` (SoundControl),
// `traceInfo` (ui.traces), `connect` (ui.join), the client side of `kick`, `setObjectives`/`clearObjectives`/`completeObjective`
// (MapObjectives), `setCameraPosition` (Core.camera), `sync()` (the client snapshot needs `control.input`, `Core.camera`,
// `ui.chatfrag`) and `getUsid`'s consumers.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::math::mathf::Mathf;
use arc_core::rt::jio::{DataInput, DataInputStream};
use arc_core::struct_::int_seq::IntSeq;
use arc_core::struct_::int_set::IntSet;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::util::io::reads::Reads;
use crate::world::modules::block_module::BlockModule;
use arc_core::util::log::Log;
use arc_core::util::time::Time;
use arc_core::util::timekeeper::Timekeeper;
use mindustry_attrs::remote;

use crate::core::game_state::State;
use crate::entities::effect_class::EffectT;
use crate::game::event_type::{PlayerChatEvent, WaveEvent};
use crate::game::map_objectives::MapObjectives;
use crate::game::rules::Rules;
use crate::gen_::{EntityMapping, Groups, Playerc, Syncc};
use crate::io::type_io::JObj;
use crate::net::administration::{Config, TraceInfo};
use crate::net::network_io::NetworkIO;
use crate::net::net::Net;
use crate::net::packets::KickReason;
use crate::vars::Vars;

/// `NetClient`
pub struct NetClient {
    ping: Cell<i64>,
    /// Whether the client is currently connecting.
    connecting: Cell<bool>,
    /// If true, no message will be shown on disconnect.
    quiet: Cell<bool>,
    /// Whether to suppress disconnect events completely.
    quiet_reset: Cell<bool>,
    /// Counter for data timeout.
    timeout_time: Cell<f32>,
    /// Timestamp for last UDP state snapshot received.
    last_snapshot_timestamp: Cell<i64>,
    /// Last sent client snapshot ID.
    last_sent: Cell<i32>,
    /// List of entities that were removed, and need not be added while syncing.
    removed: RefCell<IntSet>,
    /// Packet handlers for custom types of messages.
    custom_packet_handlers: RefCell<ObjectMap<String, Vec<Rc<dyn Fn(&str)>>>>,
    /// Packet handlers for custom types of messages, in binary.
    custom_binary_packet_handlers: RefCell<ObjectMap<String, Vec<Rc<dyn Fn(&[u8])>>>>,
    player_sync_time: RefCell<Timekeeper>,
    plan_sync_time: RefCell<Timekeeper>,
    ping_time: RefCell<Timekeeper>,
}

const ENTITY_SNAPSHOT_TIMEOUT: i64 = 1000 * 20;
const DATA_TIMEOUT: f32 = 60.0 * 30.0;

impl Default for NetClient {
    fn default() -> Self {
        Self::new()
    }
}

impl NetClient {
    /// `NetClient()`
    pub fn new() -> NetClient {
        Self::register_listeners();
        NetClient {
            ping: Cell::new(0),
            connecting: Cell::new(false),
            quiet: Cell::new(false),
            quiet_reset: Cell::new(false),
            timeout_time: Cell::new(0.0),
            last_snapshot_timestamp: Cell::new(0),
            last_sent: Cell::new(0),
            removed: RefCell::new(IntSet::new()),
            custom_packet_handlers: RefCell::new(ObjectMap::new()),
            custom_binary_packet_handlers: RefCell::new(ObjectMap::new()),
            player_sync_time: RefCell::new(Timekeeper::of_millis(66)),
            plan_sync_time: RefCell::new(Timekeeper::of_seconds(0.5)),
            ping_time: RefCell::new(Timekeeper::of_seconds(1.0)),
        }
    }

    /// the `net.handleClient(...)` listeners of the constructor
    fn register_listeners() {
        use crate::net::packets::{AssetRequirementStream, Connect, ConnectPacket, Disconnect, StreamBegin, TextureStream, WorldStream};
        let net = Vars::net();

        net.handle_client::<Connect>(|packet| {
            Log::info("Connecting to server: @", &[&packet.address_tcp.clone().unwrap_or_default()]);

            Vars::player().set_admin(false);

            let client = Vars::net_client();
            client.reset();

            // connection after reset
            if !Vars::net().client() {
                Log::info("Connection canceled.", &[]);
                client.disconnect_quietly();
                return;
            }

            if let Some(ui) = Vars::ui_opt() {
                let lf = ui.loadfrag.borrow();
                let lf = lf.as_ref().unwrap();
                lf.hide();
                lf.show_text("@connecting.establish");

                lf.set_button(Rc::new(|| {
                    Vars::ui().loadfrag.borrow().as_ref().unwrap().hide();
                    Vars::net_client().disconnect_quietly();
                }));
            }

            let mut locale = Core::settings().get_string("locale").unwrap_or_default();
            if locale == "default" {
                locale = arc_core::rt::locale::Locale::get_default().to_string();
            }

            let player = Vars::player();
            let c = ConnectPacket {
                version: 0,
                version_type: Some(crate::core::version::Version::get().type_.clone()),
                mods: Vars::mods().get_mod_strings().into_iter().map(Some).collect(),
                name: Some(player.name()),
                locale: Some(locale),
                uuid: Some(Vars::platform().get_uuid()),
                usid: Some(client.get_usid(&packet.address_tcp.clone().unwrap_or_default())),
                mobile: Vars::mobile(),
                color: player.color().rgba(),
            };

            Vars::net().send(std::sync::Arc::new(c), true);
        });

        net.handle_client::<Disconnect>(|packet| {
            let client = Vars::net_client();
            if client.quiet_reset.get() {
                return;
            }

            client.connecting.set(false);
            Vars::logic().reset();
            Vars::platform().update_rpc();
            let player = Vars::player();
            player.set_name(Core::settings().get_string("name").unwrap_or_default());
            player.color().set_rgba8888(Core::settings().get_int("color-0"));

            if client.quiet.get() {
                return;
            }

            if let Some(ui) = Vars::ui_opt() {
                Time::run_task(3.0, || Vars::ui().loadfrag.borrow().as_ref().unwrap().hide());

                match &packet.reason {
                    Some(reason) => ui.show_small(
                        match reason.as_str() {
                            "closed" => "@disconnect.closed",
                            "timeout" => "@disconnect.timeout",
                            _ => "@disconnect.error",
                        },
                        "@disconnect.closed",
                    ),
                    None => ui.show_error_message("@disconnect"),
                }
            }
        });

        net.handle_client::<WorldStream>(|data| {
            Log::info("Received world data: @", &[&arc_core::util::strings::Strings::format_byte_count(data.streamable.available() as i64)]);
            let stream = data.streamable.stream.take().expect("world stream");
            NetworkIO::load_world(arc_core::rt::zip::InflaterInputStream::new(stream));

            Self::finish_connecting();
        });

        net.handle_client::<AssetRequirementStream>(|data| {
            let stream = data.streamable.stream.take().expect("asset requirement stream");
            let required = NetworkIO::read_required_assets(arc_core::rt::zip::InflaterInputStream::new(stream));
            let mut missing: Vec<i16> = Vec::new();
            for (i, r) in required.iter().enumerate() {
                if !Vars::asset_cache().has(r) {
                    missing.push(i as i16);
                }
            }
            Log::info("Requesting @ asset(s) from the server.", &[&missing.len()]);
            crate::gen_::call::Call::request_assets(missing);
        });

        net.handle_client::<TextureStream>(|data| {
            let Some(stream) = data.streamable.stream.take() else { return };
            let mut input = DataInputStream::new(stream);
            let result: std::io::Result<()> = (|| {
                let name = input.read_utf()?;
                let length = input.read_int()?;
                let mut png = vec![0u8; length as usize];
                input.read_fully(&mut png)?;
                if !Vars::headless() {
                    // empty image data means we're removing the texture instead. see NetServer.removeTexture()
                    if png.is_empty() {
                        Vars::state().data.remove_texture(&name);
                    } else {
                        Vars::state().data.add_texture(&name, &png);
                    }
                }
                Ok(())
            })();
            if let Err(e) = result {
                Log::err(&format!("Failed to read server texture stream: {e}"), &[]);
            }
        });

        net.handle_client::<StreamBegin>(|data| {
            let is_world = data.type_ as i32 == Net::packet_id_world_stream();
            let is_assets = data.type_ as i32 == Net::packet_id_asset_stream();

            if is_world || is_assets {
                if let Some(ui) = Vars::ui_opt() {
                    let lf = ui.loadfrag.borrow();
                    let lf = lf.as_ref().unwrap();
                    lf.show_progress_bar();
                    lf.set_progress(0.0);
                    lf.snap_progress();
                    lf.set_text(&Core::bundle().format(if is_world { "receiving.world" } else { "receiving.assets" }, &[arc_core::rt::message_format::FmtArg::Str(arc_core::util::strings::Strings::format_byte_count(data.total as i64))]));
                }
            }

            if is_assets {
                // make this new thread block as it loads the assets
                let total = data.total;
                let stream = data.incremental_stream.clone();
                let done = arc_core::rt::main_post::remote_once(|| crate::gen_::call::Call::request_world());
                let fail = arc_core::rt::main_post::remote(|e: arc_core::rt::throwable::Throwable| {
                    if let Some(ui) = Vars::ui_opt() {
                        ui.show_exception("@receiving.assets.fail", e);
                    }
                    Vars::net_client().disconnect_quietly();
                });
                std::thread::Builder::new()
                    .name("Asset stream".to_string())
                    .spawn(move || {
                        Log::info("Receiving asset data: @", &[&arc_core::util::strings::Strings::format_byte_count(total as i64)]);

                        let result = arc_core::rt::throwable::try_catch(|| match stream {
                            Some(s) => NetworkIO::load_assets(&*s),
                            None => Ok(()),
                        })
                        .and_then(|r| r.map_err(Into::into));
                        match result {
                            // after receiving assets, tell the server that the client is ready to handle the world
                            Ok(()) => done.send(()),
                            Err(e) => fail.send(e),
                        }
                    })
                    .ok();
            }
        });
    }

    /// `finishConnecting()`
    fn finish_connecting() {
        Vars::state().set(State::playing);
        let client = Vars::net_client();
        client.connecting.set(false);
        if let Some(ui) = Vars::ui_opt() {
            if let Some(j) = ui.join.borrow().as_ref() {
                j.dialog.hide();
            }
        }
        Vars::net().set_client_loaded(true);
        arc_core::rt::main_post::post(|| crate::gen_::call::Call::connect_confirm());
        Time::run_task(40.0, || Vars::platform().update_rpc());
        arc_core::rt::main_post::post(|| {
            if let Some(ui) = Vars::ui_opt() {
                ui.loadfrag.borrow().as_ref().unwrap().hide();
            }
        });
        client.last_snapshot_timestamp.set(Time::millis());
    }

    /// `addPacketHandler(String type, Cons<String> handler)`
    pub fn add_packet_handler(&self, type_: &str, handler: Rc<dyn Fn(&str)>) {
        self.custom_packet_handlers.borrow_mut().get_or_insert_with(type_.to_string(), Vec::new).push(handler);
    }

    /// `getPacketHandlers(String type)`
    pub fn get_packet_handlers(&self, type_: &str) -> Vec<Rc<dyn Fn(&str)>> {
        self.custom_packet_handlers.borrow().get(&type_.to_string()).cloned().unwrap_or_default()
    }

    /// `addBinaryPacketHandler(String type, Cons<byte[]> handler)`
    pub fn add_binary_packet_handler(&self, type_: &str, handler: Rc<dyn Fn(&[u8])>) {
        self.custom_binary_packet_handlers.borrow_mut().get_or_insert_with(type_.to_string(), Vec::new).push(handler);
    }

    /// `getBinaryPacketHandlers(String type)`
    pub fn get_binary_packet_handlers(&self, type_: &str) -> Vec<Rc<dyn Fn(&[u8])>> {
        self.custom_binary_packet_handlers.borrow().get(&type_.to_string()).cloned().unwrap_or_default()
    }

    #[remote(targets = server, variants = both, packet = "ClientBinaryPacketReliableCallPacket")]
    pub fn client_binary_packet_reliable(type_: Option<String>, contents: Vec<u8>) {
        let handlers = Vars::net_client().get_binary_packet_handlers(type_.as_deref().unwrap_or("null"));
        for c in handlers {
            c(&contents);
        }
    }

    #[remote(targets = server, variants = both, unreliable, packet = "ClientBinaryPacketUnreliableCallPacket")]
    pub fn client_binary_packet_unreliable(type_: Option<String>, contents: Vec<u8>) {
        Self::client_binary_packet_reliable(type_, contents);
    }

    #[remote(targets = server, variants = both, packet = "ClientPacketReliableCallPacket")]
    pub fn client_packet_reliable(type_: Option<String>, contents: Option<String>) {
        let handlers = Vars::net_client().get_packet_handlers(type_.as_deref().unwrap_or("null"));
        for c in handlers {
            c(contents.as_deref().unwrap_or("null"));
        }
    }

    #[remote(targets = server, variants = both, unreliable, packet = "ClientPacketUnreliableCallPacket")]
    pub fn client_packet_unreliable(type_: Option<String>, contents: Option<String>) {
        Self::client_packet_reliable(type_, contents);
    }

    #[remote(variants = both, packet = "PlayMusicCallPacket")]
    pub fn play_music(music_name: Option<String>, interrupt: bool) {
        if music_name.is_none() || Vars::headless() {
            return;
        }

        Vars::control().sound.play_music(crate::audio::sound_control::SoundControl::find_music(music_name.as_deref()), interrupt);
    }

    #[remote(variants = both, unreliable, called = server, packet = "SoundCallPacket")]
    pub fn sound(sound: std::sync::Arc<arc_core::audio::sound::Sound>, volume: f32, pitch: f32, pan: f32) {
        if Vars::headless() {
            return;
        }

        sound.play_full(Mathf::clamp(volume, 0.0, 8.0) * Core::audio().sfx_volume.get(), Mathf::clamp(pitch, 0.0, 20.0), pan, false, false, None);
    }

    #[remote(variants = both, unreliable, called = server, packet = "SoundAtCallPacket")]
    pub fn sound_at(sound: std::sync::Arc<arc_core::audio::sound::Sound>, x: f32, y: f32, volume: f32, pitch: f32) {
        if Vars::headless() {
            return;
        }

        sound.at_volume(x, y, Mathf::clamp(pitch, 0.0, 20.0), Mathf::clamp(volume, 0.0, 4.0));
    }

    #[remote(variants = both, unreliable, packet = "EffectCallPacket")]
    pub fn effect(effect: Option<&'static dyn EffectT>, x: f32, y: f32, rotation: f32, color: Color) {
        let Some(effect) = effect else { return };

        effect.at_rot_color(x, y, rotation, color);
    }

    #[remote(variants = both, unreliable, packet = "EffectCallPacket2")]
    pub fn effect_data(effect: Option<&'static dyn EffectT>, x: f32, y: f32, rotation: f32, color: Color, data: Option<JObj>) {
        let Some(effect) = effect else { return };

        effect.at_full(x, y, rotation, color, data.and_then(|d| d.effect_data()));
    }

    #[remote(variants = both, packet = "EffectReliableCallPacket")]
    pub fn effect_reliable(effect: Option<&'static dyn EffectT>, x: f32, y: f32, rotation: f32, color: Color) {
        Self::effect(effect, x, y, rotation, color);
    }

    #[remote(targets = server, variants = both, packet = "SendMessageCallPacket2")]
    pub fn send_message_from(message: Option<String>, unformatted: Option<String>, playersender: Option<Rc<dyn Playerc>>) {
        if let Some(ui) = Vars::ui_opt() {
            if let Some(c) = ui.chatfrag.borrow().as_ref() {
                c.add_message(message.as_deref());
            }
            crate::gen_::Sounds::uiChat().play();
        }

        if let (Some(playersender), Some(unformatted)) = (playersender, unformatted) {
            // display raw unformatted text above player head
            playersender.set_last_text(unformatted.clone());
            playersender.set_text_fade_time(1.0);

            Events::fire(&PlayerChatEvent { player: playersender, message: unformatted });
        }
    }

    /// equivalent to above method but there's no sender and no console log
    #[remote(called = server, targets = server, packet = "SendMessageCallPacket")]
    pub fn send_message(message: Option<String>) {
        if let Some(ui) = Vars::ui_opt() {
            if let Some(c) = ui.chatfrag.borrow().as_ref() {
                c.add_message(message.as_deref());
            }
            crate::gen_::Sounds::uiChat().play();
        }
    }

    /// called when a server receives a chat message from a player
    #[remote(called = server, targets = client, packet = "SendChatMessageCallPacket")]
    pub fn send_chat_message(player: Option<Rc<dyn Playerc>>, message: Option<String>) {
        let server = Vars::net_server();

        // do not receive chat messages from clients that are too young or not registered
        if Vars::net().server() {
            if let Some(p) = &player {
                if let Some(con) = p.con().clone() {
                    if Time::time_since_millis(con.data().connect_time) < 500 || !con.data().has_connected || !p.is_added() {
                        return;
                    }
                }
            }
        }

        // detect and kick for foul play
        if let Some(p) = &player {
            if let Some(con) = p.con().clone() {
                let allowed = con.data().chat_rate.allow(2000, Config::chat_spam_limit().num());
                if !allowed {
                    con.kick_reason(KickReason::kick);
                    con.blacklist();
                    return;
                }
            }
        }

        let Some(mut message) = message else { return };

        if message.chars().count() as i32 > Vars::maxTextLength {
            std::panic::panic_any(crate::net::validate_exception::ValidateException::new(player.clone(), "Player has sent a message above the text limit."));
        }

        message = message.replace('\n', "");

        let player_rc = player.clone().expect("player");
        Events::fire(&PlayerChatEvent { player: player_rc.clone(), message: message.clone() });

        // log commands before they are handled
        let prefix = server.client_commands.borrow().get_prefix().to_string();
        if message.starts_with(&prefix) && Config::log_commands().bool() {
            // log with brackets
            Log::info("<&fi@: @&fr>", &[&format!("&lk{}", player_rc.plain_name()), &format!("&lw{message}")]);
        }

        // check if it's a command
        let response = server.client_commands.borrow().handle_message_params(Some(&message), Some(&player_rc));
        if response.type_ == arc_core::util::command_handler::ResponseType::noCommand {
            // no command to handle
            let Some(filtered) = server.admins().filter_message(&player_rc, &message) else {
                // suppress chat message if it's filtered out
                return;
            };
            message = filtered;

            // special case; graphical server needs to see its message
            if !Vars::headless() {
                Self::send_message_from(Some((server.chat_formatter.borrow())(Some(&player_rc), &message)), Some(message.clone()), Some(player_rc.clone()));
            }

            // server console logging
            Log::info("&fi@: @", &[&format!("&lc{}", player_rc.plain_name()), &format!("&lw{message}")]);

            // invoke event for all clients but also locally
            // this is required so other clients get the correct name even if they don't know who's sending it yet
            crate::gen_::call::Call::send_message_from(Some((server.chat_formatter.borrow())(Some(&player_rc), &message)), Some(message.clone()), Some(player_rc.clone()));
        } else {
            // a command was sent, now get the output
            if response.type_ != arc_core::util::command_handler::ResponseType::valid {
                let text = (server.invalid_handler.borrow())(&player_rc, &response);
                if let Some(text) = text {
                    player_rc.send_message(&text);
                }
            }
        }
    }

    #[remote(targets = client, priority = high, packet = "PingCallPacket")]
    pub fn ping(player: Option<Rc<dyn Playerc>>, time: i64) {
        if let Some(con) = player.and_then(|p| p.con().clone()) {
            crate::gen_::call::Call::ping_response_con(&*con, time);
        }
    }

    #[remote(called = client, variants = one, priority = high, packet = "ConnectCallPacket")]
    pub fn connect(ip: Option<String>, port: i32) {
        let ip = ip.unwrap_or_default();
        if !Vars::steam() && (ip.starts_with("steam:") || ip.starts_with("steamserver:")) {
            return;
        }
        Vars::net_client().disconnect_quietly();
        Vars::logic().reset();

        if let Some(j) = Vars::ui().join.borrow().as_ref() {
            j.connect_to(&ip, port);
        }
    }

    #[remote(variants = one, packet = "PingResponseCallPacket")]
    pub fn ping_response(time: i64) {
        Vars::net_client().ping.set(Time::time_since_millis(time));
    }

    #[remote(variants = one, packet = "TraceInfoCallPacket")]
    pub fn trace_info(player: Option<Rc<dyn Playerc>>, info: TraceInfo) {
        if let (Some(player), Some(ui)) = (player, Vars::ui_opt()) {
            if let Some(t) = ui.traces.borrow().as_ref() {
                t.show(&*player, &info);
            }
        }
    }

    #[remote(variants = one, priority = high, packet = "KickCallPacket2")]
    pub fn kick_reason(reason: KickReason) {
        Vars::net_client().disconnect_quietly();
        Vars::logic().reset();

        let Some(ui) = Vars::ui_opt() else { return };
        if reason == KickReason::serverRestarting {
            if let Some(j) = ui.join.borrow().as_ref() {
                j.reconnect();
            }
            return;
        }

        if !reason.quiet() {
            match reason.extra_text() {
                Some(extra) => ui.show_text(&reason.to_string_(), &extra),
                None => ui.show_text("@disconnect", &reason.to_string_()),
            }
        }
        ui.loadfrag.borrow().as_ref().unwrap().hide();
    }

    #[remote(variants = one, priority = high, packet = "KickCallPacket")]
    pub fn kick(reason: Option<String>) {
        Vars::net_client().disconnect_quietly();
        Vars::logic().reset();
        if let Some(ui) = Vars::ui_opt() {
            ui.show_text_align("@disconnect", &reason.unwrap_or_default(), arc_core::util::align::Align::left);
            ui.loadfrag.borrow().as_ref().unwrap().hide();
        }
    }

    #[remote(variants = both, packet = "SetRulesCallPacket")]
    pub fn set_rules(rules: Rules) {
        Vars::state().rules = rules;
    }

    #[remote(variants = both, packet = "SetRuleCallPacket")]
    pub fn set_rule(rule: Option<String>, json_data: Option<String>) {
        // readField searches for the specified value, so create a fake parent for it.
        let (Some(rule), Some(json_data)) = (rule, json_data) else { return };
        let result = arc_core::rt::throwable::try_catch(|| {
            let tmp = arc_core::util::serialization::json_value::JsonValue::new(arc_core::util::serialization::json_value::ValueType::object);
            tmp.add_child_named(Some(&rule), arc_core::util::serialization::json_reader::JsonReader::new().parse(&json_data));
            let rules = arc_core::rt::reflect::ToValue::to_value(&Vars::state().rules);
            crate::io::json_io::JsonIO::json().read_field_named(&rules, &rule, &tmp).unwrap_or_else(|e| panic!("{e}"));
            Vars::state().rules = <Rules as arc_core::rt::reflect::FromValue>::from_value(&rules);
        });
        if let Err(error) = result {
            Log::err("Failed to read rule", &[]);
            Log::err("@", &[&error.stack_trace_string()]);
        }
    }

    /// NOTE: avoid using this, runs into packet/buffer size limitations
    #[remote(variants = both, packet = "SetObjectivesCallPacket")]
    pub fn set_objectives(executor: MapObjectives) {
        Vars::state().rules.objectives = executor;
    }

    #[remote(variants = both, called = server, packet = "ClearObjectivesCallPacket")]
    pub fn clear_objectives() {
        Vars::state().rules.objectives.clear();
    }

    #[remote(variants = both, called = server, packet = "CompleteObjectiveCallPacket")]
    pub fn complete_objective(index: i32) {
        let obj = Vars::state().rules.objectives.get(index);
        if let Some(obj) = obj {
            crate::game::map_objectives::with_objective(&obj, |o| o.done());
        }
    }

    #[remote(variants = both, packet = "WorldDataBeginCallPacket")]
    pub fn world_data_begin() {
        Groups::clear();
        let client = Vars::net_client();
        client.removed.borrow_mut().clear();
        Vars::logic().reset();
        client.connecting.set(true);

        Vars::net().set_client_loaded(false);

        if let Some(ui) = Vars::ui_opt() {
            let lf = ui.loadfrag.borrow();
            let lf = lf.as_ref().unwrap();
            lf.show_text("@connecting.establish");
            lf.set_button(Rc::new(|| {
                Vars::ui().loadfrag.borrow().as_ref().unwrap().hide();
                Vars::net_client().disconnect_quietly();
            }));
        }
    }

    #[remote(variants = one, packet = "SetPositionCallPacket")]
    pub fn set_position(x: f32, y: f32) {
        let Some(player) = Vars::player_opt() else { return };
        if player.dead() {
            return;
        }
        if let Some(unit) = player.unit_ref() {
            crate::gen_::Posc::set(&*unit, x, y);
        }
        crate::gen_::Posc::set(&*player, x, y);
    }

    #[remote(variants = both, unreliable, packet = "SetCameraPositionCallPacket")]
    pub fn set_camera_position(x: f32, y: f32) {
        if arc_core::core::Core::has_camera() {
            arc_core::core::Core::camera().position.set_xy(x, y);
        }
    }

    #[remote(packet = "PlayerDisconnectCallPacket")]
    pub fn player_disconnect(playerid: i32) {
        if let Some(client) = Vars::net_client_opt() {
            client.add_removed_entity(playerid);
        }
        Groups::player().remove_by_id(playerid);
    }

    /// `readSyncEntity(DataInputStream input, Reads read)`: `input` and `read` wrap the same stream in Java, so everything is
    /// read through `read`.
    pub fn read_sync_entity(read: &mut Reads) {
        let id = read.i();
        let type_id = read.b();

        let mut entity: Option<Rc<dyn Syncc>> = Groups::sync().get_by_id(id);
        let (mut add, mut created) = (false, false);

        if entity.is_none() && Vars::player_opt().is_some_and(|p| id == p.id()) {
            entity = Vars::player_opt().and_then(|p| p.rc_syncc());
            add = true;
        }

        // entity must not be added yet, so create it
        let entity = match entity {
            Some(e) => e,
            None => {
                let prov = EntityMapping::map(type_id as u8 as i32).unwrap_or_else(|| panic!("NullPointerException: no entity with class id {}", type_id as u8));
                let e = prov().rc_syncc().expect("Syncc");
                e.set_id(id);
                if !Vars::net_client().is_entity_used(e.id()) {
                    add = true;
                }
                created = true;
                e
            }
        };

        // read the entity
        entity.read_sync(read);

        if created {
            // snap initial starting position
            entity.snap_sync();
        }

        if add {
            entity.add();
            Vars::net_client().add_removed_entity(entity.id());
        }
    }

    #[remote(variants = both, priority = low, unreliable, packet = "EntitySnapshotCallPacket")]
    pub fn entity_snapshot(amount: i16, data: Vec<u8>) {
        let client = Vars::net_client();
        client.last_snapshot_timestamp.set(Time::millis());
        let mut input = DataInputStream::new(std::io::Cursor::new(data));
        let mut reads = Reads::new(&mut input);
        let result = arc_core::rt::throwable::try_catch(|| {
            for _ in 0..amount {
                Self::read_sync_entity(&mut reads);
            }
        });
        if let Err(e) = result {
            // don't disconnect, just log it
            Log::err("Error reading entity snapshot", &[]);
            Log::err("@", &[&e.stack_trace_string()]);
        }
    }

    #[remote(variants = one, priority = low, unreliable, packet = "HiddenSnapshotCallPacket")]
    pub fn hidden_snapshot(ids: IntSeq) {
        for i in 0..ids.size {
            let id = ids.items[i as usize];
            if let Some(entity) = Groups::sync().get_by_id(id) {
                entity.handle_sync_hidden();
            }
        }
    }

    #[remote(variants = both, priority = low, unreliable, packet = "BlockSnapshotCallPacket")]
    pub fn block_snapshot(amount: i16, data: Vec<u8>) {
        let mut input = DataInputStream::new(std::io::Cursor::new(data));
        let result = (|| -> std::io::Result<()> {
            for _ in 0..amount {
                let pos = input.read_int()?;
                let block = input.read_short()?;
                let tile = Vars::world().tile_pos(pos);
                let Some(build) = tile.as_ref().and_then(|t| t.build()) else {
                    Log::warn("Missing entity at @. Skipping block snapshot.", &[&pos]);
                    break;
                };
                if build.block().id.get() != block {
                    Log::warn("Block ID mismatch at @: @ != @. Skipping block snapshot.", &[&pos, &build.block().id.get(), &block]);
                    break;
                }
                let mut reads = Reads::new(&mut input);
                build.read_sync(&mut reads, build.version());
            }
            Ok(())
        })();
        if let Err(e) = result {
            Log::err("@", &[&e]);
        }
    }

    #[remote(priority = low, unreliable, packet = "StateSnapshotCallPacket")]
    pub fn state_snapshot(wave_time: f32, wave: i32, enemies: i32, paused: bool, game_over: bool, time_data: i32, tps: i8, rand0: i64, rand1: i64, core_data: Vec<u8>) {
        let state = Vars::state();
        if wave > state.wave {
            state.wave = wave;
            Events::fire(&WaveEvent);
        }

        state.game_over = game_over;
        state.wavetime = wave_time;
        state.wave = wave;
        state.enemies = enemies;
        if !state.is_menu() {
            state.set(if paused { State::paused } else { State::playing });
        }
        state.server_tps = tps as u8 as i32;

        // note that this is far from a guarantee that random state is synced - tiny changes in delta and ping can throw everything off again.
        // syncing will only make much of a difference when rand() is called infrequently
        crate::logic::global_vars::GlobalVars::with_rand(|r| {
            r.seed0 = rand0;
            r.seed1 = rand1;
        });

        Vars::universe().update_net_seconds(time_data);

        let mut input = DataInputStream::new(std::io::Cursor::new(core_data));
        let result = (|| -> std::io::Result<()> {
            let teams = input.read_unsigned_byte()?;
            for _ in 0..teams {
                let team = input.read_unsigned_byte()?;
                let data = crate::game::team::Team::all()[team as usize].expect("team").data();
                let mut reads = Reads::new(&mut input);
                if let Some(core) = data.cores.borrow().first() {
                    core.items().as_mut().unwrap().read(&mut reads);
                } else {
                    crate::world::modules::item_module::ItemModule::new().read(&mut reads);
                }
            }
            Ok(())
        })();
        if let Err(e) = result {
            panic!("RuntimeException: {e}");
        }
    }

    /// Resets the world data timeout counter.
    /// `resetTimeout()`
    pub fn reset_timeout(&self) {
        self.timeout_time.set(0.0);
    }

    /// `isConnecting()`
    pub fn is_connecting(&self) -> bool {
        self.connecting.get()
    }

    /// `getPing()`
    pub fn get_ping(&self) -> i32 {
        self.ping.get() as i32
    }

    /// `reset()`
    fn reset(&self) {
        Vars::net().set_client_loaded(false);
        self.removed.borrow_mut().clear();
        self.timeout_time.set(0.0);
        self.connecting.set(true);
        self.quiet_reset.set(false);
        self.quiet.set(false);
        self.last_sent.set(0);
        self.last_snapshot_timestamp.set(0);

        Groups::clear();
        if let Some(ui) = Vars::ui_opt() {
            if let Some(c) = ui.chatfrag.borrow().as_ref() {
                c.clear_messages_pub();
            }
        }
    }

    /// `beginConnecting()`
    pub fn begin_connecting(&self) {
        self.connecting.set(true);
    }

    /// Disconnects, resetting state to the menu.
    /// `disconnectQuietly()`
    pub fn disconnect_quietly(&self) {
        self.quiet.set(true);
        self.connecting.set(false);
        Vars::net().disconnect();
    }

    /// Disconnects, causing no further changes or reset.
    /// `disconnectNoReset()`
    pub fn disconnect_no_reset(&self) {
        self.quiet.set(true);
        self.quiet_reset.set(true);
        Vars::net().disconnect();
    }

    /// When set, any disconnects will be ignored and no dialogs will be shown.
    /// `setQuiet()`
    pub fn set_quiet(&self) {
        self.quiet.set(true);
    }

    /// `clearRemovedEntity(int id)`
    pub fn clear_removed_entity(&self, id: i32) {
        self.removed.borrow_mut().remove(id);
    }

    /// `addRemovedEntity(int id)`
    pub fn add_removed_entity(&self, id: i32) {
        self.removed.borrow_mut().add(id);
    }

    /// `isEntityUsed(int id)`
    pub fn is_entity_used(&self, id: i32) -> bool {
        self.removed.borrow().contains(id)
    }

    /// `update()`
    pub fn update(&self) {
        if !Vars::net().client() {
            return;
        }

        let state = Vars::state();
        if state.is_game() {
            if !self.connecting.get() {
                self.sync();

                // timeout if UDP snapshot packets are not received for a while
                if self.last_snapshot_timestamp.get() > 0 && Time::time_since_millis(self.last_snapshot_timestamp.get()) > ENTITY_SNAPSHOT_TIMEOUT {
                    Log::err("Timed out after not received UDP snapshots.", &[]);
                    self.quiet.set(true);
                    if let Some(ui) = Vars::ui_opt() {
                        ui.show_error_message("@disconnect.snapshottimeout");
                    }
                    Vars::net().disconnect();
                    self.last_snapshot_timestamp.set(0);
                }
            }
        } else if !self.connecting.get() {
            Vars::net().disconnect();
        } else {
            // ...must be connecting
            self.timeout_time.set(self.timeout_time.get() + Time::get().delta);
            if self.timeout_time.get() > DATA_TIMEOUT {
                Log::err("Failed to load data!", &[]);
                self.quiet.set(true);
                if let Some(ui) = Vars::ui_opt() {
                    ui.loadfrag.borrow().as_ref().unwrap().hide();
                    ui.show_error_message("@disconnect.data");
                }
                Vars::net().disconnect();
                self.timeout_time.set(0.0);
            }
        }
    }

    /// `sync()`: sends the client snapshots, pings and the build plan previews.
    fn sync(&self) {
        use crate::gen_::{Builderc, Posc};
        let player = Vars::player();
        if self.player_sync_time.borrow_mut().poll() {
            let dead = player.dead();
            let unit = if dead { None } else { player.unit_ref() };
            let uid = if dead || unit.is_none() { -1 } else { unit.as_ref().map_or(-1, |u| crate::gen_::Entityc::id(&**u)) };
            let input = Vars::control().input();

            crate::gen_::call::Call::client_snapshot(
                self.last_sent.replace(self.last_sent.get() + 1),
                uid,
                dead,
                if dead { Posc::x(&*player) } else { unit.as_ref().map_or(0.0, |u| Posc::x(&**u)) },
                if dead { Posc::y(&*player) } else { unit.as_ref().map_or(0.0, |u| Posc::y(&**u)) },
                if dead { 0.0 } else { unit.as_ref().map_or(0.0, |u| u.aim_x()) },
                if dead { 0.0 } else { unit.as_ref().map_or(0.0, |u| u.aim_y()) },
                unit.as_ref().map_or(0.0, |u| u.rotation()),
                unit.as_ref().and_then(|u| u.as_mechc().map(|m| m.base_rotation())).unwrap_or(0.0),
                unit.as_ref().map_or(0.0, |u| u.vel().x),
                unit.as_ref().map_or(0.0, |u| u.vel().y),
                if dead { None } else { unit.as_ref().and_then(|u| u.mine_tile()) },
                player.boosting(),
                player.shooting(),
                Vars::ui_opt().is_some_and(|ui| ui.chatfrag.borrow().as_ref().is_some_and(|c| c.shown())),
                input.is_building.get(),
                player.selected_block(),
                player.selected_rotation(),
                if player.is_builder() { unit.as_ref().map(|u| Builderc::plans(&**u).clone()).unwrap_or_default() } else { Default::default() },
                Core::camera().position.x,
                Core::camera().position.y,
                Core::camera().width,
                Core::camera().height,
            );
        }

        if self.ping_time.borrow_mut().poll() {
            crate::gen_::call::Call::ping(Time::millis());
        }

        if self.plan_sync_time.borrow_mut().poll() {
            let id = player.last_preview_plan_group() + 1;
            player.set_last_preview_plan_group(id);

            let mut plans_out: Vec<Rc<crate::entities::units::build_plan::BuildPlan>> = Vec::new();
            Vars::control().input().get_synced_plans(&mut plans_out);
            plans_out.truncate(Vars::maxPlayerPreviewPlans as usize);

            if plans_out.is_empty() {
                crate::gen_::call::Call::client_plan_snapshot(id, None);
            } else {
                // max snapshot size = 800
                // max reasonable plan size = 12
                // divide the two to get the size of plan batches
                const CHUNK_SIZE: usize = 900 / 12;

                if plans_out.len() < CHUNK_SIZE {
                    crate::gen_::call::Call::client_plan_snapshot(id, Some(plans_out));
                } else {
                    for chunk in plans_out.chunks(CHUNK_SIZE) {
                        crate::gen_::call::Call::client_plan_snapshot(id, Some(chunk.to_vec()));
                    }
                }
            }
        }
    }

    /// `getUsid(String ip)`
    pub fn get_usid(&self, ip: &str) -> String {
        // consistently use the latter part of an IP, if possible
        let ip = match ip.find('/') {
            Some(i) => &ip[i + 1..],
            None => ip,
        };

        let key = format!("usid-{ip}");
        if let Some(v) = Core::settings().get_string_or(&key, None) {
            v
        } else {
            let mut bytes = [0i8; 8];
            let mut rand = arc_core::math::rand::Rand::new();
            rand.next_bytes(&mut bytes);
            let result = arc_core::util::serialization::base64_coder::Base64Coder::encode(&bytes.iter().map(|b| *b as u8).collect::<Vec<u8>>());
            Core::settings().put(&key, result.clone());
            result
        }
    }
}
