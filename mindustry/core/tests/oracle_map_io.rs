//! Oracle for MapIO.createMap/generatePreview on real maps (golden: oracle/golden/MapIOOracle.txt).
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::rt::zip::Crc32;
use arc_core::settings::Settings;
use mindustry::core::content_loader::{ContentLoader, ContentStage};
use mindustry::core::game_state::GameState;
use mindustry::core::logic::Logic;
use mindustry::core::world::World;
use mindustry::io::map_io::MapIO;
use mindustry::net::host::Host;
use mindustry::net::net::{Net, NetProvider};
use mindustry::net::net_connection::NetConnection;
use mindustry::net::packet::Packet;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/MapIOOracle.txt");

struct DummyNet;
impl NetProvider for DummyNet {
    fn connect_client(&self, _: &str, _: i32, _: Box<dyn FnOnce()>) -> std::io::Result<()> { Ok(()) }
    fn send_client(&self, _: std::sync::Arc<dyn Packet>, _: bool) {}
    fn disconnect_client(&self) {}
    fn discover_servers(&self, _: Rc<dyn Fn(Host)>, _: Box<dyn FnOnce()>) {}
    fn ping_host(&self, _: &str, _: i32, _: Box<dyn FnOnce(Host) + Send>, _: Box<dyn FnOnce(String) + Send>) {}
    fn host_server(&self, _: i32) -> std::io::Result<()> { Ok(()) }
    fn get_connections(&self) -> Vec<std::sync::Arc<dyn NetConnection>> { Vec::new() }
    fn close_server(&self) {}
}

#[test]
fn oracle_map_io() {
    Vars::set_headless(true);
    Core::set_app(Box::new(arc_core::mock::mock_application::MockApplication::new()));
    Core::set_audio(arc_core::mock::mock_audio::MockAudio::new());
    Core::set_settings(Settings::new());
    Vars::set_content(ContentLoader::new());
    ContentLoader::create_base_content();
    Vars::content().initialize(ContentStage::Init);
    Vars::set_state(GameState::new());
    Vars::set_world(World::new());
    Vars::set_net(Net::new(Box::new(DummyNet)));
    Vars::set_logic(Logic::new());
    let dir = std::env::temp_dir().join(format!("map_io_test_{}", std::process::id()));
    std::fs::create_dir_all(dir.join("cache")).unwrap();
    Vars::set_asset_cache_directory(Some(Fi::new(dir.join("cache").to_str().unwrap())));
    Vars::set_custom_map_directory(Some(Fi::new(dir.join("maps").to_str().unwrap())));

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../Mindustry-160.8/core/assets/maps");
    let golden: Vec<&str> = GOLDEN.lines().filter(|l| !l.contains('\u{1b}')).collect();
    let mut out = Vec::new();
    for name in ["serpulo/groundZero", "serpulo/frozenForest", "serpulo/atolls", "erekir/peaks", "default/moltenLake", "default/fork"] {
        let file = Fi::new(root.join(format!("{name}.msav")).to_str().unwrap());
        let map = MapIO::create_map(&file, false).unwrap();
        let prev = MapIO::generate_preview(&map).unwrap();
        let mut teams = String::new();
        map.teams.borrow().each(|t| teams += &format!("{t},"));
        if let Ok(d) = std::env::var("MAPIO_DUMP") {
            std::fs::write(format!("{d}/rust-{}.raw", name.replace('/', "_")), prev.pixels.as_slice()).unwrap();
        }
        let mut crc = Crc32::new();
        crc.update(prev.pixels.as_slice());
        out.push(format!(
            "{name} {}x{} version={} tags={} spawns={} teams={} preview={}x{} crc={:x}",
            map.width.get(),
            map.height.get(),
            map.version,
            map.tags.borrow().size(),
            map.spawns.get(),
            teams,
            prev.width,
            prev.height,
            crc.get_value()
        ));
    }
    let _ = std::fs::remove_dir_all(&dir);
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
