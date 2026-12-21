// port of: Mindustry-160.8/core/src/mindustry/core/NetServer.java

// PORT-INCOMPLETE: Steam (`SteamAdmin`), the graphical-server branches of `update`
// (`ui.loadfrag`), `platform.updateRPC`, `control.input.getSyncedPlans` (local player plans), the world/asset streaming
// executors (`mainExecutor.submit`: the packing runs inline), `NetworkIO.writeAssets` (assets), the `data.cores.first().items`
// ... when `Vars.state.data` has external assets, `Call.worldDataBegin`'s asset flow.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::int_seq::IntSeq;
use arc_core::struct_::int_set::IntSet;
use arc_core::struct_::object_int_map::ObjectIntMap;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::util::command_handler::{CommandHandler, CommandResponse};
use arc_core::util::log::Log;
use arc_core::util::strings::Strings;
use arc_core::util::time::Time;
use arc_core::util::timekeeper::Timekeeper;
use crate::world::modules::block_module::BlockModule;
use mindustry_attrs::remote;

use crate::content::blocks::Blocks;
use crate::core::game_state::State;
use crate::entities::units::build_plan::BuildPlan;
use crate::game::event_type::{AdminRequestEvent, ConnectPacketEvent, ConnectionEvent, PlayerConnect, PlayerConnectionConfirmed, PlayerJoin, PlayerLeave};
use crate::game::team::Team;
use crate::gen_::call::Call;
use crate::gen_::{Buildingc, Groups, Player, Playerc, Syncc};
use crate::io::type_io::JObj;
use crate::net::administration::{ActionType, Administration, Config, TraceInfo};
use crate::net::net_connection::NetConnection;
use crate::net::packets::{AdminAction, ConnectPacket, KickReason};
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::meta::block_flag::BlockFlag;
use crate::world::tile::Tile;

/// note that snapshots are compressed, so the max snapshot size here is above the typical UDP safe limit
const MAX_SNAPSHOT_SIZE: usize = 800;
/// If a player goes away of their server-side coordinates by this distance, they get teleported back.
const CORRECT_DIST: f32 = Vars::tilesize as f32 * 14.0;

pub type TeamAssigner = Rc<dyn Fn(&Rc<dyn Playerc>, &[Rc<dyn Playerc>]) -> Option<&'static Team>>;
/// @return text to be placed before player name
pub type ChatFormatter = Rc<dyn Fn(Option<&Rc<dyn Playerc>>, &str) -> String>;
pub type InvalidCommandHandler = Rc<dyn Fn(&Rc<dyn Playerc>, &CommandResponse<Rc<dyn Playerc>>) -> Option<String>>;

/// `NetServer.VoteSession`
pub struct VoteSession {
    pub target: Rc<dyn Playerc>,
    voted: RefCell<ObjectIntMap<String>>,
    task: RefCell<Option<arc_core::util::timer::Task>>,
    votes: Cell<i32>,
}

/// `NetServer`
pub struct NetServer {
    pub admins: &'static Administration,
    pub client_commands: RefCell<CommandHandler<Rc<dyn Playerc>>>,
    pub assigner: RefCell<TeamAssigner>,
    /// Converts a message + NULLABLE player sender into a single string. Override for custom prefixes/suffixes.
    pub chat_formatter: RefCell<ChatFormatter>,
    /// Handles an incorrect command response. Returns text that will be sent to player. Override for customisation.
    pub invalid_handler: RefCell<InvalidCommandHandler>,

    closing: Cell<bool>,
    pvp_auto_paused: Cell<bool>,
    build_health_changed: RefCell<IntSet>,

    /// Current kick session.
    pub currently_kicking: RefCell<Option<Rc<VoteSession>>>,

    /// Stream for writing player sync data to.
    sync_stream: RefCell<Vec<u8>>,
    /// Packet handlers for custom types of messages.
    custom_packet_handlers: RefCell<ObjectMap<String, Vec<Rc<dyn Fn(&Rc<dyn Playerc>, &str)>>>>,
    /// Packet handlers for custom types of messages - binary version.
    custom_binary_packet_handlers: RefCell<ObjectMap<String, Vec<Rc<dyn Fn(&Rc<dyn Playerc>, &[u8])>>>>,
    /// Packet handlers for logic client data
    logic_client_data_handlers: RefCell<ObjectMap<String, Vec<Rc<dyn Fn(&Rc<dyn Playerc>, Option<&JObj>)>>>>,
    /// Used for entity snapshot timing.
    pub snapshot_sync_time: Cell<i64>,

    block_sync_time: RefCell<Timekeeper>,
    health_sync_time: RefCell<Timekeeper>,
    plan_preview_sync_time: RefCell<Timekeeper>,
}

/// Duration of a kick in seconds.
pub const KICK_DURATION: i32 = 60 * 60;
/// Voting round duration in seconds.
pub const VOTE_DURATION: f32 = 0.5 * 60.0;
/// Cooldown between votes in seconds.
pub const VOTE_COOLDOWN: i32 = 60 * 5;

impl VoteSession {
    /// `VoteSession(Player target)`
    pub fn new(target: Rc<dyn Playerc>) -> Rc<VoteSession> {
        let session = Rc::new(VoteSession { target, voted: RefCell::new(ObjectIntMap::new()), task: RefCell::new(None), votes: Cell::new(0) });
        let weak = Rc::downgrade(&session);
        let task = arc_core::util::timer::Timer::schedule_runnable(
            move || {
                let Some(session) = weak.upgrade() else { return };
                if !session.check_pass() {
                    Call::send_message(Some(Strings::format("[lightgray]Vote failed. Not enough votes to kick[orange] @[lightgray].", &[&session.target.name()])));
                    *Vars::net_server().currently_kicking.borrow_mut() = None;
                    session.cancel();
                }
            },
            VOTE_DURATION,
        );
        *session.task.borrow_mut() = Some(task);
        session
    }

    /// `task.cancel()`
    pub fn cancel(&self) {
        if let Some(t) = self.task.borrow().as_ref() {
            t.cancel();
        }
    }

    /// `vote(Player player, int d)`
    pub fn vote(&self, player: &Rc<dyn Playerc>, d: i32) {
        let admins = Vars::net_server_admins();
        let last_ip = admins.get_info(&player.uuid()).borrow().last_ip.clone();
        let last_vote = self.voted.borrow().get_or(&player.uuid(), 0) | self.voted.borrow().get_or(&last_ip, 0);
        self.votes.set(self.votes.get() - last_vote);

        self.votes.set(self.votes.get() + d);
        self.voted.borrow_mut().put(player.uuid(), d);
        self.voted.borrow_mut().put(last_ip, d);

        Call::send_message(Some(Strings::format(
            "[lightgray]@[lightgray] has voted on kicking[orange] @[lightgray].[accent] (@/@)\n[lightgray]Type[orange] /vote <y/n>[] to agree.",
            &[&player.name(), &self.target.name(), &self.votes.get(), &Vars::net_server().votes_required()],
        )));

        self.check_pass();
    }

    /// `checkPass()`
    pub fn check_pass(&self) -> bool {
        if self.votes.get() >= Vars::net_server().votes_required() {
            Call::send_message(Some(Strings::format(
                "[orange]Vote passed.[scarlet] @[orange] will be banned from the server for @ minutes.",
                &[&self.target.name(), &(KICK_DURATION / 60)],
            )));
            let uuid = self.target.uuid();
            Groups::player().each_filter(|p| p.uuid() == uuid, |p| p.kick_duration(KickReason::vote, KICK_DURATION as i64 * 1000));
            *Vars::net_server().currently_kicking.borrow_mut() = None;
            self.cancel();
            return true;
        }
        false
    }
}

impl NetServer {
    /// `NetServer()`
    pub fn new() -> NetServer {
        Vars::set_net_server_admins(Administration::new());
        let admins = Vars::net_server_admins();

        let assigner: TeamAssigner = Rc::new(|player, players| {
            let state = Vars::state();
            if state.rules.pvp {
                // find team with minimum amount of players and auto-assign player to that.
                let active = state.teams.get_active();
                let mut best: Option<(f32, &'static Team)> = None;
                for data in active {
                    let score = if (std::ptr::eq(state.rules.wave_team, data.team) && state.rules.waves)
                        || !data.has_core()
                        || std::ptr::eq(data.team, Team::derelict())
                        || !data.team.rules().protect_cores
                    {
                        i32::MAX as f32
                    } else {
                        let mut count = 0;
                        for other in players {
                            if std::ptr::eq(other.team(), data.team) && !Rc::ptr_eq(other, player) {
                                count += 1;
                            }
                        }
                        count as f32 + Mathf::random_range(-0.1, 0.1) // if several have the same playercount pick random
                    };
                    if best.is_none_or(|(b, _)| score < b) {
                        best = Some((score, data.team));
                    }
                }
                return best.map(|(_, t)| t);
            }

            Some(state.rules.default_team)
        });

        let chat_formatter: ChatFormatter = Rc::new(|player, message| match player {
            None => message.to_string(),
            Some(p) => format!("[coral][[{}[coral]]:[white] {}", p.colored_name(), message),
        });

        let invalid_handler: InvalidCommandHandler = Rc::new(|_player, response| {
            use arc_core::util::command_handler::ResponseType as R;
            if response.type_ == R::manyArguments {
                let c = response.command.as_ref().unwrap();
                Some(format!("[scarlet]Too many arguments. Usage:[lightgray] {}[gray] {}", c.text, c.param_text))
            } else if response.type_ == R::fewArguments {
                let c = response.command.as_ref().unwrap();
                Some(format!("[scarlet]Too few arguments. Usage:[lightgray] {}[gray] {}", c.text, c.param_text))
            } else {
                // unknown command
                let mut min_dst = 0;
                let mut closest: Option<String> = None;

                for command in Vars::net_server().client_commands.borrow().get_command_list().iter() {
                    let dst = Strings::levenshtein(&command.text, response.run_command.as_deref().unwrap_or(""));
                    if dst < 3 && (closest.is_none() || dst < min_dst) {
                        min_dst = dst;
                        closest = Some(command.text.clone());
                    }
                }

                match closest {
                    Some(c) => Some(format!("[scarlet]Unknown command. Did you mean \"[lightgray]{c}[]\"?")),
                    None => Some("[scarlet]Unknown command. Check [lightgray]/help[scarlet].".to_string()),
                }
            }
        });

        let server = NetServer {
            admins,
            client_commands: RefCell::new(CommandHandler::new("/")),
            assigner: RefCell::new(assigner),
            chat_formatter: RefCell::new(chat_formatter),
            invalid_handler: RefCell::new(invalid_handler),
            closing: Cell::new(false),
            pvp_auto_paused: Cell::new(true),
            build_health_changed: RefCell::new(IntSet::new()),
            currently_kicking: RefCell::new(None),
            sync_stream: RefCell::new(Vec::new()),
            custom_packet_handlers: RefCell::new(ObjectMap::new()),
            custom_binary_packet_handlers: RefCell::new(ObjectMap::new()),
            logic_client_data_handlers: RefCell::new(ObjectMap::new()),
            snapshot_sync_time: Cell::new(0),
            block_sync_time: RefCell::new(Timekeeper::of_seconds(6.0)),
            health_sync_time: RefCell::new(Timekeeper::of_seconds(0.5)),
            plan_preview_sync_time: RefCell::new(Timekeeper::of_seconds(0.5)),
        };
        server.register_net_handlers();
        server.register_commands();
        server
    }

    /// `admins`
    pub fn admins(&self) -> &'static Administration {
        self.admins
    }

    /// The `net.handleServer(...)` listeners of the constructor.
    fn register_net_handlers(&self) {
        let net = Vars::net();
        net.handle_server::<crate::net::packets::Connect>(|con, connect| {
            Events::fire(&ConnectionEvent { connection: con.clone() });
            let admins = Vars::net_server_admins();
            let addr = connect.address_tcp.clone().unwrap_or_default();

            if admins.is_ip_banned(&addr) || admins.is_subnet_banned(&addr) {
                if Vars::steam() && crate::net::steam_admin::is_banned(&addr) {
                    con.kick_message("You have been banned from Steam lobbies for disruptive and shameful behavior.");
                } else {
                    con.kick_reason(KickReason::banned);
                }
            }
        });

        net.handle_server::<crate::net::packets::Disconnect>(|con, packet| {
            let player = con.data().player.clone();
            if let Some(p) = player {
                Self::on_disconnect(&p, packet.reason.as_deref().unwrap_or("null"));
            }
        });

        net.handle_server::<ConnectPacket>(|con, packet| Vars::net_server().handle_connect_packet(con, packet));
    }

    /// The body of the `ConnectPacket` listener.
    fn handle_connect_packet(&self, con: &Arc<dyn NetConnection>, packet: &mut ConnectPacket) {
        let admins = self.admins;
        if con.data().kicked {
            return;
        }

        // PORT-INCOMPLETE: steam addresses (`con.address.startsWith("steam:")`)

        Events::fire(&ConnectPacketEvent { connection: con.clone(), packet: crate::net::packets::ConnectPacket::default() });

        con.data().connect_time = Time::millis();

        let uuid = packet.uuid.clone().unwrap_or_else(|| "null".to_string());
        let address = con.address().to_string();

        if admins.is_ip_banned(&address) || admins.is_subnet_banned(&address) || con.data().kicked || !con.is_connected() {
            return;
        }

        if admins.check_uuid_changes(&address, &uuid) {
            Log::info("Banning IP @ due to more than @ ID changes in @ hour(s).", &[&address, &Config::uuid_change_limit().num(), &Config::uuid_change_time_period().num()]);
            con.kick_reason(KickReason::banned);
            return;
        }

        if con.data().has_begun_connecting {
            con.kick_reason(KickReason::idInUse);
            return;
        }

        let info = admins.get_info(&uuid);

        con.data().has_begun_connecting = true;
        con.data().mobile = packet.mobile;

        if packet.uuid.is_none() || packet.usid.is_none() {
            con.kick_reason(KickReason::idInUse);
            return;
        }
        let usid = packet.usid.clone().unwrap();

        // there's no reason to tell users that their name is inappropriate, as they may try to bypass it
        if admins.is_id_banned(&uuid) || admins.is_name_banned(packet.name.as_deref().unwrap_or("")) {
            con.kick_reason(KickReason::banned);
            return;
        }

        if Time::millis() < admins.get_kick_time(&uuid, &address) {
            con.kick_reason(KickReason::recentKick);
            return;
        }

        if admins.get_player_limit() > 0 && Groups::player().size() >= admins.get_player_limit() && !admins.is_admin(&uuid, &usid) {
            con.kick_reason(KickReason::playerLimit);
            return;
        }

        let mut extra_mods: Vec<String> = packet.mods.iter().flatten().cloned().collect();
        let missing_mods = Vars::mods().get_incompatibility(&mut extra_mods);

        if !extra_mods.is_empty() || !missing_mods.is_empty() {
            // can't easily be localized since kick reasons can't have formatted text with them
            let mut result = String::from("[accent]Incompatible mods![]\n\n");
            if !missing_mods.is_empty() {
                result.push_str("Missing:[lightgray]\n");
                result.push_str("> ");
                result.push_str(&missing_mods.join("\n> "));
                result.push_str("[]\n");
            }

            if !extra_mods.is_empty() {
                result.push_str("Unnecessary mods:[lightgray]\n");
                result.push_str("> ");
                result.push_str(&extra_mods.join("\n> "));
            }
            con.kick_message_duration(&result, 0);
            return;
        }

        if !admins.is_whitelisted(&uuid, Some(&usid)) {
            info.borrow_mut().admin_usid = Some(usid.clone());
            info.borrow_mut().last_name = packet.name.clone().unwrap_or_default();
            info.borrow_mut().id = uuid.clone();
            admins.save();
            Call::info_message_con(&**con, Some("You are not whitelisted here.".to_string()));
            Log::info("&lcDo &lywhitelist add @&lc to whitelist the player &lb'@'", &[&uuid, &packet.name.clone().unwrap_or_default()]);
            con.kick_reason(KickReason::whitelist);
            return;
        }

        let version_type = crate::core::version::Version::get().type_.clone();
        let build = crate::core::version::Version::get().build;
        if packet.version_type.is_none()
            || ((packet.version == -1 || packet.version_type.as_deref() != Some(&version_type)) && build != -1 && !admins.allows_custom_clients())
        {
            con.kick_reason(if packet.version_type.as_deref() != Some(&version_type) { KickReason::typeMismatch } else { KickReason::customClient });
            return;
        }

        let prevent_duplicates = Vars::headless() && admins.is_strict();

        if prevent_duplicates {
            let pname = Strings::strip_colors(packet.name.as_deref().unwrap_or("")).trim().to_lowercase();
            if Groups::player().contains(|p| Strings::strip_colors(&p.name()).trim().to_lowercase() == pname) {
                con.kick_reason(KickReason::nameInUse);
                return;
            }

            if Groups::player().contains(|player| player.uuid() == uuid || player.usid() == usid) {
                con.data().uuid = uuid.clone();
                con.kick_reason(KickReason::idInUse);
                return;
            }

            for other_con in Vars::net().get_connections() {
                if !Arc::ptr_eq(&other_con, con) && uuid == other_con.data().uuid {
                    con.data().uuid = uuid.clone();
                    con.kick_reason(KickReason::idInUse);
                    return;
                }
            }
        }

        packet.name = Some(self.fix_name(packet.name.as_deref().unwrap_or("")));

        if packet.name.as_deref().unwrap_or("").trim().is_empty() {
            con.kick_reason(KickReason::nameEmpty);
            return;
        }

        if packet.locale.is_none() {
            packet.locale = Some("en".to_string());
        }

        let ip = address.clone();

        admins.update_player_joined(&uuid, &ip, packet.name.as_deref().unwrap());

        if packet.version != build && build != -1 && packet.version != -1 {
            con.kick_reason(if packet.version > build { KickReason::serverOutdated } else { KickReason::clientOutdated });
            return;
        }

        if packet.version == -1 {
            con.data().modclient = true;
        }

        let player: Rc<dyn Playerc> = Player::create();
        player.set_admin(admins.is_admin(&uuid, &usid) || (Vars::steam() && crate::net::steam_admin::is_admin(con.address())));
        player.set_con(Some(con.clone()));
        con.data().usid = usid.clone();
        con.data().uuid = uuid.clone();
        con.data().mobile = packet.mobile;
        player.set_name(packet.name.clone().unwrap());
        player.set_locale(packet.locale.clone().unwrap());
        {
            let mut c = player.color();
            c.set_int(packet.color);
            c.a = 1.0;
        }

        // save admin ID but don't overwrite it
        if !player.admin() && !info.borrow().admin {
            info.borrow_mut().admin_usid = Some(usid);
        }

        // `player.write(outputBuffer)`: checks that the player can be serialized
        let write_check = arc_core::rt::throwable::try_catch(|| {
            let mut buf = Vec::new();
            let mut w = arc_core::util::io::writes::Writes::new(arc_core::rt::jio::DataOutputStream::new(&mut buf));
            player.write(&mut w);
        });
        if let Err(t) = write_check {
            con.kick_reason(KickReason::nameEmpty);
            Log::err("@", &[&t.stack_trace_string()]);
            return;
        }

        con.data().player = Some(player.clone());

        // playing in pvp mode automatically assigns players to teams
        if let Some(team) = self.assign_team(&player) {
            player.set_player_team(team);
        }

        self.send_world_and_assets(&player);

        Vars::platform().update_rpc();

        Events::fire(&PlayerConnect { player });
    }

    /// `sendWorldAndAssets(Player player)`
    pub fn send_world_and_assets(&self, player: &Rc<dyn Playerc>) {
        if Vars::state().data.has_external_assets() {
            let con = player.con().clone().expect("con");
            {
                let mut d = con.data();
                d.determining_assets = true;
                d.receiving_assets = false;
                d.has_connected = false;
            }
            self.send_asset_requirements(player);
        } else {
            self.send_world_data(player);
        }
    }

    /// `init()`
    pub fn init(&self) {
        Vars::mods().each_class(|m| m.register_client_commands(&mut self.client_commands.borrow_mut()));
    }

    /// `registerCommands()`
    fn register_commands(&self) {
        let mut commands = self.client_commands.borrow_mut();

        commands.register_params("help", "[page]", "Lists all commands.", |args, player| {
            let player = player.expect("player");
            if !args.is_empty() && !Strings::can_parse_int(&args[0]) {
                player.send_message("[scarlet]'page' must be a number.");
                return;
            }
            let commands_per_page = 6;
            let mut page = if !args.is_empty() { Strings::parse_int(&args[0]) } else { 1 };
            let list_size = Vars::net_server().client_commands.borrow().get_command_list().size();
            let pages = Mathf::ceil(list_size as f32 / commands_per_page as f32);

            page -= 1;

            if page >= pages || page < 0 {
                player.send_message(&format!("[scarlet]'page' must be a number between[orange] 1[] and[orange] {pages}[scarlet]."));
                return;
            }

            let mut result = String::new();
            result.push_str(&Strings::format("[orange]-- Commands Page[lightgray] @[gray]/[lightgray]@[orange] --\n\n", &[&(page + 1), &pages]));

            let handler = Vars::net_server().client_commands.borrow();
            let list = handler.get_command_list();
            for i in (commands_per_page * page)..(commands_per_page * (page + 1)).min(list.size()) {
                let command = list.get(i);
                result.push_str(&format!("[orange] /{}[white] {}[lightgray] - {}\n", command.text, command.param_text, command.description));
            }
            player.send_message(&result);
        });

        commands.register_params("t", "<message...>", "Send a message only to your teammates.", |args, player| {
            let player = player.expect("player");
            let server = Vars::net_server();
            if let Some(message) = server.admins.filter_message(player, &args[0]) {
                let raw = format!("[#{}]<T> {}", player.team().color.get(), (server.chat_formatter.borrow())(Some(player), &message));
                let team = player.team();
                Groups::player().each_filter(|p| std::ptr::eq(p.team(), team), |o| o.send_message_full(&raw, Some(player.clone()), Some(&message)));
            }
        });

        commands.register_params("a", "<message...>", "Send a message only to admins.", |args, player| {
            let player = player.expect("player");
            if !player.admin() {
                player.send_message("[scarlet]You must be an admin to use this command.");
                return;
            }

            let raw = format!("[#{}]<A> {}", crate::graphics::pal::Pal::adminChat, (Vars::net_server().chat_formatter.borrow())(Some(player), &args[0]));
            Groups::player().each_filter(|p| p.admin(), |a| a.send_message_full(&raw, Some(player.clone()), Some(&args[0])));
        });

        // cooldowns per player
        let cooldowns: Rc<RefCell<ObjectMap<String, Timekeeper>>> = Rc::new(RefCell::new(ObjectMap::new()));

        let cd = cooldowns.clone();
        commands.register_params("votekick", "[player] [reason...]", "Vote to kick a player with a valid reason.", move |args, player| {
            let player = player.expect("player");
            let server = Vars::net_server();
            if !Config::enable_votekick().bool() {
                player.send_message("[scarlet]Vote-kick is disabled on this server.");
                return;
            }

            if Groups::player().size() < 3 {
                player.send_message("[scarlet]At least 3 players are needed to start a votekick.");
                return;
            }

            if player.is_local() {
                player.send_message("[scarlet]Just kick them yourself if you're the host.");
                return;
            }

            if server.currently_kicking.borrow().is_some() {
                player.send_message("[scarlet]A vote is already in progress.");
                return;
            }

            if args.is_empty() {
                let mut builder = String::from("[orange]Players to kick: \n");

                Groups::player().each_filter(
                    |p| !p.admin() && p.con().is_some() && !Rc::ptr_eq(p, player),
                    |p| {
                        builder.push_str(&format!("[lightgray] {}[accent] (#{})\n", p.name(), p.id()));
                    },
                );
                player.send_message(&builder);
            } else if args.len() == 1 {
                player.send_message("[orange]You need a valid reason to kick the player. Add a reason after the player name.");
            } else {
                let found: Option<Rc<dyn Playerc>> = if args[0].chars().count() > 1 && args[0].starts_with('#') && Strings::can_parse_int(&args[0][1..]) {
                    let id = Strings::parse_int(&args[0][1..]);
                    Groups::player().find(|p| p.id() == id)
                } else {
                    Groups::player().find(|p| p.name().eq_ignore_ascii_case(&args[0]))
                };

                if let Some(found) = found {
                    if Rc::ptr_eq(&found, player) {
                        player.send_message("[scarlet]You can't vote to kick yourself.");
                    } else if found.admin() {
                        player.send_message("[scarlet]Did you really expect to be able to kick an admin?");
                    } else if found.is_local() {
                        player.send_message("[scarlet]Local players cannot be kicked.");
                    } else if !std::ptr::eq(found.team(), player.team()) {
                        player.send_message("[scarlet]Only players on your team can be kicked.");
                    } else {
                        let mut cds = cd.borrow_mut();
                        let vtime = cds.get_or_insert_with(player.uuid(), || Timekeeper::of_seconds(VOTE_COOLDOWN as f32));

                        if !vtime.get() {
                            player.send_message(&format!("[scarlet]You must wait {} minutes between votekicks.", VOTE_COOLDOWN / 60));
                            return;
                        }

                        let session = VoteSession::new(found);
                        session.vote(player, 1);
                        Call::send_message(Some(Strings::format("[lightgray]Reason:[orange] @[lightgray].", &[&args[1]])));
                        vtime.reset();
                        *server.currently_kicking.borrow_mut() = Some(session);
                    }
                } else {
                    player.send_message(&format!("[scarlet]No player [orange]'{}'[scarlet] found.", args[0]));
                }
            }
        });

        commands.register_params("vote", "<y/n/c>", "Vote to kick the current player. Admins can cancel the voting with 'c'.", |arg, player| {
            let player = player.expect("player");
            let server = Vars::net_server();
            let kicking = server.currently_kicking.borrow().clone();
            let Some(kicking) = kicking else {
                player.send_message("[scarlet]Nobody is being voted on.");
                return;
            };
            if player.admin() && arg[0].eq_ignore_ascii_case("c") {
                Call::send_message(Some(Strings::format("[lightgray]Vote canceled by admin[orange] @[lightgray].", &[&player.name()])));
                kicking.cancel();
                *server.currently_kicking.borrow_mut() = None;
                return;
            }

            if player.is_local() {
                player.send_message("[scarlet]Local players can't vote. Kick the player yourself instead.");
                return;
            }

            let sign = match arg[0].to_lowercase().as_str() {
                "y" | "yes" => 1,
                "n" | "no" => -1,
                _ => 0,
            };

            // hosts can vote all they want
            let last_ip = server.admins.get_info(&player.uuid()).borrow().last_ip.clone();
            if kicking.voted.borrow().get_or(&player.uuid(), 2) == sign || kicking.voted.borrow().get_or(&last_ip, 2) == sign {
                player.send_message(&Strings::format("[scarlet]You've already voted @. Sit down.", &[&arg[0].to_lowercase()]));
                return;
            }

            if Rc::ptr_eq(&kicking.target, player) {
                player.send_message("[scarlet]You can't vote on your own trial.");
                return;
            }

            if !std::ptr::eq(kicking.target.team(), player.team()) {
                player.send_message("[scarlet]You can't vote for other teams.");
                return;
            }

            if sign == 0 {
                player.send_message("[scarlet]Vote either 'y' (yes) or 'n' (no).");
                return;
            }

            kicking.vote(player, sign);
        });

        commands.register("sync", "Re-synchronize world state.", |_args, player| {
            let player = player.expect("player");
            if player.is_local() {
                player.send_message("[scarlet]Re-synchronizing as the host is pointless.");
            } else {
                let info = player.get_info();
                if Time::time_since_millis(info.borrow().last_sync_time) < 1000 * 5 {
                    player.send_message("[scarlet]You may only /sync every 5 seconds.");
                    return;
                }

                info.borrow_mut().last_sync_time = Time::millis();
                let con = player.con().clone().expect("con");
                Call::world_data_begin_con(&*con);
                Vars::net_server().send_world_data(player);
            }
        });
    }

    /// `votesRequired()`
    pub fn votes_required(&self) -> i32 {
        2 + if Groups::player().size() > 4 { 1 } else { 0 }
    }

    /// `assignTeam(Player current)`
    pub fn assign_team(&self, current: &Rc<dyn Playerc>) -> Option<&'static Team> {
        let players: Vec<Rc<dyn Playerc>> = Groups::player().iter().collect();
        (self.assigner.borrow())(current, &players)
    }

    /// `assignTeam(Player current, Iterable<Player> players)`
    pub fn assign_team_in(&self, current: &Rc<dyn Playerc>, players: &[Rc<dyn Playerc>]) -> Option<&'static Team> {
        (self.assigner.borrow())(current, players)
    }

    /// `sendAssetRequirements(Player player)`
    pub fn send_asset_requirements(&self, player: &Rc<dyn Playerc>) {
        let hashes = crate::net::network_io::NetworkIO::asset_hashes(&Vars::state().data.get_all_external_assets());
        let con = player.con().clone().expect("con");
        Core::executor().execute(move || {
            let mut stream = Vec::new();
            crate::net::network_io::NetworkIO::write_required_assets(&mut stream, &hashes);
            con.send_stream_async(crate::net::net::Net::get_packet_id(&crate::net::packets::AssetRequirementStream::default()), stream);
        });
    }

    /// `sendWorldData(Player player)`
    pub fn send_world_data(&self, player: &Rc<dyn Playerc>) {
        let mut stream = Vec::new();
        crate::net::network_io::NetworkIO::write_world(player, &mut stream);
        let con = player.con().clone().expect("con");
        let size = stream.len() as i64;
        con.send_stream_bytes(crate::net::net::Net::packet_id_world_stream() as i8, stream);

        Log::debug("Packed @ of world data to @ (@ / @)", &[&Strings::format_byte_count(size), &player.name(), &con.address(), &player.uuid()]);
    }

    /// Streams a texture to a single connected client. This may take some time if the image is large or if the connection is poor.
    /// Make sure to call `remove_texture_from` when the image is no longer needed to prevent resource leaks.
    /// Use `PixmapIO.writePngBytes` to get Pixmap bytes. Respect `DataPatcher.maxImageSize`.
    /// Should be called on main thread to ensure correct ordering of sends (multiple with same name), and removals (remove called right after adding).
    /// `sendTexture(NetConnection con, String name, byte[] pngData)`
    pub fn send_texture_to(&self, con: &dyn NetConnection, name: &str, png_data: &[u8]) {
        let mut stream = Vec::new();
        crate::net::network_io::NetworkIO::pack_texture(&mut stream, name, png_data);
        con.send_stream_async(crate::net::net::Net::get_packet_id(&crate::net::packets::TextureStream::default()), stream);
    }

    /// Streams a texture to every connected client. See `send_texture_to` for more info.
    /// `sendTexture(String name, byte[] pngData)`
    pub fn send_texture(&self, name: &str, png_data: &[u8]) {
        let mut stream = Vec::new();
        crate::net::network_io::NetworkIO::pack_texture(&mut stream, name, png_data);
        for con in Vars::net().get_connections() {
            con.send_stream_async(crate::net::net::Net::get_packet_id(&crate::net::packets::TextureStream::default()), stream.clone());
        }
    }

    /// Removes a texture previously sent with `send_texture_to` from a single client.
    /// If called while the texture is in use, it will be replaced with a black rectangle. Do not do this.
    /// Should be called on main thread for the same reasons as `send_texture`.
    /// `removeTexture(NetConnection con, String name)`
    pub fn remove_texture_from(&self, con: &dyn NetConnection, name: &str) {
        self.send_texture_to(con, name, &[]);
    }

    /// Removes a texture previously sent with `send_texture` from every connected client.
    /// `removeTexture(String name)`
    pub fn remove_texture(&self, name: &str) {
        self.send_texture(name, &[]);
    }

    /// `addPacketHandler(String type, Cons2<Player, String> handler)`
    pub fn add_packet_handler(&self, type_: &str, handler: Rc<dyn Fn(&Rc<dyn Playerc>, &str)>) {
        self.custom_packet_handlers.borrow_mut().get_or_insert_with(type_.to_string(), Vec::new).push(handler);
    }

    /// `getPacketHandlers(String type)`
    pub fn get_packet_handlers(&self, type_: &str) -> Vec<Rc<dyn Fn(&Rc<dyn Playerc>, &str)>> {
        self.custom_packet_handlers.borrow().get(&type_.to_string()).cloned().unwrap_or_default()
    }

    /// `addBinaryPacketHandler(String type, Cons2<Player, byte[]> handler)`
    pub fn add_binary_packet_handler(&self, type_: &str, handler: Rc<dyn Fn(&Rc<dyn Playerc>, &[u8])>) {
        self.custom_binary_packet_handlers.borrow_mut().get_or_insert_with(type_.to_string(), Vec::new).push(handler);
    }

    /// `getBinaryPacketHandlers(String type)`
    pub fn get_binary_packet_handlers(&self, type_: &str) -> Vec<Rc<dyn Fn(&Rc<dyn Playerc>, &[u8])>> {
        self.custom_binary_packet_handlers.borrow().get(&type_.to_string()).cloned().unwrap_or_default()
    }

    /// `addLogicDataHandler(String type, Cons2<Player, Object> handler)`
    pub fn add_logic_data_handler(&self, type_: &str, handler: Rc<dyn Fn(&Rc<dyn Playerc>, Option<&JObj>)>) {
        self.logic_client_data_handlers.borrow_mut().get_or_insert_with(type_.to_string(), Vec::new).push(handler);
    }

    /// `onDisconnect(Player player, String reason)`
    pub fn on_disconnect(player: &Rc<dyn Playerc>, reason: &str) {
        // singleplayer multiplayer weirdness
        let Some(con) = player.con().clone() else {
            player.remove();
            return;
        };

        if !con.data().has_disconnected {
            if con.data().has_connected {
                Events::fire(&PlayerLeave { player: player.clone() });
                if Config::show_connect_messages().bool() {
                    Call::send_message(Some(format!("[accent]{}[accent] has disconnected.", player.name())));
                }
                Call::player_disconnect(player.id());
            }

            let message = Strings::format("&lb@&fi&lk has disconnected. [&lb@&fi&lk] (@)", &[&player.plain_name(), &player.uuid(), &reason]);
            if Config::show_connect_messages().bool() {
                Log::info("@", &[&message]);
            }
        }

        // force despawn the player unit upon disconnection in case the game is paused
        if let Some(u) = player.unit_ref() {
            if u.spawned_by_core() && !u.dead() {
                Call::unit_despawn(Some(u));
            }
        }

        player.remove();
        con.data().has_disconnected = true;
    }

    // these functions are for debugging only, and will be removed!

    #[remote(targets = client, variants = one, packet = "RequestDebugStatusCallPacket")]
    pub fn request_debug_status(player: Option<Rc<dyn Playerc>>) {
        let Some(player) = player else { return };
        let con = player.con().clone().expect("con");
        let flags = (if con.data().has_disconnected { 1 } else { 0 })
            | (if con.data().has_connected { 2 } else { 0 })
            | (if player.is_added() { 4 } else { 0 })
            | (if con.data().has_begun_connecting { 8 } else { 0 });

        let last = con.data().last_received_client_snapshot;
        Call::debug_status_client_con(&*con, flags, last);
        Call::debug_status_client_unreliable_con(&*con, flags, last);
    }

    #[remote(variants = both, priority = high, packet = "DebugStatusClientCallPacket")]
    pub fn debug_status_client(value: i32, last_client_snapshot: i32) {
        Self::log_client_status(true, value, last_client_snapshot);
    }

    #[remote(variants = both, priority = high, unreliable, packet = "DebugStatusClientUnreliableCallPacket")]
    pub fn debug_status_client_unreliable(value: i32, last_client_snapshot: i32) {
        Self::log_client_status(false, value, last_client_snapshot);
    }

    /// `logClientStatus(boolean reliable, int value, int lastClientSnapshot)`
    fn log_client_status(reliable: bool, value: i32, last_client_snapshot: i32) {
        Log::info(
            "@ Debug status received. disconnected = @, connected = @, added = @, begunConnecting = @ lastClientSnapshot = @",
            &[&if reliable { "[RELIABLE]" } else { "[UNRELIABLE]" }, &((value & 1) != 0), &((value & 2) != 0), &((value & 4) != 0), &((value & 8) != 0), &last_client_snapshot],
        );
    }

    #[remote(targets = client, packet = "ServerPacketReliableCallPacket")]
    pub fn server_packet_reliable(player: Option<Rc<dyn Playerc>>, type_: Option<String>, contents: Option<String>) {
        let Some(player) = player else { return };
        for c in Vars::net_server().get_packet_handlers(type_.as_deref().unwrap_or("null")) {
            c(&player, contents.as_deref().unwrap_or("null"));
        }
    }

    #[remote(targets = client, unreliable, packet = "ServerPacketUnreliableCallPacket")]
    pub fn server_packet_unreliable(player: Option<Rc<dyn Playerc>>, type_: Option<String>, contents: Option<String>) {
        Self::server_packet_reliable(player, type_, contents);
    }

    #[remote(targets = client, packet = "ServerBinaryPacketReliableCallPacket")]
    pub fn server_binary_packet_reliable(player: Option<Rc<dyn Playerc>>, type_: Option<String>, contents: Vec<u8>) {
        let Some(player) = player else { return };
        for c in Vars::net_server().get_binary_packet_handlers(type_.as_deref().unwrap_or("null")) {
            c(&player, &contents);
        }
    }

    #[remote(targets = client, unreliable, packet = "ServerBinaryPacketUnreliableCallPacket")]
    pub fn server_binary_packet_unreliable(player: Option<Rc<dyn Playerc>>, type_: Option<String>, contents: Vec<u8>) {
        Self::server_binary_packet_reliable(player, type_, contents);
    }

    #[remote(targets = client, packet = "ClientLogicDataReliableCallPacket")]
    pub fn client_logic_data_reliable(player: Option<Rc<dyn Playerc>>, channel: Option<String>, value: Option<JObj>) {
        let Some(player) = player else { return };
        let handlers = Vars::net_server().logic_client_data_handlers.borrow().get(&channel.unwrap_or_default()).cloned();
        if let Some(handlers) = handlers {
            for handler in handlers {
                handler(&player, value.as_ref());
            }
        }
    }

    #[remote(targets = client, unreliable, packet = "ClientLogicDataUnreliableCallPacket")]
    pub fn client_logic_data_unreliable(player: Option<Rc<dyn Playerc>>, channel: Option<String>, value: Option<JObj>) {
        Self::client_logic_data_reliable(player, channel, value);
    }

    /// `invalid(float f)`
    fn invalid(f: f32) -> bool {
        f.is_infinite() || f.is_nan()
    }

    /// `syncBuilding(Building build)`
    pub fn sync_building(build: Option<&Rc<dyn Buildingc>>) {
        let Some(build) = build else { return };
        let server = Vars::net_server();
        let mut data = Vec::new();
        {
            let mut w = arc_core::util::io::writes::Writes::new(arc_core::rt::jio::DataOutputStream::new(&mut data));
            w.i(build.pos());
            w.s(build.block().id.get() as i32);
            build.write_sync(&mut w);
        }
        let _ = &server.sync_stream;

        Call::block_snapshot(1, data);
    }

    #[remote(targets = client, priority = low, unreliable, packet = "RequestBlockSnapshotCallPacket")]
    pub fn request_block_snapshot(player: Option<Rc<dyn Playerc>>, pos: i32) {
        let Some(player) = player else { return };
        let build = Vars::world().build_pos(pos);
        if let Some(build) = build {
            if std::ptr::eq(build.team(), player.team()) {
                let mut data = Vec::new();
                {
                    let mut w = arc_core::util::io::writes::Writes::new(arc_core::rt::jio::DataOutputStream::new(&mut data));
                    w.i(build.pos());
                    w.s(build.block().id.get() as i32);
                    build.write_sync(&mut w);
                }
                let con = player.con().clone().expect("con");
                Call::block_snapshot_con(&*con, 1, data);
            }
        }
    }

    /// sent from the client to the server in batches with the same incrementing groupId
    #[remote(targets = client, unreliable, priority = low, packet = "ClientPlanSnapshotCallPacket")]
    pub fn client_plan_snapshot(player: Option<Rc<dyn Playerc>>, group_id: i32, plans: Option<Vec<Rc<BuildPlan>>>) {
        let Some(player) = player else { return };
        player.handle_preview_plans(group_id, plans.as_deref());
    }

    /// sent from the server to the client in batches with the same incrementing groupId
    #[remote(targets = server, unreliable, priority = low, variants = one, packet = "ClientPlanSnapshotReceivedCallPacket")]
    pub fn client_plan_snapshot_received(player: Option<Rc<dyn Playerc>>, group_id: i32, plans: Option<Vec<Rc<BuildPlan>>>) {
        Self::client_plan_snapshot(player, group_id, plans);
    }

    #[allow(clippy::if_same_then_else, clippy::too_many_arguments)]
    #[remote(targets = client, unreliable, priority = high, packet = "ClientSnapshotCallPacket")]
    pub fn client_snapshot(
        player: Option<Rc<dyn Playerc>>,
        snapshot_id: i32,
        unit_id: i32,
        dead: bool,
        x: f32,
        y: f32,
        pointer_x: f32,
        pointer_y: f32,
        rotation: f32,
        base_rotation: f32,
        x_velocity: f32,
        y_velocity: f32,
        mining: Option<Rc<Tile>>,
        boosting: bool,
        shooting: bool,
        chatting: bool,
        building: bool,
        selected_block: Option<&'static dyn BlockT>,
        selected_rotation: i32,
        plans: std::collections::VecDeque<Rc<BuildPlan>>,
        view_x: f32,
        view_y: f32,
        view_width: f32,
        view_height: f32,
    ) {
        let Some(player) = player else { return };
        let Some(con) = player.con().clone() else { return };
        if snapshot_id < con.data().last_received_client_snapshot {
            return;
        }

        let (mut x, mut y, mut x_velocity, mut y_velocity, mut pointer_x, mut pointer_y, mut rotation, mut base_rotation) =
            (x, y, x_velocity, y_velocity, pointer_x, pointer_y, rotation, base_rotation);
        // validate coordinates just in case
        if Self::invalid(x) {
            x = 0.0;
        }
        if Self::invalid(y) {
            y = 0.0;
        }
        if Self::invalid(x_velocity) {
            x_velocity = 0.0;
        }
        if Self::invalid(y_velocity) {
            y_velocity = 0.0;
        }
        if Self::invalid(pointer_x) {
            pointer_x = 0.0;
        }
        if Self::invalid(pointer_y) {
            pointer_y = 0.0;
        }
        if Self::invalid(rotation) {
            rotation = 0.0;
        }
        if Self::invalid(base_rotation) {
            base_rotation = 0.0;
        }

        let verify_position = Vars::net_server_admins().is_strict() && Vars::headless();

        {
            let mut d = con.data();
            if d.last_received_client_time == 0 {
                d.last_received_client_time = Time::millis() - 16;
            }

            d.view_x = view_x;
            d.view_y = view_y;
            d.view_width = view_width;
            d.view_height = view_height;
        }

        let mut shooting = shooting;
        let mut boosting = boosting;
        // disable shooting when a mech flies
        if !player.dead() {
            let unit = player.unit_ref().expect("unit");
            if unit.is_flying() && unit.as_mechc().is_some() {
                shooting = false;
            }
            if unit.type_().flying.get() || !unit.type_().can_boost.get() {
                boosting = false;
            }
        }

        player.set_mouse_x(pointer_x);
        player.set_mouse_y(pointer_y);
        player.set_typing(chatting);
        player.set_shooting(shooting);
        player.set_boosting(boosting);
        player.set_selected_block(selected_block);
        player.set_selected_rotation(selected_rotation);

        let unit = player.unit_ref();

        if player.is_builder() {
            let unit = unit.clone().expect("unit");
            unit.clear_building();
            unit.set_update_building(building);

            // (a null queue is read as an empty one)
            {
                for req in plans.iter() {
                    let Some(tile) = Vars::world().tile(req.x.get(), req.y.get()) else { continue };
                    let req_block = req.block.get();
                    if !req.breaking.get() && req_block.is_none() {
                        continue;
                    }
                    // auto-skip done requests
                    if req.breaking.get() && std::ptr::addr_eq(tile.block(), Blocks::air()) {
                        continue;
                    } else if !req.breaking.get()
                        && req_block.is_some_and(|b| std::ptr::addr_eq(tile.block(), b))
                        && !std::ptr::eq(tile.team(), Team::derelict())
                        && (!req_block.unwrap().rotate.get() || tile.build().is_some_and(|b| b.rotation() == req.rotation.get()))
                    {
                        continue;
                    } else if con.data().rejected_requests.iter().any(|r| r.breaking.get() == req.breaking.get() && r.x.get() == req.x.get() && r.y.get() == req.y.get()) {
                        // check if request was recently rejected, and skip it if so
                        continue;
                    } else if !Vars::net_server_admins().allow_action_tile(
                        Some(&player),
                        if req.breaking.get() { ActionType::breakBlock } else { ActionType::placeBlock },
                        Some(tile.clone()),
                        &mut |action| {
                            // make sure request is allowed by the server
                            action.block = req_block;
                            action.rotation = req.rotation.get();
                            action.config = req.config.borrow().clone();
                        },
                    ) {
                        // force the player to remove this request if that's not the case
                        Call::remove_queue_block_con(&*con, req.x.get(), req.y.get(), req.breaking.get());
                        con.data().rejected_requests.push(req.clone());
                        continue;
                    }
                    unit.plans().push_back(req.clone());
                }
            }
        }

        con.data().rejected_requests.clear();

        if !player.dead() {
            let unit = unit.expect("unit");
            unit.control_weapons_shoot(shooting, shooting);
            unit.aim_clear(pointer_x, pointer_y, true);
            unit.set_mine_tile(mining);

            let elapsed = Time::time_since_millis(con.data().last_received_client_time).min(1500);
            let max_speed = unit.speed();

            let max_move = elapsed as f32 / 1000.0 * 60.0 * max_speed * 1.1;

            // ignore the position if the player thinks they're dead, or the unit is wrong
            let ignore_position = dead || unit.id() != unit_id;
            let (mut newx, mut newy) = (unit.x(), unit.y());

            if !ignore_position {
                {
                    use arc_core::math::geom::vector::Vector;
                    unit.vel().set_xy(x_velocity, y_velocity).limit(max_speed);
                }

                let mut vector = arc_core::math::geom::vec2::Vec2::new(x, y);
                vector.sub_xy(unit.x(), unit.y());
                {
                    use arc_core::math::geom::vector::Vector;
                    vector.limit(max_move);
                }

                let (prevx, prevy) = (unit.x(), unit.y());
                if !unit.is_flying() {
                    unit.move_xy(vector.x, vector.y);
                } else {
                    unit.trns(vector.x, vector.y);
                }

                newx = unit.x();
                newy = unit.y();

                if !verify_position {
                    crate::gen_::Posc::set(&*unit, prevx, prevy);
                    newx = x;
                    newy = y;
                } else if !Mathf::within(x, y, newx, newy, CORRECT_DIST) {
                    Call::set_position_con(&*con, newx, newy); // teleport and correct position when necessary
                }
            }

            // write sync data to the buffer
            // now, put the new position, rotation and baserotation into the buffer so it can be read
            // TODO this is terrible
            let mut fbuffer = arc_core::rt::nio_typed::FloatBuffer::allocate(20);
            if unit.as_mechc().is_some() {
                fbuffer.put(base_rotation); // base rotation is optional
            }
            fbuffer.put(rotation); // rotation is always there
            fbuffer.put(newx);
            fbuffer.put(newy);
            fbuffer.flip();

            // read sync data so it can be used for interpolation for the server
            unit.read_sync_manual(&mut fbuffer);
        } else {
            crate::gen_::Posc::set(&*player, x, y);
        }

        let mut d = con.data();
        d.last_received_client_snapshot = snapshot_id;
        d.last_received_client_time = Time::millis();
    }

    #[remote(targets = client, called = server, packet = "AdminRequestCallPacket")]
    pub fn admin_request(player: Option<Rc<dyn Playerc>>, other: Option<Rc<dyn Playerc>>, action: AdminAction, params: Option<JObj>) {
        let Some(player) = player else { return };
        if !player.admin() && !player.is_local() {
            Log::warn(
                "ACCESS DENIED: Player @ / @ attempted to perform admin action '@' on '@' without proper security access.",
                &[&player.plain_name(), &player.con().as_ref().map_or("null".to_string(), |c| c.address().to_string()), &action.name(), &other.as_ref().map_or("null".to_string(), |o| o.plain_name())],
            );
            return;
        }

        let Some(other) = other.filter(|o| !((o.admin() && !player.is_local()) && !Rc::ptr_eq(o, &player))) else {
            Log::warn("@ &fi&lk[&lb@&fi&lk]&fb attempted to perform admin action on nonexistant or admin player.", &[&player.plain_name(), &player.uuid()]);
            return;
        };

        Events::fire(&AdminRequestEvent { player: player.clone(), other: Some(other.clone()), action });

        match action {
            AdminAction::wave => {
                // no verification is done, so admins can hypothetically spam waves
                // not a real issue, because server owners may want to do just that
                Vars::logic().skip_wave();
                Log::info("&lc@ &fi&lk[&lb@&fi&lk]&fb has skipped the wave.", &[&player.plain_name(), &player.uuid()]);
            }
            AdminAction::ban => {
                let (uuid, address) = {
                    let con = other.con().clone().expect("con");
                    let u = con.data().uuid.clone();
                    (u, con.address().to_string())
                };
                Vars::net_server_admins().ban_player_id(&uuid);
                Vars::net_server_admins().ban_player_ip(&address);
                other.kick(KickReason::banned);
                Log::info("&lc@ &fi&lk[&lb@&fi&lk]&fb has banned @ &fi&lk[&lb@&fi&lk]&fb.", &[&player.plain_name(), &player.uuid(), &other.plain_name(), &other.uuid()]);
            }
            AdminAction::kick => {
                other.kick(KickReason::kick);
                Log::info("&lc@ &fi&lk[&lb@&fi&lk]&fb has kicked @ &fi&lk[&lb@&fi&lk]&fb.", &[&player.plain_name(), &player.uuid(), &other.plain_name(), &other.uuid()]);
            }
            AdminAction::trace => {
                let stats = Vars::net_server_admins().get_info(&other.uuid());
                let other_con = other.con().clone().expect("con");
                let stats = stats.borrow();
                let info = TraceInfo {
                    ip: Some(other_con.address().to_string()),
                    uuid: Some(other.uuid()),
                    locale: Some(other.locale()),
                    modded: other_con.data().modclient,
                    mobile: other_con.data().mobile,
                    times_joined: stats.times_joined,
                    times_kicked: stats.times_kicked,
                    ips: stats.ips.iter().cloned().map(Some).collect(),
                    names: stats.names.iter().cloned().map(Some).collect(),
                };
                if let Some(con) = player.con().clone() {
                    Call::trace_info_con(&*con, Some(other.clone()), info);
                } else {
                    crate::core::net_client::NetClient::trace_info(Some(other.clone()), info);
                }
            }
            AdminAction::switchTeam => {
                if let Some(JObj::Team(team)) = params {
                    other.set_player_team(team);
                }
            }
        }
    }

    #[remote(targets = client, priority = high, packet = "RequestWorldCallPacket")]
    pub fn request_world(player: Option<Rc<dyn Playerc>>) {
        let Some(player) = player else { return };
        let con = player.con().clone().expect("con");
        {
            let d = con.data();
            if !d.has_begun_connecting || d.determining_assets || !d.receiving_assets || d.has_connected {
                return;
            }
        }

        con.data().receiving_assets = false;
        Vars::net_server().send_world_data(&player);
    }

    #[remote(targets = client, priority = high, packet = "RequestAssetsCallPacket")]
    pub fn request_assets(player: Option<Rc<dyn Playerc>>, ids: Vec<i16>) {
        let Some(player) = player else { return };
        let con = player.con().clone().expect("con");
        {
            let d = con.data();
            if !d.has_begun_connecting || !d.determining_assets || d.receiving_assets || d.has_connected {
                return;
            }
        }

        {
            let mut d = con.data();
            d.determining_assets = false;
            d.receiving_assets = true;
        }

        if ids.is_empty() {
            // no assets required, all cached
            con.data().receiving_assets = false;
            Vars::net_server().send_world_data(&player);
        } else {
            let all_assets = Vars::state().data.get_all_external_assets();
            let mut requested = vec![false; all_assets.len()];
            let mut res = Vec::new();
            for id in ids {
                if id as i32 >= all_assets.len() as i32 || id < 0 || requested[id as usize] {
                    continue;
                }
                requested[id as usize] = true;
                res.push(all_assets[id as usize].clone());
            }

            // packing the data and reading it from disk can be async; it shouldn't need to block the main thread.
            let files: Vec<arc_core::files::fi::Fi> = res.iter().map(|asset| asset.borrow().base().get_cache_file_no_null()).collect();
            let (name, uuid) = (player.name(), player.uuid());
            Core::executor().execute(move || {
                let mut stream = Vec::new();
                match arc_core::rt::throwable::try_catch(|| crate::net::network_io::NetworkIO::write_assets(&mut stream, &files)) {
                    Ok(()) => {
                        Log::debug("Packed @ of asset data to @ (@ / @)", &[&Strings::format_byte_count(stream.len() as i64), &name, &con.address(), &uuid]);

                        con.send_stream_async(crate::net::net::Net::packet_id_asset_stream() as i8, stream);
                    }
                    Err(e) => Log::err("@", &[&e.stack_trace_string()]),
                }
            });
        }
    }

    #[remote(targets = client, priority = high, packet = "ConnectConfirmCallPacket")]
    pub fn connect_confirm(player: Option<Rc<dyn Playerc>>) {
        let Some(player) = player else { return };
        let Some(con) = player.con().clone() else { return };
        if con.data().kicked {
            return;
        }

        player.add();

        Events::fire(&PlayerConnectionConfirmed { player: player.clone() });

        if con.data().has_connected {
            return;
        }

        con.data().has_connected = true;

        if Config::show_connect_messages().bool() {
            Call::send_message(Some(format!("[accent]{}[accent] has connected.", player.name())));
            let message = Strings::format("&lb@&fi&lk has connected. &fi&lk[&lb@&fi&lk]", &[&player.plain_name(), &player.uuid()]);
            Log::info("@", &[&message]);
        }

        if !Config::motd().string().eq_ignore_ascii_case("off") {
            player.send_message(&Config::motd().string());
        }

        Events::fire(&PlayerJoin { player: player.clone() });

        // plugins may have kicked the player immediately in PlayerJoinEvent, so don't respawn if that happens
        if !con.data().kicked {
            // instantly respawn the player upon connection, even if the game is paused
            player.set_death_timer(crate::entities::comp::player_comp::PlayerComp::deathDelay);
            player.update();
        }
    }

    /// `isWaitingForPlayers()`
    pub fn is_waiting_for_players(&self) -> bool {
        let state = Vars::state();
        if state.get_state() == State::menu {
            return false;
        }
        if state.rules.pvp && !state.game_over {
            let mut used = 0;
            for t in state.teams.get_active() {
                if Groups::player().count(|p| std::ptr::eq(p.team(), t.team)) > 0 {
                    used += 1;
                }
            }
            return used < 2;
        }
        false
    }

    /// `update()`
    pub fn update(&self) {
        let state = Vars::state();
        if !Vars::headless() && !self.closing.get() && Vars::net().server() && state.is_menu() {
            self.closing.set(true);
            if let Some(l) = Vars::ui().loadfrag.borrow().as_ref() {
                l.show_text("@server.closing");
            }
            Time::run_task(5.0, || {
                Vars::net().close_server();
                if let Some(l) = Vars::ui().loadfrag.borrow().as_ref() {
                    l.hide();
                }
                Vars::net_server().closing.set(false);
            });
        }

        if state.is_game() && Vars::net().server() {
            if state.rules.pvp && state.rules.pvp_auto_pause {
                let waiting = self.is_waiting_for_players();
                let paused = state.is_paused();
                if waiting != paused {
                    if waiting {
                        // is now waiting, enable pausing, flag it correctly
                        self.pvp_auto_paused.set(true);
                        state.set(State::paused);
                    } else if self.pvp_auto_paused.get() {
                        // no longer waiting, stop pausing
                        state.set(State::playing);
                        self.pvp_auto_paused.set(false);
                    }
                }
            }

            self.sync();
        }
    }

    /// Queues a building health update. This will be sent in a Call.buildHealthUpdate packet later.
    /// `buildHealthUpdate(Building build)`
    pub fn build_health_update(&self, build: &dyn Buildingc) {
        self.build_health_changed.borrow_mut().add(build.pos());
    }

    /// Should only be used on the headless backend.
    /// `openServer()`
    pub fn open_server(&self) {
        match Vars::net().host(Config::port().num()) {
            Ok(()) => Log::info("Opened a server on port @.", &[&Config::port().num()]),
            Err(e) => {
                if e.kind() == std::io::ErrorKind::AddrInUse {
                    Log::err("Unable to host: Port @ already in use! Make sure no other servers are running on the same port in your network.", &[&Config::port().num()]);
                } else {
                    Log::err("@", &[&e]);
                }
                Vars::state().set(State::menu);
            }
        }
    }

    /// `kickAll(KickReason reason)`
    pub fn kick_all(&self, reason: KickReason) {
        for con in Vars::net().get_connections() {
            con.kick_reason(reason);
        }
    }

    /// Sends a block snapshot to all players.
    /// `writeBlockSnapshots()`
    pub fn write_block_snapshots(&self) {
        let mut data: Vec<u8> = Vec::new();
        let mut sent: i16 = 0;
        for team in Vars::state().teams.present.borrow().iter() {
            for build in Vars::indexer().get_flagged(team.team, BlockFlag::synced).iter() {
                sent += 1;

                {
                    let mut w = arc_core::util::io::writes::Writes::new(arc_core::rt::jio::DataOutputStream::new(&mut data));
                    w.i(build.pos());
                    w.s(build.block().id.get() as i32);
                    build.write_sync(&mut w);
                }

                if data.len() > MAX_SNAPSHOT_SIZE {
                    Call::block_snapshot(sent, std::mem::take(&mut data));
                    sent = 0;
                }
            }
        }

        if sent > 0 {
            Call::block_snapshot(sent, data);
        }
    }

    /// `writeStateSnapshot()`
    pub fn write_state_snapshot(&self) {
        let state = Vars::state();
        let tps = Core::graphics().get_frames_per_second().min(255) as i8;
        let mut data: Vec<u8> = Vec::new();
        {
            let mut w = arc_core::util::io::writes::Writes::new(arc_core::rt::jio::DataOutputStream::new(&mut data));
            let present = state.teams.present.borrow();
            let active_teams = present.iter().filter(|t| !t.cores.borrow().is_empty()).count() as i8;

            w.b(active_teams as i32);

            // block data isn't important, just send the items for each team, they're synced across cores
            for d in present.iter() {
                if let Some(core) = d.cores.borrow().first() {
                    w.b(d.team.id);
                    core.items().as_ref().unwrap().write(&mut w);
                }
            }
        }

        let (seed0, seed1) = crate::logic::global_vars::GlobalVars::with_rand(|r| (r.seed0, r.seed1));
        Call::state_snapshot(state.wavetime, state.wave, state.enemies, state.is_paused(), state.game_over, Vars::universe().seconds(), tps, seed0, seed1, data);
    }

    /// Does not check isSyncHidden. Call this if no entities are hidden.
    /// `writeEntitySnapshotsAll()`
    pub fn write_entity_snapshots_all(&self) {
        let mut data: Vec<u8> = Vec::new();
        let mut sent: i16 = 0;

        for entity in Groups::sync().iter() {
            Self::write_entity(&*entity, &mut data);

            sent += 1;

            if data.len() > MAX_SNAPSHOT_SIZE {
                Call::entity_snapshot(sent, std::mem::take(&mut data));
                sent = 0;
            }
        }

        if sent > 0 {
            Call::entity_snapshot(sent, data);
        }
    }

    /// Checks isSyncHidden for only one player per team. Called if FoW is enabled.
    /// `writeEntitySnapshotsTeam(Team team, Seq<Player> players)`
    pub fn write_entity_snapshots_team(&self, team: &'static Team, players: &[Rc<dyn Playerc>]) {
        let mut data: Vec<u8> = Vec::new();
        let mut hidden_ids = IntSeq::new();
        let mut sent: i16 = 0;
        // player.con must not be null here (the players seq must ONLY contain non-local connected clients)
        let connections: Vec<Arc<dyn NetConnection>> = players.iter().map(|p| p.con().clone().expect("con")).collect();

        for entity in Groups::sync().iter() {
            if entity.is_sync_hidden(team) {
                hidden_ids.add(entity.id());
                continue;
            }

            Self::write_entity(&*entity, &mut data);

            sent += 1;

            if data.len() > MAX_SNAPSHOT_SIZE {
                Self::send_entity_snapshots(&connections, sent, std::mem::take(&mut data));
                sent = 0;
            }
        }

        if sent > 0 {
            Self::send_entity_snapshots(&connections, sent, data);
        }

        if hidden_ids.size > 0 {
            let packet = crate::gen_::call::HiddenSnapshotCallPacket::default();
            *packet.ids.borrow_mut() = Some(hidden_ids);
            Vars::net().send_to(Arc::new(packet), &connections, false);
        }
    }

    /// `sendEntitySnapshots(Seq<NetConnection> connections, short amount, byte[] data)`
    fn send_entity_snapshots(connections: &[Arc<dyn NetConnection>], amount: i16, data: Vec<u8>) {
        let packet = crate::gen_::call::EntitySnapshotCallPacket::default();
        *packet.amount.borrow_mut() = Some(amount);
        *packet.data.borrow_mut() = Some(data);
        Vars::net().send_to(Arc::new(packet), connections, false);
    }

    /// Writes a custom snapshot containing player-local entities; this is for entities other players don't see.
    /// `writeCustomEntitySnapshot(Player player, Iterable<Syncc> entities)`
    pub fn write_custom_entity_snapshot(&self, player: &Rc<dyn Playerc>, entities: &[Rc<dyn Syncc>]) {
        let mut data: Vec<u8> = Vec::new();
        let mut sent: i16 = 0;
        let con = player.con().clone().expect("con");

        for entity in entities {
            Self::write_entity(&**entity, &mut data);

            sent += 1;

            if data.len() > MAX_SNAPSHOT_SIZE {
                Call::entity_snapshot_con(&*con, sent, std::mem::take(&mut data));
                sent = 0;
            }
        }

        if sent > 0 {
            Call::entity_snapshot_con(&*con, sent, data);
        }
    }

    /// `writeEntity(Syncc entity, DataOutputStream dataStream)`
    fn write_entity(entity: &dyn Syncc, data: &mut Vec<u8>) {
        let mut w = arc_core::util::io::writes::Writes::new(arc_core::rt::jio::DataOutputStream::new(&mut *data));
        w.i(entity.id());
        w.b(entity.class_id() & 0xFF);
        entity.before_write();
        entity.write_sync(&mut w);
    }

    /// `fixName(String name)`
    pub fn fix_name(&self, name: &str) -> String {
        let mut name: Vec<char> = name.trim().replace(['\n', '\t'], "").chars().collect();
        let s: String = name.iter().collect();
        if s == "[" || s == "]" {
            return String::new();
        }

        let mut i = 0;
        while i < name.len() {
            if name[i] == '[' && i != name.len() - 1 && name[i + 1] != '[' && (i == 0 || name[i - 1] != '[') {
                let prev: String = name[..i].iter().collect();
                let next: String = name[i..].iter().collect();
                let result = self.check_color(&next);

                name = (prev + &result).chars().collect();
            }
            i += 1;
        }

        let mut result = String::new();
        let mut cur_char = 0;
        while cur_char < name.len() && (result.len() as i32) < Vars::maxNameLength {
            result.push(name[cur_char]);
            cur_char += 1;
        }
        result
    }

    /// `checkColor(String str)`
    pub fn check_color(&self, str_: &str) -> String {
        let chars: Vec<char> = str_.chars().collect();
        for i in 1..chars.len() {
            if chars[i] == ']' {
                let color: String = chars[1..i].iter().collect();

                let upper = arc_core::graphics::colors::Colors::get(&color.to_uppercase());
                let lower = arc_core::graphics::colors::Colors::get(&color.to_lowercase());
                if upper.is_some() || lower.is_some() {
                    let result = lower.or(upper).unwrap();
                    if result.a < 1.0 {
                        return chars[i + 1..].iter().collect();
                    }
                } else {
                    match arc_core::rt::throwable::try_catch(|| arc_core::graphics::color::Color::value_of(&color)) {
                        Ok(result) => {
                            if result.a < 1.0 {
                                return chars[i + 1..].iter().collect();
                            }
                        }
                        Err(_) => return str_.to_string(),
                    }
                }
            }
        }
        str_.to_string()
    }

    /// `sync()`
    fn sync(&self) {
        let interval = Config::snapshot_interval().num();
        Groups::player().each_filter(
            |p| !p.is_local(),
            |player| {
                let disappeared = match player.con().clone() {
                    None => true,
                    Some(c) => !c.is_connected(),
                };
                if disappeared {
                    Self::on_disconnect(player, "disappeared");
                }
            },
        );

        let state = Vars::state();
        if Time::time_since_millis(self.snapshot_sync_time.get()) >= interval as i64 {
            self.snapshot_sync_time.set(Time::millis());

            self.write_state_snapshot();

            if state.rules.fog {
                // Serialize by teams
                for team in Team::all().iter().flatten() {
                    // Not Teams.active, because players can be on inactive teams
                    let tdata = team.data();
                    let players_to_send: Vec<Rc<dyn Playerc>> =
                        tdata.players.borrow().iter().filter(|p| !p.is_local() && p.con().as_ref().is_some_and(|c| c.data().has_connected)).cloned().collect();
                    if !players_to_send.is_empty() {
                        self.write_entity_snapshots_team(team, &players_to_send);
                    }
                }
            } else {
                // Serialize once for all players
                self.write_entity_snapshots_all();
            }

            // write custom player-specific entities (usually labels)
            let players: Vec<Rc<dyn Playerc>> = Groups::player().iter().collect();
            for player in players {
                let local: Vec<Rc<dyn Syncc>> = match player.con().clone() {
                    Some(c) if c.data().has_connected => c.data().local_entities.clone(),
                    _ => Vec::new(),
                };
                if !local.is_empty() {
                    self.write_custom_entity_snapshot(&player, &local);
                }
            }
        }

        if Groups::player().size() > 0 && Core::settings().get_bool_or("blocksync", false) && self.block_sync_time.borrow_mut().poll() {
            self.write_block_snapshots();
        }

        if Groups::player().size() > 0 && self.build_health_changed.borrow().size() > 0 && self.health_sync_time.borrow_mut().poll() {
            let mut health_seq = IntSeq::new();

            let positions: Vec<i32> = self.build_health_changed.borrow().iter().collect();
            for next in positions {
                let build = Vars::world().build_pos(next);

                // pack pos + health into update list
                if let Some(build) = build {
                    health_seq.add(next);
                    health_seq.add(build.health().to_bits() as i32);
                }

                // if size exceeds snapshot limit, send it out and begin building it up again
                if health_seq.size as usize * 4 >= MAX_SNAPSHOT_SIZE {
                    Call::build_health_update(std::mem::take(&mut health_seq));
                }
            }

            // send any residual health updates
            if health_seq.size > 0 {
                Call::build_health_update(health_seq);
            }

            self.build_health_changed.borrow_mut().clear();
        }

        // TODO: this system is a big bandwidth waster, it would be nicer to have a diff system instead
        if Groups::player().size() > 0 && self.plan_preview_sync_time.borrow_mut().poll() {
            if !Vars::headless() {
                // update local player's plans so that clients see it
                let mut plans = Vec::new();
                Vars::control().input().get_synced_plans(&mut plans);
                plans.truncate(Vars::maxPlayerPreviewPlans as usize);
                *Vars::player().preview_plans_current() = plans;
            }

            let players: Vec<Rc<dyn Playerc>> = Groups::player().iter().collect();
            for player in players {
                let id = player.last_preview_plan_group_server() + 1;
                player.set_last_preview_plan_group_server(id);

                let plans = player.get_preview_plans();

                if plans.is_empty() {
                    Self::client_plan_snapshot_send(&player, id, None);
                } else {
                    // max snapshot size = 800
                    // max reasonable plan size = 12
                    // divide the two to get the size of plan batches
                    const CHUNK_SIZE: usize = 900 / 12;

                    if plans.len() < CHUNK_SIZE {
                        Self::client_plan_snapshot_send(&player, id, Some(plans));
                    } else {
                        for chunk in plans.chunks(CHUNK_SIZE) {
                            Self::client_plan_snapshot_send(&player, id, Some(chunk.to_vec()));
                        }
                    }
                }
            }
        }
    }

    /// `clientPlanSnapshotSend(Player player, int groupId, ClientBuildPlans plans)`
    fn client_plan_snapshot_send(player: &Rc<dyn Playerc>, group_id: i32, plans: Option<Vec<Rc<BuildPlan>>>) {
        // only send to others of the same team
        let others: Vec<Rc<dyn Playerc>> = player.team().data().players.borrow().clone();
        for other in others {
            if !Rc::ptr_eq(&other, player) && !other.is_local() {
                if let Some(con) = other.con().clone() {
                    if con.is_connected() {
                        Call::client_plan_snapshot_received_con(&*con, Some(player.clone()), group_id, plans.clone());
                    }
                }
            }
        }
    }
}

impl Default for NetServer {
    fn default() -> Self {
        Self::new()
    }
}

use std::sync::Arc;

