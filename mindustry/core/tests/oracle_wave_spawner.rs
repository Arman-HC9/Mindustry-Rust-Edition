//! Oracle for WaveSpawner.spawnEnemies (golden: oracle/golden/WaveSpawnerOracle.txt).
use arc_core::math::geom::point2::Point2;
use arc_core::math::mathf::Mathf;
use arc_core::rt::java::float_to_string as f;
use arc_core::struct_::seq::Seq;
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
use mindustry::game::spawn_group::SpawnGroup;
use mindustry::game::team::Team;
use mindustry::gen_::*;
use mindustry::type_::item_stack::ItemStack;
use mindustry::type_::status_effect::StatusEffect;
use mindustry::net::host::Host;
use mindustry::net::net::{Net, NetProvider};
use mindustry::net::net_connection::NetConnection;
use mindustry::net::packet::Packet;
use mindustry::vars::Vars;
use std::rc::Rc;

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

const GOLDEN: &str = include_str!("../../../oracle/golden/WaveSpawnerOracle.txt");

fn dump(step: &str, out: &mut Vec<String>) {
    out.push(format!("{step}: units={} spawning={}", Groups::unit().size(), Vars::spawner().is_spawning()));
    for u in Groups::unit().iter() {
        let (item, amount) = {
            let st = u.stack();
            (st.item, st.amount)
        };
        let mut t = format!(
            "  {} team={} x={} y={} rot={} shield={} elev={} item={}x{} statuses=",
            u.type_().name,
            u.team().id,
            f(u.x()),
            f(u.y()),
            f(u.rotation()),
            f(u.shield()),
            f(u.elevation()),
            item.name,
            amount
        );
        for c in Vars::content().get_by(ContentType::status).iter() {
            let e = c.find_class::<StatusEffect>().unwrap();
            if u.has_effect(e) {
                t += &format!("{}:{},", e.name, f(u.get_duration(e)));
            }
        }
        out.push(t);
    }
}

#[test]
fn oracle_wave_spawner() {
    Vars::set_headless(true);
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
    Vars::set_net(Net::new(Box::new(DummyNet)));
    Vars::set_indexer(BlockIndexer::new());
    Vars::set_spawner(WaveSpawner::new());
    Vars::state().rules.waves = true;
    Vars::state().rules.wave_team = Team::crux();

    Vars::world().load_generator(60, 50, |tiles| {
        tiles.fill();
        tiles.getn(5, 25).set_overlay(Blocks::spawn());
        tiles.getn(40, 8).set_overlay(Blocks::spawn());
    });

    let mut dag = SpawnGroup::new(UnitTypes::dagger());
    dag.unit_amount = 2;
    dag.unit_scaling = 2.0;
    dag.shields = 5.0;
    dag.shield_scaling = 1.0;
    dag.end = 8;
    let mut fl = SpawnGroup::new(UnitTypes::flare());
    fl.begin = 1;
    fl.unit_amount = 2;
    fl.effect = Some(StatusEffects::boss());
    fl.items = Some(ItemStack::new(Items::silicon(), 3));
    let mut one = SpawnGroup::new(UnitTypes::mace());
    one.spawn = Point2::pack(40, 8);
    one.begin = 2;
    one.spacing = 2;
    Vars::state().rules.spawns = Seq::from(vec![dag, fl, one]);

    let mut out = Vec::new();
    for wave in [1, 2, 3] {
        Vars::state().wave = wave;
        Mathf::rand().set_seed(1000 + wave as i64);
        Groups::unit().clear();
        Vars::spawner().spawn_enemies();
        dump(&format!("wave {wave}"), &mut out);
    }
    Vars::state().rules.air_use_spawns = true;
    Vars::state().wave = 2;
    Mathf::rand().set_seed(77);
    Groups::unit().clear();
    Vars::spawner().spawn_enemies();
    dump("wave 2 airUseSpawns", &mut out);

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
