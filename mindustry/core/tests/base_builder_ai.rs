//! BaseBuilderAI smoke test: an enemy team with a core on a small map queues base parts as build plans.
use arc_core::core::Core;
use arc_core::settings::Settings;
use mindustry::ai::base_builder_ai::BaseBuilderAI;
use mindustry::content::blocks::Blocks;
use mindustry::core::content_loader::ContentLoader;
use mindustry::core::game_state::GameState;
use mindustry::core::world::World;
use mindustry::game::team::Team;
use mindustry::vars::Vars;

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
fn base_builder_ai_queues_plans() {
    Vars::set_headless(true);
    Core::set_files(std::sync::Arc::new(arc_core::mock::mock_files::MockFiles::new()));
    arc_core::rt::jfile::add_classpath_root(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Mindustry-160.8/core/assets").to_string());
    arc_core::rt::jfile::add_classpath_root(concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources").to_string());
    Core::set_settings(Settings::new());
    Vars::set_content(ContentLoader::new());
    Vars::set_logic_vars(mindustry::logic::global_vars::GlobalVars::new());
    ContentLoader::create_base_content();
    Vars::content().init();
    Core::set_app(Box::new(arc_core::mock::mock_application::MockApplication::new()));
    Vars::init_state();
    Vars::set_net(Net::new(Box::new(DummyNet)));
    Vars::set_world(World::new());
    Vars::set_indexer(mindustry::ai::block_indexer::BlockIndexer::new());
    Vars::set_spawner(mindustry::ai::wave_spawner::WaveSpawner::new());
    Vars::set_pathfinder(mindustry::ai::pathfinder::Pathfinder::new());
    Vars::load_bases();
    let _ = GameState::new;
    Vars::state().rules.waves = true;
    Vars::state().rules.wave_team = Team::crux();

    Vars::world().load_generator(100, 100, |tiles| {
        tiles.fill();
        tiles.getn(50, 50).set_block_team(Blocks::core_shard(), Team::crux());
        tiles.getn(10, 10).set_block_team(Blocks::core_shard(), Team::sharded());
        tiles.getn(10, 90).set_overlay(Blocks::spawn());
        for (x, y) in [(60, 50), (61, 50), (60, 51), (61, 51), (45, 55), (46, 55)] {
            tiles.getn(x, y).set_overlay(Blocks::ore_copper());
        }
    });
    Vars::state().teams.update_team_stats();

    let ai = BaseBuilderAI::new(Team::crux());
    let mut queued = 0;
    for _ in 0..3000 {
        arc_core::util::time::Time::get().time += 1.0;
        Vars::pathfinder().update();
        ai.update();
        queued = Team::crux().data().plans.borrow().len();
        if queued > 0 {
            break;
        }
    }
    assert!(queued > 0, "no plan queued");
}
