//! Oracle for junction, router, sorter, overflow gate, bridge, ducts and stack conveyors (golden: oracle/golden/DistributionOracle.txt).
use std::rc::Rc;

use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use mindustry::ai::block_indexer::BlockIndexer;
use mindustry::ai::unit_command::UnitCommand;
use mindustry::ai::unit_stance::UnitStance;
use mindustry::ai::wave_spawner::WaveSpawner;
use mindustry::content::blocks::Blocks;
use mindustry::content::bullets::Bullets;
use mindustry::content::items::Items;
use mindustry::content::liquids::Liquids;
use mindustry::content::status_effects::StatusEffects;
use mindustry::content::unit_types::UnitTypes;
use mindustry::core::content_loader::ContentLoader;
use mindustry::core::game_state::GameState;
use mindustry::core::world::World;
use mindustry::ctype::content::ContentExt;
use mindustry::ctype::content_type::ContentType;
use mindustry::game::team::Team;
use mindustry::gen_::*;
use mindustry::net::host::Host;
use mindustry::net::net::{Net, NetProvider};
use mindustry::net::net_connection::NetConnection;
use mindustry::net::packet::Packet;
use mindustry::type_::status_effect::StatusEffect;
use mindustry::io::type_io::JObj;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/DistributionOracle.txt");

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

fn dump(step: &str, out: &mut Vec<String>) {
    let mut s = format!("{step}:");
    for y in 0..18 {
        for x in 0..24 {
            if let Some(b) = Vars::world().build(x, y) {
                let t = b.tile();
                if t.x.get() as i32 == x && t.y.get() as i32 == y {
                    let items = b.items();
                    s += &format!(" [{}@{},{} r{} t{}", b.block().name, x, y, b.rotation(), items.as_ref().map_or(-1, |i| i.total()));
                    if let Some(i) = items.as_ref() {
                        for it in Vars::content().items().iter() {
                            if i.get(it) > 0 {
                                s += &format!(" {}={}", it.name, i.get(it));
                            }
                        }
                    }
                    s += "]";
                }
            }
        }
    }
    out.push(s);
}

fn run(ticks: i32, name: &str, out: &mut Vec<String>) {
    for _ in 0..ticks {
        Time::update();
        Groups::update();
    }
    dump(name, out);
}

fn conveyors(x1: i32, x2: i32, y: i32, rot: i32) {
    for x in x1..=x2 {
        Vars::world().tile(x, y).unwrap().set_block_rot(Blocks::conveyor(), Team::sharded(), rot);
    }
}

#[test]
fn oracle_distribution() {
    Vars::set_headless(true);
    arc_core::core::Core::set_app(Box::new(arc_core::mock::mock_application::MockApplication::new()));
    arc_core::core::Core::set_audio(arc_core::mock::mock_audio::MockAudio::new());
    Vars::set_content(ContentLoader::new());
    UnitCommand::load_all();
    Items::load();
    UnitStance::load_all();
    StatusEffects::load();
    Liquids::load();
    Bullets::load();
    UnitTypes::load();
    Blocks::load();
    for c in Vars::content().get_by(ContentType::status).iter() {
        c.find_class::<StatusEffect>().unwrap().init();
    }
    Vars::set_state(GameState::new());
    Vars::set_world(World::new());
    Groups::init();
    Vars::set_net(Net::new(Box::new(DummyNet)));
    Vars::set_collisions(mindustry::entities::entity_collisions::EntityCollisions::new());
    Vars::set_indexer(BlockIndexer::new());
    Vars::set_spawner(WaveSpawner::new());
    Vars::state().rules.disable_unit_cap = true;
    Time::get().delta = 1.0;
    Mathf::rand().set_seed(11);

    Vars::world().load_generator(24, 18, |tiles| tiles.fill());
    let t = Team::sharded();
    let put = |x: i32, y: i32, b: &'static dyn mindustry::world::block::BlockT, rot: i32| Vars::world().tile(x, y).unwrap().set_block_rot(b, t, rot);
    // junction line
    conveyors(2, 3, 2, 0);
    put(4, 2, Blocks::junction(), 0);
    conveyors(5, 7, 2, 0);
    // router with three outputs
    conveyors(2, 3, 5, 0);
    put(4, 5, Blocks::router(), 0);
    conveyors(4, 4, 6, 1);
    conveyors(4, 4, 4, 3);
    conveyors(5, 5, 5, 0);
    // sorter set to copper
    put(6, 5, Blocks::sorter(), 0);
    conveyors(7, 8, 5, 0);
    conveyors(6, 6, 6, 1);
    conveyors(6, 6, 4, 3);
    // overflow gate
    conveyors(2, 3, 9, 0);
    put(4, 9, Blocks::overflow_gate(), 0);
    conveyors(5, 5, 9, 1);
    conveyors(5, 5, 10, 1);
    conveyors(5, 5, 11, 1);
    conveyors(4, 4, 10, 1);
    conveyors(4, 4, 8, 3);
    // item bridge
    conveyors(11, 13, 3, 0);
    put(14, 3, Blocks::item_bridge(), 0);
    put(17, 3, Blocks::item_bridge(), 0);
    conveyors(18, 20, 3, 0);
    // duct chain
    put(11, 7, Blocks::duct(), 0);
    put(12, 7, Blocks::duct(), 0);
    put(13, 7, Blocks::duct_router(), 0);
    put(14, 7, Blocks::duct(), 0);
    put(13, 8, Blocks::duct(), 1);
    put(13, 6, Blocks::duct(), 3);
    // stack conveyor line
    for x in 11..=16 {
        put(x, 12, Blocks::plastanium_conveyor(), 0);
    }

    let b = |x, y| Vars::world().tile(x, y).unwrap().build().unwrap();
    b(6, 5).configured(None, Some(&JObj::Content(Items::copper())));
    b(13, 7).configured(None, Some(&JObj::Content(Items::lead())));
    b(14, 3).configured(None, Some(&JObj::Int(mindustry_pack(17, 3))));
    let mut out = Vec::new();
    dump("placed", &mut out);

    let feeders = [b(2, 2), b(2, 5), b(2, 9), b(11, 3)];
    let seq = [Items::copper(), Items::lead(), Items::coal(), Items::sand(), Items::copper(), Items::copper(), Items::lead(), Items::titanium()];
    let mut n = 0;
    for round in 0..8 {
        for fb in feeders.iter() {
            let it = seq[n % seq.len()];
            n += 1;
            if fb.accept_item(fb, it) {
                fb.handle_item(fb, it);
            }
        }
        run(7, &format!("r{round}"), &mut out);
    }
    let duct = b(11, 7);
    for i in 0..6 {
        let it = seq[i];
        if duct.accept_item(&duct, it) {
            duct.handle_item(&duct, it);
        }
        run(9, &format!("duct{i}"), &mut out);
    }
    run(150, "t200", &mut out);

    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out.len(), golden.len());
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {i}");
    }
}

fn mindustry_pack(x: i32, y: i32) -> i32 {
    arc_core::math::geom::point2::Point2::pack(x, y)
}
