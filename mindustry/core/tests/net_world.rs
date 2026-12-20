//! `NetworkIO.writeWorld` then `NetworkIO.loadWorld`: the world data a server sends is read back by a client.
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::settings::Settings;
use mindustry::ai::block_indexer::BlockIndexer;
use mindustry::ai::wave_spawner::WaveSpawner;
use mindustry::core::content_loader::{ContentLoader, ContentStage};
use mindustry::core::game_state::GameState;
use mindustry::core::logic::Logic;
use mindustry::core::world::World;
use mindustry::gen_::Groups;
use mindustry::io::save_io::SaveIO;
use mindustry::net::host::Host;
use mindustry::net::net::{Net, NetProvider};
use mindustry::net::net_connection::NetConnection;
use mindustry::net::packet::Packet;
use mindustry::vars::Vars;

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
fn net_world() {
    Vars::set_headless(true);
    Core::set_settings(Settings::new());
    Vars::set_content(ContentLoader::new());
    ContentLoader::create_base_content();
    Vars::content().initialize(ContentStage::Init);
    Core::set_app(Box::new(arc_core::mock::mock_application::MockApplication::new()));
    Core::set_audio(arc_core::mock::mock_audio::MockAudio::new());
    Vars::set_state(GameState::new());
    Vars::set_world(World::new());
    Vars::set_net(Net::new(Box::new(DummyNet)));
    Vars::set_indexer(BlockIndexer::new());
    Vars::set_spawner(WaveSpawner::new());
    Vars::set_waves(mindustry::game::waves::Waves::new());
    Vars::set_logic(Logic::new());

    let dir = std::env::temp_dir().join(format!("net_world_test_{}", std::process::id()));
    std::fs::create_dir_all(dir.join("cache")).unwrap();
    Vars::set_asset_cache_directory(Some(Fi::new(dir.join("cache").to_str().unwrap())));
    Vars::set_custom_map_directory(Some(Fi::new(dir.join("maps").to_str().unwrap())));

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../Mindustry-160.8/core/assets/maps/default");
    let file = Fi::new(root.join("fortress.msav").to_str().unwrap());
    SaveIO::load(&file).unwrap_or_else(|e| panic!("load: {}", e.0));

    Vars::set_net_client(mindustry::core::net_client::NetClient::new());
    let player: Rc<dyn mindustry::gen_::Playerc> = mindustry::gen_::Player::create();
    Vars::set_player(Some(player.clone()));
    player.set_id(7);
    let mut out = Vec::new();
    mindustry::net::network_io::NetworkIO::write_world(&player, &mut out);
    println!("deflated {} bytes", out.len());

    {
        use std::io::Read;
        let mut inf = arc_core::rt::zip::InflaterInputStream::new(std::io::Cursor::new(out.clone()));
        let mut all = Vec::new();
        let r = inf.read_to_end(&mut all);
        println!("inflated {} bytes: {:?} tail {:?}", all.len(), r.map_err(|e| e.to_string()), &all[all.len().saturating_sub(40)..]);
    }
    // the client reads the inflated data
    let before = Groups::all().size();
    Groups::clear();
    mindustry::net::network_io::NetworkIO::load_world(arc_core::rt::zip::InflaterInputStream::new(std::io::Cursor::new(out)));
    println!("entities before {before}, after {}", Groups::all().size());
}
