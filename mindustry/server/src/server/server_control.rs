// port of: Mindustry-160.8/server/src/mindustry/server/ServerControl.java

//! Port notes: the line reader of the terminal is `rustyline` (jline in Java): history, completion of the command names, log lines printed
//! above the prompt. The socket thread polls its listener, so that `toggleSocket(false)` can close it.

use std::cell::{Cell, RefCell};
use std::io::{BufRead, IsTerminal, Write};
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex};

use arc_core::application_listener::{ApplicationListener, ListenerRef};
use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::files::fi::Fi;
use arc_core::rt::date::simple_date_format;
use arc_core::rt::java::current_time_millis;
use arc_core::struct_::seq::Seq;
use arc_core::util::color_codes::ColorCodes;
use arc_core::util::command_handler::{Command, CommandHandler, ResponseType};
use arc_core::util::interval::Interval;
use arc_core::util::log::{Log, LogLevel};
use arc_core::util::serialization::jval::{Jformat, Jval};
use arc_core::util::serialization::json_reader::JsonReader;
use arc_core::util::serialization::json_value::{JsonValue, ValueType};
use arc_core::util::serialization::json_writer::OutputType;
use arc_core::util::strings::Strings;
use arc_core::util::time::Time;
use arc_core::util::timer::{Task, Timer};
use mindustry::core::game_state::State;

use mindustry::game::event_type::{DataPatchLoadEvent, GameOverEvent, PlayEvent, ResetEvent, RulesLoadEvent, Trigger, WorldLoadEvent};
use mindustry::game::gamemode::Gamemode;
use mindustry::game::team::Team;
use mindustry::gen_::call::Call;
use mindustry::gen_::Groups;
use mindustry::io::save_io::SaveIO;
use mindustry::io::save_options::SaveOptions;
use mindustry::maps::map::Map;
use mindustry::maps::maps::{MapProvider, ShuffleMode};
use mindustry::mod_::data::content_asset::ContentAsset;
use mindustry::mod_::data::data_asset::DataAssetRef;
use mindustry::mod_::data::data_asset_type::DataAssetType;
use mindustry::net::administration::{Config, ConfigValue};
use mindustry::net::packets::KickReason;
use mindustry::net::world_reloader::WorldReloader;
use mindustry::vars::Vars;

pub(crate) const TAGS: [&str; 5] = ["&lc&fb[D]&fr", "&lb&fb[I]&fr", "&ly&fb[W]&fr", "&lr&fb[E]", ""];
pub(crate) const DATE_TIME: &str = "MM-dd-yyyy HH:mm:ss";
const AUTOSAVE_DATE: &str = "MM-dd-yyyy_HH-mm-ss";


const DEFAULT_RULE_STRING: &str = "reactorExplosions: false\nlogicUnitBuild: false\nlogicUnitDeconstruct: false";

/// The state the logger shares with every thread (`currentLogFile`, `socketOutput`).
struct LogState {
    current_log_file: Option<Fi>,
    socket_output: Option<std::net::TcpStream>,
    /// `Config.logging`, `Config.maxLogLength` and `logFolder` belong to the main thread: it copies them here each time that it logs
    logging: bool,
    max_log_length: i64,
    log_folder: Option<Fi>,
}

static LOG_STATE: Mutex<LogState> = Mutex::new(LogState { current_log_file: None, socket_output: None, logging: false, max_log_length: 0, log_folder: None });

/// Prints a line above the prompt of the terminal, while its line reader exists.
type LinePrinter = Box<dyn rustyline::ExternalPrinter + Send>;

static TERMINAL: Mutex<Option<LinePrinter>> = Mutex::new(None);

/// `new StringsCompleter(handler.getCommandList().map(c -> c.text))`
struct CommandCompleter(Vec<String>);

impl rustyline::completion::Completer for CommandCompleter {
    type Candidate = String;

    fn complete(&self, line: &str, pos: usize, _context: &rustyline::Context<'_>) -> rustyline::Result<(usize, Vec<String>)> {
        // the word before the cursor
        let start = line[..pos].rfind(' ').map_or(0, |i| i + 1);
        Ok((start, self.0.iter().filter(|c| c.starts_with(&line[start..pos])).map(|c| format!("{c} ")).collect()))
    }
}

impl rustyline::hint::Hinter for CommandCompleter {
    type Hint = String;
}

impl rustyline::highlight::Highlighter for CommandCompleter {}

impl rustyline::validate::Validator for CommandCompleter {}

impl rustyline::Helper for CommandCompleter {}

/// Prints a line of the console (`lineReader.getTerminal().writer().println(result)`).
fn print_line(line: &str) {
    let mut terminal = TERMINAL.lock().unwrap_or_else(|e| e.into_inner());
    let printed = terminal.as_mut().is_some_and(|t| t.print(format!("{line}\n")).is_ok());
    if !printed {
        println!("{line}");
    }
}

thread_local! {
    static INSTANCE: RefCell<Option<Rc<ServerControl>>> = const { RefCell::new(None) };
}

/// `ServerControl`
pub struct ServerControl {
    pub handler: RefCell<CommandHandler<()>>,
    pub log_folder: Fi,
    autosave_count: RefCell<Interval>,
    /// Whether the server is currently waiting for the next map to be loaded.
    pub in_game_over_wait: Cell<bool>,
    /// The last gamemode loaded on this server.
    pub last_mode: Cell<Gamemode>,
    last_task: RefCell<Option<Task>>,
    /// `socketThread` and its `serverSocket`
    server_socket: RefCell<Option<Arc<Mutex<Option<std::net::TcpListener>>>>>,
    suggested: RefCell<Option<String>>,
    auto_paused: Cell<bool>,
    data_asset_directory: RefCell<Option<Fi>>,
    rules_file: RefCell<Option<Fi>>,
    data_assets: RefCell<Vec<DataAssetRef>>,
    me: RefCell<Weak<ServerControl>>,
}

/// The `ApplicationListener` of the control (it has no `update`).
struct ControlListener(#[allow(dead_code)] Rc<ServerControl>);

impl ApplicationListener for ControlListener {}

impl ServerControl {
    /// Global instance of ServerControl, initialized when the server is created. Should never be null on a dedicated server.
    /// `instance`
    pub fn instance() -> Rc<ServerControl> {
        INSTANCE.with(|i| i.borrow().clone()).unwrap_or_else(|| panic!("NullPointerException: ServerControl.instance"))
    }

    /// `ServerControl(String[] args)`
    pub fn create(args: &[String]) -> ListenerRef {
        let control = Rc::new(ServerControl {
            handler: RefCell::new(CommandHandler::new("")),
            log_folder: Core::settings().get_data_directory().child("logs/"),
            autosave_count: RefCell::new(Interval::new()),
            in_game_over_wait: Cell::new(false),
            last_mode: Cell::new(Gamemode::survival),
            last_task: RefCell::new(None),
            server_socket: RefCell::new(None),
            suggested: RefCell::new(None),
            auto_paused: Cell::new(false),
            data_asset_directory: RefCell::new(None),
            rules_file: RefCell::new(None),
            data_assets: RefCell::new(Vec::new()),
            me: RefCell::new(Weak::new()),
        });
        *control.me.borrow_mut() = Rc::downgrade(&control);
        control.setup(args);
        INSTANCE.with(|i| *i.borrow_mut() = Some(control.clone()));
        Rc::new(RefCell::new(ControlListener(control)))
    }

    fn weak(&self) -> Weak<ServerControl> {
        self.me.borrow().clone()
    }

    fn rules_file(&self) -> Fi {
        self.rules_file.borrow().clone().expect("rulesFile")
    }

    /// `serverInput`: reads the commands from the standard input.
    fn start_server_input(&self) {
        let remote = arc_core::rt::main_post::remote(|line: String| ServerControl::instance().handle_command_string(&line));
        let commands: Vec<String> = self.handler.borrow().get_command_list().iter().map(|c| c.text.clone()).collect();
        // `Terminal.TYPE_DUMB`: a pipe, a file, or a terminal without cursor keys
        let has_terminal = std::io::stdin().is_terminal() && std::io::stdout().is_terminal() && std::env::var("TERM").map_or(cfg!(windows), |t| !t.starts_with("dumb"));
        let _ = std::thread::Builder::new().name("Server Controls".into()).spawn(move || {
            if has_terminal && Self::read_terminal(commands, &|line| remote.send(line)).is_ok() {
                // `EndOfFileException | UserInterruptException`: ctrl+d and ctrl+c
                let _ = Core::app_post(Box::new(|| Core::app().exit()));
                return;
            }

            let stdin = std::io::stdin();
            for line in stdin.lock().lines() {
                let Ok(line) = line else { break };
                remote.send(line);
            }
        });
    }

    /// The loop of `serverInput` on a terminal; it returns when the user closes the input or interrupts the program.
    fn read_terminal(commands: Vec<String>, handle: &dyn Fn(String)) -> rustyline::Result<()> {
        use rustyline::error::ReadlineError;
        let config = rustyline::Config::builder().completion_type(rustyline::CompletionType::List).build();
        let mut reader = rustyline::Editor::<CommandCompleter, rustyline::history::DefaultHistory>::with_config(config)?;
        reader.set_helper(Some(CommandCompleter(commands)));
        let printer = reader.create_external_printer()?;
        *TERMINAL.lock().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(printer));

        let result = loop {
            match reader.readline("> ") {
                Ok(line) => {
                    if !line.is_empty() {
                        let _ = reader.add_history_entry(line.as_str());
                        handle(line);
                    }
                }
                Err(ReadlineError::Eof | ReadlineError::Interrupted) => break Ok(()),
                Err(e) => break Err(e),
            }
        };
        *TERMINAL.lock().unwrap_or_else(|e| e.into_inner()) = None;
        result
    }

    /// `gameOverListener`
    fn game_over_listener(&self, event: &GameOverEvent) {
        let state = Vars::state();
        let map = state.map.clone().expect("state.map");
        if state.rules.waves {
            Log::info("Game over! Reached wave @ with @ players online on map @.", &[&state.wave, &Groups::player().size(), &Strings::capitalize(&map.plain_name())]);
        } else {
            Log::info("Game over! Team @ is victorious with @ players online on map @.", &[&event.winner.name.borrow().clone(), &Groups::player().size(), &Strings::capitalize(&map.plain_name())]);
        }

        // set the next map to be played
        let next = Vars::maps().get_next_map(self.last_mode.get(), Some(&map));
        if let Some(map) = next {
            Call::info_message(Some(format!(
                "{}\nNext selected map: [accent]{}[white]{}.\nNew game begins in {} seconds.",
                if state.rules.pvp { format!("[accent]The {} team is victorious![]\n", event.winner.colored_name()) } else { "[scarlet]Game over![]\n".to_string() },
                map.name(),
                if map.has_tag("author") { format!(" by[accent] {}[white]", map.author()) } else { String::new() },
                Config::round_extra_time().num()
            )));

            state.game_over = true;
            Call::update_game_over(Some(event.winner));

            Log::info("Selected next map to be @.", &[&map.plain_name()]);

            let mode = self.last_mode.get();
            self.play(true, move || Vars::world().load_map_checked(&map, &map.apply_rules(mode)));
        } else {
            Vars::net_server().kick_all(KickReason::gameover);
            state.set(State::menu);
            Vars::net().close_server();
        }
    }

    /// `setup(String[] args)`
    fn setup(&self, args: &[String]) {
        self.register_commands();

        Core::settings().defaults(vec![
            ("bans", arc_core::settings::SettingValue::Str(String::new())),
            ("admins", arc_core::settings::SettingValue::Str(String::new())),
            ("shufflemode", arc_core::settings::SettingValue::Str("custom".into())),
        ]);

        // update log level
        Config::debug().set(ConfigValue::Bool(Config::debug().bool()));

        self.last_mode.set(Gamemode::value_of(&Core::settings().get_string_or("lastServerMode", Some("survival")).unwrap_or_else(|| "survival".into())).unwrap_or(Gamemode::survival));

        let main = std::thread::current().id();
        Log::set_logger(move |level: LogLevel, text: &str| {
            let codes = ColorCodes::get();
            let mut text = text.to_string();
            // err has red text instead of reset.
            if level == LogLevel::err {
                text = text.replace(codes.reset, &format!("{}{}", codes.light_red, codes.bold));
            }

            let now = current_time_millis();
            let result = format!(
                "{}{}[{}] {}{}",
                codes.bold,
                codes.light_black,
                simple_date_format(DATE_TIME, now),
                codes.reset,
                Log::format(&format!("{} {}&fr", TAGS[level.ordinal() as usize], text), &[])
            );
            print_line(&result);

            if std::thread::current().id() == main {
                Self::update_log_config();
            }

            let logging = LOG_STATE.lock().unwrap().logging;
            if logging {
                Self::log_to_file(&format!("[{}] {}", simple_date_format(DATE_TIME, now), Log::format_colors(&format!("{} {}&fr", TAGS[level.ordinal() as usize], text), false, &[])));
            }

            let mut state = LOG_STATE.lock().unwrap();
            if let Some(out) = state.socket_output.as_mut() {
                let line = Log::format_colors(&format!("{text}&fr"), false, &[]);
                if writeln!(out, "{line}").is_err() {
                    state.socket_output = None;
                }
            }
        });

        struct Formatter;
        impl arc_core::util::log::LogFormatter for Formatter {
            fn format(&self, text: &str, use_colors: bool, args: &[&dyn std::fmt::Display]) -> String {
                let text = Strings::format(&text.replace('@', "&fb&lb@&fr"), args);
                if use_colors { Log::add_colors(&text) } else { Log::remove_colors(&text) }
            }
        }
        Log::set_formatter(Formatter);

        Time::set_delta_provider(|| (Core::graphics().get_delta_time() * 60.0).min(Vars::max_delta_server()));

        let args_owned = args.to_vec();
        arc_core::rt::main_post::post(move || {
            // try to load auto-update save if possible
            if Config::auto_update().bool() {
                let fi = Vars::save_directory().child(&format!("autosavebe.{}", Vars::saveExtension));
                if fi.exists() {
                    match SaveIO::load(&fi) {
                        Ok(()) => {
                            Log::info("Auto-save loaded.", &[]);
                            Vars::state().set(State::playing);
                            Vars::net_server().open_server();
                        }
                        Err(e) => Log::err_throwable(&e.into()),
                    }
                }
            }

            let mut commands: Vec<String> = Vec::new();

            if !args_owned.is_empty() {
                commands.extend(arc_core::rt::java::split_char(&args_owned.join(" "), ',').into_iter().map(str::to_string));
                Log::info("Found @ command-line arguments to parse.", &[&commands.len()]);
            }

            if !Config::start_commands().string().is_empty() {
                let startup: Vec<String> = arc_core::rt::java::split_char(&Config::start_commands().string(), ',').into_iter().map(str::to_string).collect();
                Log::info("Found @ startup commands.", &[&startup.len()]);
                commands.extend(startup);
            }

            let control = ServerControl::instance();
            for s in commands {
                let response = control.handler.borrow().handle_message(Some(&s));
                if response.type_ != ResponseType::valid {
                    Log::err("Invalid command argument sent: '@': @", &[&s, &response.type_.name()]);
                    Log::err("Argument usage: &lb<command-1> <command1-args...>,<command-2> <command-2-args2...>", &[]);
                }
            }
        });

        if mindustry::core::version::Version::get().build == -1 {
            Log::warn("&lyYour server is running a custom build, which means that client checking is disabled.", &[]);
            Log::warn("&lyIt is highly advised to specify which version you're using by building with gradle args &lb&fb-Pbuildversion=&lr<build>", &[]);
        }

        Vars::custom_map_directory().mkdirs();

        *self.rules_file.borrow_mut() = Some(Vars::data_directory().child("rules.hjson"));

        if !self.rules_file().exists() && !Core::settings().has("globalrules") {
            self.rules_file().write_string(DEFAULT_RULE_STRING);
        }

        // load the old 'globalrules' value
        if Core::settings().has("globalrules") {
            let result = arc_core::rt::throwable::try_catch(|| {
                let base = Jval::new_object();
                if self.rules_file().exists() {
                    let existing = Jval::read(&self.rules_file().read_string());
                    let map = existing.as_object();
                    for (k, v) in map.0.keys.iter().zip(map.0.values.iter()) {
                        base.as_object_mut().0.put(k.clone(), v.clone());
                    }
                }
                let old = Jval::read(&Core::settings().get_string("globalrules").unwrap_or_default());
                let map = old.as_object();
                for (k, v) in map.0.keys.iter().zip(map.0.values.iter()) {
                    base.as_object_mut().0.put(k.clone(), v.clone());
                }
                self.rules_file().write_string(&base.to_string_format(Jformat::hjson));

                Core::settings().remove("globalrules");
            });
            if let Err(e) = result {
                Log::err("Failed to load previous global rules: ", &[]);
                Log::err("@", &[&e.stack_trace_string()]);
            }
        }

        let dir = Vars::data_directory().child("assets");
        dir.mkdirs();
        *self.data_asset_directory.borrow_mut() = Some(dir);
        self.load_data_assets();

        // set up default shuffle mode
        let mode = Core::settings().get_string("shufflemode").and_then(|m| ShuffleMode::value_of(&m)).unwrap_or(ShuffleMode::all);
        Vars::maps().set_shuffle_mode(mode);

        let weak = self.weak();
        Events::on(move |event: &GameOverEvent| {
            if let Some(control) = weak.upgrade() {
                if !control.in_game_over_wait.get() {
                    control.game_over_listener(event);
                }
            }
        });

        // reset autosave on world load
        let weak = self.weak();
        Events::on(move |_: &WorldLoadEvent| {
            if let Some(control) = weak.upgrade() {
                control.autosave_count.borrow_mut().reset(0, Config::autosave_spacing().num() as f32 * 60.0);
            }
        });

        // autosave periodically
        let weak = self.weak();
        Events::run(Trigger::update, move || {
            let Some(control) = weak.upgrade() else { return };
            let state = Vars::state();
            if state.is_playing() && Config::autosave().bool() {
                let due = control.autosave_count.borrow_mut().get(Config::autosave_spacing().num() as f32 * 60.0);
                if due {
                    let max = Config::autosave_amount().num() as usize;

                    // use map file name to make sure it can be saved
                    let map_name = state.map.as_ref().map_or("unknown".to_string(), |m| m.file.name_without_extension()).replace(' ', "_");
                    let date = simple_date_format(AUTOSAVE_DATE, current_time_millis());

                    let mut autosaves: Vec<Fi> = Vars::save_directory().find_all_by(|f| f.name().starts_with("auto_")).iter().cloned().collect();
                    autosaves.sort_by_key(|f| -f.last_modified());

                    // delete older saves
                    if autosaves.len() >= max {
                        for save in autosaves.iter().skip(max.saturating_sub(1)) {
                            save.delete();
                        }
                    }

                    let file_name = format!("auto_{}_{}.{}", map_name, date, Vars::saveExtension);
                    let file = Vars::save_directory().child(&file_name);
                    Log::info("Autosaving...", &[]);

                    match arc_core::rt::throwable::try_catch(|| SaveIO::save(&file)) {
                        Ok(()) => Log::info("Autosave completed.", &[]),
                        Err(e) => {
                            Log::err("Autosave failed.", &[]);
                            Log::err("@", &[&e.stack_trace_string()]);
                        }
                    }
                }
            }

            if state.is_game() {
                // run this only if the server's actually hosting
                if Config::auto_pause().bool() {
                    if Groups::player().is_empty() {
                        control.auto_paused.set(true);
                        state.set(State::paused);
                    } else if control.auto_paused.get() {
                        control.auto_paused.set(false);
                        state.set(State::playing);
                    }
                } else if control.auto_paused.get() && state.is_paused() {
                    // unpause when the config is disabled
                    state.set(State::playing);
                    control.auto_paused.set(false);
                }
            }
        });

        let weak = self.weak();
        Events::run(Trigger::socketConfigChanged, move || {
            if let Some(control) = weak.upgrade() {
                control.toggle_socket(false);
                control.toggle_socket(Config::socket_input().bool());
            }
        });

        let weak = self.weak();
        Events::on(move |_: &ResetEvent| {
            if let Some(control) = weak.upgrade() {
                control.auto_paused.set(false);
            }
        });

        let weak = self.weak();
        Events::on(move |_: &PlayEvent| {
            let Some(control) = weak.upgrade() else { return };
            let result = arc_core::rt::throwable::try_catch(|| {
                let rules = arc_core::rt::reflect::ToValue::to_value(&Vars::state().rules);
                mindustry::io::json_io::JsonIO::json().read_fields(&rules, &control.read_rules_file()).unwrap_or_else(|e| panic!("{e}"));
                Vars::state().rules = <mindustry::game::rules::Rules as arc_core::rt::reflect::FromValue>::from_value(&rules);
            });
            if let Err(t) = result {
                Log::err("Error applying custom rules, proceeding without them.", &[]);
                Log::err("@", &[&t.stack_trace_string()]);
            }
        });

        // autosave settings once a minute
        let save_interval = 60.0;
        Timer::schedule_runnable_interval(
            || {
                Vars::net_server_admins().force_save();
                Core::settings().force_save();
            },
            save_interval,
            save_interval,
        );

        if !Vars::mods().ordered_mods().is_empty() {
            Log::info("@ mods loaded.", &[&Vars::mods().ordered_mods().len()]);
        }

        let unsupported = Vars::mods().list().iter().filter(|l| !l.enabled()).count();

        if unsupported > 0 {
            Log::err("There were errors loading @ mod(s):", &[&unsupported]);
            for mod_ in Vars::mods().list().iter().filter(|l| !l.enabled()) {
                Log::err("- @ &ly(@)", &[&mod_.meta.name.clone().unwrap_or_default(), &mod_.state.get()]);
            }
        }

        self.toggle_socket(Config::socket_input().bool());

        let weak = self.weak();
        Events::on(move |_: &mindustry::game::event_type::ServerLoadEvent| {
            if let Some(control) = weak.upgrade() {
                control.start_server_input();
            }

            Log::info("Server loaded. Type @ for help.", &[&"'help'"]);
        });

        let weak = self.weak();
        Events::on(move |event: &DataPatchLoadEvent| {
            let Some(control) = weak.upgrade() else { return };
            // load server data patches
            let assets = control.data_assets.borrow().clone();
            let mut list = event.assets.borrow_mut();
            for asset in assets {
                let index = list.iter().position(|d| d.borrow().get_type() == asset.borrow().get_type() && d.borrow().base().path.eq_ignore_ascii_case(&asset.borrow().base().path));
                match index {
                    None => list.push(asset),
                    Some(i) => list[i] = asset,
                }
            }
        });
    }

    /// `readRulesFile()`
    fn read_rules_file(&self) -> JsonValue {
        JsonReader::new().parse(&Jval::read(&self.rules_file().read_string()).to_string_format(Jformat::plain))
    }

    /// `loadDataAssets()`
    fn load_data_assets(&self) {
        let data_directory = Vars::data_directory();
        let asset_dir = self.data_asset_directory.borrow().clone().expect("dataAssetDirectory");
        let old_patch_directory = data_directory.child("patches");
        if old_patch_directory.exists() {
            Log::warn("Note: Patches are now placed in assets/patches. Any files contained in that directory have been automatically moved.", &[]);
            let dest_dir = asset_dir.child("patches");
            dest_dir.mkdirs();
            for file in old_patch_directory.list() {
                let mut dest = dest_dir.child(&file.name());
                if !dest.is_directory() && dest.exists() {
                    dest = dest_dir.child(&format!("copied_patch_{}", file.name()));
                }
                if !file.is_directory() {
                    file.copy_to(&dest);
                } else {
                    file.copy_files_to(&dest);
                }
            }
            old_patch_directory.delete_directory();
        }

        let mut assets: Vec<DataAssetRef> = Vec::new();

        // special folder prefix for server-loaded content. this helps avoid conflicts.
        let prefix = "server-assets/";

        for type_ in DataAssetType::all() {
            let folder = asset_dir.child(type_.folder());
            folder.mkdirs();
            let extensions = type_.extensions();

            // content has sub-dirs based on type, which need to be passed as context to the reader
            if *type_ == DataAssetType::content {
                for ctype in ContentAsset::loadableContent {
                    let subfolder = folder.child(ctype.folder_name());

                    subfolder.mkdirs();

                    let files = subfolder.find_all_by(|f| extensions.contains(&f.extension().to_lowercase().as_str()));

                    for file in files.iter() {
                        let result = arc_core::rt::throwable::try_catch(|| {
                            let mut asset = ContentAsset::new_empty();
                            let relative = file.absolute_path()[subfolder.absolute_path().len() + 1..].to_string();
                            asset.read_override_type(&format!("{prefix}{relative}"), file, ctype).unwrap_or_else(|e| panic!("{e}"));
                            mindustry::mod_::data_manager::DataManager::wrap(asset)
                        });
                        match result {
                            Ok(asset) => assets.push(asset),
                            Err(e) => {
                                Log::err("Error loading content asset: @", &[&file.path()]);
                                Log::err("@", &[&e.stack_trace_string()]);
                            }
                        }
                    }
                }
            } else {
                let files = folder.find_all_by(|f| extensions.contains(&f.extension().to_lowercase().as_str()));

                for file in files.iter() {
                    let result = arc_core::rt::throwable::try_catch(|| {
                        let mut asset = type_.create();
                        let relative = file.absolute_path()[folder.absolute_path().len() + 1..].to_string();
                        asset.read_override(&format!("{prefix}{relative}"), file).unwrap_or_else(|e| panic!("{e}"));
                        mindustry::mod_::data_manager::DataManager::wrap_boxed(asset)
                    });
                    match result {
                        Ok(asset) => assets.push(asset),
                        Err(e) => {
                            Log::err("Error loading data asset: @", &[&file.path()]);
                            Log::err("@", &[&e.stack_trace_string()]);
                        }
                    }
                }
            }
        }

        assets.sort_by(|a, b| a.borrow().compare_to(&*b.borrow()).cmp(&0));

        if !assets.is_empty() {
            Log::info("Loaded @ data asset files.", &[&assets.len()]);
            if assets.iter().filter(|d| !d.borrow().is_always_embedded()).count() >= i16::MAX as usize {
                Log::err("Warning: You have more than 32k asset files, which is above the maximum limit. Clients will not be able to connect.", &[]);
            }
        }
        *self.data_assets.borrow_mut() = assets;
    }
}

fn cmd_line(command: &Command<()>) -> String {
    format!("  &b&lb {}{}{}&fr - &lw{}", command.text, if command.param_text.is_empty() { "" } else { " &lc&fi" }, command.param_text, command.description)
}

fn find_map(name: &str) -> Option<Rc<Map>> {
    Vars::maps().all().into_iter().find(|map| map.plain_name().replace('_', " ").eq_ignore_ascii_case(&Strings::strip_colors(name).replace('_', " ")))
}

impl ServerControl {
    /// `registerCommands()`
    fn register_commands(&self) {
        let mut handler = self.handler.borrow_mut();

        handler.register_params_args("help", "[command]", "Display the command list, or get help for a specific command.", |arg| {
            let control = ServerControl::instance();
            let handler = control.handler.borrow();
            if !arg.is_empty() {
                let command = handler.get_command_list().iter().find(|c| c.text.eq_ignore_ascii_case(&arg[0])).cloned();
                match command {
                    None => Log::err(&format!("Command {} not found!", arg[0]), &[]),
                    Some(command) => {
                        Log::info(&format!("{}:", command.text), &[]);
                        Log::info(&cmd_line(&command), &[]);
                    }
                }
            } else {
                Log::info("Commands:", &[]);
                for command in handler.get_command_list().iter() {
                    Log::info(&cmd_line(command), &[]);
                }
            }
        });

        handler.register_args("version", "Displays server version info.", |_arg| {
            let v = mindustry::core::version::Version::get();
            Log::info(
                "Version: Mindustry @-@ @ / build @",
                &[&v.number, &v.modifier, &v.type_, &format!("{}{}", v.build, if v.revision == 0 { String::new() } else { format!(".{}", v.revision) })],
            );
            Log::info("Rust Version: @", &[&mindustry::core::version::Version::RUST]);
        });

        handler.register_args("exit", "Exit the server application.", |_arg| {
            Log::info("Shutting down server.", &[]);
            Vars::net().dispose();
            Core::app().exit();
        });

        handler.register_args("stop", "Stop hosting the server.", |_arg| {
            Vars::net().close_server();
            ServerControl::instance().cancel_play_task();
            Vars::state().set(State::menu);
            Log::info("Stopped server.", &[]);
        });

        handler.register_params_args("host", "[mapname] [mode]", "Open the server. Will default to survival and a random map if not specified.", |arg| {
            let control = ServerControl::instance();
            let state = Vars::state();
            if state.is_game() {
                Log::err("Already hosting. Type 'stop' to stop hosting first.", &[]);
                return;
            }

            control.cancel_play_task();

            let mut preset = Gamemode::survival;

            if arg.len() > 1 {
                match Gamemode::value_of(&arg[1]) {
                    Some(p) => preset = p,
                    None => {
                        Log::err("No gamemode '@' found.", &[&arg[1]]);
                        return;
                    }
                }
            }

            let result: Option<Rc<Map>>;
            if !arg.is_empty() {
                result = find_map(&arg[0]);

                if result.is_none() {
                    Log::err("No map with name '@' found.", &[&arg[0]]);
                    return;
                }
            } else {
                result = Vars::maps().get_shuffle_mode().next(preset, state.map.as_ref());
                if let Some(r) = &result {
                    Log::info("Randomized next map to be @.", &[&r.plain_name()]);
                }
            }

            Log::info("Loading map...", &[]);

            Vars::logic().reset();
            if let Some(result) = result {
                control.last_mode.set(preset);
                Core::settings().put("lastServerMode", preset.name().to_string());
                let loaded = Vars::world().load_map_checked(&result, &result.apply_rules(preset));
                match loaded {
                    Ok(()) => {
                        // `Logic.reset` (called by `SaveIO.load`) replaces `Vars.state` with a new `GameState`: read the static again
                        Vars::state().rules = result.apply_rules(preset);
                        Events::fire(&RulesLoadEvent { from_save: false });
                        Vars::logic().play();

                        Log::info("Map loaded.", &[]);

                        Vars::net_server().open_server();
                    }
                    Err(e) => Log::err("@: @", &[&e.map.plain_name(), &e.message]),
                }
            }
        });

        handler.register_params_args("maps", "[all/custom/default]", "Display available maps. Displays only custom maps by default.", |arg| {
            let custom = arg.is_empty() || arg[0] == "custom" || arg[0] == "all";
            let def = !arg.is_empty() && (arg[0] == "default" || arg[0] == "all");

            if !Vars::maps().all().is_empty() {
                let mut all: Vec<Rc<Map>> = Vec::new();

                if custom {
                    all.extend(Vars::maps().custom_maps());
                }
                if def {
                    all.extend(Vars::maps().default_maps());
                }

                if all.is_empty() {
                    Log::info("No custom maps loaded. &fiTo display built-in maps, use the \"@\" argument.", &[&"all"]);
                } else {
                    Log::info("Maps:", &[]);

                    for map in all {
                        let map_name = map.plain_name().replace(' ', "_");
                        if map.custom {
                            Log::info("  @ (@): &fiCustom / @x@", &[&map_name, &map.file.name(), &map.width.get(), &map.height.get()]);
                        } else {
                            Log::info("  @: &fiDefault / @x@", &[&map_name, &map.width.get(), &map.height.get()]);
                        }
                    }
                }
            } else {
                Log::info("No maps found.", &[]);
            }
            Log::info("Map directory: &fi@", &[&Vars::custom_map_directory().file().get_absolute_path()]);
        });

        handler.register_args("reloadassets", "Reload all content/patch asset files from disk.", |_arg| {
            let control = ServerControl::instance();
            control.load_data_assets();
            if control.data_assets.borrow().is_empty() {
                Log::err("No valid asset files found.", &[]);
            }
        });

        handler.register_args("reloadmaps", "Reload all maps from disk.", |_arg| {
            let before_maps = Vars::maps().all().len();
            Vars::maps().reload();
            let after = Vars::maps().all().len();
            if after > before_maps {
                Log::info("@ new map(s) found and reloaded.", &[&(after - before_maps)]);
            } else if after < before_maps {
                Log::info("@ old map(s) deleted.", &[&(before_maps - after)]);
            } else {
                Log::info("Maps reloaded.", &[]);
            }
        });

        handler.register_args("status", "Display server status.", |_arg| {
            let state = Vars::state();
            if state.is_menu() {
                Log::info("Status: &rserver closed", &[]);
            } else {
                Log::info("Status:", &[]);
                Log::info("  Playing on map &fi@ / Wave @", &[&Strings::capitalize(&state.map.as_ref().expect("map").plain_name()), &state.wave]);

                if state.rules.waves {
                    Log::info("  @ seconds until next wave.", &[&((state.wavetime / 60.0) as i32)]);
                }
                Log::info("  @ units / @ enemies", &[&Groups::unit().size(), &state.enemies]);

                Log::info("  @ FPS, @ MB used.", &[&Core::graphics().get_frames_per_second(), &(Core::app().get_java_heap() / 1024 / 1024)]);

                if Groups::player().size() > 0 {
                    Log::info("  Players: @", &[&Groups::player().size()]);
                    for p in Groups::player().iter().collect::<Vec<_>>() {
                        Log::info("    @ @ / @", &[&if p.admin() { "&r[A]&c" } else { "&b[P]&c" }, &p.plain_name(), &p.uuid()]);
                    }
                } else {
                    Log::info("  No players connected.", &[]);
                }
            }
        });

        handler.register_args("mods", "Display all loaded mods.", |_arg| {
            let mods = Vars::mods().list();
            if !mods.is_empty() {
                Log::info("Mods:", &[]);
                for mod_ in &mods {
                    Log::info(
                        &format!("  @ &fi@ {}", if mod_.enabled() { String::new() } else { format!(" &lr({})", mod_.state.get()) }),
                        &[&mod_.meta.display_name.clone().unwrap_or_default(), &mod_.meta.version.clone().unwrap_or_default()],
                    );
                }
            } else {
                Log::info("No mods found.", &[]);
            }
            Log::info("Mod directory: &fi@", &[&Vars::mod_directory().file().get_absolute_path()]);
        });

        handler.register_params_args("mod", "<name...>", "Display information about a loaded plugin.", |arg| {
            let found = Vars::mods().list().into_iter().find(|p| p.meta.name.clone().unwrap_or_default().eq_ignore_ascii_case(&arg[0]));
            if let Some(mod_) = found {
                let n = |s: &Option<String>| s.clone().unwrap_or_else(|| "null".to_string());
                Log::info("Name: @", &[&n(&mod_.meta.display_name)]);
                Log::info("Internal Name: @", &[&mod_.name]);
                Log::info("Version: @", &[&n(&mod_.meta.version)]);
                Log::info("Author: @", &[&n(&mod_.meta.author)]);
                Log::info("Path: @", &[&mod_.file.path()]);
                Log::info("Description: @", &[&n(&mod_.meta.description)]);
            } else {
                Log::info("No mod with name '@' found.", &[&arg[0]]);
            }
        });

        handler.register_params_args("js", "<script...>", "Run arbitrary Javascript.", |arg| {
            Log::info(&format!("&fi&lw&fb{}", Vars::mods().get_scripts().run_console(&arg[0])), &[]);
        });

        handler.register_params_args("say", "<message...>", "Send a message to all players.", |arg| {
            if !Vars::state().is_game() {
                Log::err("Not hosting. Host a game first.", &[]);
                return;
            }

            Call::send_message(Some(format!("[scarlet][[Server]:[] {}", arg[0])));

            Log::info("&fi&lcServer: &fr@", &[&format!("&lw{}", arg[0])]);
        });

        handler.register_params_args("pause", "<on/off>", "Pause or unpause the game.", |arg| {
            let state = Vars::state();
            if state.is_menu() {
                Log::err("Cannot pause without a game running.", &[]);
                return;
            }
            let pause = arg[0] == "on";
            ServerControl::instance().auto_paused.set(false);
            state.set(if pause { State::paused } else { State::playing });
            Log::info(if pause { "Game paused." } else { "Game unpaused." }, &[]);
        });

        handler.register_params_args("rules", "[remove/add] [name] [value...]", "List, remove or add global rules. These will apply regardless of map.", |arg| {
            let control = ServerControl::instance();
            let base = control.read_rules_file();

            if arg.is_empty() {
                Log::info("Rules:\n@", &[&Jval::read(&base.to_json(OutputType::minimal).unwrap_or_default()).to_string_format(Jformat::hjson)]);
            } else if arg.len() == 1 {
                Log::err("Invalid usage. Specify which rule to remove or add.", &[]);
            } else {
                if !(arg[0] == "remove" || arg[0] == "add") {
                    Log::err("Invalid usage. Either add or remove rules.", &[]);
                    return;
                }

                let remove = arg[0] == "remove";
                if remove {
                    if base.has(&arg[1]) {
                        Log::info("Rule '@' removed.", &[&arg[1]]);
                        base.remove(&arg[1]);
                    } else {
                        Log::err("Rule not defined, so not removed.", &[]);
                        return;
                    }
                } else {
                    if arg.len() < 3 {
                        Log::err("Missing last argument. Specify which value to set the rule to.", &[]);
                        return;
                    }

                    let result = arc_core::rt::throwable::try_catch(|| {
                        let value = JsonReader::new().parse(&arg[2]);
                        value.set_name(Some(arg[1].as_str()));

                        let parent = JsonValue::new(ValueType::object);
                        parent.add_child(value.clone());

                        let rules = arc_core::rt::reflect::ToValue::to_value(&Vars::state().rules);
                        mindustry::io::json_io::JsonIO::json().read_field_named(&rules, &arg[1], &parent).unwrap_or_else(|e| panic!("{e}"));
                        Vars::state().rules = <mindustry::game::rules::Rules as arc_core::rt::reflect::FromValue>::from_value(&rules);
                        if base.has(&arg[1]) {
                            base.remove(&arg[1]);
                        }
                        base.add_child_named(Some(&arg[1]), value.clone());
                        Log::info("Changed rule: @", &[&value.to_string().replace('\n', " ")]);
                    });
                    if let Err(e) = result {
                        Log::err("Error parsing rule JSON: @", &[&e.message.clone().unwrap_or_default()]);
                    }
                }

                control.rules_file().write_string(&Jval::read(&base.to_string()).to_string_format(Jformat::hjson));
                Call::set_rules(Vars::state().rules.clone());
            }
        });

        handler.register_args("dumpsettings", "Print every settings value. Useful for debugging.", |_arg| {
            let settings = Core::settings();
            let mut all_keys: Vec<String> = settings.keys().cloned().collect();
            all_keys.sort();
            let max_length = all_keys.iter().map(|k| k.chars().count()).max().unwrap_or(0);
            Log::info("Total values: @ | @ bytes", &[&all_keys.len(), &Strings::format_byte_count(settings.get_settings_file().length())]);

            for key in all_keys {
                let value = settings.get(&key, None);

                let (type_name, value_to_string) = match value {
                    Some(arc_core::settings::SettingValue::Bytes(b)) => ("byte[]".to_string(), format!("[{} bytes]", b.len())),
                    Some(arc_core::settings::SettingValue::Int(v)) => ("int   ".to_string(), v.to_string()),
                    Some(arc_core::settings::SettingValue::Bool(v)) => ("bool  ".to_string(), v.to_string()),
                    Some(arc_core::settings::SettingValue::Float(v)) => ("float ".to_string(), v.to_string()),
                    Some(arc_core::settings::SettingValue::Long(v)) => ("long  ".to_string(), v.to_string()),
                    Some(arc_core::settings::SettingValue::Str(v)) => ("string".to_string(), v),
                    None => ("null".to_string(), "null".to_string()),
                };

                Log::info("&lg@  &lg| @&lg |  &lg@", &[&format!("{}{}", key, " ".repeat(max_length - key.chars().count())), &type_name, &value_to_string]);
            }
        });

        handler.register_params_args("fillitems", "[team]", "Fill the core with items.", |arg| {
            let state = Vars::state();
            if !state.is_game() {
                Log::err("Not playing. Host first.", &[]);
                return;
            }

            let team = if arg.is_empty() { Some(Team::sharded()) } else { Team::all().iter().flatten().copied().find(|t| *t.name.borrow() == arg[0]) };

            let Some(team) = team else {
                Log::err("No team with that name found.", &[]);
                return;
            };

            if state.teams.cores(team).is_empty() {
                Log::err("That team has no cores.", &[]);
                return;
            }

            let core = state.teams.cores(team)[0].clone();
            for item in Vars::content().items().iter() {
                core.items().as_ref().expect("items").set(item, core.find_class::<mindustry::world::blocks::storage::core_block::CoreBuild>().expect("CoreBuild").storage_capacity.get());
            }

            Log::info("Core filled.", &[]);
        });

        handler.register_params_args("playerlimit", "[off/somenumber]", "Set the server player limit.", |arg| {
            let admins = Vars::net_server_admins();
            if arg.is_empty() {
                let limit = admins.get_player_limit();
                Log::info("Player limit is currently @.", &[&if limit == 0 { "off".to_string() } else { limit.to_string() }]);
                return;
            }
            if arg[0] == "off" {
                admins.set_player_limit(0);
                Log::info("Player limit disabled.", &[]);
                return;
            }

            if Strings::can_parse_positive_int(&arg[0]) && Strings::parse_int(&arg[0]) > 0 {
                let lim = Strings::parse_int(&arg[0]);
                admins.set_player_limit(lim);
                Log::info("Player limit is now &lc@.", &[&lim]);
            } else {
                Log::err("Limit must be a number above 0.", &[]);
            }
        });

        handler.register_params_args("config", "[name] [value...]", "Configure server settings.", |arg| {
            fn show(v: &ConfigValue) -> String {
                match v {
                    ConfigValue::Int(i) => i.to_string(),
                    ConfigValue::Bool(b) => b.to_string(),
                    ConfigValue::Str(s) => s.clone(),
                }
            }

            if arg.is_empty() {
                Log::info("All config values:", &[]);
                for c in Config::all() {
                    Log::info("&lk| @: @", &[&c.name, &format!("&lc&fi{}", show(&c.get()))]);
                    Log::info(&format!("&lk| | &lw{}", c.description), &[]);
                    Log::info("&lk|", &[]);
                }
                return;
            }

            let c = Config::all().into_iter().find(|conf| conf.name.eq_ignore_ascii_case(&arg[0]));

            if let Some(c) = c {
                if arg.len() == 1 {
                    Log::info("'@' is currently @.", &[&c.name, &show(&c.get())]);
                } else {
                    if arg[1] == "default" {
                        c.set(c.default_value.clone());
                    } else if c.is_bool() {
                        c.set(ConfigValue::Bool(arg[1] == "on" || arg[1] == "true"));
                    } else if c.is_num() {
                        match arg[1].parse::<i32>() {
                            Ok(n) => c.set(ConfigValue::Int(n)),
                            Err(_) => {
                                Log::err("Not a valid number: @", &[&arg[1]]);
                                return;
                            }
                        }
                    } else if c.is_string() {
                        c.set(ConfigValue::Str(arg[1].replace("\\n", "\n")));
                    }

                    Log::info("@ set to @.", &[&c.name, &show(&c.get())]);
                    Core::settings().force_save();
                }
            } else {
                Log::err("Unknown config: '@'. Run the command with no arguments to get a list of valid configs.", &[&arg[0]]);
            }
        });

        handler.register_params_args("subnet-ban", "[add/remove] [address]", "Ban a subnet. This simply rejects all connections with IPs starting with some string.", |arg| {
            let admins = Vars::net_server_admins();
            if arg.is_empty() {
                Log::info("Subnets banned: @", &[&if admins.get_subnet_bans().is_empty() { "<none>" } else { "" }]);
                for subnet in admins.get_subnet_bans().iter() {
                    Log::info(&format!("&lw\t{subnet}"), &[]);
                }
            } else if arg.len() == 1 {
                Log::err("You must provide a subnet to add or remove.", &[]);
            } else if arg[0] == "add" {
                if admins.get_subnet_bans().contains(&arg[1]) {
                    Log::err("That subnet is already banned.", &[]);
                    return;
                }

                admins.add_subnet_ban(&arg[1]);
                Log::info("Banned @**", &[&arg[1]]);
            } else if arg[0] == "remove" {
                if !admins.get_subnet_bans().contains(&arg[1]) {
                    Log::err("That subnet isn't banned.", &[]);
                    return;
                }

                admins.remove_subnet_ban(&arg[1]);
                Log::info("Unbanned @**", &[&arg[1]]);
            } else {
                Log::err("Incorrect usage. Provide add/remove as the second argument.", &[]);
            }
        });

        handler.register_params_args("name-ban", "[add/remove/clear] [regex]", "Ban a name by case-insensitive regex.", |arg| {
            let admins = Vars::net_server_admins();
            if arg.is_empty() {
                Log::info("Name regexes banned: @", &[&if admins.banned_names.borrow().is_empty() { "<none>" } else { "" }]);
                for (subnet, _) in admins.banned_names.borrow().iter() {
                    Log::info(&format!("&lw\t{subnet}"), &[]);
                }
            } else if arg.len() == 1 {
                if arg[0] == "clear" {
                    admins.banned_names.borrow_mut().clear();
                    admins.save();
                } else {
                    Log::err("You must provide a name regex to add or remove.", &[]);
                }
            } else if arg[0] == "add" {
                if admins.banned_names.borrow().iter().any(|(p, _)| *p == arg[1]) {
                    Log::err("That name regex is already banned.", &[]);
                    return;
                }

                match arc_core::rt::throwable::try_catch(|| admins.add_name_ban(&arg[1])) {
                    Ok(()) => Log::info("Banned names by regex: @", &[&arg[1]]),
                    Err(e) => Log::err("Invalid regex: @", &[&e.message.clone().unwrap_or_default()]),
                }
            } else if arg[0] == "remove" {
                let target = admins.banned_names.borrow().iter().position(|(p, _)| *p == arg[1]);
                let Some(target) = target else {
                    Log::err("That name isn't banned.", &[]);
                    return;
                };

                admins.banned_names.borrow_mut().remove(target);
                admins.save();
                Log::info("Unbanned regex: @", &[&arg[1]]);
            } else {
                Log::err("Incorrect usage. Provide add/remove as the second argument.", &[]);
            }
        });

        handler.register_params_args("whitelist", "[add/remove] [ID]", "Add/remove players from the whitelist using their ID.", |arg| {
            let admins = Vars::net_server_admins();
            if arg.is_empty() {
                let whitelist = admins.get_whitelisted();

                if whitelist.is_empty() {
                    Log::info("No whitelisted players found.", &[]);
                } else {
                    Log::info("Whitelist:", &[]);
                    for p in whitelist {
                        let p = p.borrow();
                        Log::info("- Name: @ / UUID: @", &[&p.plain_last_name(), &p.id]);
                    }
                }
            } else if arg.len() == 2 {
                match admins.get_info_optional(&arg[1]) {
                    None => Log::err("Player ID not found. You must use the ID displayed when a player joins a server.", &[]),
                    Some(info) => {
                        let name = info.borrow().plain_last_name();
                        if arg[0] == "add" {
                            admins.whitelist(&arg[1]);
                            Log::info("Player '@' has been whitelisted.", &[&name]);
                        } else if arg[0] == "remove" {
                            admins.unwhitelist(&arg[1]);
                            Log::info("Player '@' has been un-whitelisted.", &[&name]);
                        } else {
                            Log::err("Incorrect usage. Provide add/remove as the second argument.", &[]);
                        }
                    }
                }
            } else {
                Log::err("Incorrect usage. Provide an ID to add or remove.", &[]);
            }
        });

        // TODO should be a config, not a separate command.
        handler.register_params_args("shuffle", "[none/all/custom/builtin]", "Set map shuffling mode.", |arg| {
            if arg.is_empty() {
                Log::info("Shuffle mode current set to '@'.", &[&Vars::maps().get_shuffle_mode().name()]);
            } else {
                match ShuffleMode::value_of(&arg[0]) {
                    Some(mode) => {
                        Core::settings().put("shufflemode", mode.name().to_string());
                        Vars::maps().set_shuffle_mode(mode);
                        Log::info("Shuffle mode set to '@'.", &[&arg[0]]);
                    }
                    None => Log::err("Invalid shuffle mode.", &[]),
                }
            }
        });

        handler.register_params_args("nextmap", "<mapname...>", "Set the next map to be played after a game-over. Overrides shuffling.", |arg| {
            match find_map(&arg[0]) {
                Some(res) => {
                    Vars::maps().set_next_map_override(Some(res.clone()));
                    Log::info("Next map set to '@'.", &[&res.plain_name()]);
                }
                None => Log::err("No map '@' found.", &[&arg[0]]),
            }
        });

        handler.register_params_args("kick", "<username...>", "Kick a person by name.", |arg| {
            if !Vars::state().is_game() {
                Log::err("Not hosting a game yet. Calm down.", &[]);
                return;
            }

            let target = Groups::player().find(|p| p.name() == arg[0]);

            if let Some(target) = target {
                Call::send_message(Some(format!("[scarlet]{}[scarlet] has been kicked by the server.", target.name())));
                target.kick(KickReason::kick);
                Log::info("It is done.", &[]);
            } else {
                Log::info("Nobody with that name could be found...", &[]);
            }
        });

        handler.register_params_args("ban", "<type-id/name/ip> <username/IP/ID...>", "Ban a person.", |arg| {
            let admins = Vars::net_server_admins();
            if arg[0] == "id" {
                admins.ban_player_id(&arg[1]);
                Log::info("Banned.", &[]);
            } else if arg[0] == "name" {
                let target = Groups::player().find(|p| p.name().eq_ignore_ascii_case(&arg[1]));
                if let Some(target) = target {
                    admins.ban_player(&target.uuid());
                    Log::info("Banned.", &[]);
                } else {
                    Log::err("No matches found.", &[]);
                }
            } else if arg[0] == "ip" {
                admins.ban_player_ip(&arg[1]);
                Log::info("Banned.", &[]);
            } else {
                Log::err("Invalid type.", &[]);
            }

            for player in Groups::player().iter().collect::<Vec<_>>() {
                if admins.is_id_banned(&player.uuid()) {
                    Call::send_message(Some(format!("[scarlet]{} has been banned.", player.name())));
                    if let Some(con) = player.con().clone() {
                        con.kick_reason(KickReason::banned);
                    }
                }
            }
        });

        handler.register_args("bans", "List all banned IPs and IDs.", |_arg| {
            let admins = Vars::net_server_admins();
            let bans = admins.get_banned();

            if bans.is_empty() {
                Log::info("No ID-banned players have been found.", &[]);
            } else {
                Log::info("Banned players [ID]:", &[]);
                for info in bans {
                    let info = info.borrow();
                    Log::info(" @ / Last known name: '@'", &[&info.id, &info.plain_last_name()]);
                }
            }

            let ipbans = admins.get_banned_ips();

            if ipbans.size() == 0 {
                Log::info("No IP-banned players have been found.", &[]);
            } else {
                Log::info("Banned players [IP]:", &[]);
                for string in ipbans.iter() {
                    match admins.find_by_ip(string) {
                        Some(info) => {
                            let info = info.borrow();
                            Log::info("  '@' / Last known name: '@' / ID: '@'", &[string, &info.plain_last_name(), &info.id]);
                        }
                        None => Log::info("  '@' (No known name or info)", &[string]),
                    }
                }
            }
        });

        handler.register_params_args("unban", "<ip/ID>", "Completely unban a person by IP or ID.", |arg| {
            let admins = Vars::net_server_admins();
            if admins.unban_player_ip(&arg[0]) || admins.unban_player_id(&arg[0]) {
                Log::info("Unbanned player: @", &[&arg[0]]);
            } else {
                Log::err("That IP/ID is not banned!", &[]);
            }
        });

        handler.register_params_args("pardon", "<ID>", "Pardons a votekicked player by ID and allows them to join again.", |arg| {
            let admins = Vars::net_server_admins();
            match admins.get_info_optional(&arg[0]) {
                Some(info) => {
                    info.borrow_mut().last_kicked = 0;
                    let ip = info.borrow().last_ip.clone();
                    admins.kicked_ips.borrow_mut().remove(&ip);
                    Log::info("Pardoned player: @", &[&info.borrow().plain_last_name()]);
                }
                None => Log::err("That ID can't be found.", &[]),
            }
        });

        handler.register_params_args("admin", "<add/remove> <username/ID...>", "Make an online user admin", |arg| {
            if !Vars::state().is_game() {
                Log::err("Open the server first.", &[]);
                return;
            }

            if !(arg[0] == "add" || arg[0] == "remove") {
                Log::err("Second parameter must be either 'add' or 'remove'.", &[]);
                return;
            }

            let admins = Vars::net_server_admins();
            let add = arg[0] == "add";

            let stripped = Strings::strip_colors(&arg[1]);
            let mut playert = Groups::player().find(|p| p.plain_name().eq_ignore_ascii_case(&stripped));
            let target = if let Some(p) = &playert {
                Some(p.get_info())
            } else {
                let t = admins.get_info_optional(&arg[1]);
                if let Some(t) = &t {
                    playert = Groups::player().find(|p| Rc::ptr_eq(&p.get_info(), t));
                }
                t
            };

            if let Some(target) = target {
                let id = target.borrow().id.clone();
                if add {
                    let usid = playert.as_ref().map_or_else(|| target.borrow().admin_usid.clone().unwrap_or_default(), |p| p.usid());
                    admins.admin_player(&id, &usid);
                } else {
                    admins.un_admin_player(&id);
                }
                if let Some(p) = &playert {
                    p.set_admin(add);
                }
                Log::info("Changed admin status of player: @", &[&target.borrow().plain_last_name()]);
            } else {
                Log::err("Nobody with that name or ID could be found. If adding an admin by name, make sure they're online; otherwise, use their UUID.", &[]);
            }
        });

        handler.register_args("admins", "List all admins.", |_arg| {
            let admins = Vars::net_server_admins().get_admins();

            if admins.is_empty() {
                Log::info("No admins have been found.", &[]);
            } else {
                Log::info("Admins:", &[]);
                for info in admins {
                    let info = info.borrow();
                    Log::info(" &lm @ /  ID: '@' / IP: '@'", &[&info.plain_last_name(), &info.id, &info.last_ip]);
                }
            }
        });

        handler.register_args("players", "List all players currently in game.", |_arg| {
            if Groups::player().size() == 0 {
                Log::info("No players are currently in the server.", &[]);
            } else {
                Log::info("Players: @", &[&Groups::player().size()]);
                for user in Groups::player().iter().collect::<Vec<_>>() {
                    Log::info(" @&lm @ / ID: @ / IP: @", &[&if user.admin() { "&r[A]&c" } else { "&b[P]&c" }, &user.plain_name(), &user.uuid(), &user.ip()]);
                }
            }
        });

        handler.register_args("runwave", "Trigger the next wave.", |_arg| {
            if !Vars::state().is_game() {
                Log::err("Not hosting. Host a game first.", &[]);
            } else {
                Vars::logic().run_wave();
                Log::info("Wave spawned.", &[]);
            }
        });

        handler.register_args("loadautosave", "Loads the last auto-save.", |_arg| {
            if Vars::state().is_game() {
                Log::err("Already hosting. Type 'stop' to stop hosting first.", &[]);
                return;
            }

            let newest = Vars::save_directory().find_all_by(|f| f.name().starts_with("auto_")).iter().cloned().min_by_key(|f| f.last_modified());

            let Some(newest_save) = newest else {
                Log::err("No auto-saves found! Type `config autosave true` to enable auto-saves.", &[]);
                return;
            };

            if !SaveIO::is_save_valid(&newest_save) {
                Log::err("No (valid) save data found for slot.", &[]);
                return;
            }

            arc_core::rt::main_post::post(move || ServerControl::load_save_and_open(&newest_save));
        });

        handler.register_params_args("load", "<slot>", "Load a save from a slot.", |arg| {
            if Vars::state().is_game() {
                Log::err("Already hosting. Type 'stop' to stop hosting first.", &[]);
                return;
            }

            let file = Vars::save_directory().child(&format!("{}.{}", arg[0], Vars::saveExtension));

            if !SaveIO::is_save_valid(&file) {
                Log::err("No (valid) save data found for slot.", &[]);
                return;
            }

            arc_core::rt::main_post::post(move || ServerControl::load_save_and_open(&file));
        });

        handler.register_params_args("save", "<slot> [embedAssets]", "Save game state to a slot.", |arg| {
            if !Vars::state().is_game() {
                Log::err("Not hosting. Host a game first.", &[]);
                return;
            }

            let file = Vars::save_directory().child(&format!("{}.{}", arg[0], Vars::saveExtension));
            let embed = arg.len() > 1 && ("true".eq_ignore_ascii_case(&arg[1]) || "yes".eq_ignore_ascii_case(&arg[1]));

            arc_core::rt::main_post::post(move || {
                SaveIO::save_options(&file, &SaveOptions { embed_assets: embed, extra_tags: None });
                Log::info("Saved to @.", &[&file.path()]);
            });
        });

        handler.register_args("saves", "List all saves in the save directory.", |_arg| {
            Log::info("Save files: ", &[]);
            for file in Vars::save_directory().list() {
                if file.extension() == Vars::saveExtension {
                    Log::info("| @", &[&file.name_without_extension()]);
                }
            }
        });

        handler.register_args("gameover", "Force a game over.", |_arg| {
            let state = Vars::state();
            if state.is_menu() {
                Log::err("Not playing a map.", &[]);
                return;
            }

            Log::info("Core destroyed.", &[]);
            ServerControl::instance().in_game_over_wait.set(false);
            Events::fire(&GameOverEvent { winner: state.rules.wave_team });
        });

        handler.register_params_args("info", "<IP/UUID/name...>", "Find player info(s). Can optionally check for all names or IPs a player has had.", |arg| {
            let infos = Vars::net_server_admins().find_by_name(&arg[0]);

            if !infos.is_empty() {
                Log::info("Players found: @", &[&infos.len()]);

                for (i, info) in infos.iter().enumerate() {
                    let info = info.borrow();
                    Log::info("[@] Trace info for player '@' / UUID @ / RAW @", &[&i, &info.plain_last_name(), &info.id, &info.last_name]);
                    Log::info("  all names used: @", &[&info.names]);
                    Log::info("  IP: @", &[&info.last_ip]);
                    Log::info("  all IPs used: @", &[&info.ips]);
                    Log::info("  times joined: @", &[&info.times_joined]);
                    Log::info("  times kicked: @", &[&info.times_kicked]);
                }
            } else {
                Log::info("Nobody with that name could be found.", &[]);
            }
        });

        handler.register_params_args("search", "<name...>", "Search players who have used part of a name.", |arg| {
            let infos = Vars::net_server_admins().search_names(&arg[0]);

            if !infos.is_empty() {
                Log::info("Players found: @", &[&infos.len()]);

                for (i, info) in infos.iter().enumerate() {
                    let info = info.borrow();
                    Log::info("- [@] '@' / @", &[&i, &info.plain_last_name(), &info.id]);
                }
            } else {
                Log::info("Nobody with that name could be found.", &[]);
            }
        });

        handler.register_args("gc", "Trigger a garbage collection. Testing only.", |_arg| {
            let pre = (Core::app().get_java_heap() / 1024 / 1024) as i32;
            let post = (Core::app().get_java_heap() / 1024 / 1024) as i32;
            Log::info("@ MB collected. Memory usage now at @ MB.", &[&(pre - post), &post]);
        });

        handler.register_args("yes", "Run the last suggested incorrect command.", |_arg| {
            let control = ServerControl::instance();
            let suggested = control.suggested.borrow().clone();
            match suggested {
                None => Log::err("There is nothing to say yes to.", &[]),
                Some(s) => control.handle_command_string(&s),
            }
        });

        handler.register_params_args("dos-ban", "[add/remove] [ip]", "Add or remove a DOS ban.", |arg| {
            let admins = Vars::net_server_admins();
            if arg.is_empty() {
                let list = mindustry::net::administration::dos_blacklist().lock().unwrap().clone();
                Log::info("DOS bans: @", &[&if list.is_empty() { "<none>" } else { "" }]);

                for address in list {
                    Log::info(&format!("&lw\t{address}"), &[]);
                }
                return;
            } else if arg.len() == 1 {
                Log::err("Expected either zero or two parameters, but only got one parameter.", &[]);
                return;
            }

            let action = arg[0].to_lowercase();
            let ip = &arg[1];

            if action == "add" {
                admins.blacklist_dos(ip);
                Log::info("Dos banned: @", &[ip]);
                return;
            } else if action == "remove" {
                admins.un_blacklist_dos(ip);
                Log::info("Removed dos ban: @", &[ip]);
                return;
            }

            Log::err("Unrecognized action: @", &[&action]);
        });

        Vars::mods().each_class(|p| p.register_server_commands(&mut handler));
    }

    /// The body shared by the `load` and `loadautosave` commands.
    fn load_save_and_open(file: &Fi) {
        match SaveIO::load(file) {
            Ok(()) => {
                Vars::state().rules.sector = None.into();
                Log::info("Save loaded.", &[]);
                Vars::state().set(State::playing);
                Vars::net_server().open_server();
            }
            Err(_) => Log::err("Failed to load save. Outdated or corrupt file.", &[]),
        }
    }

    /// `handleCommandString(String line)`
    pub fn handle_command_string(&self, line: &str) {
        let response = self.handler.borrow().handle_message(Some(line));

        if response.type_ == ResponseType::unknownCommand {
            let mut min_dst = 0;
            let mut closest: Option<Rc<Command<()>>> = None;
            let run_command = response.run_command.clone().unwrap_or_default();

            for command in self.handler.borrow().get_command_list().iter() {
                let dst = Strings::levenshtein(&command.text, &run_command);
                if dst < 3 && (closest.is_none() || dst < min_dst) {
                    min_dst = dst;
                    closest = Some(command.clone());
                }
            }

            match closest {
                Some(c) if c.text != "yes" => {
                    Log::err(&format!("Command not found. Did you mean \"{}\"?", c.text), &[]);
                    *self.suggested.borrow_mut() = Some(line.replace(&run_command, &c.text));
                }
                _ => Log::err("Invalid command. Type 'help' for help.", &[]),
            }
        } else if response.type_ == ResponseType::fewArguments {
            let c = response.command.as_ref().expect("command");
            Log::err(&format!("Too few command arguments. Usage: {} {}", c.text, c.param_text), &[]);
        } else if response.type_ == ResponseType::manyArguments {
            let c = response.command.as_ref().expect("command");
            Log::err(&format!("Too many command arguments. Usage: {} {}", c.text, c.param_text), &[]);
        } else if response.type_ == ResponseType::valid {
            *self.suggested.borrow_mut() = None;
        }
    }

    /// Cancels the world load timer task, if it is scheduled. Can be useful for stopping a server or hosting a new game.
    /// `cancelPlayTask()`
    pub fn cancel_play_task(&self) {
        if let Some(t) = self.last_task.borrow().as_ref() {
            t.cancel();
        }
    }

    /// Resets the world state, starts a new game.
    /// @param wait Whether to wait for {@link Config#roundExtraTime} seconds before starting a new game.
    /// @param run What task to run to load a new world.
    /// `play(boolean wait, Runnable run)`
    pub fn play(&self, wait: bool, run: impl Fn() -> Result<(), mindustry::maps::map_exception::MapException> + 'static) {
        self.in_game_over_wait.set(true);
        self.cancel_play_task();

        let weak = self.weak();
        let reload = move || {
            let Some(control) = weak.upgrade() else { return };
            let reloader = WorldReloader::new();
            reloader.begin();

            if let Err(e) = run() {
                Log::err("@: @", &[&e.map.plain_name(), &e.message]);
                Vars::net().close_server();
                return;
            }

            let state = Vars::state();
            state.rules = state.map.as_ref().expect("map").apply_rules(control.last_mode.get());
            Events::fire(&RulesLoadEvent { from_save: false });
            Vars::logic().play();

            reloader.end();
            control.in_game_over_wait.set(false);
        };

        if wait {
            *self.last_task.borrow_mut() = Some(Timer::schedule_runnable(reload, Config::round_extra_time().num() as f32));
        } else {
            reload();
        }
    }

    /// Copies the settings of the log for the other threads (main thread).
    fn update_log_config() {
        let mut state = LOG_STATE.lock().unwrap();
        state.logging = Config::logging().bool();
        state.max_log_length = Config::max_log_length().num() as i64;
        if state.log_folder.is_none() {
            state.log_folder = Some(Core::settings().get_data_directory().child("logs/"));
        }
    }

    /// `logToFile(String text)`
    pub fn log_to_file(text: &str) {
        let mut state = LOG_STATE.lock().unwrap();
        let Some(folder) = state.log_folder.clone() else { return };
        let max = state.max_log_length;
        if state.current_log_file.as_ref().is_some_and(|f| f.length() > max) {
            state.current_log_file.as_ref().unwrap().write_string_append(&format!("[End of log file. Date: {}]\n", simple_date_format(DATE_TIME, current_time_millis())), true);
            state.current_log_file = None;
        }

        let mut text = text.to_string();
        for value in ColorCodes::get().values.iter() {
            text = text.replace(value, "");
        }

        if state.current_log_file.is_none() {
            let mut i = 0;
            while folder.child(&format!("log-{i}.txt")).length() >= max {
                i += 1;
            }

            state.current_log_file = Some(folder.child(&format!("log-{i}.txt")));
        }

        state.current_log_file.as_ref().unwrap().write_string_append(&format!("{text}\n"), true);
    }

    /// `toggleSocket(boolean on)`
    pub fn toggle_socket(&self, on: bool) {
        let has_thread = self.server_socket.borrow().is_some();
        if on && !has_thread {
            let remote = arc_core::rt::main_post::remote(|line: String| ServerControl::instance().handle_command_string(&line));
            let address = Config::socket_input_address().string();
            let port = Config::socket_input_port().num();
            let socket = Arc::new(Mutex::new(None));
            let shared = socket.clone();
            std::thread::spawn(move || {
                // (Java prefers the IPv4 address of a name such as `localhost`)
                let bound = std::net::ToSocketAddrs::to_socket_addrs(&(address.as_str(), port as u16)).and_then(|addresses| {
                    let mut addresses: Vec<std::net::SocketAddr> = addresses.collect();
                    addresses.sort_by_key(|a| a.is_ipv6());
                    std::net::TcpListener::bind(&addresses[..]).and_then(|l| l.set_nonblocking(true).map(|()| l))
                });
                let local = match bound {
                    Ok(l) => {
                        let local = l.local_addr().map(|a| a.to_string()).unwrap_or_default();
                        *shared.lock().unwrap_or_else(|e| e.into_inner()) = Some(l);
                        local
                    }
                    Err(e) => {
                        if e.kind() == std::io::ErrorKind::AddrInUse {
                            Log::err("Command input socket already in use. Is another instance of the server running?", &[]);
                        } else {
                            Log::err("Terminating socket server.", &[]);
                            Log::err("@", &[&e]);
                        }
                        return;
                    }
                };
                loop {
                    // (`toggleSocket(false)` takes the listener away: the socket is closed)
                    let accepted = match shared.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
                        Some(l) => l.accept(),
                        None => return,
                    };
                    let client = match accepted {
                        Ok((client, _)) => client,
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(std::time::Duration::from_millis(50));
                            continue;
                        }
                        Err(e) => {
                            if e.kind() != std::io::ErrorKind::ConnectionReset {
                                Log::err("Terminating socket server.", &[]);
                                Log::err("@", &[&e]);
                            }
                            return;
                        }
                    };
                    let _ = client.set_nonblocking(false);
                    let _ = client.set_nodelay(true);
                    Log::info("&lkReceived command socket connection: &fi@", &[&local]);
                    let Ok(out) = client.try_clone() else { continue };
                    LOG_STATE.lock().unwrap().socket_output = Some(out);
                    for line in std::io::BufReader::new(client).lines() {
                        let Ok(line) = line else { break };
                        remote.send(line);
                    }
                    Log::info("&lkLost command socket connection: &fi@", &[&local]);
                    LOG_STATE.lock().unwrap().socket_output = None;
                }
            });
            *self.server_socket.borrow_mut() = Some(socket);
        } else if let Some(socket) = self.server_socket.borrow_mut().take() {
            drop(socket.lock().unwrap_or_else(|e| e.into_inner()).take());
            LOG_STATE.lock().unwrap().socket_output = None;
        }
    }
}

#[allow(dead_code)]
fn _unused(_: &Seq<()>) {}
