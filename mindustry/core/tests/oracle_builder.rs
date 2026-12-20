//! Oracle for BuilderComp.updateBuildLogic (golden: oracle/golden/BuilderOracle.txt).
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
use mindustry::game::team::Team;
use mindustry::gen_::*;
use mindustry::net::host::Host;
use mindustry::net::net::{Net, NetProvider};
use mindustry::net::net_connection::NetConnection;
use mindustry::net::packet::Packet;
use mindustry::type_::status_effect::StatusEffect;
use mindustry::entities::units::build_plan::BuildPlan;
use mindustry::world::blocks::construct_block::ConstructBuild;
use mindustry::ai::types::no_ai::NoAI;
use mindustry::ai::pathfinder::Pathfinder;
use mindustry::ai::control_pathfinder::ControlPathfinder;
use mindustry::game::fog_control::FogControl;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/BuilderOracle.txt");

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

fn dump(step: &str, u: &Rc<dyn Unitc>, core: &Rc<dyn Buildingc>, out: &mut Vec<String>) {
    let mut s = format!("{step}:");
    for y in 8..=13 {
        for x in 6..=17 {
            let t = Vars::world().tile(x, y).unwrap();
            let build = t.build();
            if let Some(c) = build.as_ref().and_then(|b| b.find_class::<ConstructBuild>()) {
                s += &format!(" [{},{} {}/{} p{}]", x, y, c.current.get().name, c.previous.get().name, f(c.progress.get()));
            } else if let (false, Some(b)) = (std::ptr::addr_eq(t.block(), Blocks::air()), build.as_ref()) {
                if b.find_class::<mindustry::world::blocks::storage::core_block::CoreBuild>().is_none() {
                    s += &format!(" [{},{} {} r{} t{}]", x, y, t.block().name, b.rotation(), t.team().id);
                }
            }
        }
    }
    let items = core.items();
    let items = items.as_ref().unwrap();
    s += &format!(" core {}/{}/{}", items.get(Items::copper()), items.get(Items::lead()), items.get(Items::graphite()));
    let n = u.plans().len();
    let act = u.actively_building();
    s += &format!(" plans {} act {}", n, act);
    for p in u.plans().iter() {
        s += &format!(" {{{},{}{} i{} s{} p{}}}", p.x.get(), p.y.get(), if p.breaking.get() { " brk" } else { "" }, p.initialized.get(), p.stuck.get(), f(p.progress.get()));
    }
    out.push(s);
}

fn run(ticks: i32, name: &str, u: &Rc<dyn Unitc>, core: &Rc<dyn Buildingc>, out: &mut Vec<String>) {
    for _ in 0..ticks {
        Time::update();
        Groups::update();
        Groups::unit().update();
    }
    dump(name, u, core, out);
}

#[test]
fn oracle_builder() {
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
    for b in [Blocks::conveyor(), Blocks::titanium_conveyor(), Blocks::junction(), Blocks::router(), Blocks::duo(), Blocks::graphite_press(), Blocks::copper_wall(), Blocks::core_shard()] {
        b.init();
    }
    Vars::set_world(World::new());
    Groups::init();
    Vars::set_net(Net::new(Box::new(DummyNet)));
    Vars::set_collisions(mindustry::entities::entity_collisions::EntityCollisions::new());
    Vars::set_indexer(BlockIndexer::new());
    Vars::set_spawner(WaveSpawner::new());
    Vars::set_pathfinder(Pathfinder::new());
    Vars::set_control_path(ControlPathfinder::new());
    Vars::set_fog_control(FogControl::new());
    Vars::state().rules.disable_unit_cap = true;
    Time::get().delta = 1.0;
    Mathf::rand().set_seed(5);

    Vars::world().load_generator(30, 20, |tiles| tiles.fill());
    let t = |x, y| Vars::world().tile(x, y).unwrap();
    t(4, 10).set_block_rot(Blocks::core_shard(), Team::sharded(), 0);
    let core = Vars::world().build(4, 10).unwrap();
    core.items().as_mut().unwrap().add(Items::copper(), 200);
    core.items().as_mut().unwrap().add(Items::lead(), 100);
    // something to deconstruct
    t(10, 12).set_block_rot(Blocks::copper_wall(), Team::sharded(), 0);

    let u = UnitTypes::alpha().create(Team::sharded());
    u.set(9.0 * 8.0, 10.0 * 8.0);
    u.set_controller(NoAI::new());
    u.add();

    let mut out = Vec::new();
    u.add_build(Rc::new(BuildPlan::new(8, 10, 0, Some(Blocks::conveyor()))));
    u.add_build(Rc::new(BuildPlan::new(9, 10, 0, Some(Blocks::conveyor()))));
    u.add_build(Rc::new(BuildPlan::new(10, 10, 1, Some(Blocks::junction()))));
    u.add_build(Rc::new(BuildPlan::new(12, 10, 2, Some(Blocks::duo()))));
    u.add_build(Rc::new(BuildPlan::new_remove(10, 12)));
    u.add_build(Rc::new(BuildPlan::new(14, 10, 0, Some(Blocks::graphite_press()))));
    dump("start", &u, &core, &mut out);
    for i in 1..=16 {
        run(25, &format!("t{}", i * 25), &u, &core, &mut out);
    }
    // out of range plan
    u.add_build(Rc::new(BuildPlan::new(28, 18, 0, Some(Blocks::conveyor()))));
    run(50, "far", &u, &core, &mut out);
    // a plan blocked by the cost: titanium is missing
    u.plans().clear();
    u.add_build(Rc::new(BuildPlan::new(15, 13, 0, Some(Blocks::titanium_conveyor()))));
    run(50, "stuck", &u, &core, &mut out);
    core.items().as_mut().unwrap().add(Items::titanium(), 10);
    run(100, "titanium", &u, &core, &mut out);
    // infinite resources + instant build
    Vars::state().rules.infinite_resources = true;
    Vars::state().rules.instant_build = true;
    u.add_build(Rc::new(BuildPlan::new(16, 9, 0, Some(Blocks::router()))));
    u.add_build(Rc::new(BuildPlan::new(16, 10, 0, Some(Blocks::router()))));
    run(5, "instant", &u, &core, &mut out);

    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out.len(), golden.len());
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {i}");
    }
}
