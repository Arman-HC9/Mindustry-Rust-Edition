//! Oracle for conveyors (golden: oracle/golden/ConveyorOracle.txt).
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
use mindustry::world::blocks::distribution::conveyor::ConveyorBuild;
use arc_core::rt::jio::DataOutputStream;
use arc_core::util::io::writes::Writes;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/ConveyorOracle.txt");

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
    for y in 3..=8 {
        for x in 3..=12 {
            if let Some(b) = Vars::world().build(x, y) {
                if let Some(c) = b.find_class::<ConveyorBuild>() {
                    s += &format!(
                        " [{},{} r{} n{} it{} bl{}/{} a{} m{} mi{} cl{}",
                        x,
                        y,
                        b.rotation(),
                        c.len.get(),
                        b.items().as_ref().unwrap().total(),
                        c.blendbits.get(),
                        c.blending.get(),
                        c.aligned.get(),
                        c.mid.get(),
                        f(c.minitem.get()),
                        f(c.clog_heat.get())
                    );
                    for i in 0..c.len.get() as usize {
                        s += &format!(" {}:{},{}", c.ids.borrow()[i].map_or("null".to_string(), |it| it.name.clone()), f(c.xs.get()[i]), f(c.ys.get()[i]));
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

#[test]
fn oracle_conveyor() {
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
    Mathf::rand().set_seed(5);

    Vars::world().load_generator(20, 12, |tiles| tiles.fill());
    let t = |x, y| Vars::world().tile(x, y).unwrap();
    for x in 4..=11 {
        t(x, 5).set_block_rot(if x < 8 { Blocks::conveyor() } else { Blocks::titanium_conveyor() }, Team::sharded(), 0);
    }
    t(7, 6).set_block_rot(Blocks::conveyor(), Team::sharded(), 3);
    t(7, 7).set_block_rot(Blocks::conveyor(), Team::sharded(), 3);
    for x in 4..=9 {
        t(x, 8).set_block_rot(Blocks::titanium_conveyor(), Team::sharded(), if x == 9 { 3 } else { 0 });
    }
    t(9, 7).set_block_rot(Blocks::titanium_conveyor(), Team::sharded(), 3);
    t(9, 6).set_block_rot(Blocks::titanium_conveyor(), Team::sharded(), 3);
    let mut out = Vec::new();
    dump("placed", &mut out);

    let feeder = Vars::world().build(4, 5).unwrap();
    let side = Vars::world().build(7, 7).unwrap();
    let src = Vars::world().build(4, 8).unwrap();
    feeder.handle_item(&feeder, Items::copper());
    run(5, "t5", &mut out);
    feeder.handle_item(&feeder, Items::lead());
    side.handle_item(&side, Items::coal());
    src.handle_item(&src, Items::sand());
    run(20, "t25", &mut out);
    for i in 0..4 {
        if feeder.accept_item(&feeder, Items::copper()) {
            feeder.handle_item(&feeder, Items::copper());
        }
        run(3, &format!("feed{i}"), &mut out);
    }
    run(60, "t100", &mut out);
    // stacks
    let mid = Vars::world().build(6, 5).unwrap();
    out.push(format!("acceptStack {} {}", mid.accept_stack(Items::copper(), 2, None), mid.remove_stack(Items::lead(), 1)));
    mid.handle_stack(Items::titanium(), 2, None);
    dump("stack", &mut out);
    run(40, "t140", &mut out);
    // write / read round trip
    let mut bytes = Vec::new();
    mid.write(&mut Writes::new(DataOutputStream::new(&mut bytes)));
    out.push(format!("write:{}", bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()));
    run(200, "t340", &mut out);

    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out.len(), golden.len());
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {i}");
    }
}
