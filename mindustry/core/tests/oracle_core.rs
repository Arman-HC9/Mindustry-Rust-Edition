//! Oracle for cores and storage blocks (golden: oracle/golden/CoreOracle.txt).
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
use mindustry::world::blocks::storage::core_block::CoreBuild;
use mindustry::world::blocks::storage::storage_block::StorageBuild;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/CoreOracle.txt");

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
    for t in [Team::sharded(), Team::crux()] {
        for c in t.data().cores.borrow().iter() {
            let core = CoreBuild::of(&**c);
            let items = c.items();
            let items = items.as_ref().unwrap();
            s += &format!(" core/{}@{},{} cap{} tot{}", t.id, c.tile_x(), c.tile_y(), core.storage_capacity.get(), items.total());
            for it in Vars::content().items().iter() {
                if items.get(it) > 0 {
                    s += &format!(" {}={}", it.name, items.get(it));
                }
            }
        }
    }
    for y in 0..24 {
        for x in 0..24 {
            if let Some(b) = Vars::world().build(x, y) {
                if let Some(sb) = b.find_class::<StorageBuild>() {
                    let tl = b.tile();
                    if tl.x.get() as i32 == x && tl.y.get() as i32 == y {
                        let linked = sb.linked_core.borrow().clone();
                        let same = linked.as_ref().is_some_and(|l| match (&*l.items(), &*b.items()) {
                            (Some(a), Some(c)) => a.same(c),
                            _ => false,
                        });
                        s += &format!(" [{}@{},{} t{} linked{} tot{} same{}]", b.block().name, x, y, b.team().id, linked.is_some(), b.items().as_ref().unwrap().total(), same);
                    }
                }
            }
        }
    }
    out.push(s);
}

#[test]
fn oracle_core() {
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
    Mathf::rand().set_seed(3);

    Vars::world().load_generator(24, 24, |tiles| tiles.fill());
    let t = Team::sharded();
    let put = |x: i32, y: i32, b: &'static dyn mindustry::world::block::BlockT, team: &'static Team| Vars::world().tile(x, y).unwrap().set_block_team(b, team);
    put(10, 10, Blocks::core_shard(), t);
    put(12, 10, Blocks::container(), t);
    put(10, 7, Blocks::vault(), t);
    put(6, 10, Blocks::container(), t);
    let mut out = Vec::new();
    dump("placed", &mut out);
    let b = |x, y| Vars::world().build(x, y).unwrap();
    let core = b(10, 10);
    let cont = b(12, 10);
    let far = b(6, 10);
    core.handle_item(&core, Items::copper());
    core.handle_stack(Items::lead(), 40, None);
    cont.handle_item(&core, Items::titanium());
    far.handle_stack(Items::sand(), 30, None);
    for _ in 0..200 {
        core.handle_stack(Items::coal(), 1000, None);
    }
    dump("items", &mut out);
    out.push(format!(
        "accept {} {} {} max {} {} {}",
        core.accept_item(&core, Items::copper()),
        cont.accept_item(&core, Items::copper()),
        far.accept_item(&core, Items::sand()),
        core.get_maximum_accepted(Items::copper()),
        cont.get_maximum_accepted(Items::copper()),
        far.get_maximum_accepted(Items::copper())
    ));
    // second container joins
    put(10, 12, Blocks::container(), t);
    dump("second container", &mut out);
    // remove one container from the network
    Vars::world().tile(12, 10).unwrap().remove();
    dump("removed container", &mut out);
    // a rival core
    put(18, 18, Blocks::core_shard(), Team::crux());
    dump("rival", &mut out);
    Vars::world().tile(10, 10).unwrap().remove();
    dump("removed core", &mut out);

    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out.len(), golden.len());
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {i}");
    }
}
