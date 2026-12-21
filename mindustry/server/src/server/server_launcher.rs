// port of: Mindustry-160.8/server/src/mindustry/server/ServerLauncher.java

// PORT-INCOMPLETE: `Vars.platform` (Platform), `Fonts.loadContentIconsHeadless`'s `Core.files.internal` lookup of mod icons.

use std::cell::RefCell;
use std::rc::Rc;

use arc_backend_headless::backend::headless::headless_application::HeadlessApplication;
use arc_core::application_listener::{ApplicationListener, ListenerRef};
use arc_core::core::Core;
use arc_core::events::Events;
use mindustry::core::content_loader::ContentLoader;
use mindustry::core::logic::Logic;
use mindustry::core::net_server::NetServer;
use mindustry::core::ui::UI;
use mindustry::game::event_type::ServerLoadEvent;
use mindustry::net::arc_net_provider::ArcNetProvider;
use mindustry::net::crash_handler::CrashHandler;
use mindustry::net::net::Net;
use mindustry::ui::fonts::Fonts;
use mindustry::vars::Vars;

use crate::server::server_control::ServerControl;

/// A listener made of closures (the anonymous `ApplicationListener`s of `ServerLauncher.init`).
struct FnListener {
    update: Box<dyn FnMut()>,
    dispose: Box<dyn FnMut()>,
}

impl ApplicationListener for FnListener {
    fn update(&mut self) {
        (self.update)();
    }

    fn dispose(&mut self) {
        (self.dispose)();
    }
}

/// `ServerLauncher`
pub struct ServerLauncher {
    args: Vec<String>,
}

/// `ServerLauncher.main(String[] args)`
pub fn main(args: Vec<String>) {
    // the Rust binaries have no jar: the assets are the `assets`/`resources` folders next to the executable (or `MINDUSTRY_ASSETS`/
    // `MINDUSTRY_RESOURCES`), or, with the `embed-assets` feature, compiled into the executable
    #[cfg(feature = "embed-assets")]
    {
        arc_core::rt::jfile::register_default_roots(None);
        mindustry_embedded_assets::register();
    }
    #[cfg(not(feature = "embed-assets"))]
    arc_core::rt::jfile::register_default_roots(Some((concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets"), concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources"))));

    // `Vars.net = new Net(platform.getNet())` and the logger are created on the application thread: the game's statics
    // belong to the thread that first touches them
    let handle = HeadlessApplication::start_handler(
        move || {
            Vars::set_net(Net::new(Box::new(ArcNetProvider::new())));

            let launcher: ListenerRef = Rc::new(RefCell::new(ServerLauncher { args }));
            launcher
        },
        Box::new(|throwable| {
            CrashHandler::handle(&throwable, |_| {});
        }),
    );
    let _ = handle.join();
}

impl ApplicationListener for ServerLauncher {
    fn init(&mut self) {
        Core::settings().set_data_directory(Core::files().local("config"));
        // `loadLocales = false`
        Vars::set_headless(true);

        Vars::load_settings();
        Vars::init();

        UI::load_colors();
        Fonts::load_content_icons_headless();

        ContentLoader::create_base_content();
        Vars::mods().load_scripts();
        Vars::content().create_mod_content();
        Vars::content().init();
        Vars::init_state();
        Vars::mods().load_mod_patches();

        if Vars::mods().has_content_errors() {
            for mod_ in Vars::mods().list() {
                if mod_.has_content_errors() {
                    if let Some(cont) = mod_.errored_content.borrow().first() {
                        let minfo = cont.content().minfo.borrow();
                        panic!(
                            "RuntimeException: error in file: {}: {}",
                            minfo.source_file.as_ref().map_or(String::new(), |f| f.path()),
                            minfo.error.clone().unwrap_or_default()
                        );
                    }
                }
            }
        }

        Vars::load_bases();

        Core::app().add_listener(Rc::new(RefCell::new(FnListener { update: Box::new(|| Vars::async_core().begin()), dispose: Box::new(|| {}) })));
        Vars::set_logic(Logic::new());
        Core::app().add_listener(Rc::new(RefCell::new(FnListener {
            update: Box::new(|| Vars::logic().update()),
            dispose: Box::new(|| Vars::logic().dispose()),
        })));
        Vars::set_net_server(NetServer::new());
        Core::app().add_listener(Rc::new(RefCell::new(FnListener { update: Box::new(|| Vars::net_server().update()), dispose: Box::new(|| {}) })));
        Core::app().add_listener(ServerControl::create(&self.args));
        Core::app().add_listener(Rc::new(RefCell::new(FnListener { update: Box::new(|| Vars::async_core().end()), dispose: Box::new(|| {}) })));

        Vars::mods().each_class(|m| m.init());

        Events::fire(&ServerLoadEvent);
    }
}
