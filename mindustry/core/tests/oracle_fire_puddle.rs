//! Oracle for Fires and Puddles (golden: oracle/golden/FirePuddleOracle.txt).
use std::rc::Rc;

use arc_core::rt::java::float_to_string as f;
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
use mindustry::entities::fires::Fires;
use mindustry::entities::puddles::Puddles;
use mindustry::game::team::Team;
use mindustry::gen_::*;
use mindustry::net::host::Host;
use mindustry::net::net::{Net, NetProvider};
use mindustry::net::net_connection::NetConnection;
use mindustry::net::packet::Packet;
use mindustry::type_::status_effect::StatusEffect;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/FirePuddleOracle.txt");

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
    let mut s = format!("{step}: all={} sync={} |", Groups::all().size(), Groups::sync().size());
    let world = Vars::world();
    let tiles = world.tiles();
    for t in tiles.iter() {
        if let Some(fire) = Fires::get(Some(&t)) {
            s += &format!(" F{},{}={}/{}", t.x.get(), t.y.get(), f(fire.time()), f(fire.lifetime()));
        }
    }
    s += " |";
    for t in tiles.iter() {
        if let Some(p) = Puddles::get(Some(&t)) {
            s += &format!(" P{},{}={}:{}", t.x.get(), t.y.get(), p.liquid().map_or("null".to_string(), |l| l.name.clone()), f(p.amount()));
        }
    }
    out.push(s);
}

fn run(ticks: i32, name: &str, out: &mut Vec<String>) {
    for _ in 0..ticks {
        Time::update();
        Groups::update();
        Groups::bullet().update();
    }
    dump(name, out);
}

#[test]
fn oracle_fire_puddle() {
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
    Time::get().delta = 1.0;
    Mathf::rand().set_seed(2024);

    Vars::world().load_generator(30, 30, |tiles| {
        tiles.fill();
    });
    let w = Vars::world();
    w.tile(5, 5).unwrap().set_block_team(Blocks::container(), Team::sharded());
    w.tile(8, 5).unwrap().set_block_team(Blocks::copper_wall(), Team::sharded());
    w.tile(5, 5).unwrap().build().unwrap().items().as_mut().unwrap().add(Items::coal(), 100);
    Time::get().delta = 1.0;
    let mut out = Vec::new();
    let t = |x, y| Vars::world().tile(x, y).unwrap();

    Fires::create(Some(&t(5, 5)));
    Fires::create(Some(&t(20, 20)));
    dump("fires", &mut out);
    for i in 0..60 {
        Time::update();
        Groups::update();
        Groups::bullet().update();
        let bb = t(5, 5).build();
        let mut q = format!("dbg {} b={} bul={} fires={}", i, bb.map_or("null".to_string(), |b| f(b.health())), Groups::bullet().size(), Groups::all().size());
        Groups::bullet().each(|b| q += &format!(" {}@{},{}", b.type_().id.get(), f(b.x()), f(b.y())));
        out.push(q);
    }
    run(0, "t60", &mut out);
    out.push(format!("has {} {} {}", Fires::has(5, 5), Fires::has(20, 20), Fires::has(1, 1)));
    Fires::extinguish(Some(&t(5, 5)), 100.0);
    run(1, "extinguished", &mut out);

    Puddles::deposit(&t(10, 10), Liquids::oil(), 40.0);
    Puddles::deposit(&t(12, 10), Liquids::water(), 30.0);
    Puddles::deposit(&t(14, 10), Liquids::slag(), 20.0);
    Puddles::deposit_source(Some(&t(10, 10)), &t(10, 11), Liquids::oil(), 5.0);
    dump("puddles", &mut out);
    run(40, "p40", &mut out);
    Puddles::deposit(&t(14, 10), Liquids::water(), 20.0);
    Puddles::deposit(&t(10, 10), Liquids::slag(), 20.0);
    Puddles::deposit(&t(12, 10), Liquids::oil(), 20.0);
    run(60, "react60", &mut out);
    Puddles::deposit(&t(25, 25), Liquids::neoplasm(), 60.0);
    Puddles::deposit(&t(26, 25), Liquids::cryofluid(), 60.0);
    for i in 0..200 {
        Time::update();
        Groups::update();
        Groups::bullet().update();
        let mut q = format!("dbg2 {} bul={} all={}", i, Groups::bullet().size(), Groups::all().size());
        Groups::bullet().each(|b| q += &format!(" {}@{},{}", b.type_().id.get(), f(b.x()), f(b.y())));
        out.push(q);
    }
    run(0, "t200", &mut out);
    out.push(format!("hasLiquid {} {}", Puddles::has_liquid(Some(&t(12, 10)), Liquids::oil()), Puddles::has_liquid(Some(&t(12, 10)), Liquids::water())));

    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out.len(), golden.len());
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {i}");
    }
}
