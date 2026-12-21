//! Port of Mindustry's unit tests (`Mindustry-160.8/tests/src/test/java`): the tests are in `tests/`, one binary per
//! Java test class (the game's statics are per thread, and each test binary runs its test functions in one function).

// the tests use the game crates (dependencies of the test binaries)
pub use arc_core;
pub use mindustry;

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

/// `ApplicationTests.testDataFolder`: the data folder of the game of this test binary.
pub fn test_data_folder() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("mindustry_test_data_{}", std::process::id()))
}

/// `ApplicationTests.launchApplication(boolean clear)`: the headless game of the Java tests (on the calling thread: the
/// game's statics belong to the first thread that touches them, so the test function runs the game itself). Only starts once.
///
/// Port notes: the Java test overrides `World.getDarkness` (world borders) with 0; the Rust `World` is not subclassable, the
/// tests that depend on it do not here.
pub fn launch_application(clear: bool) {
    thread_local! {
        static INITIALIZED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    //only gets called once
    if INITIALIZED.with(|i| i.replace(true)) {
        return;
    }

    arc_core::util::log::Log::set_use_colors(false);
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    Core::set_files(Arc::new(arc_core::mock::mock_files::MockFiles::new()));
    arc_core::rt::jfile::add_classpath_root(manifest.join("../../assets").to_string_lossy().to_string());
    arc_core::rt::jfile::add_classpath_root(manifest.join("resources").to_string_lossy().to_string());
    arc_core::rt::jfile::add_classpath_root(manifest.join("../../resources").to_string_lossy().to_string());
    Core::set_settings(Settings::new());
    Core::set_app(Box::new(arc_core::mock::mock_application::MockApplication::new()));
    Core::set_audio(arc_core::mock::mock_audio::MockAudio::new());

    //clear older data
    let test_data_folder = test_data_folder();
    if clear {
        let _ = std::fs::remove_dir_all(&test_data_folder);
    }
    std::fs::create_dir_all(&test_data_folder).unwrap();
    Core::settings().set_data_directory(Fi::new(test_data_folder.to_str().unwrap()));
    Vars::set_headless(true);
    Vars::set_net(Net::new(Box::new(NoNet)));
    Vars::init();
    // (`tree = new FileTree()` is created by Vars.init)

    ContentLoader::create_base_content();
    Vars::mods().load_scripts();
    Vars::content().create_mod_content();

    Vars::set_logic(Logic::new());
    Vars::set_net_server(NetServer::new());

    Vars::content().init();
    Vars::init_state();
    Vars::load_bases();

    // (the Java `init()` of the application core, run once the modules exist)
    let map = Vars::maps().load_internal_map("serpulo/groundZero");
    TEST_MAP.with(|m| *m.borrow_mut() = Some(map));

    let block = Vars::content().get_by_name(mindustry::ctype::content_type::ContentType::block, Some("build2"));
    assert!(block.is_some_and(|b| b.find_class::<mindustry::ctype::mappable_content::MappableContent>().is_some_and(|m| m.name == "build2")), "2x2 construct block doesn't exist?");
}

thread_local! {
    static TEST_MAP: std::cell::RefCell<Option<Rc<mindustry::maps::map::Map>>> = const { std::cell::RefCell::new(None) };
}

/// `ApplicationTests.testMap`
pub fn test_map() -> Rc<mindustry::maps::map::Map> {
    TEST_MAP.with(|m| m.borrow().clone().expect("launch_application was not called"))
}
