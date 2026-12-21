// port of: Mindustry-160.8/tools/src/mindustry/tools/HeadlessSetup.java

//! `HeadlessSetup`: starts the game without a window or a network (what the Java tools run on the main thread through a
//! `HeadlessApplication` that does not create its own thread). Like the Java tests' `launchApplication`, the game's statics belong
//! to the calling thread, so the tool runs on it.

use std::rc::Rc;
use std::sync::Arc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::settings::Settings;
use mindustry::core::content_loader::ContentLoader;
use mindustry::core::logic::Logic;
use mindustry::core::net_server::NetServer;
use mindustry::net::host::Host;
use mindustry::net::net::{Net, NetProvider};
use mindustry::net::net_connection::NetConnection;
use mindustry::net::packet::Packet;
use mindustry::vars::Vars;

/// `new Net(null)`: a provider that does nothing.
struct NoNet;

impl NetProvider for NoNet {
    fn connect_client(&self, _: &str, _: i32, _: Box<dyn FnOnce()>) -> std::io::Result<()> {
        Ok(())
    }
    fn send_client(&self, _: Arc<dyn Packet>, _: bool) {}
    fn disconnect_client(&self) {}
    fn discover_servers(&self, _: Rc<dyn Fn(Host)>, _: Box<dyn FnOnce()>) {}
    fn ping_host(&self, _: &str, _: i32, _: Box<dyn FnOnce(Host) + Send>, _: Box<dyn FnOnce(String) + Send>) {}
    fn host_server(&self, _: i32) -> std::io::Result<()> {
        Ok(())
    }
    fn get_connections(&self) -> Vec<Arc<dyn NetConnection>> {
        Vec::new()
    }
    fn close_server(&self) {}
}

/// `setup()`
pub fn setup() {
    setup_in(None);
}

/// `setup()` with the data folder of the game (mods, settings, saves).
pub fn setup_in(data: Option<&str>) {
    arc_core::rt::jfile::register_default_roots(Some((concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets"), concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources"))));
    Core::set_files(Arc::new(arc_core::mock::mock_files::MockFiles::new()));
    Core::set_settings(Settings::new());
    Core::set_app(Box::new(arc_core::mock::mock_application::MockApplication::new()));
    Core::set_audio(arc_core::mock::mock_audio::MockAudio::new());

    // `ApplicationCore.setup()`
    Core::settings().set_data_directory(Fi::new(data.unwrap_or("../../tools/build/test_data")));
    Core::set_bundle(arc_core::util::i18_n_bundle::I18NBundle::create_bundle_locale(&Core::files().internal("bundles/bundle"), &arc_core::rt::locale::Locale::new("en")));
    Vars::set_headless(true);
    Vars::set_net(Net::new(Box::new(NoNet)));
    Vars::init();
    // `tree = new FileTree()`, `world = new World()`: created by Vars.init
    ContentLoader::create_base_content();
    Vars::mods().load_scripts();
    Vars::content().create_mod_content();

    Vars::set_logic(Logic::new());
    Vars::set_net_server(NetServer::new());

    Vars::content().init();
    Vars::init_state();
    Vars::load_bases();
    // `editor = new MapEditor()`: created by Vars.init
}

/// `ImagePacker.main` content setup: `new ContentLoader()`, `createBaseContent()`, `init()` with no mods, no logic, no scripts.
pub fn setup_content_only() {
    arc_core::rt::jfile::register_default_roots(Some((concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets"), concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources"))));
    Core::set_files(Arc::new(arc_core::mock::mock_files::MockFiles::new()));
    Core::set_settings(Settings::new());
    Core::set_app(Box::new(arc_core::mock::mock_application::MockApplication::new()));
    Core::set_audio(arc_core::mock::mock_audio::MockAudio::new());
    Core::settings().set_data_directory(Fi::new("../../tools/build/test_data"));
    Core::set_bundle(arc_core::util::i18_n_bundle::I18NBundle::create_bundle_locale(&Core::files().internal("bundles/bundle"), &arc_core::rt::locale::Locale::new("en")));
    Vars::set_net(Net::new(Box::new(NoNet)));
    Vars::init();
    ContentLoader::create_base_content();
    Vars::content().init();
}
