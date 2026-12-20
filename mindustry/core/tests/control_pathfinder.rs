//! ControlPathfinder: a ground unit asks for a path around a wall and gets a waypoint.
use arc_core::core::Core;
use arc_core::settings::Settings;
use mindustry::content::blocks::Blocks;
use mindustry::core::content_loader::ContentLoader;
use mindustry::core::world::World;
use mindustry::game::team::Team;
use mindustry::vars::Vars;
use arc_core::math::geom::vec2::Vec2;
use mindustry::ai::control_pathfinder::ControlPathfinder;
use mindustry::content::unit_types::UnitTypes;

use std::rc::Rc;
use mindustry::net::host::Host;
use mindustry::net::net::{Net, NetProvider};
use mindustry::net::net_connection::NetConnection;
use mindustry::net::packet::Packet;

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
fn control_pathfinder_routes_around_wall() {
    Vars::set_headless(true);
    Core::set_files(std::sync::Arc::new(arc_core::mock::mock_files::MockFiles::new()));
    arc_core::rt::jfile::add_classpath_root(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Mindustry-160.8/core/assets").to_string());
    Core::set_settings(Settings::new());
    Vars::set_content(ContentLoader::new());
    Vars::set_logic_vars(mindustry::logic::global_vars::GlobalVars::new());
    ContentLoader::create_base_content();
    Vars::content().init();
    Core::set_audio(arc_core::mock::mock_audio::MockAudio::new());
    Core::set_app(Box::new(arc_core::mock::mock_application::MockApplication::new()));
    Vars::init_state();
    Vars::set_net(Net::new(Box::new(DummyNet)));
    Vars::set_world(World::new());
    Vars::set_indexer(mindustry::ai::block_indexer::BlockIndexer::new());
    Vars::set_spawner(mindustry::ai::wave_spawner::WaveSpawner::new());
    Vars::set_pathfinder(mindustry::ai::pathfinder::Pathfinder::new());
    Vars::set_control_path(ControlPathfinder::new());
    Vars::state().set(mindustry::core::game_state::State::playing);

    Vars::world().load_generator(60, 60, |tiles| {
        tiles.fill();
        // a vertical wall with a gap at the top
        for y in 0..50 {
            tiles.getn(30, y).set_block(Blocks::stone_wall());
        }
    });

    let unit = UnitTypes::dagger().create(Team::sharded());
    unit.set(10.0 * 8.0, 10.0 * 8.0);
    unit.add();
    let dest = Vec2::new(50.0 * 8.0, 10.0 * 8.0);

    let mut got = None;
    for _ in 0..120 {
        std::thread::sleep(std::time::Duration::from_millis(35));
        Vars::state().update_id += 1;
        Vars::pathfinder().update();
        Vars::control_path().update();
        let r = Vars::control_path().get_path_position(&unit, &dest);
        if r.move_ {
            got = Some(r.dest);
            break;
        }
    }
    let d = got.expect("no waypoint");
    // the straight line is blocked: the waypoint must lead up toward the gap, not straight east
    assert!(d.x < 30.0 * 8.0, "waypoint {:?}", (d.x, d.y));
}
